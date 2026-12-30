//! `NALA-Grid` Distributed Rendering Scheduler & Future-Device Hot-Onboarding Engine.
//! Coordinates parallel frame/tile/shot execution across Studio workstations, NVIDIA GPUs,
//! Strix Halo UMA prefill workers, NALA-Grid workers, and any newly added accelerator hardware
//! with automatic fault-tolerant failover and `ZERO_MODEL_EVICTION` VRAM protection.

use std::fs;
use std::path::Path;

use crate::crypto_and_png::{JsonVal, json_escape, parse_json, sha256_hex};
use crate::hardware_hal::HardwareInventory;
use crate::security::{RuntimeConfig, sanitize_html_text, validate_outbound_url};

#[derive(Clone, Debug)]
pub struct GridDeviceNode {
    pub node_id: String,
    pub display_name: String,
    pub device_class: String,
    pub arch: String,
    pub vram_mb: u64,
    pub ram_mb: u64,
    pub link_gbps: f64,
    pub zero_model_eviction: bool,
    pub online: bool,
    pub role: String,
    pub endpoint_hint: String,
    pub pairing_fingerprint: String,
}

#[derive(Clone, Debug)]
pub struct RegisterDeviceRequest {
    pub node_id: String,
    pub display_name: String,
    pub device_class: String,
    pub arch: String,
    pub vram_mb: u64,
    pub ram_mb: u64,
    pub link_gbps: f64,
    pub endpoint_url: Option<String>,
    pub zero_model_eviction: bool,
}

#[derive(Clone, Debug)]
pub struct GridShardAssignment {
    pub node_id: String,
    pub display_name: String,
    pub device_class: String,
    pub role_assigned: String,
    pub unit_start: u32,
    pub unit_end: u32,
    pub unit_count: u32,
    pub reserved_vram_guard_mb: u64,
}

#[derive(Clone, Debug)]
pub struct DistributedRenderPlan {
    pub job_id: String,
    pub job_type: String,
    pub model_hint: String,
    pub total_units: u32,
    pub prefill_node_id: String,
    pub active_compute_nodes: usize,
    pub total_grid_vram_mb: u64,
    pub predicted_speedup_x: f64,
    pub job_crashed: bool,
    pub zero_model_eviction_preserved: bool,
    pub failover_events: Vec<String>,
    pub shards: Vec<GridShardAssignment>,
}

/// Return seeded logical cluster topology (0 private IPs or usernames) + persisted custom devices.
pub fn load_grid_devices(data_dir: &Path, hw: &HardwareInventory) -> Vec<GridDeviceNode> {
    let path = data_dir.join("nala_grid_devices.json");
    if let Ok(raw) = fs::read_to_string(&path)
        && let Ok(dom) = parse_json(&raw)
        && let Some(arr) = dom.as_arr()
    {
        let mut parsed = Vec::new();
        for item in arr {
            if let Some(node) = node_from_json(item) {
                parsed.push(node);
            }
        }
        if !parsed.is_empty() {
            return parsed;
        }
    }

    default_grid_topology(hw)
}

fn default_grid_topology(hw: &HardwareInventory) -> Vec<GridDeviceNode> {
    let local_vram: u64 = hw.gpus.iter().map(|g| g.vram_total_mb).sum();
    let local_class = if hw.os == "macos" && hw.arch == "aarch64" {
        "apple_silicon_metal"
    } else if hw.recommended_mode.contains("blackwell") {
        "nvidia_blackwell_cuda"
    } else if hw.recommended_mode.contains("thin_client") {
        "thin_client_0w"
    } else {
        "nvidia_rtx_cuda"
    };

    vec![
        GridDeviceNode {
            node_id: "local-studio-primary".to_string(),
            display_name: format!("Local Workstation ({}/{})", hw.os, hw.arch),
            device_class: local_class.to_string(),
            arch: hw.arch.clone(),
            vram_mb: local_vram.max(4096),
            ram_mb: hw.total_ram_mb,
            link_gbps: 10.0,
            zero_model_eviction: true,
            online: true,
            role: "primary_studio_metal_or_gpu".to_string(),
            endpoint_hint: "local-loopback".to_string(),
            pairing_fingerprint: fingerprint_of("local-studio-primary", local_class),
        },
        GridDeviceNode {
            node_id: "nala-gpu-dual-blackwell".to_string(),
            display_name: "NALA Dual-Blackwell Diffusion Node (2x 24GB Guarded)".to_string(),
            device_class: "nvidia_blackwell_cuda".to_string(),
            arch: "x86_64".to_string(),
            vram_mb: 49152,
            ram_mb: 252928,
            link_gbps: 10.0,
            zero_model_eviction: true,
            online: true,
            role: "diffusion_heavy_48gb_layersplit".to_string(),
            endpoint_hint: "paired-mesh:primary-gpu".to_string(),
            pairing_fingerprint: fingerprint_of("nala-gpu-dual-blackwell", "nvidia_blackwell_cuda"),
        },
        GridDeviceNode {
            node_id: "nala-uma-prefill-worker".to_string(),
            display_name: "NALA Unified Memory Storyboard & Text-Encoder Worker".to_string(),
            device_class: "amd_strix_halo_uma".to_string(),
            arch: "x86_64".to_string(),
            vram_mb: 98304,
            ram_mb: 131072,
            link_gbps: 10.0,
            zero_model_eviction: true,
            online: true,
            role: "prefill_3000tok_and_burst".to_string(),
            endpoint_hint: "paired-mesh:uma-worker".to_string(),
            pairing_fingerprint: fingerprint_of("nala-uma-prefill-worker", "amd_strix_halo_uma"),
        },
        GridDeviceNode {
            node_id: "nala-grid-pool-01".to_string(),
            display_name: "NALA-Grid Elastic Tile & Frame Pool (Proxmox/Workstation)".to_string(),
            device_class: "nala_grid_worker".to_string(),
            arch: "x86_64".to_string(),
            vram_mb: 16384,
            ram_mb: 65536,
            link_gbps: 2.5,
            zero_model_eviction: false,
            online: true,
            role: "distributed_tile_frame_worker".to_string(),
            endpoint_hint: "paired-mesh:nala-grid".to_string(),
            pairing_fingerprint: fingerprint_of("nala-grid-pool-01", "nala_grid_worker"),
        },
    ]
}

/// Hot-onboard any current or future device (Blackwell/RTX, Grace-Blackwell ARM64,
/// Apple Silicon M-series, AMD Strix/ROCm, Custom NPU, or 0W Thin-Client) into `NALA-Grid`.
pub fn register_grid_device(
    data_dir: &Path,
    hw: &HardwareInventory,
    cfg: &RuntimeConfig,
    req: RegisterDeviceRequest,
) -> Result<Vec<GridDeviceNode>, String> {
    let clean_id: String = req
        .node_id
        .trim()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .take(40)
        .collect();
    if clean_id.is_empty() {
        return Err("node_id must not be empty".to_string());
    }

    let endpoint_hint = if let Some(url) = req.endpoint_url.as_deref().filter(|s| !s.trim().is_empty()) {
        validate_outbound_url(url, &cfg.paired_hosts)?
    } else {
        format!("paired-mesh:{}", clean_id)
    };

    let role = if req.device_class == "thin_client_0w" {
        "thin_client_remote_ui_0w".to_string()
    } else if req.device_class.contains("uma") || req.device_class.contains("grace_blackwell") {
        "uma_prefill_and_distributed_worker".to_string()
    } else {
        "distributed_tile_frame_worker".to_string()
    };

    let node = GridDeviceNode {
        node_id: clean_id.clone(),
        display_name: sanitize_html_text(if req.display_name.trim().is_empty() {
            &clean_id
        } else {
            req.display_name.trim()
        }),
        device_class: sanitize_html_text(&req.device_class),
        arch: if req.arch.trim().is_empty() {
            "aarch64".to_string()
        } else {
            sanitize_html_text(req.arch.trim())
        },
        vram_mb: if req.device_class == "thin_client_0w" { 0 } else { req.vram_mb.max(2048) },
        ram_mb: req.ram_mb.max(4096),
        link_gbps: req.link_gbps.clamp(0.1, 400.0),
        zero_model_eviction: req.zero_model_eviction,
        online: true,
        role,
        endpoint_hint,
        pairing_fingerprint: fingerprint_of(&clean_id, &req.device_class),
    };

    let mut list = load_grid_devices(data_dir, hw);
    if let Some(slot) = list.iter_mut().find(|n| n.node_id == clean_id) {
        *slot = node;
    } else {
        list.push(node);
    }

    let _ = fs::create_dir_all(data_dir);
    fs::write(data_dir.join("nala_grid_devices.json"), grid_devices_json(&list))
        .map_err(|e| format!("Failed saving nala_grid_devices.json: {}", e))?;
    Ok(list)
}

pub fn remove_grid_device(
    data_dir: &Path,
    hw: &HardwareInventory,
    node_id: &str,
) -> Result<Vec<GridDeviceNode>, String> {
    if node_id == "local-studio-primary" {
        return Err("Cannot remove primary local studio node".to_string());
    }
    let mut list = load_grid_devices(data_dir, hw);
    let before = list.len();
    list.retain(|n| n.node_id != node_id);
    if list.len() == before {
        return Err(format!("Grid node '{}' not found", node_id));
    }
    let _ = fs::create_dir_all(data_dir);
    fs::write(data_dir.join("nala_grid_devices.json"), grid_devices_json(&list))
        .map_err(|e| format!("Failed saving nala_grid_devices.json: {}", e))?;
    Ok(list)
}

/// Partition video frames, 4K tiles, or storyboard shots across active `NALA-Grid` nodes,
/// reserving 15% VRAM headroom on `ZERO_MODEL_EVICTION` hosts and automatically failing over
/// if a node drops offline (`simulate_node_drop`).
pub fn plan_distributed_render(
    devices: &[GridDeviceNode],
    job_type: &str,
    total_units: u32,
    model_hint: &str,
    simulate_node_drop: Option<&str>,
) -> Result<DistributedRenderPlan, String> {
    let units = total_units.clamp(1, 4096);
    let mut failover_events = Vec::new();
    let mut workers: Vec<(&GridDeviceNode, u64)> = Vec::new();

    for d in devices {
        if let Some(drop_id) = simulate_node_drop
            && !drop_id.trim().is_empty()
            && d.node_id == drop_id.trim()
        {
            failover_events.push(format!(
                "FAILOVER: Node '{}' unreachable — shards automatically re-routed to healthy NALA-Grid peers (0% work lost)",
                d.node_id
            ));
            continue;
        }
        if !d.online || d.device_class == "thin_client_0w" || d.vram_mb == 0 {
            continue;
        }
        let weight = compute_node_weight(d);
        workers.push((d, weight));
    }

    if workers.is_empty() {
        return Err("No online compute nodes available in NALA-Grid (all dropped or 0W Thin-Client)".to_string());
    }

    // Highest RAM node handles Conditioning/LLM Prefill so diffusion VRAM stays unfragmented.
    let prefill_node_id = workers
        .iter()
        .max_by_key(|(d, _)| d.ram_mb + d.vram_mb / 4)
        .map(|(d, _)| d.node_id.clone())
        .unwrap_or_else(|| workers[0].0.node_id.clone());

    let total_weight: u64 = workers.iter().map(|(_, w)| *w).sum::<u64>().max(1);
    let total_vram: u64 = workers.iter().map(|(d, _)| d.vram_mb).sum();
    let base_single_weight = workers.iter().map(|(_, w)| *w).max().unwrap_or(1).max(1);
    let speedup = ((total_weight as f64 / base_single_weight as f64) * 0.92).max(1.0);

    let mut shards = Vec::with_capacity(workers.len());
    let mut assigned = 0u32;

    for (idx, (dev, w)) in workers.iter().enumerate() {
        let count = if idx + 1 == workers.len() {
            units.saturating_sub(assigned)
        } else {
            let share = ((*w as f64 / total_weight as f64) * units as f64).round() as u32;
            share.min(units.saturating_sub(assigned))
        };
        if count == 0 && units >= workers.len() as u32 {
            continue;
        }
        let start = assigned;
        let end = assigned + count;
        assigned = end;
        let reserved_guard = if dev.zero_model_eviction {
            (dev.vram_mb * 15) / 100
        } else {
            0
        };
        let role_assigned = if dev.node_id == prefill_node_id && workers.len() > 1 {
            format!("conditioning_prefill + {} shard", job_type)
        } else {
            format!("{} worker shard", job_type)
        };
        shards.push(GridShardAssignment {
            node_id: dev.node_id.clone(),
            display_name: dev.display_name.clone(),
            device_class: dev.device_class.clone(),
            role_assigned,
            unit_start: start,
            unit_end: end,
            unit_count: count,
            reserved_vram_guard_mb: reserved_guard,
        });
    }

    let id_seed = format!("{}:{}:{}:{}", job_type, model_hint, units, workers.len());
    let job_id = format!("grid_{}", &sha256_hex(id_seed.as_bytes())[..12]);

    Ok(DistributedRenderPlan {
        job_id,
        job_type: job_type.to_string(),
        model_hint: model_hint.to_string(),
        total_units: units,
        prefill_node_id,
        active_compute_nodes: workers.len(),
        total_grid_vram_mb: total_vram,
        predicted_speedup_x: (speedup * 100.0).round() / 100.0,
        job_crashed: false,
        zero_model_eviction_preserved: true,
        failover_events,
        shards,
    })
}

fn compute_node_weight(d: &GridDeviceNode) -> u64 {
    let usable_vram = if d.zero_model_eviction {
        (d.vram_mb * 85) / 100
    } else {
        d.vram_mb
    };
    let class_mult = match d.device_class.as_str() {
        "arm64_grace_blackwell_spark" | "nvidia_blackwell_cuda" => 150,
        "nvidia_rtx_cuda" => 125,
        "apple_silicon_metal" => 115,
        "amd_strix_halo_uma" | "amd_rocm_proxmox" => 95,
        "future_custom_accelerator" => 130,
        _ => 75,
    };
    ((usable_vram / 1024).max(1) * class_mult) + (d.link_gbps as u64 * 5)
}

fn fingerprint_of(id: &str, class: &str) -> String {
    sha256_hex(format!("NALA-GRID:{}:{}", id, class).as_bytes())[..16].to_string()
}

fn node_from_json(v: &JsonVal) -> Option<GridDeviceNode> {
    let node_id = v.get("node_id")?.as_str()?.to_string();
    let device_class = v.get("device_class")?.as_str()?.to_string();
    Some(GridDeviceNode {
        node_id: node_id.clone(),
        display_name: v
            .get("display_name")
            .and_then(JsonVal::as_str)
            .unwrap_or(&node_id)
            .to_string(),
        device_class: device_class.clone(),
        arch: v
            .get("arch")
            .and_then(JsonVal::as_str)
            .unwrap_or("x86_64")
            .to_string(),
        vram_mb: v.get("vram_mb").and_then(JsonVal::as_u64).unwrap_or(16384),
        ram_mb: v.get("ram_mb").and_then(JsonVal::as_u64).unwrap_or(32768),
        link_gbps: v.get("link_gbps").and_then(JsonVal::as_f64).unwrap_or(2.5),
        zero_model_eviction: v
            .get("zero_model_eviction")
            .and_then(JsonVal::as_bool)
            .unwrap_or(true),
        online: v.get("online").and_then(JsonVal::as_bool).unwrap_or(true),
        role: v
            .get("role")
            .and_then(JsonVal::as_str)
            .unwrap_or("distributed_tile_frame_worker")
            .to_string(),
        endpoint_hint: v
            .get("endpoint_hint")
            .and_then(JsonVal::as_str)
            .unwrap_or("paired-mesh")
            .to_string(),
        pairing_fingerprint: v
            .get("pairing_fingerprint")
            .and_then(JsonVal::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| fingerprint_of(&node_id, &device_class)),
    })
}

pub fn grid_devices_json(list: &[GridDeviceNode]) -> String {
    let items: Vec<String> = list
        .iter()
        .map(|d| {
            format!(
                "{{\"node_id\":{},\"display_name\":{},\"device_class\":{},\"arch\":{},\"vram_mb\":{},\"ram_mb\":{},\"link_gbps\":{:.1},\"zero_model_eviction\":{},\"online\":{},\"role\":{},\"endpoint_hint\":{},\"pairing_fingerprint\":{}}}",
                json_escape(&d.node_id),
                json_escape(&d.display_name),
                json_escape(&d.device_class),
                json_escape(&d.arch),
                d.vram_mb,
                d.ram_mb,
                d.link_gbps,
                d.zero_model_eviction,
                d.online,
                json_escape(&d.role),
                json_escape(&d.endpoint_hint),
                json_escape(&d.pairing_fingerprint)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

impl DistributedRenderPlan {
    pub fn to_json_string(&self) -> String {
        let fails: Vec<String> = self.failover_events.iter().map(|s| json_escape(s)).collect();
        let shards: Vec<String> = self
            .shards
            .iter()
            .map(|s| {
                format!(
                    "{{\"node_id\":{},\"display_name\":{},\"device_class\":{},\"role_assigned\":{},\"unit_start\":{},\"unit_end\":{},\"unit_count\":{},\"reserved_vram_guard_mb\":{}}}",
                    json_escape(&s.node_id),
                    json_escape(&s.display_name),
                    json_escape(&s.device_class),
                    json_escape(&s.role_assigned),
                    s.unit_start,
                    s.unit_end,
                    s.unit_count,
                    s.reserved_vram_guard_mb
                )
            })
            .collect();
        format!(
            "{{\"job_id\":{},\"job_type\":{},\"model_hint\":{},\"total_units\":{},\"prefill_node_id\":{},\"active_compute_nodes\":{},\"total_grid_vram_mb\":{},\"predicted_speedup_x\":{:.2},\"job_crashed\":{},\"zero_model_eviction_preserved\":{},\"failover_events\":[{}],\"shards\":[{}]}}",
            json_escape(&self.job_id),
            json_escape(&self.job_type),
            json_escape(&self.model_hint),
            self.total_units,
            json_escape(&self.prefill_node_id),
            self.active_compute_nodes,
            self.total_grid_vram_mb,
            self.predicted_speedup_x,
            self.job_crashed,
            self.zero_model_eviction_preserved,
            fails.join(","),
            shards.join(",")
        )
    }
}

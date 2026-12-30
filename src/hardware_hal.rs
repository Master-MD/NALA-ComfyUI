//! Cross-OS GPU Hardware Abstraction Layer (`HAL`), PCI Vendor/Device Detector,
//! `nala-nvdriver-ctl` Blackwell `0x2c34` Hard-Lock Guardian, and Thin-Client 0W Mode.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

static HW_CACHE_FULL: OnceLock<HardwareInventory> = OnceLock::new();
static HW_CACHE_THIN: OnceLock<HardwareInventory> = OnceLock::new();

#[derive(Clone, Debug)]
pub struct GpuDeviceInfo {
    pub index: usize,
    pub vendor: String,
    pub vendor_id: String,
    pub device_id: String,
    pub name: String,
    pub backend: String,
    pub vram_total_mb: u64,
    pub vram_free_mb: u64,
    pub nvdriver_hardlock: bool,
    pub sandbox_approved: bool,
    pub execution_tier: String,
}

#[derive(Clone, Debug)]
pub struct HardwareInventory {
    pub os: String,
    pub arch: String,
    pub cpu_cores: usize,
    pub total_ram_mb: u64,
    pub recommended_mode: String,
    pub metal_helper_path: Option<String>,
    pub ffmpeg_available: bool,
    pub blender_available: bool,
    pub rustc_available: bool,
    pub gpus: Vec<GpuDeviceInfo>,
}

impl HardwareInventory {
    /// Cached hardware probe (`OnceLock`) — eliminates repeated subprocess spawns (`< 0.5 ms`).
    pub fn probe_cached(thin_client_forced: bool) -> Self {
        if thin_client_forced {
            HW_CACHE_THIN.get_or_init(|| Self::probe(true)).clone()
        } else {
            HW_CACHE_FULL.get_or_init(|| Self::probe(false)).clone()
        }
    }

    pub fn probe(thin_client_forced: bool) -> Self {
        let os = env::consts::OS.to_string();
        let arch = env::consts::ARCH.to_string();
        let cpu_cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);

        let total_ram_mb = probe_system_ram_mb(&os);
        let mut gpus = Vec::new();

        match os.as_str() {
            "macos" => probe_macos_gpus(&arch, total_ram_mb, &mut gpus),
            "linux" => probe_linux_gpus(&mut gpus),
            "windows" => probe_windows_gpus(&mut gpus),
            _ => {}
        }

        if gpus.is_empty() {
            gpus.push(GpuDeviceInfo {
                index: 0,
                vendor: "CPU-SIMD".to_string(),
                vendor_id: "0x0000".to_string(),
                device_id: "0x0000".to_string(),
                name: format!("Pure-Rust Multi-Thread CPU Compute ({} cores)", cpu_cores),
                backend: "rust_simd_cpu".to_string(),
                vram_total_mb: total_ram_mb / 2,
                vram_free_mb: total_ram_mb / 3,
                nvdriver_hardlock: false,
                sandbox_approved: true,
                execution_tier: "cpu_fallback".to_string(),
            });
        }

        let has_only_intel_igpu = gpus
            .iter()
            .all(|g| g.vendor_id == "0x8086" || g.backend == "rust_simd_cpu");

        let recommended_mode = if thin_client_forced {
            "thin_client_0w_remote_mesh".to_string()
        } else if os == "macos" && arch == "aarch64" {
            "apple_metal_unified_studio".to_string()
        } else if gpus.iter().any(|g| g.device_id == "0x2c34") {
            "dual_blackwell_nvdriver_guarded".to_string()
        } else if gpus.iter().any(|g| g.vendor_id == "0x1002") {
            "amd_rocm_vulkan_uma".to_string()
        } else if has_only_intel_igpu && os == "linux" {
            "thin_client_0w_remote_mesh".to_string()
        } else {
            "native_rust_local_compute".to_string()
        };

        let metal_helper_path = find_metal_helper();
        let ffmpeg_available = cmd_exists("ffmpeg");
        let blender_available = cmd_exists("blender");
        let rustc_available = cmd_exists("rustc");

        Self {
            os,
            arch,
            cpu_cores,
            total_ram_mb,
            recommended_mode,
            metal_helper_path,
            ffmpeg_available,
            blender_available,
            rustc_available,
            gpus,
        }
    }

    pub fn to_json_string(&self) -> String {
        let mut out = String::from("{");
        out.push_str(&format!("\"os\":\"{}\",", self.os));
        out.push_str(&format!("\"arch\":\"{}\",", self.arch));
        out.push_str(&format!("\"cpu_cores\":{},", self.cpu_cores));
        out.push_str(&format!("\"total_ram_mb\":{},", self.total_ram_mb));
        out.push_str(&format!("\"recommended_mode\":\"{}\",", self.recommended_mode));
        out.push_str(&format!(
            "\"metal_helper_available\":{},",
            self.metal_helper_path.is_some()
        ));
        out.push_str(&format!("\"ffmpeg_available\":{},", self.ffmpeg_available));
        out.push_str(&format!("\"blender_available\":{},", self.blender_available));
        out.push_str(&format!("\"rustc_available\":{},", self.rustc_available));
        let spark_ok = self.gpus.iter().any(|g| {
            g.backend.contains("blackwell")
                || g.backend.contains("ada")
                || g.backend.contains("ampere")
                || g.backend.contains("turing")
                || g.backend == "apple_metal"
        });
        let attn_priority = if self.gpus.iter().any(|g| g.backend.contains("blackwell") || g.backend.contains("ada")) {
            "cudnn_sm10x_sm90_priority"
        } else if self.gpus.iter().any(|g| g.vendor_id == "0x1002") {
            "conv2d_hip_fastpath"
        } else if self.gpus.iter().any(|g| g.device_id == "0x1eb1") {
            "spark_attention_turing"
        } else if self.gpus.iter().any(|g| g.device_id == "0x1bb0") {
            "fp32_vae_nan_guard"
        } else if self.os == "macos" {
            "apple_metal_sdpa"
        } else {
            "rust_simd_cpu_fallback"
        };
        out.push_str(&format!("\"spark_attention_supported\":{},", spark_ok));
        out.push_str(&format!("\"attention_priority\":\"{}\",", attn_priority));
        out.push_str("\"gpus\":[");
        for (i, g) in self.gpus.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"index\":{},\"vendor\":\"{}\",\"vendor_id\":\"{}\",\"device_id\":\"{}\",\"name\":\"{}\",\"backend\":\"{}\",\"vram_total_mb\":{},\"vram_free_mb\":{},\"nvdriver_hardlock\":{},\"sandbox_approved\":{},\"execution_tier\":\"{}\"}}",
                g.index,
                g.vendor.replace('"', "'"),
                g.vendor_id,
                g.device_id,
                g.name.replace('"', "'"),
                g.backend,
                g.vram_total_mb,
                g.vram_free_mb,
                g.nvdriver_hardlock,
                g.sandbox_approved,
                g.execution_tier
            ));
        }
        out.push_str("]}");
        out
    }
}

fn cmd_exists(bin: &str) -> bool {
    if let Ok(path_var) = env::var("PATH") {
        for dir in env::split_paths(&path_var) {
            let candidate = dir.join(bin);
            if candidate.is_file() {
                return true;
            }
            #[cfg(windows)]
            {
                let exe = dir.join(format!("{}.exe", bin));
                if exe.is_file() {
                    return true;
                }
            }
        }
    }
    for extra in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"] {
        if Path::new(extra).join(bin).is_file() {
            return true;
        }
    }
    false
}

pub fn find_metal_helper() -> Option<String> {
    if env::consts::OS != "macos" {
        return None;
    }
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let sibling = dir.join("nala-comfyui-metal");
        if sibling.is_file() {
            return Some(sibling.to_string_lossy().to_string());
        }
    }
    if let Ok(home) = env::var("HOME") {
        let user_bin = PathBuf::from(home).join("bin/nala-comfyui-metal");
        if user_bin.is_file() {
            return Some(user_bin.to_string_lossy().to_string());
        }
    }
    None
}

fn probe_system_ram_mb(os: &str) -> u64 {
    if os == "macos"
        && let Ok(out) = Command::new("sysctl").args(["-n", "hw.memsize"]).output()
        && out.status.success()
        && let Ok(bytes) = String::from_utf8_lossy(&out.stdout).trim().parse::<u64>()
    {
        return bytes / (1024 * 1024);
    }
    if os == "linux"
        && let Ok(meminfo) = fs::read_to_string("/proc/meminfo")
    {
        for line in meminfo.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                let kb: u64 = rest
                    .split_whitespace()
                    .next()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                if kb > 0 {
                    return kb / 1024;
                }
            }
        }
    }
    16384
}

fn probe_macos_gpus(arch: &str, total_ram_mb: u64, gpus: &mut Vec<GpuDeviceInfo>) {
    let brand = Command::new("sysctl")
        .args(["-n", "machdep.cpu.brand_string"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| format!("Apple {}", arch));

    if arch == "aarch64" {
        let unified_gpu_budget = (total_ram_mb * 75) / 100;
        gpus.push(GpuDeviceInfo {
            index: 0,
            vendor: "Apple Silicon".to_string(),
            vendor_id: "0x106b".to_string(),
            device_id: "metal-arm64".to_string(),
            name: format!("{} (Metal Unified Memory)", brand),
            backend: "apple_metal".to_string(),
            vram_total_mb: unified_gpu_budget,
            vram_free_mb: (unified_gpu_budget * 70) / 100,
            nvdriver_hardlock: false,
            sandbox_approved: true,
            execution_tier: "metal_unified_high_bandwidth".to_string(),
        });
    } else {
        gpus.push(GpuDeviceInfo {
            index: 0,
            vendor: "Apple Intel / Metal".to_string(),
            vendor_id: "0x106b".to_string(),
            device_id: "metal-x86_64".to_string(),
            name: format!("{} (Metal / AVX2)", brand),
            backend: "apple_metal_x64".to_string(),
            vram_total_mb: 8192,
            vram_free_mb: 6144,
            nvdriver_hardlock: false,
            sandbox_approved: true,
            execution_tier: "metal_intel".to_string(),
        });
    }
}

fn probe_linux_gpus(gpus: &mut Vec<GpuDeviceInfo>) {
    // 1. Direct Pure-Rust Sysfs PCI probe (works even when nvidia-smi hits NVML mismatch!)
    if let Ok(entries) = fs::read_dir("/sys/bus/pci/devices") {
        let mut idx = 0usize;
        let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            let class_hex = fs::read_to_string(p.join("class"))
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            // 0x0300xx = VGA compatible, 0x0302xx = 3D controller, 0x0380xx = Display controller
            if !(class_hex.starts_with("0x0300")
                || class_hex.starts_with("0x0302")
                || class_hex.starts_with("0x0380"))
            {
                continue;
            }
            let vendor_id = fs::read_to_string(p.join("vendor"))
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            let device_id = fs::read_to_string(p.join("device"))
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();

            let (vendor, name, backend, vram_mb, hardlock, sandbox_ok, tier) =
                classify_pci_gpu(&vendor_id, &device_id);
            gpus.push(GpuDeviceInfo {
                index: idx,
                vendor,
                vendor_id,
                device_id,
                name,
                backend,
                vram_total_mb: vram_mb,
                vram_free_mb: (vram_mb * 85) / 100,
                nvdriver_hardlock: hardlock,
                sandbox_approved: sandbox_ok,
                execution_tier: tier,
            });
            idx += 1;
        }
    }

    // 2. Enrich with live nvidia-smi telemetry if NVML is healthy
    if let Ok(out) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=index,name,memory.total,memory.free",
            "--format=csv,noheader,nounits",
        ])
        .output()
        && out.status.success()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let cols: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
            if cols.len() >= 4 {
                let g_idx: usize = cols[0].parse().unwrap_or(0);
                let g_name = cols[1].to_string();
                let total: u64 = cols[2].parse().unwrap_or(8192);
                let free: u64 = cols[3].parse().unwrap_or(total);
                if let Some(existing) = gpus
                    .iter_mut()
                    .find(|g| g.vendor_id == "0x10de" && g.index == g_idx)
                {
                    existing.name = g_name;
                    existing.vram_total_mb = total;
                    existing.vram_free_mb = free;
                } else if !gpus.iter().any(|g| g.vendor_id == "0x10de") {
                    gpus.push(GpuDeviceInfo {
                        index: g_idx,
                        vendor: "NVIDIA".to_string(),
                        vendor_id: "0x10de".to_string(),
                        device_id: "nvidia-smi".to_string(),
                        name: g_name,
                        backend: "rust_cuda_driver".to_string(),
                        vram_total_mb: total,
                        vram_free_mb: free,
                        nvdriver_hardlock: false,
                        sandbox_approved: true,
                        execution_tier: "cuda_discrete".to_string(),
                    });
                }
            }
        }
    }
}

fn probe_windows_gpus(gpus: &mut Vec<GpuDeviceInfo>) {
    for smi_bin in [
        "nvidia-smi",
        r"C:\Program Files\NVIDIA Corporation\NVSMI\nvidia-smi.exe",
        r"C:\Windows\System32\nvidia-smi.exe",
    ] {
        if let Ok(out) = Command::new(smi_bin)
            .args([
                "--query-gpu=index,name,memory.total,memory.free",
                "--format=csv,noheader,nounits",
            ])
            .output()
            && out.status.success()
        {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let cols: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                if cols.len() >= 4 {
                    gpus.push(GpuDeviceInfo {
                        index: cols[0].parse().unwrap_or(0),
                        vendor: "NVIDIA".to_string(),
                        vendor_id: "0x10de".to_string(),
                        device_id: "win-cuda".to_string(),
                        name: format!("{} (NALA Rust CUDA Portable)", cols[1]),
                        backend: "rust_cuda_windows_portable".to_string(),
                        vram_total_mb: cols[2].parse().unwrap_or(8192),
                        vram_free_mb: cols[3].parse().unwrap_or(6144),
                        nvdriver_hardlock: false,
                        sandbox_approved: true,
                        execution_tier: "cuda_windows_portable".to_string(),
                    });
                }
            }
            if !gpus.is_empty() {
                return;
            }
        }
    }

    // PowerShell WMI/CIM fallback when NVSMI is not installed in PATH
    if let Ok(out) = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name",
        ])
        .output()
        && out.status.success()
    {
        for (idx, line) in String::from_utf8_lossy(&out.stdout).lines().enumerate() {
            let name = line.trim();
            if name.is_empty() {
                continue;
            }
            let low = name.to_ascii_lowercase();
            let (vendor, vid, backend, vram, tier) = if low.contains("nvidia") {
                ("NVIDIA", "0x10de", "rust_cuda_windows_portable", 16384, "cuda_windows_portable")
            } else if low.contains("amd") || low.contains("radeon") {
                ("AMD", "0x1002", "rust_vulkan_directml", 16384, "amd_windows_vulkan")
            } else {
                ("Display", "0x8086", "vaapi_thin_client", 2048, "thin_client_offload")
            };
            gpus.push(GpuDeviceInfo {
                index: idx,
                vendor: vendor.to_string(),
                vendor_id: vid.to_string(),
                device_id: "win-cim".to_string(),
                name: name.to_string(),
                backend: backend.to_string(),
                vram_total_mb: vram,
                vram_free_mb: (vram * 80) / 100,
                nvdriver_hardlock: false,
                sandbox_approved: true,
                execution_tier: tier.to_string(),
            });
        }
    }
}

/// Classify PCI GPU IDs including NVIDIA Blackwell (GB202/GB203GL/Grace-Blackwell),
/// Ada Lovelace (RTX 4090/L40S), Ampere (RTX 3090/A6000), Turing (0x1eb1),
/// Pascal FP32-VAE-guarded (0x1bb0), AMD Vega 20 (0x66a1), and AMD Strix Halo UMA.
pub fn classify_pci_gpu(
    vendor_id: &str,
    device_id: &str,
) -> (String, String, String, u64, bool, bool, String) {
    match (vendor_id, device_id) {
        ("0x10de", "0x2c34") => (
            "NVIDIA".to_string(),
            "NVIDIA RTX PRO 4000 Blackwell (GB203GL · Signed-Canonical Guard)".to_string(),
            "rust_cuda_blackwell".to_string(),
            24576,
            true,
            false,
            "blackwell_24gb_fp8_bf16_hardlocked".to_string(),
        ),
        ("0x10de", "0x2b85") => (
            "NVIDIA".to_string(),
            "NVIDIA GeForce RTX 5090 Blackwell (32GB GDDR7)".to_string(),
            "rust_cuda_blackwell".to_string(),
            32768,
            false,
            true,
            "blackwell_32gb_fp8_nvfp4".to_string(),
        ),
        ("0x10de", "0x2c02") | ("0x10de", "0x2c05") => (
            "NVIDIA".to_string(),
            format!("NVIDIA GeForce RTX 5080/5070Ti Blackwell ({})", device_id),
            "rust_cuda_blackwell".to_string(),
            16384,
            false,
            true,
            "blackwell_16gb_fp8".to_string(),
        ),
        ("0x10de", "0x2900") | ("0x10de", "0x2941") | ("0x10de", "0x2980") => (
            "NVIDIA".to_string(),
            format!("NVIDIA Grace-Blackwell / DGX Spark UMA ({})", device_id),
            "rust_cuda_grace_blackwell_uma".to_string(),
            131072,
            false,
            true,
            "grace_blackwell_uma_128gb".to_string(),
        ),
        ("0x10de", "0x2684") | ("0x10de", "0x2704") | ("0x10de", "0x26b9") => (
            "NVIDIA".to_string(),
            format!("NVIDIA Ada Lovelace RTX 4090/L40S ({})", device_id),
            "rust_cuda_ada_fp8".to_string(),
            24576,
            false,
            true,
            "ada_24gb_fp8".to_string(),
        ),
        ("0x10de", "0x2204") | ("0x10de", "0x2230") | ("0x10de", "0x2206") => (
            "NVIDIA".to_string(),
            format!("NVIDIA Ampere RTX 3090/A6000 ({})", device_id),
            "rust_cuda_ampere_bf16".to_string(),
            24576,
            false,
            true,
            "ampere_24gb_bf16".to_string(),
        ),
        ("0x10de", "0x1eb1") => (
            "NVIDIA".to_string(),
            "NVIDIA Quadro RTX 4000 Turing (TU104GL · Sandbox Approved)".to_string(),
            "rust_cuda_turing".to_string(),
            8192,
            false,
            true,
            "turing_8gb_sandbox".to_string(),
        ),
        ("0x10de", "0x1bb0") => (
            "NVIDIA".to_string(),
            "NVIDIA Quadro P5000 Pascal (GP104GL · FP32 VAE Guarded)".to_string(),
            "rust_cuda_pascal".to_string(),
            16384,
            false,
            true,
            "pascal_16gb_fp32_vae_guarded".to_string(),
        ),
        ("0x10de", _) => (
            "NVIDIA".to_string(),
            format!("NVIDIA CUDA GPU ({})", device_id),
            "rust_cuda_driver".to_string(),
            16384,
            false,
            true,
            "cuda_discrete".to_string(),
        ),
        ("0x1002", "0x66a1") => (
            "AMD".to_string(),
            "AMD Radeon Pro VII / Vega 20 16GB HBM2 (1002:66a1)".to_string(),
            "rust_rocm_vulkan".to_string(),
            16384,
            false,
            true,
            "amd_vega20_16gb".to_string(),
        ),
        ("0x1002", "0x1586") | ("0x1002", "0x150e") | ("0x1002", "0x15bf") => (
            "AMD".to_string(),
            format!("AMD Ryzen AI Max Strix Halo Radeon 890M UMA ({})", device_id),
            "rust_rocm_vulkan_uma".to_string(),
            98304,
            false,
            true,
            "strix_halo_uma".to_string(),
        ),
        ("0x1002", _) => (
            "AMD".to_string(),
            format!("AMD Radeon ROCm/Vulkan GPU ({})", device_id),
            "rust_rocm_vulkan".to_string(),
            16384,
            false,
            true,
            "amd_discrete_or_uma".to_string(),
        ),
        ("0x8086", _) => (
            "Intel".to_string(),
            format!("Intel Iris Xe / UHD Integrated ({}) — Recommend 0W Thin-Client", device_id),
            "vaapi_thin_client".to_string(),
            2048,
            false,
            true,
            "thin_client_offload".to_string(),
        ),
        _ => (
            vendor_id.to_string(),
            format!("PCI Display Adapter ({}:{})", vendor_id, device_id),
            "rust_simd_cpu".to_string(),
            4096,
            false,
            true,
            "generic".to_string(),
        ),
    }
}

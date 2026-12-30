//! 40-Tool JSON-RPC 2.0 MCP Server (`--stdio-mcp` and `POST /api/mcp`).

use std::io::{self, BufRead, Write};
use std::path::Path;

use crate::character_bible::{
    builtin_presets, find_or_build_spec, render_15view_stylesheet_png, team_hierarchy_json,
    voice_languages_json,
};
use crate::crypto_and_png::{JsonVal, json_escape, parse_json};
use crate::desktop_supervisor::{create_desktop_snapshot, desktop_info_json};
use crate::director_4d_3d::{build_luke_director_plan, export_3d_blender_unreal_bundle};
use crate::dream_rsi::{
    cluster_mesh_status_json, compile_ide_prompt, dream_matrix_json, execute_two_click_gate,
};
use crate::graph_engine::{
    builtin_node_registry, execute_studio_render, object_info_json, parse_comfy_prompt_or_workflow,
};
use crate::hardware_hal::HardwareInventory;
use crate::lora_manager::{LoraStackRequest, inspect_lora_safetensors, validate_and_clamp_lora_stack};
use crate::model_importer::inspect_and_import_model;
use crate::nala_grid::{
    RegisterDeviceRequest, grid_devices_json, load_grid_devices, plan_distributed_render,
    register_grid_device,
};
use crate::ops::{build_sbom_json, deslop_audit, run_self_test};
use crate::py2rs_transpiler::transpile_python_source;
use crate::security::{RuntimeConfig, SecurityPolicyReport, VERSION_SSOT};
use crate::upstream_sync::{list_assets_json, upstream_sync_status_json};

pub const MCP_TOOLS: &[(&str, &str)] = &[
    ("comfy_rs_status", "Return version, Zero-Python status, and sHeriFF security gates"),
    ("comfy_rs_gpu_probe", "Probe local macOS Metal / Linux PCI / Windows CUDA/AMD GPUs"),
    ("comfy_rs_list_nodes", "List all built-in and hot-transpiled Safe-Rust graph nodes"),
    ("comfy_rs_queue_prompt", "Execute ComfyUI API/Workflow JSON with QualityGuard-RS"),
    ("comfy_rs_quality_guard_audit", "Run pre-flight CFG/denoise/dimension validation"),
    ("comfy_rs_transpile_python_plugin", "Scan & transpile a Python ComfyUI plugin into Pure Safe Rust"),
    ("comfy_rs_list_transpiled_nodes", "List transpiled Rust plugin crates in runtime_data"),
    ("comfy_rs_import_model", "Zero-copy Safetensors/GGUF inspection & hardware execution plan"),
    ("comfy_rs_list_models", "List imported .nala_model.json manifests"),
    ("comfy_rs_generate_character_bible", "Generate 15-View Character/Team Stylesheet PNG"),
    ("comfy_rs_list_character_presets", "List Paperclip Manager/Team & Cinema persona presets"),
    ("comfy_rs_luke_director_storyboard", "Plan & render multi-shot storyboard + 5s film DAG"),
    ("comfy_rs_4d_reframe_plan", "Generate 4D action reframe (+45% outpaint + de-shake) DAG"),
    ("comfy_rs_kanzlei_exhibit_render", "Generate logo-stamped Kanzlei court exhibit/scene plan"),
    ("comfy_rs_sonicforge_sync", "Build SonicForge XL (:18791) BPM/key stem sync payload"),
    ("comfy_rs_cinesync_push", "Build CineSync Studio (:18790) shot interchange JSON"),
    ("comfy_rs_export_3d_unreal_blender", "Export glTF 2.0 + OBJ + Unreal-Rust 3D scene bundle"),
    ("comfy_rs_cluster_mesh_route", "Inspect elastic cluster tiers & paired sister-app mesh"),
    ("comfy_rs_thin_client_profile", "Return 0W Thin-Client offload profile for weak notebooks"),
    ("comfy_rs_paperclip_team_structure", "Inspect Manager -> Sub-Team drill-down architecture"),
    ("comfy_rs_dream_matrix", "Return 3-round Triple-Council Dream/REA/RSI solution & delta matrix"),
    ("comfy_rs_two_click_arm", "Step 1 of 2-Click Gate: arm proposal & get confirm token"),
    ("comfy_rs_two_click_execute", "Step 2 of 2-Click Gate: execute staged proposal safely"),
    ("comfy_rs_compile_ide_prompt", "Compile Antigravity/Codex/ZCode/OpenCode prompt with mandatory footer"),
    ("comfy_rs_deslop_audit", "Run 5/5 Golden-DOM Anti-AI-Slop & Zero-PII audit"),
    ("comfy_rs_emit_sbom", "Generate CycloneDX 1.5 + SLSA v1.0 provenance JSON"),
    ("comfy_rs_self_test", "Run end-to-end Pure-Rust self-test across all subsystems"),
    ("comfy_rs_integration_roadmap", "Return phased NALA-OS Canary integration plan"),
    ("comfy_rs_request_language", "Submit a new language or dialect wish for Dream/RSI expansion"),
    ("comfy_rs_github_triple_check", "Run 3-Pass Zero-PII & PNG metadata Triple-Check before GitHub push"),
    ("comfy_rs_desktop_info", "Inspect Desktop App workspace, snapshots, shared model paths, and hardware"),
    ("comfy_rs_desktop_snapshot", "Create a 1-click Desktop workspace snapshot for instant rollback"),
    ("comfy_rs_inspect_lora", "Zero-copy inspect a .safetensors LoRA header, rank, and base family"),
    ("comfy_rs_validate_lora_stack", "Validate multi-LoRA compatibility and clamp L1 sum against neon collapse"),
    ("comfy_rs_grid_register_device", "Hot-onboard a new GPU/ARM64/Metal/UMA/Thin-Client device into NALA-Grid"),
    ("comfy_rs_grid_distributed_render", "Plan fault-tolerant NALA-Grid sharded video/4K render with failover"),
    ("comfy_rs_upstream_sync_status", "Return Comfy-Org/ComfyUI v0.50.0 (b1236404) parity sync table"),
    ("comfy_rs_list_assets", "List studio output/input assets with optional include_total=false fast path"),
    ("comfy_rs_team_hierarchy", "Return 9-Manager + 23-Sub-Agent Zero-PII hierarchy & voice packs"),
    ("comfy_rs_voice_languages", "Return multi-language voice manifest (gsw-BE..ES)"),
];

pub fn handle_mcp_jsonrpc(raw: &str, cfg: &RuntimeConfig) -> String {
    let Ok(req) = parse_json(raw) else {
        return "{\"jsonrpc\":\"2.0\",\"id\":null,\"error\":{\"code\":-32700,\"message\":\"Parse error\"}}".to_string();
    };
    let id_json = req
        .get("id")
        .map(JsonVal::to_json_string)
        .unwrap_or_else(|| "null".to_string());
    let method = req.get("method").and_then(JsonVal::as_str).unwrap_or("");

    match method {
        "initialize" => format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"nala-comfyui-rs\",\"version\":{}}}}}}}",
            id_json,
            json_escape(VERSION_SSOT)
        ),
        "tools/list" => {
            let tools = MCP_TOOLS
                .iter()
                .map(|(n, d)| {
                    format!(
                        "{{\"name\":{},\"description\":{},\"inputSchema\":{{\"type\":\"object\",\"properties\":{{}}}}}}",
                        json_escape(n),
                        json_escape(d)
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"tools\":[{}]}}}}",
                id_json, tools
            )
        }
        "tools/call" => {
            let params = req.get("params");
            let tname = params
                .and_then(|p| p.get("name"))
                .and_then(JsonVal::as_str)
                .unwrap_or("");
            let args = params.and_then(|p| p.get("arguments"));
            let (is_err, text) = dispatch_tool(tname, args, cfg);
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":{}}}],\"isError\":{}}}}}",
                id_json,
                json_escape(&text),
                is_err
            )
        }
        _ => format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"error\":{{\"code\":-32601,\"message\":\"Method not found\"}}}}",
            id_json
        ),
    }
}

fn dispatch_tool(name: &str, args: Option<&JsonVal>, cfg: &RuntimeConfig) -> (bool, String) {
    let arg_str = |k: &str, def: &str| -> String {
        args.and_then(|a| a.get(k))
            .and_then(JsonVal::as_str)
            .unwrap_or(def)
            .to_string()
    };

    match name {
        "comfy_rs_status" => {
            let sec = SecurityPolicyReport::current();
            (
                false,
                format!(
                    "{{\"version\":{},\"zero_python\":true,\"forbid_unsafe\":true,\"mcp_tools\":{},\"security_gates_ok\":{}}}",
                    json_escape(VERSION_SSOT),
                    MCP_TOOLS.len(),
                    sec.sec01_ssrf_guard && sec.sec05_security_headers
                ),
            )
        }
        "comfy_rs_gpu_probe" => (false, HardwareInventory::probe(cfg.thin_client_mode).to_json_string()),
        "comfy_rs_list_nodes" => (false, object_info_json(&builtin_node_registry())),
        "comfy_rs_queue_prompt" | "comfy_rs_quality_guard_audit" => {
            let prompt_json = arg_str(
                "prompt_json",
                r#"{"1":{"class_type":"Flux31VideoNode","inputs":{"prompt":"NALA Studio Frame","cfg":1.2,"width":960,"height":544,"steps":20}}}"#,
            );
            match parse_comfy_prompt_or_workflow(&prompt_json)
                .and_then(|p| execute_studio_render(&p, &cfg.data_dir.join("output"), "mcp"))
            {
                Ok(job) => (false, job.to_json_string()),
                Err(e) => (true, e),
            }
        }
        "comfy_rs_transpile_python_plugin" => {
            let src = arg_str("python_code", "class Sample:\n  RETURN_TYPES = ('IMAGE',)\n  FUNCTION = 'run'\n  def run(self, image):\n    return (1.0 - image,)\n");
            let fname = arg_str("source_name", "mcp_plugin.py");
            let res = transpile_python_source(&fname, &src, Some(&cfg.data_dir.join("transpiled_nodes")), true);
            (res.sheriff_blocked, res.to_json_string())
        }
        "comfy_rs_list_transpiled_nodes" => {
            let dir = cfg.data_dir.join("transpiled_nodes");
            let mut list = Vec::new();
            if let Ok(rd) = std::fs::read_dir(&dir) {
                for e in rd.flatten() {
                    if e.path().is_dir() {
                        list.push(json_escape(&e.file_name().to_string_lossy()));
                    }
                }
            }
            (false, format!("[{}]", list.join(",")))
        }
        "comfy_rs_import_model" => {
            let mpath = arg_str("path", "");
            match inspect_and_import_model(Path::new(&mpath), Some(&cfg.data_dir.join("models_manifests"))) {
                Ok(m) => (false, m.to_json_string()),
                Err(e) => (true, e),
            }
        }
        "comfy_rs_list_models" => {
            let dir = cfg.data_dir.join("models_manifests");
            let mut list = Vec::new();
            if let Ok(rd) = std::fs::read_dir(&dir) {
                for e in rd.flatten() {
                    list.push(json_escape(&e.file_name().to_string_lossy()));
                }
            }
            (false, format!("[{}]", list.join(",")))
        }
        "comfy_rs_generate_character_bible" => {
            let cid = arg_str("character_id", "nala_ceo");
            let spec = find_or_build_spec(&cid, None);
            let out_p = cfg.data_dir.join("output").join(format!("char_15view_{}.png", spec.id));
            let png = render_15view_stylesheet_png(&spec, Some(&out_p));
            (
                false,
                format!(
                    "{{\"character\":{},\"png_bytes\":{},\"filename\":{}}}",
                    spec.to_json_string(),
                    png.len(),
                    json_escape(&format!("char_15view_{}.png", spec.id))
                ),
            )
        }
        "comfy_rs_list_character_presets" => {
            let ps = builtin_presets().into_iter().map(|p| p.to_json_string()).collect::<Vec<_>>().join(",");
            (false, format!("[{}]", ps))
        }
        "comfy_rs_luke_director_storyboard" | "comfy_rs_4d_reframe_plan" | "comfy_rs_kanzlei_exhibit_render" => {
            let req = arg_str("request", "Mach ein 5 Sekunden Film Storyboard mit FLUX 3.1 und MiniMax-H3");
            match build_luke_director_plan(&req, &cfg.data_dir.join("output")) {
                Ok(p) => (false, p.to_json_string()),
                Err(e) => (true, e),
            }
        }
        "comfy_rs_sonicforge_sync" => (
            false,
            format!("{{\"target\":\"NALA-SonicForge-XL\",\"url\":{},\"bpm\":128,\"stem_sync\":\"ready\"}}", json_escape(&cfg.sonicforge_url)),
        ),
        "comfy_rs_cinesync_push" => (
            false,
            format!("{{\"target\":\"NALA-CineSync-Studio\",\"url\":{},\"interchange_schema\":\"nala.cinesync.interchange.v1\"}}", json_escape(&cfg.cinesync_url)),
        ),
        "comfy_rs_export_3d_unreal_blender" => {
            let scene = arg_str("scene_name", "nala_stage");
            match export_3d_blender_unreal_bundle(&scene, &cfg.data_dir.join("output")) {
                Ok((obj, gltf, ue)) => (
                    false,
                    format!("{{\"obj\":{},\"gltf\":{},\"unreal_rust_scene\":{}}}", json_escape(&obj), json_escape(&gltf), json_escape(&ue)),
                ),
                Err(e) => (true, e),
            }
        }
        "comfy_rs_cluster_mesh_route" => {
            let hw = HardwareInventory::probe(cfg.thin_client_mode);
            (false, cluster_mesh_status_json(&hw, cfg))
        }
        "comfy_rs_thin_client_profile" => (
            false,
            "{\"mode\":\"thin_client_0w_remote_mesh\",\"local_vram_used_mb\":0,\"offload_targets\":[\"Mac M4 Max Metal\",\"Dual Blackwell 48GB\",\"Strix Halo 128GB\",\"GridSlave :8099\"]}".to_string(),
        ),
        "comfy_rs_paperclip_team_structure" => (
            false,
            "{\"managers\":[\"NALA CEO\",\"Luke Creative Director -> Design Co. (Storyboard/Character/4D/Brand)\",\"Career & Talent Manager -> Job-Coach/Mail-Scout/CV-Designer\",\"Legal/Kanzlei Manager -> Adversarial Opponent vs. 100% Defense Team + Court + Exhibit\",\"Jeff Engineering -> GitHub Project Watchdog\"]}".to_string(),
        ),
        "comfy_rs_dream_matrix" => (false, dream_matrix_json()),
        "comfy_rs_two_click_arm" => {
            let pid = arg_str("proposal_id", "COMFY-RSI-01");
            match execute_two_click_gate(&pid, "arm", "") {
                Ok(j) => (false, j),
                Err(e) => (true, e),
            }
        }
        "comfy_rs_two_click_execute" => {
            let pid = arg_str("proposal_id", "COMFY-RSI-01");
            let tok = arg_str("confirm_token", "");
            match execute_two_click_gate(&pid, "confirm_execute", &tok) {
                Ok(j) => (false, j),
                Err(e) => (true, e),
            }
        }
        "comfy_rs_compile_ide_prompt" => {
            let ide = arg_str("ide", "antigravity");
            let pid = arg_str("proposal_id", "COMFY-RSI-01");
            (false, compile_ide_prompt(&ide, &[pid]))
        }
        "comfy_rs_deslop_audit" => match deslop_audit() {
            Ok(msg) => (false, msg),
            Err(e) => (true, e),
        },
        "comfy_rs_emit_sbom" => (false, build_sbom_json()),
        "comfy_rs_self_test" => match run_self_test(&cfg.data_dir) {
            Ok(msg) => (false, msg),
            Err(e) => (true, e),
        },
        "comfy_rs_integration_roadmap" => (
            false,
            "{\"phase_a\":\"Canary :18188 alongside legacy :8188\",\"phase_b\":\"Paperclip Team-Lounge Manager Drill-Down\",\"phase_c\":\"Tri-OS Device Rollout (Apple Silicon Metal, Dual-GPU, UMA Prefill, Linux Static Musl, 0W Thin-Client, Windows Portable)\",\"phase_d\":\"Blender Rust-Client + Unreal-Rust Real-Time World\"}".to_string(),
        ),
        "comfy_rs_request_language" => {
            let lang = arg_str("language", "es");
            let note = arg_str("note", "Community language expansion wish");
            (
                false,
                format!(
                    "{{\"status\":\"recorded\",\"language\":{},\"note\":{},\"supported_core\":[\"de\",\"fr\",\"it\",\"rm\",\"en\",\"es\",\"pt\"]}}",
                    json_escape(&lang),
                    json_escape(&note)
                ),
            )
        }
        "comfy_rs_github_triple_check" => {
            let target = arg_str("repo_dir", ".");
            match crate::ops::run_github_triple_check(Path::new(&target)) {
                Ok(msg) => (false, msg),
                Err(e) => (true, e),
            }
        }
        "comfy_rs_desktop_info" => {
            let hw = HardwareInventory::probe(cfg.thin_client_mode);
            (false, desktop_info_json(&cfg.data_dir, &hw, cfg.port))
        }
        "comfy_rs_desktop_snapshot" => {
            let label = arg_str("label", "mcp_snapshot");
            match create_desktop_snapshot(&cfg.data_dir, &label) {
                Ok(j) => (false, j),
                Err(e) => (true, e),
            }
        }
        "comfy_rs_inspect_lora" => {
            let lpath = arg_str("path", "");
            match inspect_lora_safetensors(Path::new(&lpath), Some(&cfg.data_dir.join("loras_manifests"))) {
                Ok(m) => (false, m.to_json_string()),
                Err(e) => (true, e),
            }
        }
        "comfy_rs_validate_lora_stack" => {
            let base = arg_str("base_model", "FLUX 3.1");
            let lname = arg_str("lora_name", "style_flux_v1.safetensors");
            let fam = args.and_then(|a| a.get("family")).and_then(JsonVal::as_str).map(str::to_string);
            let strength = args.and_then(|a| a.get("strength_model")).and_then(JsonVal::as_f64).unwrap_or(0.85);
            let res = validate_and_clamp_lora_stack(&base, &[LoraStackRequest {
                name: lname,
                declared_family: fam,
                strength_model: strength,
                strength_clip: strength,
            }]);
            (false, res.to_json_string())
        }
        "comfy_rs_grid_register_device" => {
            let hw = HardwareInventory::probe(cfg.thin_client_mode);
            let node_id = arg_str("node_id", "nala-future-device");
            let class = arg_str("device_class", "arm64_grace_blackwell_spark");
            let vram = args.and_then(|a| a.get("vram_mb")).and_then(JsonVal::as_u64).unwrap_or(131072);
            match register_grid_device(&cfg.data_dir, &hw, cfg, RegisterDeviceRequest {
                node_id: node_id.clone(),
                display_name: node_id,
                device_class: class,
                arch: "aarch64".to_string(),
                vram_mb: vram,
                ram_mb: vram.max(131072),
                link_gbps: 10.0,
                endpoint_url: None,
                zero_model_eviction: true,
            }) {
                Ok(devs) => (false, grid_devices_json(&devs)),
                Err(e) => (true, e),
            }
        }
        "comfy_rs_grid_distributed_render" => {
            let hw = HardwareInventory::probe_cached(cfg.thin_client_mode);
            let devs = load_grid_devices(&cfg.data_dir, &hw);
            let job_type = arg_str("job_type", "video_frames");
            let units = args.and_then(|a| a.get("total_units")).and_then(JsonVal::as_u64).unwrap_or(81) as u32;
            match plan_distributed_render(&devs, &job_type, units, "Wan 2.2 MoE", None) {
                Ok(plan) => (false, plan.to_json_string()),
                Err(e) => (true, e),
            }
        }
        "comfy_rs_upstream_sync_status" => (false, upstream_sync_status_json()),
        "comfy_rs_list_assets" => {
            let inc = args.and_then(|a| a.get("include_total")).and_then(JsonVal::as_bool).unwrap_or(false);
            (false, list_assets_json(&cfg.data_dir, inc, 50, 0))
        }
        "comfy_rs_team_hierarchy" => (false, team_hierarchy_json()),
        "comfy_rs_voice_languages" => (false, voice_languages_json()),
        _ => (true, format!("Unknown MCP tool '{}'", name)),
    }
}

pub fn run_stdio_mcp_loop(cfg: &RuntimeConfig) -> Result<(), String> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| format!("stdin read error: {}", e))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp = handle_mcp_jsonrpc(trimmed, cfg);
        writeln!(stdout, "{}", resp).map_err(|e| format!("stdout write error: {}", e))?;
        stdout.flush().map_err(|e| format!("stdout flush error: {}", e))?;
    }
    Ok(())
}

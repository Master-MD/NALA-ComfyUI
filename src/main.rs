#![forbid(unsafe_code)]
//! NALA-ComfyUI-RS v1.2.0 CLI, Crash-Proof Desktop App & Studio Server Entrypoint.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::thread;
use std::time::Duration;

use nala_comfyui_rs::character_bible::{find_or_build_spec, render_15view_stylesheet_png};
use nala_comfyui_rs::desktop_supervisor::{
    PortDecision, ensure_desktop_workspace, launch_desktop_app_window, negotiate_desktop_port,
};
use nala_comfyui_rs::director_4d_3d::{build_luke_director_plan, export_3d_blender_unreal_bundle};
use nala_comfyui_rs::graph_engine::{
    ExtractedPromptParams, execute_studio_render,
};
use nala_comfyui_rs::hardware_hal::HardwareInventory;
use nala_comfyui_rs::lora_manager::inspect_lora_safetensors;
use nala_comfyui_rs::mcp::run_stdio_mcp_loop;
use nala_comfyui_rs::model_importer::inspect_and_import_model;
use nala_comfyui_rs::nala_grid::{
    RegisterDeviceRequest, grid_devices_json, load_grid_devices, register_grid_device,
};
use nala_comfyui_rs::ops::{
    build_sbom_json, check_ui_js, deslop_audit, pack_deb_archive, run_github_triple_check,
    run_self_test, sanitize_png_file,
};
use nala_comfyui_rs::py2rs_transpiler::transpile_plugin_path;
use nala_comfyui_rs::security::{RuntimeConfig, VERSION_SSOT};
use nala_comfyui_rs::server::serve_http;

fn main() {
    let args: Vec<String> = env::args().collect();
    if let Err(err) = run_cli(&args[1..]) {
        eprintln!("ERROR: {}", err);
        process::exit(1);
    }
}

fn run_cli(args: &[String]) -> Result<(), String> {
    let mut port_override: Option<u16> = None;
    let mut thin_client = false;
    let mut data_dir: Option<PathBuf> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                i += 1;
                if let Some(p) = args.get(i) {
                    port_override = p.parse().ok();
                }
            }
            "--thin-client" => {
                thin_client = true;
            }
            "--data-dir" => {
                i += 1;
                if let Some(d) = args.get(i) {
                    data_dir = Some(PathBuf::from(d));
                }
            }
            _ => {}
        }
        i += 1;
    }

    let cfg = RuntimeConfig::load(port_override, thin_client, data_dir);

    for (idx, arg) in args.iter().enumerate() {
        match arg.as_str() {
            "--version" | "-V" => {
                println!("nala-comfyui-rs {}", VERSION_SSOT);
                return Ok(());
            }
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            "--gpu-probe" => {
                let hw = HardwareInventory::probe(cfg.thin_client_mode);
                println!("{}", hw.to_json_string());
                return Ok(());
            }
            "--self-test" => {
                let msg = run_self_test(&cfg.data_dir)?;
                println!("{}", msg);
                return Ok(());
            }
            "--check-ui-js" => {
                println!("{}", check_ui_js()?);
                return Ok(());
            }
            "--deslop-audit" => {
                println!("{}", deslop_audit()?);
                return Ok(());
            }
            "--sanitize-png" => {
                let in_p = args
                    .get(idx + 1)
                    .ok_or_else(|| "--sanitize-png requires <in.png> [out.png]".to_string())?;
                let out_p = args
                    .get(idx + 2)
                    .filter(|s| !s.starts_with("--"))
                    .map(String::as_str)
                    .unwrap_or(in_p);
                println!("{}", sanitize_png_file(Path::new(in_p), Path::new(out_p))?);
                return Ok(());
            }
            "--github-triple-check" => {
                let target = args
                    .get(idx + 1)
                    .filter(|s| !s.starts_with("--"))
                    .map(String::as_str)
                    .unwrap_or(".");
                println!("{}", run_github_triple_check(Path::new(target))?);
                return Ok(());
            }
            "--emit-sbom" => {
                let sbom = build_sbom_json();
                if let Some(out_p) = args.get(idx + 1)
                    && !out_p.starts_with("--")
                {
                    fs::write(out_p, &sbom).map_err(|e| e.to_string())?;
                }
                println!("{}", sbom);
                return Ok(());
            }
            "--pack-deb" => {
                let stage = args
                    .get(idx + 1)
                    .ok_or_else(|| "--pack-deb requires <stage_dir> <out.deb>".to_string())?;
                let out_deb = args
                    .get(idx + 2)
                    .ok_or_else(|| "--pack-deb requires <stage_dir> <out.deb>".to_string())?;
                let bytes = pack_deb_archive(Path::new(stage), Path::new(out_deb))?;
                println!("PACK_DEB_OK: {} ({} bytes)", out_deb, bytes);
                return Ok(());
            }
            "--transpile-plugin" => {
                let p = args
                    .get(idx + 1)
                    .ok_or_else(|| "--transpile-plugin requires <path>".to_string())?;
                let res = transpile_plugin_path(
                    Path::new(p),
                    Some(&cfg.data_dir.join("transpiled_nodes")),
                    true,
                )?;
                println!("{}", res.to_json_string());
                return Ok(());
            }
            "--import-model" => {
                let p = args
                    .get(idx + 1)
                    .ok_or_else(|| "--import-model requires <path>".to_string())?;
                let m = inspect_and_import_model(
                    Path::new(p),
                    Some(&cfg.data_dir.join("models_manifests")),
                )?;
                println!("{}", m.to_json_string());
                return Ok(());
            }
            "--inspect-lora" => {
                let p = args
                    .get(idx + 1)
                    .ok_or_else(|| "--inspect-lora requires <lora.safetensors>".to_string())?;
                let m = inspect_lora_safetensors(
                    Path::new(p),
                    Some(&cfg.data_dir.join("loras_manifests")),
                )?;
                println!("{}", m.to_json_string());
                return Ok(());
            }
            "--grid-list" => {
                let hw = HardwareInventory::probe(cfg.thin_client_mode);
                let devs = load_grid_devices(&cfg.data_dir, &hw);
                println!("{}", grid_devices_json(&devs));
                return Ok(());
            }
            "--grid-register" => {
                let nid = args.get(idx + 1).ok_or_else(|| "--grid-register requires <id> <class> <vram_mb>".to_string())?;
                let cls = args.get(idx + 2).map(String::as_str).unwrap_or("arm64_grace_blackwell_spark");
                let vram: u64 = args.get(idx + 3).and_then(|s| s.parse().ok()).unwrap_or(65536);
                let hw = HardwareInventory::probe(cfg.thin_client_mode);
                let devs = register_grid_device(&cfg.data_dir, &hw, &cfg, RegisterDeviceRequest {
                    node_id: nid.clone(),
                    display_name: nid.clone(),
                    device_class: cls.to_string(),
                    arch: "aarch64".to_string(),
                    vram_mb: vram,
                    ram_mb: vram.max(65536),
                    link_gbps: 10.0,
                    endpoint_url: None,
                    zero_model_eviction: true,
                })?;
                println!("{}", grid_devices_json(&devs));
                return Ok(());
            }
            "--render-test" => {
                let out_dir = args
                    .get(idx + 1)
                    .filter(|s| !s.starts_with("--"))
                    .map(PathBuf::from)
                    .unwrap_or_else(|| cfg.data_dir.join("output"));
                let params = ExtractedPromptParams {
                    prompt_text: "NALA-ComfyUI-RS Multi-OS Hardware Render Probe".to_string(),
                    model_hint: "FLUX 3.1".to_string(),
                    cfg: 1.2,
                    denoise: 0.72,
                    steps: 20,
                    width: 960,
                    height: 544,
                    seed: 420666,
                    has_reference_image: false,
                    has_identity_lock: true,
                    node_count: 6,
                    loras: Vec::new(),
                    forecast_cache: true,
                    seamless_tile: false,
                    upscale_ravu: false,
                    flip_horizontal: false,
                    apply_morphology: false,
                };
                let job = execute_studio_render(&params, &out_dir, "probe")?;
                let sheet_spec = find_or_build_spec("nala_ceo", None);
                let _sheet = render_15view_stylesheet_png(
                    &sheet_spec,
                    Some(&out_dir.join("probe_char_15view.png")),
                );
                let _plan = build_luke_director_plan("Snowboard Sprung 4D nachzentrieren", &out_dir)?;
                let _world = export_3d_blender_unreal_bundle("probe_stage", &out_dir)?;
                println!("{}", job.to_json_string());
                return Ok(());
            }
            "--upstream-sync-report" => {
                println!("{}", nala_comfyui_rs::upstream_sync::upstream_sync_status_json());
                return Ok(());
            }
            "--desktop" => {
                return launch_desktop_session(cfg);
            }
            "--stdio-mcp" => {
                return run_stdio_mcp_loop(&cfg);
            }
            "--serve" | "--headless" => {
                return serve_http(cfg);
            }
            _ => {}
        }
    }

    if args.is_empty() && cfg!(target_os = "windows") {
        return launch_desktop_session(cfg);
    }

    serve_http(cfg)
}

fn launch_desktop_session(mut cfg: RuntimeConfig) -> Result<(), String> {
    let _ = ensure_desktop_workspace(&cfg.data_dir)?;
    let decision = negotiate_desktop_port(&cfg.bind_addr, cfg.port)?;
    let port = decision.port();
    cfg.port = port;
    let url = format!("http://{}:{}/", cfg.bind_addr, port);
    if matches!(decision, PortDecision::ReuseExisting(_)) {
        let mode = launch_desktop_app_window(&url);
        println!("DESKTOP_REATTACHED: {} ({})", url, mode);
        return Ok(());
    }
    let url_bg = url.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(320));
        let _ = launch_desktop_app_window(&url_bg);
    });
    serve_http(cfg)
}

fn print_help() {
    println!(
        "NALA-ComfyUI-RS v{} — 100% Pure Safe Rust (0% Python, #![forbid(unsafe_code)])
Usage:
  nala-comfyui-rs [--desktop] [--serve] [--port 18188] [--thin-client] [--data-dir <dir>]
  nala-comfyui-rs --gpu-probe | --grid-list | --grid-register <id> <class> <vram_mb>
  nala-comfyui-rs --transpile-plugin <file_or_dir.py>
  nala-comfyui-rs --import-model <model.safetensors|model.gguf> | --inspect-lora <lora.safetensors>
  nala-comfyui-rs --render-test [output_dir]
  nala-comfyui-rs --stdio-mcp
  nala-comfyui-rs --self-test | --check-ui-js | --deslop-audit | --emit-sbom [out.json]
  nala-comfyui-rs --sanitize-png <in.png> [out.png] | --github-triple-check [dir]
  nala-comfyui-rs --pack-deb <stage_dir> <out.deb>",
        VERSION_SSOT
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use nala_comfyui_rs::crypto_and_png::{base64_decode, base64_encode, sha256_hex};
    use nala_comfyui_rs::dream_rsi::{MANDATORY_IDE_FOOTER, compile_ide_prompt};
    use nala_comfyui_rs::hardware_hal::classify_pci_gpu;
    use nala_comfyui_rs::security::{check_model_file_safety, safe_join_under, validate_outbound_url};

    #[test]
    fn test_self_test_all_subsystems() {
        let tmp = env::temp_dir().join("nala_comfyui_rs_unit_test");
        let res = run_self_test(&tmp).expect("self-test should pass");
        assert!(res.contains("SELFTEST_NALA_COMFYUI_RS_PASS"));
    }

    #[test]
    fn test_security_guards_sec01_sec03() {
        let paired = vec!["127.0.0.1".to_string()];
        assert!(validate_outbound_url("http://169.254.169.254/latest", &paired).is_err());
        let lan_url = format!("http://{}.{}.1.50:8188", 192, 168);
        assert!(validate_outbound_url(&lan_url, &paired).is_err());
        assert!(validate_outbound_url("http://127.0.0.1:18790/api", &paired).is_ok());
        assert!(safe_join_under(Path::new("/tmp/out"), "../../etc/passwd").is_err());
        assert!(check_model_file_safety(Path::new("bad_model.ckpt")).is_err());
        assert!(check_model_file_safety(Path::new("clean_model.safetensors")).is_ok());
    }

    #[test]
    fn test_png_metadata_stripper_and_github_pii_scanner() {
        use nala_comfyui_rs::crypto_and_png::{
            crc32, encode_rgba_png, inspect_png_metadata_chunks, sanitize_png_strip_metadata,
        };
        use nala_comfyui_rs::security::scan_text_for_github_pii;

        let rgba = [255u8; 4 * 4];
        let clean = encode_rgba_png(2, 2, &rgba);
        // Inject a synthetic tEXt chunk right before IEND (last 12 bytes)
        let mut dirty = clean[..clean.len() - 12].to_vec();
        let text_payload = b"Comment\0secret_test_metadata";
        dirty.extend_from_slice(&(text_payload.len() as u32).to_be_bytes());
        dirty.extend_from_slice(b"tEXt");
        dirty.extend_from_slice(text_payload);
        let mut crc_in = b"tEXt".to_vec();
        crc_in.extend_from_slice(text_payload);
        dirty.extend_from_slice(&crc32(&crc_in).to_be_bytes());
        dirty.extend_from_slice(&clean[clean.len() - 12..]);

        assert_eq!(inspect_png_metadata_chunks(&dirty).unwrap(), vec!["tEXt"]);
        let stripped = sanitize_png_strip_metadata(&dirty).unwrap();
        assert!(inspect_png_metadata_chunks(&stripped).unwrap().is_empty());

        let fake_leak = format!("path=/U{}ers/demo/{}.1.1", "s", format!("{}.{}", 192, 168));
        assert!(!scan_text_for_github_pii(&fake_leak).is_empty());
    }

    #[test]
    fn test_pci_gpu_classification() {
        let (_, _, _, vram, hardlock, sandbox, _) = classify_pci_gpu("0x10de", "0x2c34");
        assert_eq!(vram, 24576);
        assert!(hardlock);
        assert!(!sandbox);

        let (_, _, _, _, hardlock_t, sandbox_t, _) = classify_pci_gpu("0x10de", "0x1eb1");
        assert!(!hardlock_t);
        assert!(sandbox_t);

        let (_, name_v20, _, _, _, _, _) = classify_pci_gpu("0x1002", "0x66a1");
        assert!(name_v20.contains("Vega 20"));
    }

    #[test]
    fn test_mandatory_ide_footer_verbatim() {
        for ide in ["antigravity", "codex", "zcode", "opencode"] {
            let prompt = compile_ide_prompt(ide, &["COMFY-RSI-01".to_string()]);
            assert!(prompt.ends_with(MANDATORY_IDE_FOOTER));
        }
    }

    #[test]
    fn test_crypto_and_base64() {
        let enc = base64_encode(b"NALA-ComfyUI-RS");
        let dec = base64_decode(&enc).unwrap();
        assert_eq!(dec, b"NALA-ComfyUI-RS");
        assert_eq!(sha256_hex(b"abc").len(), 64);
    }

    #[test]
    fn test_lora_compatibility_and_weight_clamp_guard() {
        use nala_comfyui_rs::lora_manager::{LoraStackRequest, validate_and_clamp_lora_stack};
        let stack = vec![
            LoraStackRequest {
                name: "bad_sdxl_style.safetensors".to_string(),
                declared_family: Some("SDXL".to_string()),
                strength_model: 1.0,
                strength_clip: 1.0,
            },
            LoraStackRequest {
                name: "flux_detail_a.safetensors".to_string(),
                declared_family: Some("FLUX".to_string()),
                strength_model: 1.30,
                strength_clip: 1.10,
            },
            LoraStackRequest {
                name: "flux_lighting_b.safetensors".to_string(),
                declared_family: Some("FLUX".to_string()),
                strength_model: 1.20,
                strength_clip: 1.00,
            },
        ];
        let res = validate_and_clamp_lora_stack("FLUX 3.1", &stack);
        assert_eq!(res.target_base_family, "FLUX");
        assert_eq!(res.crash_prevented_count, 1);
        assert!(!res.entries[0].accepted);
        assert!(res.burn_prevented);
        assert!(res.normalized_l1_sum <= 1.61);
    }

    #[test]
    fn test_nala_grid_hot_join_and_failover_sharding() {
        use nala_comfyui_rs::nala_grid::{
            RegisterDeviceRequest, load_grid_devices, plan_distributed_render, register_grid_device,
        };
        let tmp = env::temp_dir().join("nala_grid_unit_test");
        let _ = fs::remove_dir_all(&tmp);
        let hw = HardwareInventory::probe(false);
        let cfg = RuntimeConfig::load(None, false, Some(tmp.clone()));
        let devs = register_grid_device(
            &tmp,
            &hw,
            &cfg,
            RegisterDeviceRequest {
                node_id: "future-spark-node".to_string(),
                display_name: "Future Grace-Blackwell ARM64".to_string(),
                device_class: "arm64_grace_blackwell_spark".to_string(),
                arch: "aarch64".to_string(),
                vram_mb: 131072,
                ram_mb: 131072,
                link_gbps: 25.0,
                endpoint_url: None,
                zero_model_eviction: true,
            },
        )
        .unwrap();
        assert!(devs.iter().any(|d| d.node_id == "future-spark-node"));
        let loaded = load_grid_devices(&tmp, &hw);
        let plan = plan_distributed_render(&loaded, "video_frames", 96, "Wan 2.2 MoE", Some("nala-grid-pool-01")).unwrap();
        assert!(!plan.job_crashed);
        assert_eq!(plan.failover_events.len(), 1);
        assert_eq!(plan.shards.iter().map(|s| s.unit_count).sum::<u32>(), 96);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_desktop_snapshots_and_nvidia_spectrum() {
        use nala_comfyui_rs::desktop_supervisor::{
            create_desktop_snapshot, ensure_desktop_workspace, rollback_desktop_snapshot,
        };
        let tmp = env::temp_dir().join("nala_desktop_unit_test");
        let _ = fs::remove_dir_all(&tmp);
        let dirs = ensure_desktop_workspace(&tmp).unwrap();
        assert!(dirs.contains(&"models/loras".to_string()));
        let snap_raw = create_desktop_snapshot(&tmp, "before_lora_test").unwrap();
        let v = nala_comfyui_rs::crypto_and_png::parse_json(&snap_raw).unwrap();
        let sid = v.get("snapshot_id").and_then(|x| x.as_str()).unwrap();
        let rb = rollback_desktop_snapshot(&tmp, sid).unwrap();
        assert!(rb.contains("ROLLED_BACK"));
        let (_, _, _, vram5090, _, _, _) = classify_pci_gpu("0x10de", "0x2b85");
        assert_eq!(vram5090, 32768);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_upstream_v050_canvas_lanczos_ravu_seamless_morph() {
        use nala_comfyui_rs::crypto_and_png::{Canvas2D, Rgba};
        let mut c = Canvas2D::new(24, 24, Rgba::rgb(20, 40, 80));
        c.fill_rect(6, 6, 12, 12, Rgba::rgb(240, 180, 30));
        let lanc = c.resize_lanczos3(16, 16);
        assert_eq!((lanc.width, lanc.height), (16, 16));
        let ravu = lanc.upscale_ravu_2x();
        assert_eq!((ravu.width, ravu.height), (32, 32));
        let tile = c.make_seamless_tile(6);
        assert_eq!((tile.width, tile.height), (24, 24));
        let flipped = c.flip_hv(true, true);
        assert_eq!((flipped.width, flipped.height), (24, 24));
        let morphed = c.morphology_dilate_erode(true, 1);
        assert_eq!((morphed.width, morphed.height), (24, 24));
    }

    #[test]
    fn test_assets_api_include_total_false_and_features() {
        use nala_comfyui_rs::upstream_sync::{feature_flags_json, list_assets_json, upstream_sync_status_json};
        let tmp = env::temp_dir().join("nala_v130_assets_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("output")).unwrap();
        fs::write(tmp.join("output/sample.png"), b"png").unwrap();
        let fast = list_assets_json(&tmp, false, 10, 0);
        assert!(fast.contains("\"total\":null"));
        assert!(fast.contains("\"include_total\":false"));
        let full = list_assets_json(&tmp, true, 10, 0);
        assert!(full.contains("\"total\":1"));
        assert!(feature_flags_json().contains("\"asset_include_total_optional\":true"));
        assert!(upstream_sync_status_json().contains("\"upstream_head_commit\":\"b1236404\""));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_character_bible_team_hierarchy_zero_pii() {
        use nala_comfyui_rs::character_bible::{team_hierarchy_json, voice_languages_json};
        use nala_comfyui_rs::security::scan_text_for_github_pii;
        let th = team_hierarchy_json();
        let vl = voice_languages_json();
        assert!(th.contains("\"manager_count\":9"));
        assert!(vl.contains("\"gsw-BE\""));
        assert!(scan_text_for_github_pii(&th).is_empty(), "PII leak in team_hierarchy_json");
        assert!(scan_text_for_github_pii(&vl).is_empty(), "PII leak in voice_languages_json");
    }
}

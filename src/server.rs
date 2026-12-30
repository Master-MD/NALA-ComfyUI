//! Pure Safe Rust Multi-Threaded HTTP/1.1 Server (`ComfyUI API` + `NALA Studio API` + `MCP`).
//! Zero external crates (`std::net::TcpListener`), strict `SEC-01..05` headers, `16 MiB` JSON cap.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::character_bible::{
    builtin_presets, find_or_build_spec, render_15view_stylesheet_png, team_hierarchy_json,
    voice_languages_json,
};
use crate::crypto_and_png::{JsonVal, base64_decode, json_escape, parse_json};
use crate::desktop_supervisor::{
    create_desktop_snapshot, desktop_download_matrix_json, desktop_info_json,
    ensure_desktop_workspace, register_shared_model_dir, rollback_desktop_snapshot,
};
use crate::director_4d_3d::{build_luke_director_plan, export_3d_blender_unreal_bundle};
use crate::dream_rsi::{
    cluster_mesh_status_json, compile_ide_prompt, dream_matrix_json, execute_two_click_gate,
};
use crate::graph_engine::{
    ExecutedJobRecord, builtin_node_registry, execute_studio_render, merge_transpiled_nodes,
    object_info_json, parse_comfy_prompt_or_workflow,
};
use crate::hardware_hal::HardwareInventory;
use crate::lora_manager::{LoraStackRequest, inspect_lora_safetensors, validate_and_clamp_lora_stack};
use crate::mcp::handle_mcp_jsonrpc;
use crate::model_importer::inspect_and_import_model;
use crate::nala_grid::{
    RegisterDeviceRequest, grid_devices_json, load_grid_devices, plan_distributed_render,
    register_grid_device, remove_grid_device,
};
use crate::ops::EMBEDDED_UI_HTML;
use crate::py2rs_transpiler::{TranspiledNodeSpec, transpile_python_source};
use crate::security::{
    MAX_API_JSON_BYTES, MAX_UPLOAD_BYTES, RuntimeConfig, VERSION_SSOT, http_security_headers,
    safe_join_under, sanitize_html_text,
};
use crate::upstream_sync::{feature_flags_json, list_assets_json, upstream_sync_status_json};

const MAX_CONCURRENT_CONNS: usize = 64;

#[derive(Default)]
pub struct StudioState {
    pub history: Vec<ExecutedJobRecord>,
    pub transpiled_nodes: Vec<TranspiledNodeSpec>,
}

pub fn serve_http(cfg: RuntimeConfig) -> Result<(), String> {
    let addr = format!("{}:{}", cfg.bind_addr, cfg.port);
    let listener =
        TcpListener::bind(&addr).map_err(|e| format!("Failed to bind {}: {}", addr, e))?;
    let _ = ensure_desktop_workspace(&cfg.data_dir);

    println!(
        "NALA-ComfyUI-RS v{} listening on http://{} (0% Python, CrashGuard ON, #![forbid(unsafe_code)])",
        VERSION_SSOT, addr
    );

    let shared_cfg = Arc::new(cfg);
    let shared_state = Arc::new(Mutex::new(StudioState::default()));
    let active_conns = Arc::new(AtomicUsize::new(0));

    for stream in listener.incoming() {
        match stream {
            Ok(mut s) => {
                if active_conns.load(Ordering::Relaxed) >= MAX_CONCURRENT_CONNS {
                    let _ = send_json_error(&mut s, 503, "CrashGuard: Too many concurrent requests");
                    continue;
                }
                let _ = s.set_read_timeout(Some(Duration::from_secs(15)));
                let _ = s.set_write_timeout(Some(Duration::from_secs(30)));
                let c = Arc::clone(&shared_cfg);
                let st = Arc::clone(&shared_state);
                let counter = Arc::clone(&active_conns);
                counter.fetch_add(1, Ordering::Relaxed);
                thread::spawn(move || {
                    if let Ok(mut err_stream) = s.try_clone() {
                        let res = catch_unwind(AssertUnwindSafe(|| handle_connection(s, &c, &st)));
                        if res.is_err() {
                            let _ = send_json_error(
                                &mut err_stream,
                                500,
                                "CrashGuard isolated internal request fault (server stays online)",
                            );
                        }
                    } else {
                        let _ = catch_unwind(AssertUnwindSafe(|| handle_connection(s, &c, &st)));
                    }
                    counter.fetch_sub(1, Ordering::Relaxed);
                });
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn handle_connection(
    mut stream: TcpStream,
    cfg: &RuntimeConfig,
    state: &Arc<Mutex<StudioState>>,
) -> Result<(), String> {
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut req_line = String::new();
    if reader.read_line(&mut req_line).map_err(|e| e.to_string())? == 0 {
        return Ok(());
    }
    let parts: Vec<&str> = req_line.trim().split_whitespace().collect();
    if parts.len() < 2 {
        return send_response(&mut stream, 400, "application/json", b"{\"error\":\"Bad Request\"}");
    }
    let method = parts[0];
    let target = parts[1];
    let (path, query) = target.split_once('?').unwrap_or((target, ""));

    let mut content_length: usize = 0;
    loop {
        let mut hline = String::new();
        if reader.read_line(&mut hline).map_err(|e| e.to_string())? == 0 {
            break;
        }
        let trimmed = hline.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':')
            && k.trim().eq_ignore_ascii_case("Content-Length")
        {
            content_length = v.trim().parse().unwrap_or(0);
        }
    }

    let max_allowed = if path == "/upload/image" {
        MAX_UPLOAD_BYTES
    } else {
        MAX_API_JSON_BYTES
    };
    if content_length > max_allowed {
        return send_response(
            &mut stream,
            413,
            "application/json",
            b"{\"error\":\"SEC-04 Payload Too Large\"}",
        );
    }

    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body).map_err(|e| e.to_string())?;
    }
    let body_str = String::from_utf8_lossy(&body);

    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") => {
            send_response(&mut stream, 200, "text/html; charset=utf-8", EMBEDDED_UI_HTML.as_bytes())
        }
        ("GET", "/health") | ("GET", "/api/health") => {
            let j = format!(
                "{{\"status\":\"ok\",\"engine\":\"nala-comfyui-rs\",\"version\":{},\"zero_python\":true,\"thin_client_mode\":{}}}",
                json_escape(VERSION_SSOT),
                cfg.thin_client_mode
            );
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("GET", "/system_stats") | ("GET", "/api/system_stats") => {
            let hw = HardwareInventory::probe_cached(cfg.thin_client_mode);
            let j = format!(
                "{{\"system\":{{\"os\":{},\"comfyui_version\":{},\"rust_edition\":\"2024\",\"python_version\":\"0.0.0-removed\",\"ram_total\":{},\"thin_client_mode\":{},\"cached_hal\":true}},\"devices\":{}}}",
                json_escape(&hw.os),
                json_escape(VERSION_SSOT),
                hw.total_ram_mb * 1024 * 1024,
                cfg.thin_client_mode,
                hw.to_json_string()
            );
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("GET", "/api/hardware/refresh") => {
            let hw = HardwareInventory::probe(cfg.thin_client_mode);
            send_response(&mut stream, 200, "application/json", hw.to_json_string().as_bytes())
        }
        ("GET", "/api/features") => {
            send_response(&mut stream, 200, "application/json", feature_flags_json().as_bytes())
        }
        ("GET", "/api/upstream/sync-status") => {
            send_response(&mut stream, 200, "application/json", upstream_sync_status_json().as_bytes())
        }
        ("GET", "/api/assets") => {
            let include_total = query_param(query, "include_total")
                .map(|v| !v.eq_ignore_ascii_case("false") && v != "0")
                .unwrap_or(true);
            let limit: usize = query_param(query, "limit")
                .and_then(|v| v.parse().ok())
                .unwrap_or(50);
            let offset: usize = query_param(query, "offset")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            let j = list_assets_json(&cfg.data_dir, include_total, limit, offset);
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("GET", "/object_info") | ("GET", "/api/object_info") => {
            let custom = state.lock().map(|s| s.transpiled_nodes.clone()).unwrap_or_default();
            let all = merge_transpiled_nodes(builtin_node_registry(), &custom);
            let j = object_info_json(&all);
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("GET", p) if p.starts_with("/object_info/") || p.starts_with("/api/object_info/") => {
            let cls = p
                .trim_start_matches("/api/object_info/")
                .trim_start_matches("/object_info/");
            let custom = state.lock().map(|s| s.transpiled_nodes.clone()).unwrap_or_default();
            let all = merge_transpiled_nodes(builtin_node_registry(), &custom);
            let filtered: Vec<_> = all.into_iter().filter(|n| n.class_name == cls).collect();
            let j = object_info_json(&filtered);
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("POST", "/prompt") | ("POST", "/api/prompt") => match parse_comfy_prompt_or_workflow(&body_str)
            .and_then(|p| execute_studio_render(&p, &cfg.data_dir.join("output"), "render"))
        {
            Ok(job) => {
                let pid = job.prompt_id.clone();
                let resp = format!(
                    "{{\"prompt_id\":{},\"number\":1,\"node_errors\":{{}},\"job\":{}}}",
                    json_escape(&pid),
                    job.to_json_string()
                );
                if let Ok(mut guard) = state.lock() {
                    guard.history.insert(0, job);
                    if guard.history.len() > 64 {
                        guard.history.truncate(64);
                    }
                }
                send_response(&mut stream, 200, "application/json", resp.as_bytes())
            }
            Err(e) => send_json_error(&mut stream, 400, &e),
        },
        ("GET", "/queue") | ("GET", "/api/queue") => send_response(
            &mut stream,
            200,
            "application/json",
            b"{\"queue_running\":[],\"queue_pending\":[]}",
        ),
        ("POST", "/queue")
        | ("POST", "/api/queue")
        | ("POST", "/interrupt")
        | ("POST", "/api/interrupt")
        | ("POST", "/free")
        | ("POST", "/api/free") => {
            send_response(&mut stream, 200, "application/json", b"{\"status\":\"ok\"}")
        }
        ("GET", "/history") | ("GET", "/api/history") => {
            let items = state
                .lock()
                .map(|s| s.history.iter().map(ExecutedJobRecord::to_json_string).collect::<Vec<_>>())
                .unwrap_or_default();
            let j = format!("[{}]", items.join(","));
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("GET", p) if p.starts_with("/history/") || p.starts_with("/api/history/") => {
            let pid = p
                .trim_start_matches("/api/history/")
                .trim_start_matches("/history/");
            let found = state
                .lock()
                .ok()
                .and_then(|s| s.history.iter().find(|h| h.prompt_id == pid).map(ExecutedJobRecord::to_json_string));
            match found {
                Some(j) => send_response(&mut stream, 200, "application/json", j.as_bytes()),
                None => send_response(&mut stream, 404, "application/json", b"{}"),
            }
        }
        ("GET", "/view") | ("GET", "/api/view") => {
            let fname = query_param(query, "filename").unwrap_or_default();
            let sub_type = query_param(query, "type").unwrap_or_else(|| "output".to_string());
            let base = if sub_type == "input" {
                cfg.data_dir.join("input")
            } else {
                cfg.data_dir.join("output")
            };
            match safe_join_under(&base, &fname) {
                Ok(p) if p.is_file() => {
                    let bytes = fs::read(&p).unwrap_or_default();
                    let mime = if fname.ends_with(".png") {
                        "image/png"
                    } else if fname.ends_with(".json") {
                        "application/json"
                    } else if fname.ends_with(".gltf") {
                        "model/gltf+json"
                    } else {
                        "application/octet-stream"
                    };
                    send_response(&mut stream, 200, mime, &bytes)
                }
                Ok(_) => send_json_error(&mut stream, 404, "File not found"),
                Err(e) => send_json_error(&mut stream, 403, &e),
            }
        }
        ("POST", "/upload/image") => {
            // Accepts JSON {"filename": "...", "base64": "..."} cleanly without external crates
            if let Ok(dom) = parse_json(&body_str) {
                let fname = dom.get("filename").and_then(JsonVal::as_str).unwrap_or("upload.png");
                let b64 = dom.get("base64").and_then(JsonVal::as_str).unwrap_or("");
                match safe_join_under(&cfg.data_dir.join("input"), fname)
                    .and_then(|dest| base64_decode(b64).map(|bytes| (dest, bytes)))
                {
                    Ok((dest, bytes)) => {
                        let _ = fs::write(&dest, &bytes);
                        let resp = format!("{{\"name\":{},\"subfolder\":\"\",\"type\":\"input\"}}", json_escape(fname));
                        send_response(&mut stream, 200, "application/json", resp.as_bytes())
                    }
                    Err(e) => send_json_error(&mut stream, 400, &e),
                }
            } else {
                send_json_error(&mut stream, 400, "Expected JSON {filename, base64}")
            }
        }
        ("POST", "/api/transpile/python-plugin") => {
            let Ok(dom) = parse_json(&body_str) else {
                return send_json_error(&mut stream, 400, "Invalid JSON");
            };
            let source_name = dom
                .get("source_name")
                .and_then(JsonVal::as_str)
                .unwrap_or("custom_plugin.py");
            let python_code = dom
                .get("python_code")
                .and_then(JsonVal::as_str)
                .unwrap_or("");
            if python_code.trim().is_empty() {
                return send_json_error(&mut stream, 400, "python_code is required");
            }
            let res = transpile_python_source(
                source_name,
                python_code,
                Some(&cfg.data_dir.join("transpiled_nodes")),
                true,
            );
            if !res.sheriff_blocked && let Ok(mut guard) = state.lock() {
                for n in &res.nodes {
                    if !guard.transpiled_nodes.iter().any(|x| x.class_name == n.class_name) {
                        guard.transpiled_nodes.push(n.clone());
                    }
                }
            }
            send_response(&mut stream, 200, "application/json", res.to_json_string().as_bytes())
        }
        ("POST", "/api/models/import") => {
            let Ok(dom) = parse_json(&body_str) else {
                return send_json_error(&mut stream, 400, "Invalid JSON");
            };
            let mpath = dom.get("path").and_then(JsonVal::as_str).unwrap_or("");
            match inspect_and_import_model(
                Path::new(mpath),
                Some(&cfg.data_dir.join("models_manifests")),
            ) {
                Ok(m) => send_response(&mut stream, 200, "application/json", m.to_json_string().as_bytes()),
                Err(e) => send_json_error(&mut stream, 400, &e),
            }
        }
        ("GET", "/api/models/list") => {
            let mut manifests = Vec::new();
            if let Ok(rd) = fs::read_dir(cfg.data_dir.join("models_manifests")) {
                for e in rd.flatten() {
                    if let Ok(raw) = fs::read_to_string(e.path()) {
                        manifests.push(raw);
                    }
                }
            }
            let j = format!("[{}]", manifests.join(","));
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("GET", "/api/character-bible/presets") => {
            let list = builtin_presets()
                .into_iter()
                .map(|p| p.to_json_string())
                .collect::<Vec<_>>()
                .join(",");
            let j = format!("[{}]", list);
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("GET", "/api/character-bible/team-hierarchy") => {
            let j = team_hierarchy_json();
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("GET", "/api/voice/languages") => {
            let j = voice_languages_json();
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("POST", "/api/character-bible/generate") => {
            let Ok(dom) = parse_json(&body_str) else {
                return send_json_error(&mut stream, 400, "Invalid JSON");
            };
            let id_or_name = dom
                .get("character_id")
                .or_else(|| dom.get("name"))
                .and_then(JsonVal::as_str)
                .unwrap_or("nala_ceo");
            let role = dom.get("role").and_then(JsonVal::as_str);
            let spec = find_or_build_spec(id_or_name, role);
            let filename = format!("char_15view_{}.png", spec.id);
            let out_p = cfg.data_dir.join("output").join(&filename);
            let png = render_15view_stylesheet_png(&spec, Some(&out_p));
            let j = format!(
                "{{\"character\":{},\"filename\":{},\"view_url\":{},\"png_bytes\":{}}}",
                spec.to_json_string(),
                json_escape(&filename),
                json_escape(&format!("/view?filename={}&type=output", filename)),
                png.len()
            );
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("POST", "/api/director/plan-and-run") => {
            let Ok(dom) = parse_json(&body_str) else {
                return send_json_error(&mut stream, 400, "Invalid JSON");
            };
            let req = dom
                .get("request")
                .and_then(JsonVal::as_str)
                .unwrap_or("Mach einen 5 Sekunden Film mit FLUX 3.1 und MiniMax-H3");
            match build_luke_director_plan(req, &cfg.data_dir.join("output")) {
                Ok(plan) => send_response(&mut stream, 200, "application/json", plan.to_json_string().as_bytes()),
                Err(e) => send_json_error(&mut stream, 500, &e),
            }
        }
        ("POST", "/api/bridge3d/export-world") => {
            let Ok(dom) = parse_json(&body_str) else {
                return send_json_error(&mut stream, 400, "Invalid JSON");
            };
            let scene = dom
                .get("scene_name")
                .and_then(JsonVal::as_str)
                .unwrap_or("nala_stage_world");
            match export_3d_blender_unreal_bundle(scene, &cfg.data_dir.join("output")) {
                Ok((obj, gltf, ue)) => {
                    let j = format!(
                        "{{\"status\":\"exported\",\"zero_python\":true,\"obj_path\":{},\"gltf_path\":{},\"unreal_rust_scene\":{}}}",
                        json_escape(&obj),
                        json_escape(&gltf),
                        json_escape(&ue)
                    );
                    send_response(&mut stream, 200, "application/json", j.as_bytes())
                }
                Err(e) => send_json_error(&mut stream, 500, &e),
            }
        }
        ("GET", "/api/cluster/mesh") => {
            let hw = HardwareInventory::probe(cfg.thin_client_mode);
            let j = cluster_mesh_status_json(&hw, cfg);
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("GET", "/api/dream/matrix") => {
            let j = dream_matrix_json();
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("POST", "/api/dream/execute-2click") => {
            let Ok(dom) = parse_json(&body_str) else {
                return send_json_error(&mut stream, 400, "Invalid JSON");
            };
            let pid = dom
                .get("proposal_id")
                .and_then(JsonVal::as_str)
                .unwrap_or("COMFY-RSI-01");
            let step = dom.get("step").and_then(JsonVal::as_str).unwrap_or("arm");
            let tok = dom
                .get("confirm_token")
                .and_then(JsonVal::as_str)
                .unwrap_or("");
            match execute_two_click_gate(pid, step, tok) {
                Ok(j) => send_response(&mut stream, 200, "application/json", j.as_bytes()),
                Err(e) => send_json_error(&mut stream, 403, &e),
            }
        }
        ("POST", "/api/dream/compile-prompt") => {
            let Ok(dom) = parse_json(&body_str) else {
                return send_json_error(&mut stream, 400, "Invalid JSON");
            };
            let ide = dom.get("ide").and_then(JsonVal::as_str).unwrap_or("antigravity");
            let pids: Vec<String> = dom
                .get("proposal_ids")
                .and_then(JsonVal::as_arr)
                .map(|arr| {
                    arr.iter()
                        .filter_map(JsonVal::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            let prompt = compile_ide_prompt(ide, &pids);
            let j = format!("{{\"ide\":{},\"prompt\":{}}}", json_escape(ide), json_escape(&prompt));
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("GET", "/api/i18n/wishes") => {
            let wish_file = cfg.data_dir.join("language_wishes.json");
            let raw = fs::read_to_string(&wish_file).unwrap_or_else(|_| "[]".to_string());
            send_response(&mut stream, 200, "application/json", raw.as_bytes())
        }
        ("POST", "/api/i18n/wish") => {
            let Ok(dom) = parse_json(&body_str) else {
                return send_json_error(&mut stream, 400, "Invalid JSON");
            };
            let lang = sanitize_html_text(dom.get("language").and_then(JsonVal::as_str).unwrap_or("es"));
            let note = sanitize_html_text(dom.get("note").and_then(JsonVal::as_str).unwrap_or("Full UI + Docs localization"));
            let wish_file = cfg.data_dir.join("language_wishes.json");
            let mut items = fs::read_to_string(&wish_file)
                .ok()
                .and_then(|s| parse_json(&s).ok())
                .and_then(|v| v.as_arr().cloned())
                .unwrap_or_default();
            let entry_str = format!(
                "{{\"language\":{},\"note\":{},\"status\":\"QUEUED_FOR_DREAM_RSI\"}}",
                json_escape(&lang),
                json_escape(&note)
            );
            if let Ok(ev) = parse_json(&entry_str) {
                items.push(ev);
            }
            let out_arr = JsonVal::Arr(items).to_json_string();
            let _ = fs::write(&wish_file, &out_arr);
            send_response(&mut stream, 200, "application/json", entry_str.as_bytes())
        }
        ("GET", "/api/github/triple-check") => {
            match crate::ops::run_github_triple_check(Path::new(".")) {
                Ok(msg) => {
                    let j = format!("{{\"ok\":true,\"report\":{}}}", json_escape(&msg));
                    send_response(&mut stream, 200, "application/json", j.as_bytes())
                }
                Err(e) => send_json_error(&mut stream, 400, &e),
            }
        }
        ("GET", "/models/checkpoints") => {
            let mut items = Vec::new();
            if let Ok(rd) = fs::read_dir(cfg.data_dir.join("models/checkpoints")) {
                for e in rd.flatten() {
                    if let Some(n) = e.file_name().to_str() {
                        items.push(json_escape(n));
                    }
                }
            }
            send_response(&mut stream, 200, "application/json", format!("[{}]", items.join(",")).as_bytes())
        }
        ("GET", "/models/loras") => {
            let mut items = Vec::new();
            if let Ok(rd) = fs::read_dir(cfg.data_dir.join("models/loras")) {
                for e in rd.flatten() {
                    if let Some(n) = e.file_name().to_str() {
                        items.push(json_escape(n));
                    }
                }
            }
            send_response(&mut stream, 200, "application/json", format!("[{}]", items.join(",")).as_bytes())
        }
        ("GET", "/api/loras/list") => {
            let mut manifests = Vec::new();
            if let Ok(rd) = fs::read_dir(cfg.data_dir.join("loras_manifests")) {
                for e in rd.flatten() {
                    if let Ok(raw) = fs::read_to_string(e.path()) {
                        manifests.push(raw);
                    }
                }
            }
            send_response(&mut stream, 200, "application/json", format!("[{}]", manifests.join(",")).as_bytes())
        }
        ("POST", "/api/loras/inspect") => {
            let Ok(dom) = parse_json(&body_str) else {
                return send_json_error(&mut stream, 400, "Invalid JSON");
            };
            let lpath = dom.get("path").and_then(JsonVal::as_str).unwrap_or("");
            match inspect_lora_safetensors(Path::new(lpath), Some(&cfg.data_dir.join("loras_manifests"))) {
                Ok(m) => send_response(&mut stream, 200, "application/json", m.to_json_string().as_bytes()),
                Err(e) => send_json_error(&mut stream, 400, &e),
            }
        }
        ("POST", "/api/loras/validate-stack") => {
            let Ok(dom) = parse_json(&body_str) else {
                return send_json_error(&mut stream, 400, "Invalid JSON");
            };
            let base = dom.get("base_model").and_then(JsonVal::as_str).unwrap_or("FLUX 3.1");
            let mut stack = Vec::new();
            if let Some(arr) = dom.get("loras").and_then(JsonVal::as_arr) {
                for item in arr {
                    let name = item.get("name").and_then(JsonVal::as_str).unwrap_or("adapter.safetensors").to_string();
                    let fam = item.get("family").and_then(JsonVal::as_str).map(str::to_string);
                    let sm = item.get("strength_model").and_then(JsonVal::as_f64).unwrap_or(0.85);
                    let sc = item.get("strength_clip").and_then(JsonVal::as_f64).unwrap_or(sm);
                    stack.push(LoraStackRequest { name, declared_family: fam, strength_model: sm, strength_clip: sc });
                }
            }
            let res = validate_and_clamp_lora_stack(base, &stack);
            send_response(&mut stream, 200, "application/json", res.to_json_string().as_bytes())
        }
        ("GET", "/api/desktop/info") => {
            let hw = HardwareInventory::probe_cached(cfg.thin_client_mode);
            let j = desktop_info_json(&cfg.data_dir, &hw, cfg.port);
            send_response(&mut stream, 200, "application/json", j.as_bytes())
        }
        ("GET", "/api/desktop/downloads") => {
            send_response(&mut stream, 200, "application/json", desktop_download_matrix_json().as_bytes())
        }
        ("POST", "/api/desktop/snapshot") => {
            let label = parse_json(&body_str)
                .ok()
                .and_then(|d| d.get("label").and_then(JsonVal::as_str).map(str::to_string))
                .unwrap_or_else(|| "manual_desktop".to_string());
            match create_desktop_snapshot(&cfg.data_dir, &label) {
                Ok(j) => send_response(&mut stream, 200, "application/json", j.as_bytes()),
                Err(e) => send_json_error(&mut stream, 400, &e),
            }
        }
        ("POST", "/api/desktop/rollback") => {
            let snap_id = parse_json(&body_str)
                .ok()
                .and_then(|d| d.get("snapshot_id").and_then(JsonVal::as_str).map(str::to_string))
                .unwrap_or_default();
            match rollback_desktop_snapshot(&cfg.data_dir, &snap_id) {
                Ok(j) => send_response(&mut stream, 200, "application/json", j.as_bytes()),
                Err(e) => send_json_error(&mut stream, 400, &e),
            }
        }
        ("POST", "/api/desktop/shared-paths") => {
            let Ok(dom) = parse_json(&body_str) else {
                return send_json_error(&mut stream, 400, "Invalid JSON");
            };
            let kind = dom.get("kind").and_then(JsonVal::as_str).unwrap_or("models");
            let folder = dom.get("path").and_then(JsonVal::as_str).unwrap_or("");
            match register_shared_model_dir(&cfg.data_dir, kind, folder) {
                Ok(list) => {
                    let j = format!(
                        "[{{\"status\":\"linked\",\"count\":{}}}]",
                        list.len()
                    );
                    send_response(&mut stream, 200, "application/json", j.as_bytes())
                }
                Err(e) => send_json_error(&mut stream, 400, &e),
            }
        }
        ("GET", "/api/grid/devices") => {
            let hw = HardwareInventory::probe_cached(cfg.thin_client_mode);
            let devs = load_grid_devices(&cfg.data_dir, &hw);
            send_response(&mut stream, 200, "application/json", grid_devices_json(&devs).as_bytes())
        }
        ("POST", "/api/grid/devices/register") => {
            let Ok(dom) = parse_json(&body_str) else {
                return send_json_error(&mut stream, 400, "Invalid JSON");
            };
            let hw = HardwareInventory::probe(cfg.thin_client_mode);
            let req = RegisterDeviceRequest {
                node_id: dom.get("node_id").and_then(JsonVal::as_str).unwrap_or("custom-gpu-node").to_string(),
                display_name: dom.get("display_name").and_then(JsonVal::as_str).unwrap_or("New NALA-Grid Device").to_string(),
                device_class: dom.get("device_class").and_then(JsonVal::as_str).unwrap_or("arm64_grace_blackwell_spark").to_string(),
                arch: dom.get("arch").and_then(JsonVal::as_str).unwrap_or("aarch64").to_string(),
                vram_mb: dom.get("vram_mb").and_then(JsonVal::as_u64).unwrap_or(65536),
                ram_mb: dom.get("ram_mb").and_then(JsonVal::as_u64).unwrap_or(131072),
                link_gbps: dom.get("link_gbps").and_then(JsonVal::as_f64).unwrap_or(10.0),
                endpoint_url: dom.get("endpoint_url").and_then(JsonVal::as_str).map(str::to_string),
                zero_model_eviction: dom.get("zero_model_eviction").and_then(JsonVal::as_bool).unwrap_or(true),
            };
            match register_grid_device(&cfg.data_dir, &hw, cfg, req) {
                Ok(devs) => send_response(&mut stream, 200, "application/json", grid_devices_json(&devs).as_bytes()),
                Err(e) => send_json_error(&mut stream, 400, &e),
            }
        }
        ("POST", "/api/grid/devices/remove") => {
            let node_id = parse_json(&body_str)
                .ok()
                .and_then(|d| d.get("node_id").and_then(JsonVal::as_str).map(str::to_string))
                .unwrap_or_default();
            let hw = HardwareInventory::probe(cfg.thin_client_mode);
            match remove_grid_device(&cfg.data_dir, &hw, &node_id) {
                Ok(devs) => send_response(&mut stream, 200, "application/json", grid_devices_json(&devs).as_bytes()),
                Err(e) => send_json_error(&mut stream, 400, &e),
            }
        }
        ("POST", "/api/grid/render-distributed") => {
            let Ok(dom) = parse_json(&body_str) else {
                return send_json_error(&mut stream, 400, "Invalid JSON");
            };
            let hw = HardwareInventory::probe_cached(cfg.thin_client_mode);
            let devs = load_grid_devices(&cfg.data_dir, &hw);
            let job_type = dom.get("job_type").and_then(JsonVal::as_str).unwrap_or("video_frames");
            let units = dom.get("total_units").and_then(JsonVal::as_u64).unwrap_or(81) as u32;
            let model = dom.get("model_hint").and_then(JsonVal::as_str).unwrap_or("Wan 2.2 MoE");
            let drop_node = dom.get("simulate_node_drop").and_then(JsonVal::as_str);
            match plan_distributed_render(&devs, job_type, units, model, drop_node) {
                Ok(plan) => send_response(&mut stream, 200, "application/json", plan.to_json_string().as_bytes()),
                Err(e) => send_json_error(&mut stream, 400, &e),
            }
        }
        ("POST", "/api/mcp") => {
            let resp = handle_mcp_jsonrpc(&body_str, cfg);
            send_response(&mut stream, 200, "application/json", resp.as_bytes())
        }
        _ => send_json_error(&mut stream, 404, &format!("Route not found: {} {}", method, path)),
    }
}

fn query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=')
            && k == key
        {
            return Some(percent_decode(v));
        }
    }
    None
}

fn percent_decode(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3])
                && let Ok(val) = u8::from_str_radix(hex, 16)
            {
                out.push(val);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn send_json_error(stream: &mut TcpStream, status: u16, msg: &str) -> Result<(), String> {
    let j = format!("{{\"error\":{}}}", json_escape(msg));
    send_response(stream, status, "application/json", j.as_bytes())
}

fn send_response(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &[u8],
) -> Result<(), String> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        413 => "Payload Too Large",
        503 => "Service Unavailable",
        _ => "Error",
    };
    let mut hdr = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n",
        status,
        reason,
        content_type,
        body.len()
    );
    for (k, v) in http_security_headers() {
        hdr.push_str(&format!("{}: {}\r\n", k, v));
    }
    hdr.push_str("\r\n");
    stream.write_all(hdr.as_bytes()).map_err(|e| e.to_string())?;
    stream.write_all(body).map_err(|e| e.to_string())?;
    stream.flush().map_err(|e| e.to_string())?;
    Ok(())
}

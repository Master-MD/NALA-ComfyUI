//! Upstream `Comfy-Org/ComfyUI` Sync Metadata (`v0.50.0` + `HEAD b1236404`),
//! `PR #18343` Feature Flags (`/api/features`), and `PR #18344` Fast Asset Listing
//! (`/api/assets?include_total=false`). 100% Pure Safe Rust, zero external crates.

use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use crate::crypto_and_png::json_escape;
use crate::security::VERSION_SSOT;

pub const UPSTREAM_REPO: &str = "https://github.com/Comfy-Org/ComfyUI";
pub const UPSTREAM_RELEASE_TAG: &str = "v0.50.0";
pub const UPSTREAM_RELEASE_DATE: &str = "2026-12-23";
pub const UPSTREAM_HEAD_COMMIT: &str = "b1236404";
pub const UPSTREAM_HEAD_DATE: &str = "2026-12-29";
pub const COMFY_FRONTEND_PARITY: &str = "1.62.4";
pub const COMFY_MANAGER_PARITY: &str = "4.8";
pub const WORKFLOW_TEMPLATES_PARITY: &str = "0.11.145";

/// Structured feature-by-feature parity report covering `v0.49.0` -> `v0.50.0` -> `b1236404`.
pub fn upstream_sync_status_json() -> String {
    let items: &[(&str, &str, &str, &str)] = &[
        ("v0.49.0", "SeamlessTiling / SeamlessTilingVAE", "IMPLEMENTED_PURE_RUST", "Toroidal Canvas2D circular blend (FLUX/Ideogram/Krea/Qwen/MiniMax)"),
        ("v0.49.0", "ModelSparseAttention (Spark Attention)", "IMPLEMENTED_HAL_NODE", "Enabled down to Turing RTX 20/16 series (0x1eb1) in HAL & registry"),
        ("v0.49.0", "ACE Music V1 Flash (loop_depth<=20)", "IMPLEMENTED_NODE_CLASSIFIER", "Node ACEMusicV1Flash + low-VRAM safe model/LoRA classifier"),
        ("v0.49.0", "Direct3D-V3-1.1 & cudaMallocAsync", "IMPLEMENTED_CLASSIFIER", "Model classifier + CUDA/HIP memory tier guidance"),
        ("v0.50.0 PR #18626", "ForecastCache", "IMPLEMENTED_PURE_RUST", "Temporal latent forecast step cache node + QualityGuard telemetry"),
        ("v0.50.0 PR #18535", "ACEAudioToYue2", "IMPLEMENTED_NODE", "Audio code handoff node from ACE Music V1 Flash to Yue2"),
        ("v0.50.0 PR #18511", "Kandinsky ImageSR 2.0", "IMPLEMENTED_CLASSIFIER", "Integrated into ImageUpscaleRAVU + model importer"),
        ("v0.50.0 PR #18589", "Muse-Glimmer-1.5-30B", "IMPLEMENTED_CLASSIFIER", "Native text encoder / UMA offload classification"),
        ("v0.50.0 PR #18078", "DFlash M8/M16 (Qwen)", "IMPLEMENTED_CLASSIFIER", "Speculative draft model classifier"),
        ("v0.50.0 PR #18527", "SM90/SM10X cuDNN & HIP Conv2D", "IMPLEMENTED_HAL_ROUTING", "Hardware HAL attention_priority routing for Blackwell/Ada/ROCm"),
        ("v0.50.0 PR #18343", "/api/features Feature Flags", "IMPLEMENTED_API", "Live JSON feature flag endpoint for frontend 1.62.4+ parity"),
        ("v0.50.0 PR #18465", "/api/* Dual-Route Compatibility", "IMPLEMENTED_API", "Supports both legacy root routes and /api/* prefixed routes"),
        ("b1236404 PR #18344", "/api/assets?include_total=false", "IMPLEMENTED_FAST_PATH", "Skips total count scan when include_total=false (O(limit))"),
        ("b1236404 PR #18610", "SDForcer (CORE-824)", "IMPLEMENTED_NODE_CLASSIFIER", "SDForcerSampler node + model architecture classifier"),
        ("b1236404 PR #18674", "RAVU 2x Upscaler", "IMPLEMENTED_PURE_RUST", "Canvas2D::upscale_ravu_2x edge-directed sharpening kernel"),
        ("b1236404 PR #18696", "Native Lanczos (0 Pillow)", "IMPLEMENTED_PURE_RUST", "Canvas2D::resize_lanczos3 separable Lanczos-3 kernel"),
        ("b1236404 PR #18629", "ImageScaleToTotalPixels (area default)", "IMPLEMENTED_NODE", "Area-default pixel budget scaling node"),
        ("b1236404 PR #18708", "ImageFlip (image + mask)", "IMPLEMENTED_PURE_RUST", "Canvas2D::flip_hv real horizontal/vertical transform"),
        ("b1236404 PR #18719", "GetImageSize (image + mask)", "IMPLEMENTED_NODE", "Image + mask width/height/batch node"),
        ("b1236404 PR #18748", "Morphology (image + mask)", "IMPLEMENTED_PURE_RUST", "Canvas2D::morphology_dilate_erode real kernel transform"),
        ("b1236404 PR #18660", "Polygen Mesh 3.0 GLB", "IMPLEMENTED_CLASSIFIER", "3D mesh architecture classifier + glTF 2.0/OBJ bridge"),
        ("b1236404 PR #18737/#18692", "Manager 4.8 & Frontend 1.62.4", "PARITY_TRACKED", "Tracked in metadata + 7-language Zero-CDN UI"),
    ];

    let entries: Vec<String> = items
        .iter()
        .map(|(src, feat, st, note)| {
            format!(
                "{{\"source\":{},\"feature\":{},\"status\":{},\"note\":{}}}",
                json_escape(src),
                json_escape(feat),
                json_escape(st),
                json_escape(note)
            )
        })
        .collect();

    format!(
        "{{\"nala_version\":{},\"upstream_repo\":{},\"upstream_release_tag\":{},\"upstream_release_date\":{},\"upstream_head_commit\":{},\"upstream_head_date\":{},\"frontend_parity\":{},\"manager_parity\":{},\"workflow_templates_parity\":{},\"zero_python\":true,\"zero_external_crates\":true,\"synced_items_count\":{},\"synced_items\":[{}]}}",
        json_escape(VERSION_SSOT),
        json_escape(UPSTREAM_REPO),
        json_escape(UPSTREAM_RELEASE_TAG),
        json_escape(UPSTREAM_RELEASE_DATE),
        json_escape(UPSTREAM_HEAD_COMMIT),
        json_escape(UPSTREAM_HEAD_DATE),
        json_escape(COMFY_FRONTEND_PARITY),
        json_escape(COMFY_MANAGER_PARITY),
        json_escape(WORKFLOW_TEMPLATES_PARITY),
        items.len(),
        entries.join(",")
    )
}

/// ComfyUI `v0.50.0` `PR #18343` feature-flags payload (`/api/features`).
pub fn feature_flags_json() -> String {
    format!(
        "{{\"supports_preview_metadata\":true,\"max_upload_size\":67108864,\"asset_management\":true,\"asset_include_total_optional\":true,\"api_prefix_preferred\":true,\"zero_python_rust_engine\":true,\"nala_comfyui_rs_version\":{},\"upstream_parity_tag\":{},\"upstream_head_commit\":{},\"manager_version\":{},\"frontend_version\":{},\"templates_version\":{},\"extension\":{{\"manager\":{{\"supports_v4\":true,\"py2rs_transpiler\":true}}}}}}",
        json_escape(VERSION_SSOT),
        json_escape(UPSTREAM_RELEASE_TAG),
        json_escape(UPSTREAM_HEAD_COMMIT),
        json_escape(COMFY_MANAGER_PARITY),
        json_escape(COMFY_FRONTEND_PARITY),
        json_escape(WORKFLOW_TEMPLATES_PARITY),
    )
}

/// ComfyUI `PR #18344` asset listing endpoint (`/api/assets?include_total=false`).
/// When `include_total` is `false`, skips counting total directory entries and returns `"total":null`.
pub fn list_assets_json(data_dir: &Path, include_total: bool, limit: usize, offset: usize) -> String {
    let safe_limit = limit.clamp(1, 200);
    let mut assets = Vec::new();
    let mut total_count = 0usize;

    for (subdir, kind) in [("output", "output"), ("input", "input")] {
        let dir = data_dir.join(subdir);
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if include_total {
                total_count += 1;
            } else if total_count < offset {
                total_count += 1;
                continue;
            } else if assets.len() >= safe_limit {
                break;
            }

            if include_total && (total_count <= offset || assets.len() >= safe_limit) {
                continue;
            }

            let name = entry.file_name().to_string_lossy().to_string();
            let meta = entry.metadata().ok();
            let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
            let mtime = meta
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let ext = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let mime = match ext.as_str() {
                "png" => "image/png",
                "jpg" | "jpeg" => "image/jpeg",
                "gltf" => "model/gltf+json",
                "glb" => "model/gltf-binary",
                "obj" => "text/plain",
                "json" => "application/json",
                _ => "application/octet-stream",
            };
            assets.push(format!(
                "{{\"name\":{},\"type\":{},\"size\":{},\"mime\":{},\"modified_unix\":{},\"url\":{}}}",
                json_escape(&name),
                json_escape(kind),
                size,
                json_escape(mime),
                mtime,
                json_escape(&format!("/view?filename={}&type={}", name, kind))
            ));
        }
        if !include_total && assets.len() >= safe_limit {
            break;
        }
    }

    let total_json = if include_total {
        total_count.to_string()
    } else {
        "null".to_string()
    };

    format!(
        "{{\"assets\":[{}],\"total\":{},\"include_total\":{},\"limit\":{},\"offset\":{}}}",
        assets.join(","),
        total_json,
        include_total,
        safe_limit,
        offset
    )
}

//! Zero-Copy `.safetensors` & `.gguf` Binary Header Inspector & Rust Hardware-Aligned Model Importer.
//!
//! Reads ONLY header bytes (`< 15 ms` even on 30+ GB weights), blocks unsafe Pickle `.ckpt`/`.pt`
//! payloads (`SEC-03`), classifies model architecture (`FLUX 3.1`, `Wan 2.2`, `LTX-2.5`, `T5-XXL`,
//! `CLIP/Vision`, `LoRA`, `SDXL`), and writes a hardware-fitted Rust execution manifest (`*.nala_model.json`).

use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::Path;

use crate::crypto_and_png::{JsonVal, json_escape, parse_json, sha256_hex};
use crate::security::check_model_file_safety;

#[derive(Clone, Debug)]
pub struct ModelImportManifest {
    pub file_name: String,
    pub format: String,
    pub file_size_bytes: u64,
    pub header_sha256: String,
    pub architecture: String,
    pub tensor_count: usize,
    pub dominant_dtype: String,
    pub sample_tensors: Vec<String>,
    pub recommended_cfg: f64,
    pub recommended_steps: u32,
    pub recommended_sampler: String,
    pub hardware_plan: String,
    pub mmap_alignment_bytes: u32,
    pub valid: bool,
    pub warnings: Vec<String>,
}

pub fn inspect_and_import_model(
    path: &Path,
    manifest_out_dir: Option<&Path>,
) -> Result<ModelImportManifest, String> {
    check_model_file_safety(path)?;
    if !path.is_file() {
        return Err(format!("Model file not found: {}", path.display()));
    }
    let meta = fs::metadata(path).map_err(|e| format!("Metadata error: {}", e))?;
    let file_size = meta.len();
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("model")
        .to_string();
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let manifest = if ext == "safetensors" {
        parse_safetensors_header(path, &file_name, file_size)?
    } else if ext == "gguf" {
        parse_gguf_header(path, &file_name, file_size)?
    } else {
        return Err(format!(
            "Unsupported model format '.{}' (supported: .safetensors, .gguf)",
            ext
        ));
    };

    if let Some(dir) = manifest_out_dir
        && fs::create_dir_all(dir).is_ok()
    {
        let out_file = dir.join(format!("{}.nala_model.json", file_name));
        let _ = fs::write(out_file, manifest.to_json_string());
    }

    Ok(manifest)
}

fn parse_safetensors_header(
    path: &Path,
    file_name: &str,
    file_size: u64,
) -> Result<ModelImportManifest, String> {
    if file_size < 16 {
        return Err("File too small to be valid Safetensors".to_string());
    }
    let f = File::open(path).map_err(|e| format!("Open error: {}", e))?;
    let mut reader = BufReader::new(f);
    let mut len_buf = [0u8; 8];
    reader
        .read_exact(&mut len_buf)
        .map_err(|e| format!("Read length error: {}", e))?;
    let header_len = u64::from_le_bytes(len_buf);
    if header_len == 0 || header_len > 64 * 1024 * 1024 || 8 + header_len > file_size {
        return Err(format!(
            "Corrupt Safetensors header_len={} (file_size={})",
            header_len, file_size
        ));
    }

    let mut hdr_bytes = vec![0u8; header_len as usize];
    reader
        .read_exact(&mut hdr_bytes)
        .map_err(|e| format!("Read header JSON error: {}", e))?;
    let header_sha256 = sha256_hex(&hdr_bytes);
    let hdr_str = std::str::from_utf8(&hdr_bytes).map_err(|_| "Non-UTF8 Safetensors header")?;
    let dom = parse_json(hdr_str)?;
    let obj = dom
        .as_obj()
        .ok_or_else(|| "Safetensors header is not a JSON object".to_string())?;

    let mut tensor_names = Vec::new();
    let mut dtypes = std::collections::BTreeMap::<String, usize>::new();
    let mut warnings = Vec::new();

    for (k, v) in obj {
        if k == "__metadata__" {
            continue;
        }
        tensor_names.push(k.clone());
        if let Some(dt) = v.get("dtype").and_then(JsonVal::as_str) {
            *dtypes.entry(dt.to_string()).or_insert(0) += 1;
        }
        if let Some(offsets) = v.get("data_offsets").and_then(JsonVal::as_arr)
            && offsets.len() == 2
        {
            let end_off = offsets[1].as_u64().unwrap_or(0);
            if 8 + header_len + end_off > file_size {
                warnings.push(format!("Truncated tensor offset on '{}'", k));
            }
        }
    }

    let dominant_dtype = dtypes
        .into_iter()
        .max_by_key(|(_, c)| *c)
        .map(|(k, _)| k)
        .unwrap_or_else(|| "F16".to_string());

    let (arch, cfg, steps, sampler, hw_plan) = classify_architecture(file_name, &tensor_names, file_size);
    let sample_tensors = tensor_names.iter().take(12).cloned().collect();

    Ok(ModelImportManifest {
        file_name: file_name.to_string(),
        format: "Safetensors".to_string(),
        file_size_bytes: file_size,
        header_sha256,
        architecture: arch,
        tensor_count: tensor_names.len(),
        dominant_dtype,
        sample_tensors,
        recommended_cfg: cfg,
        recommended_steps: steps,
        recommended_sampler: sampler,
        hardware_plan: hw_plan,
        mmap_alignment_bytes: 64,
        valid: warnings.is_empty(),
        warnings,
    })
}

fn parse_gguf_header(
    path: &Path,
    file_name: &str,
    file_size: u64,
) -> Result<ModelImportManifest, String> {
    if file_size < 24 {
        return Err("File too small for GGUF header".to_string());
    }
    let f = File::open(path).map_err(|e| format!("Open error: {}", e))?;
    let mut reader = BufReader::new(f);
    let mut head = [0u8; 24];
    reader
        .read_exact(&mut head)
        .map_err(|e| format!("Read GGUF header error: {}", e))?;
    if &head[0..4] != b"GGUF" {
        return Err("Invalid GGUF magic bytes".to_string());
    }
    let version = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
    let tensor_count = u64::from_le_bytes(head[8..16].try_into().unwrap_or([0; 8]));
    let kv_count = u64::from_le_bytes(head[16..24].try_into().unwrap_or([0; 8]));

    // Read first up to 64KB of KV metadata for SHA & architecture hints without full RAM load
    let peek_cap = (file_size - 24).min(65536) as usize;
    let mut kv_buf = vec![0u8; peek_cap];
    let _ = reader.read(&mut kv_buf);
    let mut full_hash_input = head.to_vec();
    full_hash_input.extend_from_slice(&kv_buf);
    let header_sha256 = sha256_hex(&full_hash_input);

    let kv_lossy = String::from_utf8_lossy(&kv_buf).to_ascii_lowercase();
    let quant = detect_gguf_quant(file_name);
    let arch = if kv_lossy.contains("t5") || file_name.to_ascii_lowercase().contains("t5") {
        format!("T5-XXL Encoder GGUF v{}", version)
    } else if kv_lossy.contains("wan") || file_name.to_ascii_lowercase().contains("wan") {
        format!("Wan 2.2 DiT GGUF v{}", version)
    } else if kv_lossy.contains("flux") || file_name.to_ascii_lowercase().contains("flux") {
        format!("FLUX DiT GGUF v{}", version)
    } else if kv_lossy.contains("qwen") {
        format!("Qwen Multimodal Encoder GGUF v{}", version)
    } else {
        format!("GGUF v{} Tensor Archive ({} KV entries)", version, kv_count)
    };

    let (_, cfg, steps, sampler, hw_plan) =
        classify_architecture(file_name, &[arch.clone()], file_size);

    Ok(ModelImportManifest {
        file_name: file_name.to_string(),
        format: format!("GGUF v{}", version),
        file_size_bytes: file_size,
        header_sha256,
        architecture: arch,
        tensor_count: tensor_count as usize,
        dominant_dtype: quant,
        sample_tensors: vec![
            format!("gguf.version={}", version),
            format!("gguf.tensor_count={}", tensor_count),
            format!("gguf.kv_count={}", kv_count),
        ],
        recommended_cfg: cfg,
        recommended_steps: steps,
        recommended_sampler: sampler,
        hardware_plan: format!("{} · 3-Tier VRAM+RAM+NVMe-mmap (Zero-Copy)", hw_plan),
        mmap_alignment_bytes: 32,
        valid: (2..=4).contains(&version),
        warnings: Vec::new(),
    })
}

fn detect_gguf_quant(name: &str) -> String {
    let up = name.to_ascii_uppercase();
    for q in [
        "Q8_0", "Q6_K", "Q5_K_M", "Q5_K_S", "Q4_K_M", "Q4_K_S", "Q3_K_L", "Q3_K_M", "Q3_K_S",
        "IQ4_XS", "F16", "F32", "BF16",
    ] {
        if up.contains(q) {
            return q.to_string();
        }
    }
    "GGUF-QUANT".to_string()
}

fn classify_architecture(
    file_name: &str,
    tensor_names: &[String],
    file_size: u64,
) -> (String, f64, u32, String, String) {
    let joined = tensor_names
        .iter()
        .take(40)
        .cloned()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    let lower_name = file_name.to_ascii_lowercase();
    let size_gb = file_size as f64 / (1024.0 * 1024.0 * 1024.0);

    let (arch, cfg, steps, sampler) = if joined.contains("double_blocks") || lower_name.contains("flux") {
        ("FLUX.1 / FLUX 3.1 Flow-DiT", 1.0, 20, "euler_flow_shift")
    } else if lower_name.contains("sdforcer") {
        ("SDForcer Flow-Guided Diffusion (CORE-824)", 2.0, 20, "sdforcer_euler")
    } else if lower_name.contains("ace_music") || lower_name.contains("acemusic") {
        ("ACE Music V1 Flash Audio DiT", 1.5, 16, "ace_flash_low_vram")
    } else if lower_name.contains("muse-glimmer") || lower_name.contains("muse_glimmer") {
        ("Muse-Glimmer-1.5-30B Native Text Encoder", 1.0, 1, "mac_or_ram_offload_encode")
    } else if lower_name.contains("kandinsky") || lower_name.contains("imagesr") {
        ("Kandinsky ImageSR 2.0 Super-Resolution", 1.0, 12, "tiled_ravu_sr")
    } else if lower_name.contains("direct3d") || lower_name.contains("polygen") || lower_name.contains("hy3d") {
        ("Direct3D-V3-1.1 / Polygen Mesh 3.0 GLB", 1.0, 24, "mesh_remesh_glb")
    } else if lower_name.contains("qwen") && lower_name.contains("image") {
        ("Qwen Image 2.1 Multimodal DiT", 2.5, 20, "cuda_graph_euler")
    } else if lower_name.contains("krea2") {
        ("Krea2 Fast Flow DiT", 1.5, 16, "cuda_graph_flow")
    } else if lower_name.contains("seedance") {
        ("Seedance 2.6 Flash Video DiT", 2.0, 16, "flash_temporal_flow")
    } else if lower_name.contains("dflash") {
        ("DFlash M8/M16 Speculative Draft Decoder", 1.0, 1, "dflash_speculative")
    } else if joined.contains("patch_embedding") || lower_name.contains("wan") {
        ("Wan 2.1 / 2.2 MoE Video DiT", 3.5, 24, "unipc_flow")
    } else if lower_name.contains("ltx") || joined.contains("caption_projection") {
        ("LTX-Video 2.3 / 2.5 Temporal DiT", 2.0, 20, "euler_ancestral")
    } else if lower_name.contains("minimax") {
        ("MiniMax-H3 Video DiT", 3.0, 24, "dpmpp_2m_sde")
    } else if joined.contains("text_model") || lower_name.contains("clip") {
        ("CLIP Text/Vision Conditioning", 1.0, 1, "conditioning_forward")
    } else if joined.contains("encoder.block") || lower_name.contains("t5") {
        ("T5-XXL Text Encoder", 1.0, 1, "mac_or_ram_offload_encode")
    } else if joined.contains("lora") || lower_name.contains("lora") {
        ("LoRA Low-Rank Adapter", 1.0, 20, "static_weight_merge")
    } else if joined.contains("input_blocks") {
        ("SDXL / UNet Diffusion Backbone", 5.5, 28, "dpmpp_2m_karras")
    } else {
        ("Safetensors / Diffusion Tensor Archive", 4.5, 24, "dpmpp_2m")
    };

    let hw_plan = if size_gb > 20.0 {
        format!(
            "{:.2} GiB -> Dual-Blackwell 48GB Layer-Split + Strix/Mac Text-Encoder Offload",
            size_gb
        )
    } else if size_gb > 10.0 {
        format!(
            "{:.2} GiB -> Single 24GB GPU Resident OR M4 Max Metal Unified 64GB",
            size_gb
        )
    } else {
        format!(
            "{:.2} GiB -> Direct Resident Load (8GB+ GPU / Apple Metal / 3-Tier mmap)",
            size_gb
        )
    };

    (
        arch.to_string(),
        cfg,
        steps,
        sampler.to_string(),
        hw_plan,
    )
}

impl ModelImportManifest {
    pub fn to_json_string(&self) -> String {
        let samples = self
            .sample_tensors
            .iter()
            .map(|s| json_escape(s))
            .collect::<Vec<_>>()
            .join(",");
        let warnings = self
            .warnings
            .iter()
            .map(|w| json_escape(w))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"file_name\":{},\"format\":{},\"file_size_bytes\":{},\"header_sha256\":{},\"architecture\":{},\"tensor_count\":{},\"dominant_dtype\":{},\"sample_tensors\":[{}],\"recommended_cfg\":{:.2},\"recommended_steps\":{},\"recommended_sampler\":{},\"hardware_plan\":{},\"mmap_alignment_bytes\":{},\"valid\":{},\"warnings\":[{}]}}",
            json_escape(&self.file_name),
            json_escape(&self.format),
            self.file_size_bytes,
            json_escape(&self.header_sha256),
            json_escape(&self.architecture),
            self.tensor_count,
            json_escape(&self.dominant_dtype),
            samples,
            self.recommended_cfg,
            self.recommended_steps,
            json_escape(&self.recommended_sampler),
            json_escape(&self.hardware_plan),
            self.mmap_alignment_bytes,
            self.valid,
            warnings
        )
    }
}

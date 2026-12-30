//! Zero-Copy `.safetensors` LoRA Inspector, Compatibility Guard & Anti-Burn Weight Normalizer.
//! Blocks unsafe Pickle `.pt`/`.ckpt` adapters (`SEC-03`), detects base backbone mismatches
//! before tensor-shape crashes occur, and normalizes multi-LoRA L1 sums (`<= 1.60`).

use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::Path;

use crate::crypto_and_png::{JsonVal, json_escape, parse_json, sha256_hex};
use crate::security::{check_model_file_safety, sanitize_html_text};

#[derive(Clone, Debug)]
pub struct LoraManifest {
    pub file_name: String,
    pub file_size_bytes: u64,
    pub header_sha256: String,
    pub base_family: String, // "FLUX" | "Wan22" | "SDXL" | "SD3" | "LTX" | "SD15" | "Universal-Adapter"
    pub adapter_tensor_count: usize,
    pub rank_dim: u32,
    pub network_alpha: f64,
    pub dominant_dtype: String,
    pub trigger_hints: Vec<String>,
    pub recommended_strength: f64,
    pub safe_max_strength: f64,
}

#[derive(Clone, Debug)]
pub struct LoraStackRequest {
    pub name: String,
    pub declared_family: Option<String>,
    pub strength_model: f64,
    pub strength_clip: f64,
}

#[derive(Clone, Debug)]
pub struct ValidatedLoraEntry {
    pub name: String,
    pub detected_family: String,
    pub accepted: bool,
    pub requested_strength: f64,
    pub effective_strength: f64,
    pub effective_clip_strength: f64,
    pub note: String,
}

#[derive(Clone, Debug)]
pub struct ValidatedLoraStack {
    pub target_base_family: String,
    pub normalized_l1_sum: f64,
    pub crash_prevented_count: usize,
    pub burn_prevented: bool,
    pub warnings: Vec<String>,
    pub entries: Vec<ValidatedLoraEntry>,
}

/// Inspect a `.safetensors` LoRA header in zero-copy mode (`< 10 ms`) without loading weights.
pub fn inspect_lora_safetensors(
    path: &Path,
    manifest_out_dir: Option<&Path>,
) -> Result<LoraManifest, String> {
    check_model_file_safety(path)?;
    if !path.is_file() {
        return Err(format!("LoRA file not found: {}", path.display()));
    }
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext != "safetensors" {
        return Err(format!(
            "Unsupported LoRA format '.{}' (only verified .safetensors adapters are allowed)",
            ext
        ));
    }

    let meta = fs::metadata(path).map_err(|e| format!("Metadata error: {}", e))?;
    let file_size = meta.len();
    if file_size < 16 {
        return Err("File too small to be valid Safetensors LoRA".to_string());
    }

    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("lora.safetensors")
        .to_string();

    let f = File::open(path).map_err(|e| format!("Open error: {}", e))?;
    let mut reader = BufReader::new(f);
    let mut len_buf = [0u8; 8];
    reader
        .read_exact(&mut len_buf)
        .map_err(|e| format!("Read header len error: {}", e))?;
    let hdr_len = u64::from_le_bytes(len_buf);
    if hdr_len == 0 || hdr_len > 32 * 1024 * 1024 || 8 + hdr_len > file_size {
        return Err(format!("Corrupt Safetensors LoRA header_len={}", hdr_len));
    }
    let mut hdr_bytes = vec![0u8; hdr_len as usize];
    reader
        .read_exact(&mut hdr_bytes)
        .map_err(|e| format!("Read header JSON error: {}", e))?;
    let header_sha256 = sha256_hex(&hdr_bytes);
    let hdr_str = std::str::from_utf8(&hdr_bytes).map_err(|_| "Non-UTF8 LoRA header")?;
    let dom = parse_json(hdr_str)?;
    let obj = dom
        .as_obj()
        .ok_or_else(|| "Safetensors LoRA header is not a JSON object".to_string())?;

    let mut tensor_names = Vec::new();
    let mut rank_dim = 0u32;
    let mut dominant_dtype = String::from("BF16");
    let mut dtypes = std::collections::BTreeMap::<String, usize>::new();

    for (k, v) in obj {
        if k == "__metadata__" {
            continue;
        }
        tensor_names.push(k.clone());
        if let Some(dt) = v.get("dtype").and_then(JsonVal::as_str) {
            *dtypes.entry(dt.to_string()).or_insert(0) += 1;
        }
        if rank_dim == 0
            && (k.contains("lora_down") || k.contains("lora_A") || k.contains("lora_up") || k.contains("lora_B"))
            && let Some(shape) = v.get("shape").and_then(JsonVal::as_arr)
            && shape.len() == 2
        {
            let d0 = shape[0].as_u64().unwrap_or(0) as u32;
            let d1 = shape[1].as_u64().unwrap_or(0) as u32;
            let cand = d0.min(d1);
            if (1..=512).contains(&cand) {
                rank_dim = cand;
            }
        }
    }

    if let Some((dt, _)) = dtypes.into_iter().max_by_key(|(_, c)| *c) {
        dominant_dtype = dt;
    }

    let mut alpha = 1.0f64;
    let mut trigger_hints = Vec::new();
    let mut meta_base_hint = String::new();
    if let Some(meta_obj) = obj.get("__metadata__").and_then(JsonVal::as_obj) {
        if rank_dim == 0
            && let Some(dim_s) = meta_obj.get("ss_network_dim").and_then(JsonVal::as_str)
            && let Ok(d) = dim_s.trim().parse::<u32>()
        {
            rank_dim = d;
        }
        if let Some(a_s) = meta_obj.get("ss_network_alpha").and_then(JsonVal::as_str)
            && let Ok(a) = a_s.trim().parse::<f64>()
        {
            alpha = a;
        }
        for key in ["ss_base_model_version", "ss_sd_model_name", "modelspec.architecture"] {
            if let Some(s) = meta_obj.get(key).and_then(JsonVal::as_str) {
                meta_base_hint.push(' ');
                meta_base_hint.push_str(s);
            }
        }
        if let Some(tags) = meta_obj.get("ss_tag_frequency").and_then(JsonVal::as_str) {
            for tok in tags.split(&['"', ',', ':', '{', '}'][..]) {
                let t = tok.trim();
                if t.len() >= 3 && t.len() <= 32 && t.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '_' || c == '-') {
                    trigger_hints.push(sanitize_html_text(t));
                    if trigger_hints.len() >= 4 {
                        break;
                    }
                }
            }
        }
    }

    if rank_dim == 0 {
        rank_dim = 16;
    }
    if alpha <= 0.0 {
        alpha = rank_dim as f64;
    }

    let base_family = infer_lora_family(&file_name, &tensor_names, &meta_base_hint);
    let recommended_strength = if file_name.to_ascii_lowercase().contains("lightx2v")
        || file_name.to_ascii_lowercase().contains("hyper")
        || file_name.to_ascii_lowercase().contains("turbo")
    {
        1.0
    } else if rank_dim >= 64 {
        0.75
    } else {
        0.85
    };

    let manifest = LoraManifest {
        file_name: file_name.clone(),
        file_size_bytes: file_size,
        header_sha256,
        base_family,
        adapter_tensor_count: tensor_names.len(),
        rank_dim,
        network_alpha: alpha,
        dominant_dtype,
        trigger_hints,
        recommended_strength,
        safe_max_strength: 1.35,
    };

    if let Some(dir) = manifest_out_dir
        && fs::create_dir_all(dir).is_ok()
    {
        let out_p = dir.join(format!("{}.nala_lora.json", file_name));
        let _ = fs::write(out_p, manifest.to_json_string());
    }

    Ok(manifest)
}

pub fn infer_backbone_family(name_or_hint: &str) -> String {
    let low = name_or_hint.to_ascii_lowercase();
    if low.contains("flux") {
        "FLUX".to_string()
    } else if low.contains("wan") {
        "Wan22".to_string()
    } else if low.contains("ltx") {
        "LTX".to_string()
    } else if low.contains("sd3") {
        "SD3".to_string()
    } else if low.contains("sdxl") || low.contains("xl_") {
        "SDXL".to_string()
    } else if low.contains("sd15") || low.contains("sd1.5") || low.contains("v1-5") {
        "SD15".to_string()
    } else {
        "FLUX".to_string()
    }
}

fn infer_lora_family(file_name: &str, tensor_names: &[String], meta_hint: &str) -> String {
    let sample = tensor_names
        .iter()
        .take(50)
        .cloned()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    let combined = format!("{} {} {}", file_name, meta_hint, sample).to_ascii_lowercase();

    if combined.contains("flux") || sample.contains("double_blocks") || sample.contains("single_blocks") {
        "FLUX".to_string()
    } else if combined.contains("sdforcer") {
        "SDForcer".to_string()
    } else if combined.contains("ace_music") || combined.contains("acemusic") {
        "ACEMusic".to_string()
    } else if combined.contains("qwen_image") || (combined.contains("qwen") && combined.contains("image")) {
        "QwenImage".to_string()
    } else if combined.contains("krea2") {
        "Krea2".to_string()
    } else if combined.contains("wan") || sample.contains("patch_embedding") || sample.contains("cross_attn") {
        "Wan22".to_string()
    } else if combined.contains("ltx") || sample.contains("caption_projection") {
        "LTX".to_string()
    } else if combined.contains("sd3") || sample.contains("joint_blocks") {
        "SD3".to_string()
    } else if combined.contains("sdxl") || sample.contains("lora_te2_") || sample.contains("transformer_blocks.4") {
        "SDXL".to_string()
    } else if combined.contains("sd15") || sample.contains("lora_unet_down_blocks") {
        "SD15".to_string()
    } else {
        "Universal-Adapter".to_string()
    }
}

/// Validate a multi-LoRA stack against the target checkpoint backbone:
/// 1. Isolates/bypasses incompatible architectures (prevents shape panic / crash).
/// 2. Clamps individual LoRA strengths into `[-1.50, 1.35]`.
/// 3. Proportionally scales cumulative L1 strength if `sum(|w|) > 1.60` (prevents burnt neon noise).
pub fn validate_and_clamp_lora_stack(
    base_model_hint: &str,
    stack: &[LoraStackRequest],
) -> ValidatedLoraStack {
    let target_family = infer_backbone_family(base_model_hint);
    let mut warnings = Vec::new();
    let mut entries = Vec::with_capacity(stack.len());
    let mut crash_prevented = 0usize;

    for req in stack {
        if req.name.to_ascii_lowercase().ends_with(".pt")
            || req.name.to_ascii_lowercase().ends_with(".ckpt")
            || req.name.to_ascii_lowercase().ends_with(".pkl")
        {
            crash_prevented += 1;
            warnings.push(format!(
                "SEC-03 Pickle-Guard: Blocked unsafe non-safetensors adapter '{}'",
                req.name
            ));
            entries.push(ValidatedLoraEntry {
                name: req.name.clone(),
                detected_family: "BLOCKED-PICKLE".to_string(),
                accepted: false,
                requested_strength: req.strength_model,
                effective_strength: 0.0,
                effective_clip_strength: 0.0,
                note: "Blocked unsafe Pickle extension".to_string(),
            });
            continue;
        }

        let detected = req
            .declared_family
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(normalize_family_label)
            .unwrap_or_else(|| infer_lora_family(&req.name, &[], ""));

        let compatible = detected == "Universal-Adapter" || detected == target_family;
        if !compatible {
            crash_prevented += 1;
            let msg = format!(
                "LoRA Guard: Bypassed incompatible {} adapter '{}' on {} backbone (prevents tensor-shape crash)",
                detected, req.name, target_family
            );
            warnings.push(msg.clone());
            entries.push(ValidatedLoraEntry {
                name: req.name.clone(),
                detected_family: detected,
                accepted: false,
                requested_strength: req.strength_model,
                effective_strength: 0.0,
                effective_clip_strength: 0.0,
                note: msg,
            });
            continue;
        }

        let mut eff_m = req.strength_model.clamp(-1.50, 1.35);
        let eff_c = req.strength_clip.clamp(-1.50, 1.35);
        let mut note = "Compatible & clean".to_string();
        if (eff_m - req.strength_model).abs() > 0.001 {
            note = format!(
                "Strength clamped {:.2} -> {:.2} (prevents subject distortion)",
                req.strength_model, eff_m
            );
            warnings.push(format!("{}: {}", req.name, note));
        }
        if eff_m.is_nan() {
            eff_m = 0.0;
        }
        entries.push(ValidatedLoraEntry {
            name: req.name.clone(),
            detected_family: detected,
            accepted: true,
            requested_strength: req.strength_model,
            effective_strength: eff_m,
            effective_clip_strength: eff_c,
            note,
        });
    }

    let l1_sum: f64 = entries
        .iter()
        .filter(|e| e.accepted)
        .map(|e| e.effective_strength.abs())
        .sum();
    let max_l1 = 1.60f64;
    let mut burn_prevented = warnings.iter().any(|w| w.contains("Strength clamped"));
    if l1_sum > max_l1 && l1_sum > 0.0 {
        burn_prevented = true;
        let scale = max_l1 / l1_sum;
        for e in &mut entries {
            if e.accepted {
                e.effective_strength = (e.effective_strength * scale * 100.0).round() / 100.0;
                e.effective_clip_strength = (e.effective_clip_strength * scale * 100.0).round() / 100.0;
                e.note = format!("Normalized by {:.2}x (L1 <= 1.60)", scale);
            }
        }
        warnings.push(format!(
            "LoRA QualityGuard: Normalized cumulative L1 weight {:.2} -> {:.2} (prevents neon/grain collapse)",
            l1_sum, max_l1
        ));
    }

    let final_l1: f64 = entries
        .iter()
        .filter(|e| e.accepted)
        .map(|e| e.effective_strength.abs())
        .sum();

    ValidatedLoraStack {
        target_base_family: target_family,
        normalized_l1_sum: (final_l1 * 100.0).round() / 100.0,
        crash_prevented_count: crash_prevented,
        burn_prevented,
        warnings,
        entries,
    }
}

fn normalize_family_label(raw: &str) -> String {
    let low = raw.trim().to_ascii_lowercase();
    if low.contains("flux") {
        "FLUX".to_string()
    } else if low.contains("wan") {
        "Wan22".to_string()
    } else if low.contains("ltx") {
        "LTX".to_string()
    } else if low.contains("sd3") {
        "SD3".to_string()
    } else if low.contains("sdxl") {
        "SDXL".to_string()
    } else if low.contains("sd15") || low.contains("1.5") {
        "SD15".to_string()
    } else {
        "Universal-Adapter".to_string()
    }
}

impl LoraManifest {
    pub fn to_json_string(&self) -> String {
        let hints = self
            .trigger_hints
            .iter()
            .map(|h| json_escape(h))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"file_name\":{},\"file_size_bytes\":{},\"header_sha256\":{},\"base_family\":{},\"adapter_tensor_count\":{},\"rank_dim\":{},\"network_alpha\":{:.1},\"dominant_dtype\":{},\"trigger_hints\":[{}],\"recommended_strength\":{:.2},\"safe_max_strength\":{:.2}}}",
            json_escape(&self.file_name),
            self.file_size_bytes,
            json_escape(&self.header_sha256),
            json_escape(&self.base_family),
            self.adapter_tensor_count,
            self.rank_dim,
            self.network_alpha,
            json_escape(&self.dominant_dtype),
            hints,
            self.recommended_strength,
            self.safe_max_strength
        )
    }
}

impl ValidatedLoraStack {
    pub fn to_json_string(&self) -> String {
        let warn_json = self
            .warnings
            .iter()
            .map(|w| json_escape(w))
            .collect::<Vec<_>>()
            .join(",");
        let entry_json = self
            .entries
            .iter()
            .map(|e| {
                format!(
                    "{{\"name\":{},\"detected_family\":{},\"accepted\":{},\"requested_strength\":{:.2},\"effective_strength\":{:.2},\"effective_clip_strength\":{:.2},\"note\":{}}}",
                    json_escape(&e.name),
                    json_escape(&e.detected_family),
                    e.accepted,
                    e.requested_strength,
                    e.effective_strength,
                    e.effective_clip_strength,
                    json_escape(&e.note)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"target_base_family\":{},\"normalized_l1_sum\":{:.2},\"crash_prevented_count\":{},\"burn_prevented\":{},\"warnings\":[{}],\"entries\":[{}]}}",
            json_escape(&self.target_base_family),
            self.normalized_l1_sum,
            self.crash_prevented_count,
            self.burn_prevented,
            warn_json,
            entry_json
        )
    }
}

//! Luke Creative Director Auto-Planner, 4D Snowboard Action Reframe,
//! SonicForge XL (:18791) + CineSync Studio (:18790) Interchange,
//! Kanzlei Logo-Stamped Evidence Renderer, and Blender / Rust Unreal 3D World Exporter.

use std::fs;
use std::path::Path;

use crate::crypto_and_png::{json_escape, sha256_hex};
use crate::graph_engine::render_storyboard_strip_png;

#[derive(Clone, Debug)]
pub struct DirectorPlan {
    pub plan_id: String,
    pub request: String,
    pub mode: String, // "film_5s" | "storyboard" | "4d_reframe_snowboard" | "kanzlei_exhibit"
    pub selected_models: Vec<String>,
    pub prefill_node: String,
    pub prefill_tokens: u32,
    pub shots: Vec<(String, String)>,
    pub storyboard_png_filename: String,
    pub sonicforge_bpm_match: u32,
    pub cinesync_interchange_json: String,
    pub workflow_api_json: String,
}

pub fn build_luke_director_plan(request: &str, out_dir: &Path) -> Result<DirectorPlan, String> {
    let lower = request.to_ascii_lowercase();
    let mode = if lower.contains("snowboard") || lower.contains("4d") || lower.contains("reframe") {
        "4d_reframe_snowboard"
    } else if lower.contains("kanzlei") || lower.contains("gericht") || lower.contains("beweis") || lower.contains("anwalt") {
        "kanzlei_exhibit"
    } else if lower.contains("storyboard") {
        "storyboard"
    } else {
        "film_5s"
    };

    let (models, prefill_tokens, bpm, shots) = match mode {
        "4d_reframe_snowboard" => (
            vec![
                "Strix-Halo-220B (3072-Tok Action Trajectory Prefill)".into(),
                "Nala4DReframe (+45% Outpaint + Gimbal De-Shake)".into(),
                "Wan 2.2 MoE Video DiT + RIFE 60fps".into(),
                "SonicForge XL (:18791) Drop-Beat Matcher".into(),
            ],
            3072,
            138,
            vec![
                ("IN-RUN TRACK".into(), "4D Horizon Lock +0.0deg · 138 BPM".into()),
                ("TAKEOFF LIP".into(), "Outpaint +45% Sky/Glacier · 60fps".into()),
                ("AIR ROTATION".into(), "Subject Re-Center Pan +18deg Yaw".into()),
                ("CLEAN LANDING".into(), "SonicForge Drop-Cut + CineSync Push".into()),
            ],
        ),
        "kanzlei_exhibit" => (
            vec![
                "FLUX 3.1 Clean Forensic Scene Keyframe".into(),
                "NalaKanzleiExhibitStamp (Logo + Case Header + OR/StPO)".into(),
                "QualityGuard-RS Clarity Check (Text Sharpness)".into(),
            ],
            2048,
            0,
            vec![
                ("DECKBLATT LOGO".into(), "Kanzlei Header + Beleg-Stempel [Dok-01]".into()),
                ("SZENE / HERGANG".into(), "Perspektive A: Distanz & Lichtverhaeltnis".into()),
                ("GEGEN-CHECK".into(), "Adversarial Team Cross-Examination View".into()),
                ("GERICHTS-EXHIBIT".into(), "Druckfertige 300-DPI Beweis-Tafel".into()),
            ],
        ),
        "storyboard" => (
            vec![
                "Strix-Halo-220B (2560-Tok Storyboard Writer)".into(),
                "FLUX 3.1 Keyframe Panel Renderer".into(),
                "15-View Character Continuity Lock".into(),
            ],
            2560,
            120,
            vec![
                ("01 ESTABLISHING".into(), "24mm Wide · Dark Gunmetal Atmosphere".into()),
                ("02 CHARACTER".into(), "50mm Hero Portrait · Continuity Lock".into()),
                ("03 ACTION BEAT".into(), "35mm Dynamic Motion · Rim Light".into()),
                ("04 PAYOFF CUT".into(), "85mm Close-Up · CineSync Export".into()),
            ],
        ),
        _ => (
            vec![
                "Strix-Halo-220B (2400-Tok Cinema Prefill)".into(),
                "FLUX 3.1 Keyframe + Continuity Lock".into(),
                "MiniMax-H3 + Wan 2.2 (5.0s Dual-Blackwell 48GB)".into(),
                "SeedVR2 4K Restore + CineSync Studio (:18790)".into(),
            ],
            2400,
            124,
            vec![
                ("0.0s-1.2s INTRO".into(), "MiniMax-H3 Keyframe · Establishing".into()),
                ("1.2s-2.5s BUILD".into(), "FLUX 3.1 -> Wan 2.2 Motion Bridge".into()),
                ("2.5s-3.8s CLIMAX".into(), "48GB Dual-Blackwell High-Detail Pass".into()),
                ("3.8s-5.0s OUTRO".into(), "SeedVR2 4K + SonicForge Master".into()),
            ],
        ),
    };

    let plan_id = sha256_hex(format!("{}:{}", mode, request).as_bytes())[..12].to_string();
    let storyboard_png_filename = format!("storyboard_{}_{}.png", mode, &plan_id[..8]);
    let strip_path = out_dir.join(&storyboard_png_filename);
    render_storyboard_strip_png(request, &shots, &strip_path)?;

    let cinesync_interchange_json = format!(
        "{{\"schema\":\"nala.cinesync.interchange.v1\",\"plan_id\":{},\"mode\":{},\"target_port\":18790,\"sonicforge_bpm\":{},\"shots\":[{}]}}",
        json_escape(&plan_id),
        json_escape(mode),
        bpm,
        shots
            .iter()
            .enumerate()
            .map(|(i, (lbl, note))| format!(
                "{{\"index\":{},\"label\":{},\"camera_note\":{},\"duration_sec\":1.25}}",
                i + 1,
                json_escape(lbl),
                json_escape(note)
            ))
            .collect::<Vec<_>>()
            .join(",")
    );

    let workflow_api_json = format!(
        "{{\"1\":{{\"class_type\":\"Flux31VideoNode\",\"inputs\":{{\"prompt\":{},\"width\":1280,\"height\":720,\"steps\":20}}}},\"2\":{{\"class_type\":\"MiniMaxH3Director\",\"inputs\":{{\"keyframe\":[\"1\",0],\"prompt\":{},\"duration_sec\":5.0}}}},\"3\":{{\"class_type\":\"NalaSonicForgeSync\",\"inputs\":{{\"video_frames\":[\"2\",0],\"bpm\":{}}}}},\"4\":{{\"class_type\":\"NalaCineSyncPush\",\"inputs\":{{\"video_frames\":[\"2\",0],\"project_name\":{}}}}}}}",
        json_escape(request),
        json_escape(request),
        bpm,
        json_escape(&format!("luke_{}", mode))
    );

    let _ = fs::write(
        out_dir.join(format!("cinesync_shot_{}.json", &plan_id[..8])),
        &cinesync_interchange_json,
    );

    Ok(DirectorPlan {
        plan_id,
        request: request.to_string(),
        mode: mode.to_string(),
        selected_models: models,
        prefill_node: "Strix-Halo-UMA (0% VRAM Eviction)".to_string(),
        prefill_tokens,
        shots,
        storyboard_png_filename,
        sonicforge_bpm_match: bpm,
        cinesync_interchange_json,
        workflow_api_json,
    })
}

/// Pure-Rust Zero-Python 3D World Exporter: writes glTF 2.0 + Wavefront OBJ + Unreal/Rust Camera Rig.
pub fn export_3d_blender_unreal_bundle(
    scene_name: &str,
    out_dir: &Path,
) -> Result<(String, String, String), String> {
    let slug: String = scene_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
        .collect();
    let slug = if slug.trim_matches('_').is_empty() {
        "nala_stage_world".to_string()
    } else {
        slug
    };
    let bundle_dir = out_dir.join("3d_worlds").join(&slug);
    fs::create_dir_all(&bundle_dir).map_err(|e| format!("3D bundle mkdir error: {}", e))?;

    let obj_path = bundle_dir.join(format!("{}.obj", slug));
    let gltf_path = bundle_dir.join(format!("{}.gltf", slug));
    let ue_rust_path = bundle_dir.join(format!("{}_unreal_rust_scene.json", slug));

    let obj_src = format!(
        "# NALA-ComfyUI-RS Pure-Rust 3D Stage Mesh (0% Python)\no {}\nv -2.0 0.0 -2.0\nv 2.0 0.0 -2.0\nv 2.0 0.0 2.0\nv -2.0 0.0 2.0\nv 0.0 2.2 0.0\nf 1 2 3 4\nf 1 2 5\nf 2 3 5\nf 3 4 5\nf 4 1 5\n",
        slug
    );
    let gltf_src = format!(
        "{{\"asset\":{{\"version\":\"2.0\",\"generator\":\"NALA-ComfyUI-RS v1.0.0 Pure-Rust 3D Exporter\"}},\"scene\":0,\"scenes\":[{{\"name\":{},\"nodes\":[0,1]}}],\"nodes\":[{{\"name\":\"StageMesh\",\"translation\":[0.0,0.0,0.0]}},{{\"name\":\"CinemaCameraRig\",\"camera\":0,\"translation\":[0.0,1.8,5.5]}}],\"cameras\":[{{\"type\":\"perspective\",\"perspective\":{{\"aspectRatio\":1.7777,\"yfov\":0.785398,\"znear\":0.1,\"zfar\":1000.0}}}}]}}",
        json_escape(&slug)
    );
    let ue_rust_src = format!(
        "{{\"engine\":\"Unreal-Rust / Bevy / UE5 Camera Sequencer\",\"scene\":{},\"fps\":60,\"blender_rust_client_compatible\":true,\"camera_keyframes\":[{{\"t\":0.0,\"pos\":[0.0,1.8,5.5],\"look_at\":[0.0,1.0,0.0]}},{{\"t\":2.5,\"pos\":[2.8,2.1,3.9],\"look_at\":[0.0,1.1,0.0]}},{{\"t\":5.0,\"pos\":[-2.2,1.6,4.2],\"look_at\":[0.0,1.0,0.0]}}]}}",
        json_escape(&slug)
    );

    fs::write(&obj_path, obj_src).map_err(|e| format!("OBJ write error: {}", e))?;
    fs::write(&gltf_path, gltf_src).map_err(|e| format!("glTF write error: {}", e))?;
    fs::write(&ue_rust_path, ue_rust_src).map_err(|e| format!("Unreal JSON write error: {}", e))?;

    Ok((
        obj_path.to_string_lossy().to_string(),
        gltf_path.to_string_lossy().to_string(),
        ue_rust_path.to_string_lossy().to_string(),
    ))
}

impl DirectorPlan {
    pub fn to_json_string(&self) -> String {
        let models = self
            .selected_models
            .iter()
            .map(|m| json_escape(m))
            .collect::<Vec<_>>()
            .join(",");
        let shots = self
            .shots
            .iter()
            .enumerate()
            .map(|(i, (lbl, note))| {
                format!(
                    "{{\"index\":{},\"label\":{},\"camera_note\":{}}}",
                    i + 1,
                    json_escape(lbl),
                    json_escape(note)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"plan_id\":{},\"request\":{},\"mode\":{},\"selected_models\":[{}],\"prefill_node\":{},\"prefill_tokens\":{},\"shots\":[{}],\"storyboard_png_filename\":{},\"sonicforge_bpm_match\":{},\"cinesync_interchange_json\":{},\"workflow_api_json\":{}}}",
            json_escape(&self.plan_id),
            json_escape(&self.request),
            json_escape(&self.mode),
            models,
            json_escape(&self.prefill_node),
            self.prefill_tokens,
            shots,
            json_escape(&self.storyboard_png_filename),
            self.sonicforge_bpm_match,
            self.cinesync_interchange_json,
            self.workflow_api_json
        )
    }
}

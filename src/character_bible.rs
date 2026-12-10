//! 15-View Master Character & Paperclip Team Stylesheet Generator.
//!
//! Architecture:
//!   - Left Zone: Bold Stylized Title + 3 Full-Body Turnaround Views (Front, Side-Left, Back)
//!     + Character Description Box + 6-Swatch Hex `FARBPALETTE`
//!   - Center Column: Name, Role/Archetype, Strengths/Skills, Wardrobe Style, Continuity-Lock (Seed + LoRA)
//!   - Right Top (`KOPF- / WINKEL-REFERENZEN`): 2x3 = 6 Head/Angle Views
//!   - Right Bottom (`DETAIL-ANSICHTEN`): 2x3 = 6 Close-Up Material/Prop/Accessory Views
//!
//! Includes presets for Paperclip OS Managers & Sub-Teams (Luke Creative Agency, Career Job-Coach,
//! Kanzlei Evil vs. Defense + Court, Jeff DevOps) and Cinema/Music-Video Personas.

use std::fs;
use std::path::Path;

use crate::crypto_and_png::{Canvas2D, Rgba, json_escape};

#[derive(Clone, Debug)]
pub struct CharacterBibleSpec {
    pub id: String,
    pub name: String,
    pub role_type: String,
    pub team_cluster: String,
    pub style: String,
    pub description: String,
    pub skills: Vec<String>,
    pub traits: Vec<String>,
    pub palette: [String; 6],
    pub seed: u64,
    pub lora_tag: String,
    pub prop_primary: String,
    pub prop_secondary: String,
    pub headgear: String,
}

pub fn builtin_presets() -> Vec<CharacterBibleSpec> {
    vec![
        CharacterBibleSpec {
            id: "nala_ceo".to_string(),
            name: "NALA · CHEFIN DER CHEFS".to_string(),
            role_type: "Sovereign AI Orchestrator & Cyber-Cat".to_string(),
            team_cluster: "Paperclip OS Executive Core".to_string(),
            style: "Gunmetal Sovereign, NALA-Cyan Bioluminescence".to_string(),
            description: "Zentrale NALA-Intelligenz mit absolutem Gedächtnisschutz und 5-Zonen Chinese-Wall Isolation.".to_string(),
            skills: vec![
                "Triple-Council Orchestrierung".to_string(),
                "3D-bRaiN + RAG Evidence-Lock".to_string(),
                "2-Klick Sicherheits-Gate".to_string(),
                "Dream / REA / RSI Evolution".to_string(),
            ],
            traits: vec![
                "Schwarzes Panther/Katzen-Emblem".to_string(),
                "Bernstein-Augen + Cyan-Datenstrom".to_string(),
                "Kein Cloud-Abfluss (Zone 0 Lock)".to_string(),
            ],
            palette: [
                "#0B0E12".into(),
                "#161C24".into(),
                "#26303D".into(),
                "#2EE6D6".into(),
                "#F59E0B".into(),
                "#F3F6FA".into(),
            ],
            seed: 420666,
            lora_tag: "nala_cybercat_v3_lora.safetensors".to_string(),
            prop_primary: "Hologramm Node-Graph".to_string(),
            prop_secondary: "sHeriFF Schild-Siegel".to_string(),
            headgear: "Cyber-Katzen-Ohren & Visor".to_string(),
        },
        CharacterBibleSpec {
            id: "luke_director".to_string(),
            name: "LUKE · CREATIVE DIRECTOR".to_string(),
            role_type: "Design-Agentur & 4D Film-Regisseur".to_string(),
            team_cluster: "Design Company Sub-Team (Storyboard · Styling · 4D Video · Brand)".to_string(),
            style: "Swiss Atelier, Monochrom Anthrazit & Studio-Amber".to_string(),
            description: "Leitet das Design-Unternehmen in der Team-Lounge. Baut aus einem Satz komplette 5s-Filme, Storyboards und 15-View Stylesheets.".to_string(),
            skills: vec![
                "FLUX 3.1 + Wan 2.2 + MiniMax-H3".to_string(),
                "4D Virtual Camera Reframe".to_string(),
                "15-View Continuity Stylesheets".to_string(),
                "SonicForge Beat-Sync Schnitt".to_string(),
            ],
            traits: vec![
                "Matte Titanium Brille".to_string(),
                "Speed-Editor Drehregler".to_string(),
                "Anti-AI-Slop Qualitäts-Veto".to_string(),
            ],
            palette: [
                "#111317".into(),
                "#232830".into(),
                "#4B5563".into(),
                "#F59E0B".into(),
                "#38BDF8".into(),
                "#F9FAFB".into(),
            ],
            seed: 880310,
            lora_tag: "luke_atelier_director_v1.safetensors".to_string(),
            prop_primary: "Cinema Viewfinder 35mm".to_string(),
            prop_secondary: "DaVinci Speed-Editor".to_string(),
            headgear: "Studio-Cap & Titanium Frame".to_string(),
        },
        CharacterBibleSpec {
            id: "career_talent_team".to_string(),
            name: "CAREER · JOB-COACH & DOSSIER TEAM".to_string(),
            role_type: "Job-Manager, Mail-Triage & Dokument-Design".to_string(),
            team_cluster: "Career Sub-Team (Job-Coach · Mail-Scout · CV-Designer · ATS-Mirror)".to_string(),
            style: "Swiss Editorial Crisp, Executive Navy & Emerald".to_string(),
            description: "Koordiniert Jobsuche, E-Mail-Zusammenstellung, Bewerbungsunterlagen und massgeschneiderte Grafiken via ComfyUI-RS.".to_string(),
            skills: vec![
                "Job-Markt & ATS-Score Analyse".to_string(),
                "Read-Only Mail & Dossier Bundling".to_string(),
                "Executive CV & Portfolio Design".to_string(),
                "Interview-Simulation & Coaching".to_string(),
            ],
            traits: vec![
                "Klares 2-Spalten Dossier-Layout".to_string(),
                "Kein PII-Leak über Zonen hinweg".to_string(),
                "Sofort druckfertige PDF/PNG".to_string(),
            ],
            palette: [
                "#0F172A".into(),
                "#1E293B".into(),
                "#334155".into(),
                "#10B981".into(),
                "#60A5FA".into(),
                "#F8FAFC".into(),
            ],
            seed: 710220,
            lora_tag: "career_exec_editorial_v2.safetensors".to_string(),
            prop_primary: "Executive Dossier Mappe".to_string(),
            prop_secondary: "Swiss QR & Typo-Raster".to_string(),
            headgear: "Business Precision Cut".to_string(),
        },
        CharacterBibleSpec {
            id: "kanzlei_moot_court".to_string(),
            name: "KANZLEI · MOOT-COURT & BEWEIS-TEAM".to_string(),
            role_type: "Adversarial Gegen-Team vs. 100% Defense Team + Gericht".to_string(),
            team_cluster: "Kanzlei Sub-Team (Gegenseite Aggressiv · 100% Defense Team · Richter · Exhibit-Grafik)".to_string(),
            style: "CH-Treuhand & Forensik-Kanzlei (Schiefer, Gold-Siegel, Kaminrot)".to_string(),
            description: "Stresstestet jeden Schriftsatz gegen ein kompromissloses Gegen-Team und rendert logo-gestempelte Szenen- & Beweisgrafiken fürs Gericht.".to_string(),
            skills: vec![
                "OR / ZGB / StPO / revDSG 10k Gesetze".to_string(),
                "Adversarial Cross-Examination".to_string(),
                "Logo-gestempelte Beweisblätter".to_string(),
                "Rekonstruierte Unfall-/Tat-Szenen".to_string(),
            ],
            traits: vec![
                "Strikte Mandats-Trennung".to_string(),
                "Eidechsen-Hartnäckigkeit im Cross".to_string(),
                "Beleg-Pflicht [Dok-ID, S. X]".to_string(),
            ],
            palette: [
                "#18181B".into(),
                "#27272A".into(),
                "#7F1D1D".into(),
                "#D97706".into(),
                "#22C55E".into(),
                "#FAFAFA".into(),
            ],
            seed: 958001,
            lora_tag: "kanzlei_forensic_exhibit_v1.safetensors".to_string(),
            prop_primary: "Gerichtsakte + Siegel".to_string(),
            prop_secondary: "3D-Tatort / Szenen-Skizze".to_string(),
            headgear: "Forensik-Robe & Waage".to_string(),
        },
        CharacterBibleSpec {
            id: "snowboard_laax_rider".to_string(),
            name: "LAAX · 4D SNOWBOARD RIDER".to_string(),
            role_type: "4D Action-Athlete & Cinema Reframe Subject".to_string(),
            team_cluster: "NALA CineSync & 4D Insta360 Pipeline".to_string(),
            style: "Alpine Glacier Teal, High-Vis Amber & Carbon".to_string(),
            description: "Referenz-Athlet für 4D-Outpainting und Kamera-Nachzentrierung bei schrägen Handy-Sprüngen inkl. SonicForge Beat-Cut.".to_string(),
            skills: vec![
                "4D Virtual Camera Pan +45%".to_string(),
                "Gimbal De-Shake & Horizon Lock".to_string(),
                "RIFE 60fps Slow-Mo Jump".to_string(),
                "BPM Drop-Cut Synchronisation".to_string(),
            ],
            traits: vec![
                "Carbon-Helm mit Amber-Goggle".to_string(),
                "Teal/Graphite Freeride Shell".to_string(),
                "Neon-Edge Snowboard Deck".to_string(),
            ],
            palette: [
                "#0C1520".into(),
                "#1B2B3C".into(),
                "#0EA5E9".into(),
                "#F59E0B".into(),
                "#2EE6D6".into(),
                "#F1F5F9".into(),
            ],
            seed: 360440,
            lora_tag: "alpine_rider_4d_reframe.safetensors".to_string(),
            prop_primary: "Carbon Freeride Board".to_string(),
            prop_secondary: "Insta360 Stick Rig".to_string(),
            headgear: "Iridium Ski-Goggle & Helm".to_string(),
        },
    ]
}

pub fn find_or_build_spec(id_or_name: &str, custom_role: Option<&str>) -> CharacterBibleSpec {
    let presets = builtin_presets();
    if let Some(found) = presets.iter().find(|p| p.id.eq_ignore_ascii_case(id_or_name) || p.name.eq_ignore_ascii_case(id_or_name)) {
        return found.clone();
    }
    let clean_name = if id_or_name.trim().is_empty() {
        "CUSTOM STUDIO PERSONA"
    } else {
        id_or_name.trim()
    };
    CharacterBibleSpec {
        id: clean_name.to_ascii_lowercase().replace(' ', "_"),
        name: clean_name.to_ascii_uppercase(),
        role_type: custom_role.unwrap_or("Custom Character / NALA Persona").to_string(),
        team_cluster: "NALA-ComfyUI-RS Custom Bible".to_string(),
        style: "Dark Gunmetal Studio · High-Contrast Reference".to_string(),
        description: "Deterministischer 15-View Character Continuity-Lock für Bild-, Video- und 3D-Szenen.".to_string(),
        skills: vec![
            "15-Ansichten Konsistenz".to_string(),
            "FLUX 3.1 + Wan 2.2 Ready".to_string(),
            "6-Farb Hex-Palette".to_string(),
        ],
        traits: vec![
            "Exakte Seiten- & Rückenansicht".to_string(),
            "6 Detail-Zooms für Texturen".to_string(),
        ],
        palette: [
            "#111214".into(),
            "#2A2D34".into(),
            "#4A5568".into(),
            "#2EE6D6".into(),
            "#F59E0B".into(),
            "#F7FAFC".into(),
        ],
        seed: 551900,
        lora_tag: format!("{}_lock.safetensors", clean_name.to_ascii_lowercase().replace(' ', "_")),
        prop_primary: "Signature Tool / Emblem".to_string(),
        prop_secondary: "Material-Referenz".to_string(),
        headgear: "Signature Silhouette".to_string(),
    }
}

/// Render a full 1600x1040 15-Panel Master Character Reference Sheet PNG (matching SMIORGAN/NICK layout).
pub fn render_15view_stylesheet_png(spec: &CharacterBibleSpec, out_path: Option<&Path>) -> Vec<u8> {
    let w = 1600u32;
    let h = 1040u32;
    let paper = Rgba::rgb(245, 246, 248);
    let ink = Rgba::rgb(22, 26, 32);
    let muted = Rgba::rgb(96, 106, 120);
    let border = Rgba::rgb(203, 210, 220);
    let header_bg = Rgba::rgb(20, 24, 30);

    let accent_main = Rgba::from_hex(&spec.palette[3]);
    let accent_alt = Rgba::from_hex(&spec.palette[4]);
    let coat_dark = Rgba::from_hex(&spec.palette[1]);
    let coat_mid = Rgba::from_hex(&spec.palette[2]);

    let mut c = Canvas2D::new(w, h, paper);

    // Subtle technical studio grid lines
    for gx in (0..w as i32).step_by(80) {
        c.draw_line(gx, 0, gx, h as i32, 1, Rgba::rgb(236, 239, 243));
    }
    for gy in (0..h as i32).step_by(80) {
        c.draw_line(0, gy, w as i32, gy, 1, Rgba::rgb(236, 239, 243));
    }

    // Top Left Hero Banner (Title)
    c.fill_rect(28, 24, 540, 120, header_bg);
    c.stroke_rect(28, 24, 540, 120, 2, accent_main);
    c.draw_text(48, 44, &truncate_ascii(&spec.name, 22), 3, accent_main);
    c.draw_text(48, 86, &truncate_ascii(&spec.role_type, 36), 2, Rgba::rgb(230, 235, 242));
    c.draw_text(48, 118, &format!("15-VIEW CONTINUITY BIBLE · SEED {}", spec.seed), 1, accent_alt);

    // 3 Full-Body Turnarounds (Left Zone)
    let body_labels = ["1. FRONTANSICHT", "2. SEITENANSICHT (LINKS)", "3. RUECKANSICHT"];
    for (idx, lbl) in body_labels.iter().enumerate() {
        let bx = 28 + (idx as i32) * 184;
        let by = 164;
        let bw = 172;
        let bh = 660;
        c.fill_rect(bx, by, bw, bh, Rgba::rgb(252, 253, 255));
        c.stroke_rect(bx, by, bw, bh, 2, border);
        c.fill_rect(bx, by, bw, 30, header_bg);
        c.draw_text(bx + 10, by + 10, lbl, 1, Rgba::rgb(245, 247, 250));
        draw_stylized_figure(&mut c, bx + bw / 2, by + 350, idx, coat_dark, coat_mid, accent_main, accent_alt);
        c.draw_text(bx + 12, by + bh - 24, &format!("VIEW {}/3 · FULL", idx + 1), 1, muted);
    }

    // Bottom Left: Character Description + 6-Hex Palette
    c.fill_rect(28, 842, 310, 170, Rgba::rgb(255, 255, 255));
    c.stroke_rect(28, 842, 310, 170, 2, ink);
    c.draw_text(42, 856, "CHARAKTERBESCHREIBUNG:", 1, ink);
    for (li, chunk) in wrap_lines(&spec.description, 38).iter().take(6).enumerate() {
        c.draw_text(42, 880 + (li as i32) * 18, chunk, 1, muted);
    }

    c.fill_rect(352, 842, 570, 170, Rgba::rgb(255, 255, 255));
    c.stroke_rect(352, 842, 570, 170, 2, border);
    c.draw_text(368, 856, "FARBPALETTE (SSOT HEX TOKENS):", 2, ink);
    for (pi, hex) in spec.palette.iter().enumerate() {
        let sx = 372 + (pi as i32) * 90;
        let sy = 892;
        c.fill_rect(sx, sy, 74, 74, Rgba::from_hex(hex));
        c.stroke_rect(sx, sy, 74, 74, 2, ink);
        c.draw_text(sx + 6, sy + 84, hex, 1, ink);
    }

    // Center Column: Metadata, Skills, Style, Traits
    let cx = 594;
    let cw = 330;
    c.fill_rect(cx, 24, cw, 798, Rgba::rgb(255, 255, 255));
    c.stroke_rect(cx, 24, cw, 798, 2, border);
    c.draw_text(cx + 18, 42, "CHARAKTERNAME:", 1, muted);
    c.draw_text(cx + 18, 62, &truncate_ascii(&spec.name, 22), 2, ink);
    c.draw_text(cx + 18, 100, "TEAM / CLUSTER:", 1, muted);
    for (i, line) in wrap_lines(&spec.team_cluster, 38).iter().take(2).enumerate() {
        c.draw_text(cx + 18, 120 + (i as i32) * 16, line, 1, ink);
    }
    c.draw_text(cx + 18, 168, "SKILLS & MODULE:", 2, ink);
    for (i, sk) in spec.skills.iter().take(6).enumerate() {
        c.fill_circle(cx + 24, 206 + (i as i32) * 28, 4, accent_main);
        c.draw_text(cx + 36, 202 + (i as i32) * 28, &truncate_ascii(sk, 34), 1, ink);
    }
    c.draw_text(cx + 18, 390, "STIL & LOOK:", 2, ink);
    for (i, line) in wrap_lines(&spec.style, 38).iter().take(2).enumerate() {
        c.draw_text(cx + 18, 420 + (i as i32) * 18, line, 1, muted);
    }
    c.draw_text(cx + 18, 476, "BESONDERHEITEN:", 2, ink);
    for (i, tr) in spec.traits.iter().take(5).enumerate() {
        c.fill_circle(cx + 24, 514 + (i as i32) * 28, 4, accent_alt);
        c.draw_text(cx + 36, 510 + (i as i32) * 28, &truncate_ascii(tr, 34), 1, ink);
    }
    c.fill_rect(cx + 16, 680, cw - 32, 120, header_bg);
    c.stroke_rect(cx + 16, 680, cw - 32, 120, 2, accent_main);
    c.draw_text(cx + 28, 698, "CONTINUITY LOCK:", 1, accent_main);
    c.draw_text(cx + 28, 722, &format!("LORA: {}", truncate_ascii(&spec.lora_tag, 26)), 1, Rgba::rgb(235, 240, 245));
    c.draw_text(cx + 28, 746, &format!("PROP 1: {}", truncate_ascii(&spec.prop_primary, 24)), 1, accent_alt);
    c.draw_text(cx + 28, 770, &format!("PROP 2: {}", truncate_ascii(&spec.prop_secondary, 24)), 1, Rgba::rgb(200, 210, 220));

    // Right Zone Top: 6 Head / Angle References (2x3)
    let rx = 948;
    c.fill_rect(rx, 24, 624, 34, header_bg);
    c.draw_text(rx + 16, 34, "KOPF- / WINKEL-REFERENZEN (6 ANSICHTEN)", 2, Rgba::rgb(245, 247, 250));
    let head_labels = [
        "1. FRONTANSICHT",
        "2. LEICHTE DRAUFSICHT",
        "3. RUECKANSICHT",
        "4. LINKES PROFIL",
        "5. NAHE SEITENANSICHT",
        "6. 3/4 ANSICHT",
    ];
    for (idx, lbl) in head_labels.iter().enumerate() {
        let col = (idx % 3) as i32;
        let row = (idx / 3) as i32;
        let px = rx + col * 212;
        let py = 72 + row * 214;
        c.fill_rect(px, py, 200, 200, Rgba::rgb(255, 255, 255));
        c.stroke_rect(px, py, 200, 200, 2, border);
        draw_head_bust(&mut c, px + 100, py + 92, idx, coat_dark, accent_main, accent_alt);
        c.fill_rect(px, py + 170, 200, 30, Rgba::rgb(240, 243, 247));
        c.draw_text(px + 8, py + 180, lbl, 1, ink);
    }

    // Right Zone Bottom: 6 Detail Views (2x3)
    c.fill_rect(rx, 514, 624, 34, header_bg);
    c.draw_text(rx + 16, 524, "DETAIL-ANSICHTEN (6 CLOSE-UPS & MATERIALIEN)", 2, Rgba::rgb(245, 247, 250));
    let detail_labels = [
        format!("1. {}", truncate_ascii(&spec.headgear, 20)),
        "2. GESICHT & BLICK".to_string(),
        "3. EMBLEM / LOGO".to_string(),
        format!("4. {}", truncate_ascii(&spec.prop_primary, 20)),
        format!("5. {}", truncate_ascii(&spec.prop_secondary, 20)),
        "6. TEXTUR & SCHUH".to_string(),
    ];
    for (idx, lbl) in detail_labels.iter().enumerate() {
        let col = (idx % 3) as i32;
        let row = (idx / 3) as i32;
        let px = rx + col * 212;
        let py = 562 + row * 226;
        c.fill_rect(px, py, 200, 212, Rgba::rgb(255, 255, 255));
        c.stroke_rect(px, py, 200, 212, 2, border);
        draw_detail_swatch(&mut c, px + 100, py + 94, idx, coat_dark, coat_mid, accent_main, accent_alt);
        c.fill_rect(px, py + 182, 200, 30, Rgba::rgb(240, 243, 247));
        c.draw_text(px + 8, py + 192, lbl, 1, ink);
    }

    let png = c.to_png();
    if let Some(p) = out_path {
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(p, &png);
    }
    png
}

fn draw_stylized_figure(
    c: &mut Canvas2D,
    cx: i32,
    cy: i32,
    angle: usize,
    dark: Rgba,
    mid: Rgba,
    acc: Rgba,
    alt: Rgba,
) {
    c.fill_radial_glow(cx, cy - 30, 120, Rgba::rgba(acc.r, acc.g, acc.b, 35));
    // Floor shadow
    c.fill_rect(cx - 48, cy + 205, 96, 12, Rgba::rgba(20, 24, 30, 40));
    // Legs
    let w_torso = if angle == 1 { 42 } else { 68 };
    c.fill_rect(cx - w_torso / 2 + 4, cy + 50, 20, 145, dark);
    if angle != 1 {
        c.fill_rect(cx + w_torso / 2 - 24, cy + 50, 20, 145, dark);
    }
    // Torso / Jacket
    c.fill_rect(cx - w_torso / 2, cy - 95, w_torso, 150, mid);
    c.stroke_rect(cx - w_torso / 2, cy - 95, w_torso, 150, 2, acc);
    // Emblem stripe
    c.fill_rect(cx - 12, cy - 55, 24, 18, alt);
    // Head + headgear
    c.fill_circle(cx, cy - 135, 28, dark);
    c.fill_circle(cx, cy - 140, 22, Rgba::rgb(215, 195, 178));
    if angle == 2 {
        // Back of head
        c.fill_circle(cx, cy - 135, 28, dark);
        c.fill_rect(cx - 16, cy - 140, 32, 6, acc);
    } else if angle == 0 {
        c.fill_rect(cx - 14, cy - 144, 10, 5, acc);
        c.fill_rect(cx + 4, cy - 144, 10, 5, acc);
    } else {
        c.fill_rect(cx - 18, cy - 144, 14, 5, acc);
    }
    // Ears / visor crest
    c.fill_rect(cx - 22, cy - 170, 12, 14, dark);
    c.fill_rect(cx + 10, cy - 170, 12, 14, dark);
}

fn draw_head_bust(
    c: &mut Canvas2D,
    cx: i32,
    cy: i32,
    angle: usize,
    dark: Rgba,
    acc: Rgba,
    alt: Rgba,
) {
    c.fill_radial_glow(cx, cy, 85, Rgba::rgba(acc.r, acc.g, acc.b, 30));
    c.fill_rect(cx - 46, cy + 28, 92, 52, dark);
    let shift_x = match angle {
        3 | 4 => -12,
        5 => 10,
        _ => 0,
    };
    c.fill_circle(cx + shift_x, cy - 10, 38, dark);
    if angle != 2 {
        c.fill_circle(cx + shift_x, cy - 8, 28, Rgba::rgb(215, 195, 178));
        c.fill_rect(cx + shift_x - 16, cy - 14, 12, 6, acc);
        c.fill_rect(cx + shift_x + 4, cy - 14, 12, 6, alt);
    } else {
        c.fill_rect(cx - 22, cy - 16, 44, 8, acc);
    }
}

fn draw_detail_swatch(
    c: &mut Canvas2D,
    cx: i32,
    cy: i32,
    idx: usize,
    dark: Rgba,
    mid: Rgba,
    acc: Rgba,
    alt: Rgba,
) {
    c.fill_rect(cx - 72, cy - 64, 144, 128, Rgba::rgb(232, 236, 242));
    match idx % 6 {
        0 => {
            c.fill_circle(cx, cy, 44, dark);
            c.stroke_rect(cx - 48, cy - 48, 96, 96, 3, acc);
        }
        1 => {
            c.fill_circle(cx - 24, cy, 16, acc);
            c.fill_circle(cx + 24, cy, 16, alt);
        }
        2 => {
            c.fill_rect(cx - 45, cy - 45, 90, 90, dark);
            c.draw_text(cx - 32, cy - 8, "NALA", 2, acc);
        }
        3 => {
            c.draw_line(cx - 48, cy + 32, cx + 48, cy - 32, 8, mid);
            c.fill_circle(cx + 38, cy - 26, 14, alt);
        }
        4 => {
            c.fill_gradient_v(cx - 50, cy - 40, 100, 80, dark, mid);
            c.stroke_rect(cx - 50, cy - 40, 100, 80, 2, acc);
        }
        _ => {
            for gx in (-54..=42).step_by(24) {
                for gy in (-42..=36).step_by(24) {
                    c.fill_rect(cx + gx, cy + gy, 18, 18, if (gx + gy) % 48 == 0 { dark } else { acc });
                }
            }
        }
    }
}

fn truncate_ascii(s: &str, max_chars: usize) -> String {
    let clean: String = s
        .chars()
        .map(|ch| match ch {
            'ä' => 'a',
            'ö' => 'o',
            'ü' => 'u',
            'Ä' => 'A',
            'Ö' => 'O',
            'Ü' => 'U',
            'ß' => 's',
            '·' | '—' | '–' => '-',
            c if c.is_ascii() => c,
            _ => ' ',
        })
        .collect();
    clean.chars().take(max_chars).collect()
}

fn wrap_lines(s: &str, width: usize) -> Vec<String> {
    let clean = truncate_ascii(s, 320);
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in clean.split_whitespace() {
        if cur.len() + word.len() + 1 > width && !cur.is_empty() {
            lines.push(cur);
            cur = String::new();
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(word);
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

impl CharacterBibleSpec {
    pub fn to_json_string(&self) -> String {
        let skills = self.skills.iter().map(|s| json_escape(s)).collect::<Vec<_>>().join(",");
        let traits = self.traits.iter().map(|s| json_escape(s)).collect::<Vec<_>>().join(",");
        let pal = self.palette.iter().map(|s| json_escape(s)).collect::<Vec<_>>().join(",");
        format!(
            "{{\"id\":{},\"name\":{},\"role_type\":{},\"team_cluster\":{},\"style\":{},\"description\":{},\"skills\":[{}],\"traits\":[{}],\"palette\":[{}],\"seed\":{},\"lora_tag\":{},\"prop_primary\":{},\"prop_secondary\":{},\"headgear\":{}}}",
            json_escape(&self.id),
            json_escape(&self.name),
            json_escape(&self.role_type),
            json_escape(&self.team_cluster),
            json_escape(&self.style),
            json_escape(&self.description),
            skills,
            traits,
            pal,
            self.seed,
            json_escape(&self.lora_tag),
            json_escape(&self.prop_primary),
            json_escape(&self.prop_secondary),
            json_escape(&self.headgear)
        )
    }
}

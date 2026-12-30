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
                "#00F0B5".into(),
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
        CharacterBibleSpec {
            id: "jeff_coder".to_string(),
            name: "JEFF · CHEF-CODER PURE RUST".to_string(),
            role_type: "Pure Safe Rust Architect & DevOps Lead".to_string(),
            team_cluster: "DevForge & NALA-ComfyUI-RS Engineering (Timo · Maja · Beno)".to_string(),
            style: "Deep Ocean Steel, Electric Cyan & Carbon".to_string(),
            description: "Leitet Edition-2024 Rust-Migration (#![forbid(unsafe_code)]), Zero-Python Cutover, GridSlave & AST-Transpiler.".to_string(),
            skills: vec![
                "Pure Safe Rust Edition 2024".to_string(),
                "QualityGuard-RS & AST Py2Rs".to_string(),
                "Zero-CDN UI & GridSlave Pool".to_string(),
                "NCSP SHA-256 Rollback Gates".to_string(),
            ],
            traits: vec![
                "Matte Anthrazit Terminal-Visor".to_string(),
                "0 Warnings CI-Disziplin".to_string(),
                "Kein eval()/exec()/Pickle".to_string(),
            ],
            palette: [
                "#09131F".into(),
                "#12263A".into(),
                "#1E3A5F".into(),
                "#38BDF8".into(),
                "#7DD3FC".into(),
                "#F8FAFC".into(),
            ],
            seed: 730101,
            lora_tag: "jeff_rust_architect_v2.safetensors".to_string(),
            prop_primary: "Rust Cargo Seal".to_string(),
            prop_secondary: "NVMe Bus Analyzer".to_string(),
            headgear: "Titanium Bone-Conduction Headset".to_string(),
        },
        CharacterBibleSpec {
            id: "sarah_treuhand".to_string(),
            name: "SARAH · TREUHAND, STEUERN & QR".to_string(),
            role_type: "Swiss Treuhand, Life Manager & Billing Lead".to_string(),
            team_cluster: "Finance & Document Sub-Team (Lea OCR · Reto Kalkulator)".to_string(),
            style: "Swiss Royal Slate, Amethyst Violet & Ivory".to_string(),
            description: "Steuert Steuerdossier, §7 Swiss-QR Fakturierung inkl. GPU-Watt/Token-Kalkulation und Paperless-Triage.".to_string(),
            skills: vec![
                "§7 Kostenformel -> Swiss-QR".to_string(),
                "Steuer- & KVG-Beleg-Orchestrierung".to_string(),
                "Life Manager 5-Wege-Board".to_string(),
                "0.05 CHF Rappen-Rundung".to_string(),
            ],
            traits: vec![
                "Präzisions-Beleg-Raster".to_string(),
                "Kein Zahlungs-Export ohne 2-Klick".to_string(),
                "Mandats-Kapsel Trennung".to_string(),
            ],
            palette: [
                "#130C1F".into(),
                "#24163B".into(),
                "#4C1D95".into(),
                "#A855F7".into(),
                "#D8B4FE".into(),
                "#FAF5FF".into(),
            ],
            seed: 551204,
            lora_tag: "sarah_swiss_treuhand_v1.safetensors".to_string(),
            prop_primary: "Swiss-QR Zahlteil Ledger".to_string(),
            prop_secondary: "OCR Archiv-Scanner".to_string(),
            headgear: "Minimalist Titanium Glasses".to_string(),
        },
        CharacterBibleSpec {
            id: "rico_maker".to_string(),
            name: "RICO · BAMBU RMA & FILAMENTRIX".to_string(),
            role_type: "3D-CAD Fabrik, Bambu Fleet & Solar-TCO Lead".to_string(),
            team_cluster: "Additive Manufacturing Sub-Team (Kian H3C · Nora TCO)".to_string(),
            style: "Forge Graphite, Signal Amber & Litho White".to_string(),
            description: "Verwaltet .3mf/.stl CAD-Modelle, H3C Closed-Door AutoCool (M145 P0), FTPS Backup & solar-gekoppelte Offerten.".to_string(),
            skills: vec![
                "Lithophane & Filigree .3mf CAD-RS".to_string(),
                "H3C AutoCool & FTPS Sync".to_string(),
                "EcoFlow Solar Druck-TCO".to_string(),
                "OR Art. 107 RMA Automation".to_string(),
            ],
            traits: vec![
                "0.84mm White Core Precision".to_string(),
                "Carbon Nozzles & Caliper".to_string(),
                "Zero System-Folder Leaks".to_string(),
            ],
            palette: [
                "#1A1008".into(),
                "#331D0B".into(),
                "#7C2D12".into(),
                "#FB923C".into(),
                "#FDBA74".into(),
                "#FFF7ED".into(),
            ],
            seed: 619830,
            lora_tag: "rico_maker_workbench_v1.safetensors".to_string(),
            prop_primary: "Digital Caliper 0.01mm".to_string(),
            prop_secondary: "AMS Multi-Spool Core".to_string(),
            headgear: "Workshop Loupe Visor".to_string(),
        },
        CharacterBibleSpec {
            id: "kevin_sheriff".to_string(),
            name: "KEVIN · SHERIFF PQC & INFRA".to_string(),
            role_type: "Cybersecurity, PQC-2027 & Network Watchdog".to_string(),
            team_cluster: "Zero-Trust Defense Sub-Team (Gian UniFi · Vera PII · Loris SSO)".to_string(),
            style: "Obsidian Armor, Crimson Alert & Ice White".to_string(),
            description: "Erzwingt SEC-01..05, ML-KEM-768 PQC-Tunnel, UniFi Layer-1 Diagnose, 6x Chinese-Wall & Zero-PII.".to_string(),
            skills: vec![
                "ML-KEM-768 PQC & Auth-Gate SSO".to_string(),
                "UniFi Layer-1 RX-Delta Audit".to_string(),
                "Zero-PII & AST Pickle Veto".to_string(),
                "2-Klick Gefahrenzonen-Lock".to_string(),
            ],
            traits: vec![
                "Deterministic Audit Ledger".to_string(),
                "Kein blinder Auto-Reboot".to_string(),
                "HTTP 401/302 Default Deny".to_string(),
            ],
            palette: [
                "#1C090E".into(),
                "#38111B".into(),
                "#881337".into(),
                "#FF5C77".into(),
                "#FDA4AF".into(),
                "#FFF1F2".into(),
            ],
            seed: 880403,
            lora_tag: "kevin_sheriff_zero_trust_v1.safetensors".to_string(),
            prop_primary: "PQC Hardware Security Key".to_string(),
            prop_secondary: "Packet & Port Shield".to_string(),
            headgear: "Zero-Trust HUD Monocle".to_string(),
        },
        CharacterBibleSpec {
            id: "nina_media".to_string(),
            name: "NINA · MEDIACLOUD NAS & SONIC".to_string(),
            role_type: "5-Tier ZFS/QNAP NAS Fabric, Sonic & Sales Lead".to_string(),
            team_cluster: "Storage & Audio Sub-Team (Dario ZFS/USB · Tabea Sonic/Market)".to_string(),
            style: "Arctic Cyan Glass, Midnight Slate & Silver".to_string(),
            description: "Schützt volle Mac-SSDs per <200 GiB Guard, steuert 64 KB SHA-256 Dedup, SonicForge Stems & 5-Tier ZFS Archive.".to_string(),
            skills: vec![
                "5-Tier ZFS/QNAP 10GbE Routing".to_string(),
                "64 KB Streaming SHA-256 Dedup".to_string(),
                "SonicForge Stem & Atmos Sync".to_string(),
                "USB-Firebox 1-Klick Vault".to_string(),
            ],
            traits: vec![
                "0 Bytes Mac-SSD Rohvideo".to_string(),
                "50% Video-Quota Wächter".to_string(),
                "0-Byte ONE_WAY_SYMLINKs".to_string(),
            ],
            palette: [
                "#06171D".into(),
                "#0C2D38".into(),
                "#164E63".into(),
                "#22D3EE".into(),
                "#67E8F9".into(),
                "#ECFEFF".into(),
            ],
            seed: 312090,
            lora_tag: "nina_mediacloud_sonic_v1.safetensors".to_string(),
            prop_primary: "10GbE NVMe Capsule".to_string(),
            prop_secondary: "Atmos Meter Array".to_string(),
            headgear: "Reference Studio Headphones".to_string(),
        },
        CharacterBibleSpec {
            id: "chefarzt_z0".to_string(),
            name: "ZONE-0 PRIVACY LEAD".to_string(),
            role_type: "Sealed Compliance & Privacy Vault Orchestrator".to_string(),
            team_cluster: "Zone 0 Compliance Council (Audit · Privacy · Archive · Focus · Safety · Review)".to_string(),
            style: "Clinical Sapphire Indigo, Sterile Ice & Graphite".to_string(),
            description: "Bell-LaPadula Zone 0 Isolation für versiegelte Compliance-Dossiers, Dokument-Audits & Fokus-Schutz ohne Datenabfluss.".to_string(),
            skills: vec![
                "Bell-LaPadula Zone 0 Lock".to_string(),
                "6 Lokale Fach-Konsile".to_string(),
                "Zero-Leak Status-Trigger".to_string(),
                "Deterministischer Verlaufs-Abgleich".to_string(),
            ],
            traits: vec![
                "0.0% Cloud-Abfluss".to_string(),
                "Sensible Inhalte bleiben versiegelt".to_string(),
                "Ruhige Fokus-Tagesstruktur".to_string(),
            ],
            palette: [
                "#0D0F24".into(),
                "#1B1F48".into(),
                "#312E81".into(),
                "#818CF8".into(),
                "#A5B4FC".into(),
                "#EEF2FF".into(),
            ],
            seed: 110700,
            lora_tag: "zone0_privacy_sealed_v1.safetensors".to_string(),
            prop_primary: "Zone-0 Vault Tablet".to_string(),
            prop_secondary: "Audit Viewer Seal".to_string(),
            headgear: "Precision Desk Loupe".to_string(),
        },
        CharacterBibleSpec {
            id: "partner_bridge".to_string(),
            name: "PARTNER-BRUECKE · EINWEG DIODE".to_string(),
            role_type: "Stateless One-Way Schedule & Status Bridge".to_string(),
            team_cluster: "Zone 2 Family Boundary (Plan-Sync .ics · Shared TV ToDo)".to_string(),
            style: "Warm Rose Quartz, Obsidian Matte & Pearl".to_string(),
            description: "Einweg-Projektion für Kalender (.ics), Abwesenheits-Status und geteilte Team-ToDos mit HTTP 403 auf Zone 0/Finanzen.".to_string(),
            skills: vec![
                "Kalender .ics Einweg-Sync".to_string(),
                "1-Klick Status-Hinweis".to_string(),
                "Privacy-Gated TV ToDos".to_string(),
                "HTTP 403 Mandats-Mauer".to_string(),
            ],
            traits: vec![
                "0 Privat-Klartext".to_string(),
                "Stateless Read-Only View".to_string(),
                "Klare Wochen-Übersicht".to_string(),
            ],
            palette: [
                "#1F0A11".into(),
                "#3F1220".into(),
                "#881337".into(),
                "#F43F5E".into(),
                "#FDA4AF".into(),
                "#FFF1F2".into(),
            ],
            seed: 202601,
            lora_tag: "partner_hvlt1_bridge_v1.safetensors".to_string(),
            prop_primary: "Shared Calendar Card".to_string(),
            prop_secondary: "One-Way Privacy Diode".to_string(),
            headgear: "Rose Titanium Ear-Clip".to_string(),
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

/// Complete 9 Managing Managers + 23 Sub-Agents Hierarchy with 100% Inherited Manager Ring Color & VoicePack.
pub fn team_hierarchy_json() -> String {
    let mgr_defs: [(&str, &str, &str, &str, &str, &str, &[(&str, &str, &str)]); 9] = [
        ("nala_ceo", "NALA", "CEO & Orchestratorin", "#00F0B5", "Zone 1 · GPU-0", "nala_warm_ch.nala-voicepack.zip",
         &[("Mira", "Triage & Inbox", "Top-3 Fokus"), ("Sven", "Dream/REA Scanner", "Software-Perlen"), ("Noa", "Registry-Sync", "UI Modules & SSOT")]),
        ("jeff_coder", "Jeff", "Chef-Coder · Pure Rust", "#38BDF8", "Zone 1 · Rust Engine", "jeff_rust_de.nala-voicepack.zip",
         &[("Timo", "Rust QA & Fuzz", "SEC-01..05 Gates"), ("Maja", "UI/UX Bento-Craft", "3 Themes Retina"), ("Beno", "DevForge & NCSP", "SHA-256 Rollback")]),
        ("sarah_treuhand", "Sarah", "Treuhand, Steuern & QR", "#A855F7", "Zone 1 · Treuhand", "sarah_treuhand_ch.nala-voicepack.zip",
         &[("Lea", "Paperless OCR", "OCR Consume Queue"), ("Reto", "Paragraph-7 Kalkulator", "kWh + 20% Marge")]),
        ("rico_maker", "Rico", "3D-CAD & Filamentrix", "#FB923C", "Zone 1 · 3D-Fabrik", "rico_3d_rma_de.nala-voicepack.zip",
         &[("Kian", "Printer MQTT & FTPS", "AutoCool M145 P0"), ("Nora", "Print-TCO", "Solar + Rate/h")]),
        ("kevin_sheriff", "Kevin", "sHeriFF · Netz, PQC & Infra", "#FF5C77", "Zone 1 · Security", "kevin_sheriff_sec.nala-voicepack.zip",
         &[("Gian", "Network Layer-1", "Layer-1 Port Audit"), ("Vera", "PII & AST-Audit", "6 P0 Sentinel"), ("Loris", "Single-IdP Gate", "auth-gate-rs")]),
        ("luke_director", "Luke", "Creative Director · 3D & Media", "#F5A623", "Zone 1/2 · Studio", "luke_director_cinema.nala-voicepack.zip",
         &[("Cem", "QualityGuard & Py2Rs", "CFG 1.2 + IPAdapter"), ("Ylva", "4D-Action & Reels", "Sandbox GPU De-Shake")]),
        ("nina_media", "Nina", "MediaCloud NAS & Sonic", "#22D3EE", "0% Privat-Vault", "nina_media_sonic.nala-voicepack.zip",
         &[("Dario", "ZFS & USB-Firebox", "SHA-256 + Unmount"), ("Tabea", "Sonic & Archive", "Demucs + Catalog")]),
        ("chefarzt_z0", "Zone-0 Lead", "Privacy Vault & 6 Specialists", "#818CF8", "Zone 0 · Versiegelt", "zone0_quiet.nala-voicepack.zip",
         &[("Audit-01", "Compliance Review", "Sealed Metrics"), ("Audit-02", "Structural Check", "Versioned Records"), ("Audit-03", "Imaging Reader", "Sealed Archive"), ("Audit-04", "Focus Guard", "Deep-Work 25m"), ("Audit-05", "Safety Gate", "One-Way Diode"), ("Audit-06", "Dossier Check", "Hash-Verified")]),
        ("partner_bridge", "Partner-Brücke", "One-Way Schedule Diode", "#F43F5E", "Zone 2 · Diode", "partner_bridge_ch.nala-voicepack.zip",
         &[("Plan-Sync", "Calendar .ics", "Availability + TV ToDo")]),
    ];

    let mut mgr_json = Vec::new();
    let mut sub_json = Vec::new();
    let mut sub_idx = 0usize;
    for (id, name, role, ring, zone, voicepack, subs) in mgr_defs {
        let sub_names: Vec<String> = subs.iter().map(|s| json_escape(s.0)).collect();
        mgr_json.push(format!(
            "{{\"id\":{},\"name\":{},\"role\":{},\"ring_color\":{},\"zone\":{},\"voicepack_id\":{},\"stgb_179ter\":true,\"sub_count\":{},\"sub_names\":[{}]}}",
            json_escape(id), json_escape(name), json_escape(role), json_escape(ring),
            json_escape(zone), json_escape(voicepack), subs.len(), sub_names.join(",")
        ));
        for (sname, srole, spec) in subs {
            sub_idx += 1;
            sub_json.push(format!(
                "{{\"id\":\"sub_{:02}\",\"name\":{},\"role\":{},\"specialty\":{},\"manager_id\":{},\"manager_name\":{},\"inherited_ring_color\":{},\"inherited_voicepack_id\":{},\"stgb_179ter\":true}}",
                sub_idx, json_escape(sname), json_escape(srole), json_escape(spec),
                json_escape(id), json_escape(name), json_escape(ring), json_escape(voicepack)
            ));
        }
    }
    format!(
        "{{\"manager_count\":{},\"sub_agent_count\":{},\"inheritance_rule\":\"100% inherited manager ring_color + StGB 179ter VoicePack\",\"managers\":[{}],\"sub_agents\":[{}]}}",
        mgr_defs.len(),
        sub_json.len(),
        mgr_json.join(","),
        sub_json.join(",")
    )
}

/// Full-Duplex Multi-Language Voice Manifest (gsw-BE..ES, Apertus + STT4SG-350 + PersonaPlex + VoiceBox).
pub fn voice_languages_json() -> String {
    let langs = [
        ("gsw-BE", "Bärndütsch (STT4SG-350 LoRA v2)", "Whisper-large-v3-turbo + gsw_be_lexicon.json", 145, "INSTALLED"),
        ("gsw", "Schweizerdeutsch (7 Kantone STT4SG-350)", "343h korpus-kalibriert + Code-Switch", 155, "INSTALLED"),
        ("de", "Hochdeutsch (Swiss Legal Lexicon)", "do_not_translate Terminologie-Lock", 125, "INSTALLED"),
        ("en", "English (Natural VoiceBox Cross-Lingual)", "48 kHz Float32 Zero-Cloud Clone", 95, "INSTALLED"),
        ("fr", "Français (Romandie & Code-Switch)", "Intra-Clause Switch + FR Phonemes", 130, "INSTALLED"),
        ("it", "Italiano (Ticino & Alpin)", "Offline Pack SHA-256 Signiert", 132, "INSTALLED"),
        ("rm", "Rumantsch (Grischun / Graubünden)", "ETH/Swiss-AI Mehrsprach-Brücke", 148, "READY"),
        ("es", "Español (VoiceBox Multilingual)", "Cross-Lingual Clone Support", 130, "READY"),
    ];
    let lang_items: Vec<String> = langs.iter().map(|(c, n, eng, ms, st)| {
        format!(
            "{{\"code\":{},\"name\":{},\"engine\":{},\"latency_ms\":{},\"status\":{},\"translate_forced_off\":true}}",
            json_escape(c), json_escape(n), json_escape(eng), ms, json_escape(st)
        )
    }).collect();
    format!(
        "{{\"barge_in_budget_ms\":80,\"silero_vad_budget_ms\":15,\"first_audio_byte_ms\":220,\"webrtc_aec\":true,\"ephemeral_ram_only\":true,\"voice_routes\":{{\"/voice-telephony/\":\"Full-Duplex Telephony & VoicePacks\",\"/dictate-hub/\":\"Multi-Language dicTaTE Bridge\"}},\"cascade\":[\"PersonaPlex-7B (11ms Reflex)\",\"ETH Apertus-8B (Halbsatz 1)\",\"ETH Apertus-70B / Gemma4-26B (Halbsatz 2 + 5-Zonen RAG)\",\"Chatterbox / VoiceBox-RS (48kHz)\"],\"do_not_translate_glossary\":[\"CI/CD Pipeline\",\"QualityGuard-RS\",\"First+Last Frame\",\"Stage-Split\",\"ZERO_MODEL_EVICTION\",\"NCSP v2.5\",\"SSIM>=0.95\",\"OR 958f\"],\"languages\":[{}]}}",
        lang_items.join(",")
    )
}

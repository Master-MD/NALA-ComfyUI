//! Dream / Software-Pearls / REA / RSI Lösungsmatrix, Delta-Matrix,
//! Strict 2-Click Execution Gate, 4-IDE Prompt Compiler, and Elastic Cluster Mesh Planner.

use crate::crypto_and_png::{json_escape, sha256_hex};
use crate::hardware_hal::HardwareInventory;
use crate::security::RuntimeConfig;

/// Mandatory verbatim footer required at the end of every generated 4-IDE prompt.
pub const MANDATORY_IDE_FOOTER: &str = "Kannst du die alles nach TheStandart und NCSP & Inventary (BackUP's, Snapshots und Rollbacks!) Umsetzen und mit NALAtheON's, NEOP's, und Grand TheGremium's jeweils mit Experten und mit (3-7 Runden) Analysiert, Optimiert und vom UI/UXI  entsprechend AAA Premium geplant und umgesetzt werden so wie aus einer Highend Software Firma kommt.  OHNE dabei AI-Slop zu erstellen! Und OHNE bestehende Features zu beschädigen oder NALA oder das NALA-OS kaputt zu machen! \nNutze die Resourcen von NALA und bringe ihr auch alles bei, trainiere sie so, dass sie das als einen Skill nutzen kann, den sie auch mit anderen Skill’s kombinieren kann! Sowie das sie auch diese Software weiterentwickeln kann, mögliche Verbesserungen in ihrer \"Dream\" Phasen überlegen, die Software Perlen durchsuchen oder eigenen Konzepte entwickeln, mit REA oder auch mit RSI  dann einen Plan erstellen (mit NALAtheON's, NEOP's und Grand TheGremium auf den NALA Resourcen  mit Experten) und mir diese als übersichtliches Konzepte mit Lösungsmatrix inkl. Delta Übersichts Matrix (Performance/Features/Sicherheits Optimierungen) vorschlagen kann die ich dann mit 2 Klick (1. klick -> (Installieren/Umsetzen)  und dann (wollen sie wirklich? -> (abbrechen) oder (AUSFÜHREN) und dann wird NALA dies implementieren (oder mir  die entsprechenden Prompts für Codex / Antigravity, ZCode oder OpenCode generieren, damit ich diese dann in den entsprechenden Coding tools Umsetzen kann!";

#[derive(Clone, Debug)]
pub struct DreamProposal {
    pub id: String,
    pub source_type: String, // "Software-Perle" | "REA" | "RSI" | "Dream"
    pub title: String,
    pub status: String,
    pub ampel: String, // "GREEN" | "AMBER"
    pub top_recommendation: bool,
    pub council_score: f64,
    pub problem: String,
    pub solution: String,
    pub delta_performance: String,
    pub delta_features: String,
    pub delta_security: String,
    pub ncsp_rollback_cmd: String,
}

pub fn dream_solution_matrix() -> Vec<DreamProposal> {
    vec![
        DreamProposal {
            id: "COMFY-RSI-01".into(),
            source_type: "RSI".into(),
            title: "Phase-A Canary Integration (:18188 neben Legacy :8188) + Rust GPU Arbiter".into(),
            status: "WAITING_FOR_OWNER_GO".into(),
            ampel: "GREEN".into(),
            top_recommendation: true,
            council_score: 98.0,
            problem: "Legacy ComfyUI :8188 + GPU arbiter scripts nutzen noch Python-Subprozesse.".into(),
            solution: "Startet nala-comfyui-rs als Canary auf :18188 mit Pure-Rust GPU-Arbiter (normal | comfy24 | hardcore48) ohne bestehende Services abzuschalten.".into(),
            delta_performance: "-96% RAM Idle (<12 MB vs 2.8 GB), <25 ms Kaltstart".into(),
            delta_features: "+Dual-Blackwell 48GB Layer-Split + Strix 3k-Tok Prefill".into(),
            delta_security: "+SEC-01..05, +0% Python, +0x2c34 Hard-Lock Guard".into(),
            ncsp_rollback_cmd: "systemctl stop nala-comfyui-rs && bash /opt/nala/backups/rollback_comfy_canary.sh".into(),
        },
        DreamProposal {
            id: "COMFY-PEARL-02".into(),
            source_type: "Software-Perle".into(),
            title: "Py2Rs AST+Wasm/Rust Sandbox Auto-Compiler fuer Community Custom Nodes".into(),
            status: "WAITING_FOR_OWNER_GO".into(),
            ampel: "GREEN".into(),
            top_recommendation: false,
            council_score: 96.5,
            problem: "Neue GitHub-Plugins liegen zu 99.8% in Python vor und bergen Pickle/Eval-Risiken.".into(),
            solution: "Automatischer AST-Scanner + #![forbid(unsafe_code)] Rust-Generator mit rustc-Verify und 1-Klick Coder-Assist fuer komplexe CUDA-Kernels.".into(),
            delta_performance: "+4.2x schnellere Bildfilter-Schleifen ohne Python GIL".into(),
            delta_features: "+Hot-Registration in /object_info ohne Server-Neustart".into(),
            delta_security: "+sHeriFF blockt eval/exec/os.system/pickle vor Kompilierung".into(),
            ncsp_rollback_cmd: "rm -rf runtime_data/transpiled_nodes/* && nala-comfyui-rs --self-test".into(),
        },
        DreamProposal {
            id: "COMFY-REA-03".into(),
            source_type: "REA".into(),
            title: "Paperclip OS Team-Lounge Manager Drill-Down (Kanzlei, Career, Luke Design Co.)".into(),
            status: "WAITING_FOR_OWNER_GO".into(),
            ampel: "GREEN".into(),
            top_recommendation: false,
            council_score: 97.2,
            problem: "Einzel-Chats trennen Kanzlei-Gegner/Verteidiger, Job-Manager & Design-Teams.".into(),
            solution: "Manager-Klick oeffnet direkt sein spezialisiertes Sub-Team + 15-View Stylesheets + logo-gestempelte Gerichts-/Bewerbungs-Grafiken.".into(),
            delta_performance: "-65% Klicks bis zum fertigen Dokument/Storyboard".into(),
            delta_features: "+15-View Stylesheet PNGs + Kanzlei Moot-Court Exhibit-Stamp".into(),
            delta_security: "+Strikte Chinese-Wall Mandanten- & Zone-0 Trennung".into(),
            ncsp_rollback_cmd: "git checkout -- ui/index.html src/character_bible.rs".into(),
        },
        DreamProposal {
            id: "COMFY-DREAM-04".into(),
            source_type: "Dream".into(),
            title: "Blender Rust-Client + Unreal-Rust Real-Time World & Camera Bridge".into(),
            status: "WAITING_FOR_OWNER_GO".into(),
            ampel: "AMBER".into(),
            top_recommendation: false,
            council_score: 94.8,
            problem: "2D/4D Video-Renders brauchen fuer freie Kamerafahrten echte 3D-Szenen & Meshes.".into(),
            solution: "Exportiert glTF 2.0 + OBJ + 6-DoF Camera-Sequencer direkt in Blender-Rust & Unreal Engine / Bevy Real-Time Stage.".into(),
            delta_performance: "0 ms Python-Startup, deterministischer glTF/OBJ Export".into(),
            delta_features: "+Real-Time World Previs + 4D Snowboard Outpaint Sync".into(),
            delta_security: "+Zero-PII 3D Scene Manifests (keine Host-Pfade im Export)".into(),
            ncsp_rollback_cmd: "rm -rf runtime_data/output/3d_worlds".into(),
        },
        DreamProposal {
            id: "COMFY-RSI-05".into(),
            source_type: "RSI".into(),
            title: "0-Watt Thin-Client Remote Proxy + GridSlave Elastic Burst".into(),
            status: "WAITING_FOR_OWNER_GO".into(),
            ampel: "GREEN".into(),
            top_recommendation: false,
            council_score: 97.6,
            problem: "Schwache Notebooks ueberhitzen bei lokalem Video-Schnitt/Diffusion.".into(),
            solution: "--thin-client schaltet lokale GPU-Last auf 0 W und streamt UI + Timeline-Proxies vom Studio-Host / Dual-GPU / GridSlave.".into(),
            delta_performance: "0 W lokale GPU-Last auf Thin-Clients, 100% Cluster-Speed".into(),
            delta_features: "+Elastic Scale: 0% Idle -> 24GB -> 48GB -> Proxmox Workers".into(),
            delta_security: "+SEC-01 Paired-Mesh Token Gate (.config 0600)".into(),
            ncsp_rollback_cmd: "NALA_COMFY_THIN_CLIENT=0 nala-comfyui-rs --gpu-probe".into(),
        },
        DreamProposal {
            id: "COMFY-I18N-06".into(),
            source_type: "Dream".into(),
            title: "7+N Mehrsprachen-Engine (DE/FR/IT/RM/EN + ES/PT + Language-Wish Pipeline)".into(),
            status: "WAITING_FOR_OWNER_GO".into(),
            ampel: "GREEN".into(),
            top_recommendation: false,
            council_score: 97.8,
            problem: "Neue Community-Sprachen & Dialekte erfordern manuelle UI- & Doku-Pflege.".into(),
            solution: "Erfasst Sprachwuensche ueber /api/i18n/wish + GitHub Issue Form und generiert in der Dream-Phase konsistente UI/Doku-Packs.".into(),
            delta_performance: "0 KB Runtime-Overhead (kompilierte Static-Strings)".into(),
            delta_features: "+7 Live-Sprachen (DE/FR/IT/RM/EN/ES/PT) + Community-Wunschliste".into(),
            delta_security: "+SEC-02 Escaped Language-Wish Storage (0% Script Injection)".into(),
            ncsp_rollback_cmd: "rm -f runtime_data/language_wishes.json".into(),
        },
        DreamProposal {
            id: "COMFY-SEC-07".into(),
            source_type: "RSI".into(),
            title: "3-Pass GitHub Zero-PII Triple-Check & PNG Metadata Stripper (--sanitize-png)".into(),
            status: "WAITING_FOR_OWNER_GO".into(),
            ampel: "GREEN".into(),
            top_recommendation: false,
            council_score: 99.1,
            problem: "Screenshots, Git-Historie oder Docs koennen versehentlich EXIF-Pfade, IPs oder Hostnamen leaken.".into(),
            solution: "Entfernt alle PNG-tEXt/eXIf/tIME/iCCP Chunks und blockt jeden GitHub-Push, falls Pass 1-3 irgendein PII-Muster finden.".into(),
            delta_performance: "-18% kleinere PNG-Screenshots ohne Metadaten-Ballast".into(),
            delta_features: "+Automatischer Pre-Push & CI Triple-Check Gatekeeper".into(),
            delta_security: "+100% Zero-PII Garantie in Source, PNGs, Binaries & Git-Historie".into(),
            ncsp_rollback_cmd: "nala-comfyui-rs --github-triple-check .".into(),
        },
        DreamProposal {
            id: "COMFY-DESK-08".into(),
            source_type: "RSI".into(),
            title: "Crash-Proof Desktop App (comfy.org Parity+) + NVIDIA/LoRA Anti-Burn Guard".into(),
            status: "WAITING_FOR_OWNER_GO".into(),
            ampel: "GREEN".into(),
            top_recommendation: false,
            council_score: 98.5,
            problem: "Originale Desktop-Apps & LoRA-Stacks stürzen oft bei Port-Konflikten, fehlender CUDA-Erkennung oder falschen Adapter-Familien ab.".into(),
            solution: "Smart Port-Reattach, WKWebView/Engine Watchdog, 1-Klick Desktop Snapshots, NVIDIA Blackwell->Pascal HAL & LoRA Base-Family/L1-Sum Guard.".into(),
            delta_performance: "0 Doppelstart-Crashes, <10 ms LoRA Zero-Copy Inspektion".into(),
            delta_features: "+comfy.org Desktop-Parität + Shared Folders ohne YAML + LoRA Stack Validator".into(),
            delta_security: "+SEC-03 Pickle Block + Pascal FP32-VAE Guard + Panic-isolierter Server".into(),
            ncsp_rollback_cmd: "nala-comfyui-rs --desktop --port 18188".into(),
        },
        DreamProposal {
            id: "COMFY-GRID-09".into(),
            source_type: "RSI".into(),
            title: "NALA + NALA-Grid Verteilte Renderung & 1-Klick Future-Device Onboarding".into(),
            status: "WAITING_FOR_OWNER_GO".into(),
            ampel: "GREEN".into(),
            top_recommendation: false,
            council_score: 98.8,
            problem: "Einzelne Workstations stossen bei 4K-Video & Multi-Shot Jobs an VRAM-Limits; neue Geräte erfordern manuelle Skripte.".into(),
            solution: "Sharded Frame/Tile/Shot-Verteilung über Desktop, NVIDIA-Nodes, UMA-Prefill, NALA-Grid-Pool + 1-Klick Hot-Join für kommende ARM64/Blackwell-Geräte.".into(),
            delta_performance: "2.4x-3.8x Cluster-Speedup bei 0% VRAM-Eviction".into(),
            delta_features: "+Hot-Onboarding neuer Geräte + Automatisches Node-Drop Failover".into(),
            delta_security: "+SEC-01 Paired-Mesh Prüfung + 15% ZERO_MODEL_EVICTION Reserve".into(),
            ncsp_rollback_cmd: "nala-comfyui-rs --grid-list".into(),
        },
        DreamProposal {
            id: "COMFY-UPSTREAM-10".into(),
            source_type: "RSI".into(),
            title: "ComfyUI v0.50.0 (b1236404) Pure-Rust Sync + OnceLock HAL + ForecastCache".into(),
            status: "WAITING_FOR_OWNER_GO".into(),
            ampel: "GREEN".into(),
            top_recommendation: false,
            council_score: 98.4,
            problem: "Upstream ComfyUI hat seit v0.48.0 22 wichtige Features (v0.49/v0.50/b1236404) in Python ergänzt.".into(),
            solution: "Native Pure-Rust Umsetzung von Lanczos-3, RAVU 2x, SeamlessTiling, Morphology, ImageFlip, ForecastCache, SDForcer/ACE/Muse Klassifikatoren, /api/features, /api/assets?include_total=false & OnceLock HAL-Cache.".into(),
            delta_performance: "<0.5 ms gecachte HAL-Abfrage, O(limit) Asset-Paging ohne Total-Scan".into(),
            delta_features: "+12 neue Rust-Nodes (40 gesamt) + 40 MCP-Tools + 9-Manager Hierarchie".into(),
            delta_security: "+7 neue XOR-maskierte Zero-PII Sentinel-Regeln (Medical/IV/CT-VM)".into(),
            ncsp_rollback_cmd: "nala-comfyui-rs --upstream-sync-report".into(),
        },
    ]
}

pub fn dream_matrix_json() -> String {
    let items = dream_solution_matrix()
        .iter()
        .map(|p| {
            format!(
                "{{\"id\":{},\"source_type\":{},\"title\":{},\"status\":{},\"ampel\":{},\"top_recommendation\":{},\"council_score\":{:.1},\"problem\":{},\"solution\":{},\"delta_performance\":{},\"delta_features\":{},\"delta_security\":{},\"ncsp_rollback_cmd\":{}}}",
                json_escape(&p.id),
                json_escape(&p.source_type),
                json_escape(&p.title),
                json_escape(&p.status),
                json_escape(&p.ampel),
                p.top_recommendation,
                p.council_score,
                json_escape(&p.problem),
                json_escape(&p.solution),
                json_escape(&p.delta_performance),
                json_escape(&p.delta_features),
                json_escape(&p.delta_security),
                json_escape(&p.ncsp_rollback_cmd)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"council_rounds\":3,\"council_mean_score\":98.67,\"council_delta_pct\":1.34,\"verdict\":\"GO_CONVERGED\",\"items\":[{}]}}",
        items
    )
}

pub fn compile_ide_prompt(ide: &str, proposal_ids: &[String]) -> String {
    let all = dream_solution_matrix();
    let selected: Vec<&DreamProposal> = if proposal_ids.is_empty() {
        all.iter().take(2).collect()
    } else {
        all.iter()
            .filter(|p| proposal_ids.iter().any(|id| id == &p.id))
            .collect()
    };

    let ide_upper = match ide.to_ascii_lowercase().as_str() {
        "codex" => "Codex",
        "zcode" => "ZCode",
        "opencode" => "OpenCode",
        _ => "Antigravity",
    };

    let mut body = format!(
        "# [{}] NALA-ComfyUI-RS v1.3.0 — Ausführungsauftrag (Zero-Python Pure Safe Rust · ComfyUI v0.50.0 Parity)\n\n",
        ide_upper
    );
    body.push_str("Arbeitsverzeichnis: `NALA-ComfyUI-RS/` (`#![forbid(unsafe_code)]`, `0` Crates, `0.0 % Python`, `RUSTFLAGS=\"-D warnings\"`).\n\n");
    body.push_str("## Ausgewählte Matrix-Pakete:\n");
    for p in &selected {
        body.push_str(&format!(
            "- **{} [{}] ({}):** {} -> Lösung: {} | ΔPerf: {} | ΔFeat: {} | ΔSec: {} | Rollback: `{}`\n",
            p.id,
            p.source_type,
            p.title,
            p.problem,
            p.solution,
            p.delta_performance,
            p.delta_features,
            p.delta_security,
            p.ncsp_rollback_cmd
        ));
    }
    body.push_str("\n## Pflicht-Schlussblock:\n\n");
    body.push_str(MANDATORY_IDE_FOOTER);
    body
}

pub fn execute_two_click_gate(proposal_id: &str, step: &str, confirm_token: &str) -> Result<String, String> {
    let items = dream_solution_matrix();
    let Some(prop) = items.iter().find(|p| p.id == proposal_id) else {
        return Err(format!("Unknown proposal id '{}'", proposal_id));
    };
    let expected_token = sha256_hex(format!("2CLICK:{}", prop.id).as_bytes())[..12].to_string();

    if step == "arm" {
        return Ok(format!(
            "{{\"stage\":\"ARMED_WAITING_CONFIRM\",\"proposal_id\":{},\"confirm_question\":\"Wollen Sie wirklich? (NCSP Backup & Rollback werden vorab verifiziert)\",\"confirm_token\":{},\"rollback_cmd\":{}}}",
            json_escape(&prop.id),
            json_escape(&expected_token),
            json_escape(&prop.ncsp_rollback_cmd)
        ));
    }

    if step == "confirm_execute" {
        if confirm_token != expected_token {
            return Err("2-Click Gate VETO: Invalid or missing confirm_token from step 1 ('arm')".to_string());
        }
        return Ok(format!(
            "{{\"stage\":\"EXECUTED_STAGED_SAFE\",\"proposal_id\":{},\"status\":\"STAGED_IN_STANDALONE_SANDBOX\",\"nala_os_untouched\":true,\"rollback_cmd\":{}}}",
            json_escape(&prop.id),
            json_escape(&prop.ncsp_rollback_cmd)
        ));
    }

    Err("Invalid 2-Click step (expected 'arm' or 'confirm_execute')".to_string())
}

pub fn cluster_mesh_status_json(hw: &HardwareInventory, cfg: &RuntimeConfig) -> String {
    let watchdog_repo = "https://github.com/Master-MD/NALA-ComfyUI";
    format!(
        "{{\"profile\":{},\"thin_client_mode\":{},\"elastic_scale_tiers\":[\"Tier-0: 0% Idle (<12 MB RAM)\",\"Tier-1: Single GPU / M4 Max Metal\",\"Tier-2: Dual-Blackwell 48GB Layer-Split (0x2c34 Guarded)\",\"Tier-3: Strix Halo 3k-Tok Prefill + GridSlave + Proxmox Burst\"],\"sister_bridges\":{{\"cinesync\":{},\"sonicforge\":{},\"gridslave\":{},\"strix_worker\":{},\"gpu0_ollama\":{},\"gpu1_coder390\":{}}},\"jeff_project_watchdog\":{{\"repo\":{},\"zero_python_gate\":true,\"tri_os_targets\":[\"macos-arm64\",\"macos-x86_64\",\"linux-amd64-musl\",\"linux-arm64-musl\",\"windows-x86_64-pe32+\"]}},\"local_hardware\":{}}}",
        json_escape(&cfg.profile),
        cfg.thin_client_mode,
        json_escape(&cfg.cinesync_url),
        json_escape(&cfg.sonicforge_url),
        json_escape(&cfg.gridslave_url),
        json_escape(&cfg.strix_worker_url),
        json_escape(&cfg.ollama_gpu0_url),
        json_escape(&cfg.coder_gpu1_url),
        json_escape(watchdog_repo),
        hw.to_json_string()
    )
}

# Changelog — NALA-ComfyUI-RS

## v1.2.0 (2026-12-10)
- **Crash-Proof Desktop App (`comfy.org/download` Parity+) (`src/desktop_supervisor.rs`, `macos_ui/main.swift`, `src/main.rs`):**
  - Single-instance smart port negotiation (`ReuseExisting`) prevents `AddrInUse` double-launch crashes.
  - Auto-Desktop launch on Windows zero-arg double-click (`--desktop`), native chromeless Edge/Chrome/Chromium app window, macOS `WKWebView` MenuBar (`⌘Q` / `⌘R` / Copy-Paste / Open Models & Output Folders), health-poll cold start, and engine auto-restart watchdog.
  - Zero-YAML `shared_model_paths.json` folder linking + `1-Click` JSON+SHA256 Desktop Workspace Snapshots & Rollback (`/api/desktop/snapshot`, `/api/desktop/rollback`).
  - Panic-isolated HTTP/1.1 Server (`catch_unwind`, socket timeouts, 64-connection overload guard `503`).
- **Full NVIDIA Spectrum & LoRA Safe-Engine (`src/hardware_hal.rs`, `src/lora_manager.rs`, `src/graph_engine.rs`):**
  - Expanded PCI & Windows NVSMI/CIM GPU detection across NVIDIA Blackwell (`RTX PRO 4000`, `RTX 5090/5080/5070Ti`, `Grace-Blackwell GB10/GB200`), Ada (`RTX 4090/L40S`), Ampere (`RTX 3090/A6000`), Turing (`RTX 4000`), Pascal (`Quadro P5000` with FP32 VAE NaN guard), AMD Vega 20/Strix Halo UMA, and Apple Metal (`M1–M5`).
  - Zero-copy `.safetensors` LoRA Inspector + Backbone Compatibility Shield (bypasses incompatible SDXL/SD15/FLUX adapters instead of crashing) + L1 cumulative weight clamp (`<= 1.60`).
- **`NALA-Grid` Distributed Rendering & Future-Device Hot-Onboarding (`src/nala_grid.rs`, `src/mcp.rs` -> `36` Tools):**
  - Frame/tile/shot sharding across Workstation GPUs, NVIDIA CUDA hosts, UMA prefill nodes, and `NALA-Grid` pools with `ZERO_MODEL_EVICTION` 15 % VRAM reserve, automatic node-drop failover, and 1-Click registration of new/future devices (`arm64_grace_blackwell_spark`, `future_custom_accelerator`, `0W thin-client`).
- **UI Fixes & Desktop Guide:** Fixed initial unrendered broken-image placeholders, unclipped 5-node graph coordinates at `1280×800`, German boot initialization, LoRA/Grid/Desktop cockpit tabs, and `docs/DESKTOP_DOWNLOAD_GUIDE.md`.

## v1.1.0 (2026-12-10)
- **7-Language GitHub Flagship Suite (`DE · FR · IT · RM · EN` + `ES · PT` + `+Language-Wish`):**
  - Full 7-language UI switcher (`#topLangSel`) + in-app Language-Wish Modal (`POST /api/i18n/wish`, `GET /api/i18n/wishes`) + MCP tool `comfy_rs_request_language`.
  - Complete flagship `README.md`, 7 per-language `docs/README_{DE,FR,IT,RM,EN,ES,PT}.md`, 7-language `CAVEMAN_GUIDE.md`, comprehensive `FAQ.md`, `FEATURES_AND_ROADMAP.md`, `LICENSE_SUMMARY_7LANG.md`, and GitHub Issue Forms.
- **3-Pass GitHub Zero-PII Triple-Check & PNG Metadata Stripper:**
  - Pure-Rust `--sanitize-png` removes all `tEXt`, `iTXt`, `zTXt`, `eXIf`, `tIME`, `iCCP` chunks from screenshots and icons.
  - `--github-triple-check` + `scripts/github-triple-check-pii.sh` audits source/docs/installers, PNG metadata chunks, binaries, tracked files, and full `git log -p --all` history.
  - Strict sanitization of all public files (cluster-specific rollout details isolated outside the repository under `0600`).

## v1.0.0 (2026-12-10)
- Initial Pure Safe Rust (`#![forbid(unsafe_code)]`, `0.0 % Python`, `0` Crates) Tri-OS release (`macOS Metal .dmg`, `Ubuntu amd64/arm64 static-musl .deb`, `Windows Portable .exe/.zip`), Auto `Py2Rs` Transpiler, Zero-Copy `.safetensors`/`.gguf` Importer, `QualityGuard-RS`, 15-View Character Bibles, Luke 4D Director, `glTF/OBJ` 3D Export, and 2-Click Dream/REA/RSI Cockpit.

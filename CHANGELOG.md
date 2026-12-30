# Changelog — NALA-ComfyUI-RS

## v1.3.0 (2026-12-30)
- **Upstream Sync (`Comfy-Org/ComfyUI v0.50.0` + `HEAD b1236404`, `2026-12-29`) (`src/upstream_sync.rs`, `docs/UPSTREAM_SYNC_V0_50_0.md`):**
  - Added 12 new Pure Safe Rust built-in nodes (**`28 -> 40` nodes**): `SeamlessTiling`, `SeamlessTilingVAE`, `ModelSparseAttention` (Spark Attention down to Turing RTX 20/16 series), `ForecastCache` (`PR #18626`), `SDForcerSampler` (`PR #18610`), `ACEMusicV1Flash`, `ACEAudioToYue2`, `ImageUpscaleRAVU`, `ImageScaleToTotalPixels`, `Morphology`, `GetImageSize`, `ImageFlip`.
  - Real Pure-Rust `Canvas2D` kernels (`0` Pillow / `0` Python): separable `resize_lanczos3` (`PR #18696`), edge-directed `upscale_ravu_2x` (`PR #18674`), toroidal `make_seamless_tile` (`v0.49.0`), `flip_hv` (`PR #18708`), and `morphology_dilate_erode` (`PR #18748`).
  - Added `/api/features` (`PR #18343`), `/api/assets?include_total=false` (`PR #18344` O(limit) fast path), `/api/upstream/sync-status`, `/api/hardware/refresh`, and `/api/*` dual-route compatibility (`PR #18465`).
  - Expanded `model_importer.rs` & `lora_manager.rs` classifiers for `SDForcer`, `ACE Music V1 Flash`, `Muse-Glimmer-1.5-30B`, `Kandinsky ImageSR 2.0`, `Direct3D-V3-1.1`, `Polygen Mesh 3.0`, `Qwen Image 2.1`, `Krea2`, `Seedance 2.6 Flash`, and `DFlash M8/M16`.
- **Performance & Security Hardening:**
  - `HardwareInventory::probe_cached()` (`OnceLock`) eliminates repeated `sysctl`/`nvidia-smi` subprocess spawns (`< 0.5 ms` cached GETs) + `attention_priority` routing (`cudnn_sm10x_sm90_priority`, `conv2d_hip_fastpath`, `spark_attention_turing`, `fp32_vae_nan_guard`).
  - Preserved & Zero-PII sanitized 9-Manager + 24-Sub-Agent hierarchy (`/api/character-bible/team-hierarchy`) and multi-language voice manifest (`/api/voice/languages`), plus 7 new XOR-masked rules in `scan_text_for_github_pii()`.
  - Expanded MCP Server to **`40` tools**, unit tests to **`12/12`**, and Dream matrix to **`COMFY-UPSTREAM-10`**.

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

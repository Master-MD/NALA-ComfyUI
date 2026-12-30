# NALA-ComfyUI-RS `v1.3.0` — Upstream Sync Report (`Comfy-Org/ComfyUI v0.50.0` + `HEAD b1236404`)

> **Version-SSOT:** `1.3.0` · **Upstream Source:** `https://github.com/Comfy-Org/ComfyUI` (`v0.50.0` `2026-12-23` -> `HEAD b1236404` `2026-12-29`) · **Python:** `0.0 %` · **External Crates:** `0` · **Safety:** `#![forbid(unsafe_code)]`

---

## 1. Upstream Delta Sync Matrix (`v0.48.0` -> `v0.49.0` -> `v0.50.0` -> `b1236404`)

| Upstream Source / PR | Feature | Pure-Rust `v1.3.0` Mapping | Module |
|---|---|---|---|
| `v0.49.0` | **Seamless Tiling & Seamless Tiling (VAE)** | `Canvas2D::make_seamless_tile()` toroidal cross-fade + `SeamlessTiling` / `SeamlessTilingVAE` nodes | `src/crypto_and_png.rs`, `src/graph_engine.rs` |
| `v0.49.0` | **Spark Attention (RTX 20 / 16 series)** | `ModelSparseAttention` node + `spark_attention_supported` / `spark_attention_turing` HAL routing | `src/hardware_hal.rs`, `src/graph_engine.rs` |
| `v0.49.0` | **ACE Music V1 Flash (`loop_depth <= 20`)** | `ACEMusicV1Flash` node + low-VRAM safe model/LoRA classifier | `src/graph_engine.rs`, `src/model_importer.rs`, `src/lora_manager.rs` |
| `v0.49.0` | **Direct3D-V3-1.1 & `cudaMallocAsync`** | Model classifier + CUDA/HIP memory tier guidance | `src/model_importer.rs`, `src/hardware_hal.rs` |
| `v0.50.0 PR #18626` | **`ForecastCache`** | `ForecastCache` temporal step cache node + `forecast_cache_enabled` QualityGuard telemetry | `src/graph_engine.rs` |
| `v0.50.0 PR #18535` | **`ACEAudioToYue2`** | Node passing ACE Music audio codes to Yue2 conditioning | `src/graph_engine.rs` |
| `v0.50.0 PR #18511` | **Kandinsky ImageSR 2.0** | Classifier + integrated in `ImageUpscaleRAVU` | `src/model_importer.rs`, `src/graph_engine.rs` |
| `v0.50.0 PR #18589` | **Muse-Glimmer-1.5-30B** | Native text encoder / UMA offload architecture classifier | `src/model_importer.rs` |
| `v0.50.0 PR #18078` | **DFlash M8/M16 (Qwen)** | Speculative draft model classifier | `src/model_importer.rs` |
| `v0.50.0 PR #18527 / #17581 / #18594` | **SM90/SM10X cuDNN, HIP mesh & Conv2D fast-path** | `attention_priority` routing (`cudnn_sm10x_sm90_priority`, `conv2d_hip_fastpath`, `apple_metal_sdpa`) | `src/hardware_hal.rs` |
| `v0.50.0 PR #18343` | **`/api/features` Feature Flags** | Live JSON endpoint for Frontend `1.62.4+` / Manager `4.8` parity | `src/upstream_sync.rs`, `src/server.rs` |
| `v0.50.0 PR #18465` | **`/api/*` Dual-Route Compatibility** | Mirrors root routes on `/api/system_stats`, `/api/object_info`, `/api/prompt`, `/api/queue`, `/api/history`, `/api/view` | `src/server.rs` |
| `b1236404 PR #18344` | **`/api/assets?include_total=false`** | Skips full total count scan when `include_total=false` (`"total":null`, `O(limit)`) | `src/upstream_sync.rs`, `src/server.rs` |
| `b1236404 PR #18610` | **SDForcer (`CORE-824`)** | `SDForcerSampler` node + model/LoRA classifier | `src/graph_engine.rs`, `src/model_importer.rs`, `src/lora_manager.rs` |
| `b1236404 PR #18674` | **RAVU 2x Upscaler** | Real Pure-Rust `Canvas2D::upscale_ravu_2x()` edge-directed sharpening | `src/crypto_and_png.rs`, `src/graph_engine.rs` |
| `b1236404 PR #18696` | **Native Lanczos (0 Pillow)** | Real Pure-Rust separable `Canvas2D::resize_lanczos3()` resampling kernel | `src/crypto_and_png.rs`, `src/graph_engine.rs` |
| `b1236404 PR #18629` | **`ImageScaleToTotalPixels` (area default)** | Area-default total pixel budget node | `src/graph_engine.rs` |
| `b1236404 PR #18708` | **`ImageFlip` (image + mask)** | Real Pure-Rust `Canvas2D::flip_hv()` transform | `src/crypto_and_png.rs`, `src/graph_engine.rs` |
| `b1236404 PR #18719` | **`GetImageSize` (image + mask)** | Width/height/batch node | `src/graph_engine.rs` |
| `b1236404 PR #18748` | **`Morphology` (image + mask)** | Real Pure-Rust `Canvas2D::morphology_dilate_erode()` kernel | `src/crypto_and_png.rs`, `src/graph_engine.rs` |
| `b1236404 PR #18660` | **Polygen Mesh 3.0 GLB** | Classifier + deterministic `glTF 2.0 / OBJ` exporter | `src/model_importer.rs`, `src/director_4d_3d.rs` |
| `b1236404 PR #18737 / #18692 / #18643` | **Manager `4.8`, Frontend `1.62.4`, Templates `0.11.145`** | Parity metadata tracked in `/api/features` & `/api/upstream/sync-status` | `src/upstream_sync.rs` |

---

## 2. Speed & Security Improvements Added in `v1.3.0`

- **Cached Hardware HAL (`OnceLock`):** `HardwareInventory::probe_cached()` eliminates repeated `sysctl` / `nvidia-smi` process spawns on hot GET routes (`/system_stats`, `/api/desktop/info`, `/api/grid/devices`), while `/api/hardware/refresh` runs a live probe on demand.
- **Zero-PII Hardening:** Preserved the 9-Manager + 24-Sub-Agent hierarchy (`/api/character-bible/team-hierarchy`) and multi-language voice manifest (`/api/voice/languages`) with 100 % sanitized enterprise labels and **7 new XOR-masked sentinel rules** in `src/security.rs` (zero cleartext literals in `.rodata`).
- **40 Built-in Safe-Rust Nodes & 40 MCP Tools:** Full `--stdio-mcp` and `POST /api/mcp` coverage including `comfy_rs_upstream_sync_status`, `comfy_rs_list_assets`, `comfy_rs_team_hierarchy`, and `comfy_rs_voice_languages`.

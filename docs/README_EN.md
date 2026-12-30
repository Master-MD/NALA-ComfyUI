# 🇬🇧 NALA-ComfyUI-RS v1.3.0 — English (EN)

> **100% Pure Safe Rust (`#![forbid(unsafe_code)]`, Edition 2024, `0` external crates, `0.0% Python`)** — Tri-OS diffusion, 4D video, automatic `Py2Rs` plugin transpilation, zero-copy model inspection, and `glTF/OBJ` 3D export workstation.

## 1. Core Capabilities
- **Drop-In ComfyUI REST API in Pure Rust:** `/system_stats`, `/object_info`, `/prompt`, `/queue`, `/history`, `/view`, `/upload/image`, plus interactive node graph UI with zero external CDNs.
- **Automatic `Py2Rs` Plugin Transpiler:** Audits community Python custom nodes via `sHeriFF` (blocks `eval`/`exec`/`os.system`/`pickle`), generates `#![forbid(unsafe_code)]` Rust crates, verifies compilation with `rustc --edition 2024 -D warnings`, and hot-registers nodes live.
- **Zero-Copy `.safetensors` & `.gguf` Model Importer:** Inspects binary headers in `< 15 ms` without loading gigabytes into RAM, blocks unsafe `.ckpt`/`.pt` pickle files (`SEC-03`), classifies architectures (`FLUX 3.1`, `Wan 2.2`, `LTX-2.5`, `T5`, `CLIP`, `LoRA`, `SDXL`), and emits hardware execution manifests.
- **`QualityGuard-RS` Anti-Garbage Gate:** Clamps over-driven `CFG` on distilled FLUX/Turbo flows and protects reference images, followed by pixel-level Signal-QA.
- **15-View Character Bibles & 4D Storyboards:** Generates `1600×1040` PNG turnarounds (`3× full body + 6× head + 6× detail + 6-hex palette`), 4-panel 4D action storyboards, and `glTF 2.0` / `.obj` / Unreal-Rust 3D bundles.
- **Tri-OS Packages & `0W` Thin-Client Mode:** Native Apple Silicon Metal `.dmg`, Intel macOS `.dmg`, Ubuntu `amd64`/`arm64` static `musl` `.deb` (with `--thin-client`), and Windows 10/11 Portable `.exe`/`.zip`.

## 2. Quickstart & 3-Pass Zero-PII Triple-Check
```bash
cargo test --release
./target/release/nala-comfyui-rs --github-triple-check .
./target/release/nala-comfyui-rs --serve --port 18188
```

- [Complete Feature List & Roadmap](../FEATURES_AND_ROADMAP.md)
- [7-Language Caveman Guide](../CAVEMAN_GUIDE.md) · [FAQ](../FAQ.md) · [Request a Language](../.github/ISSUE_TEMPLATE/language_request.yml)

- [Upstream Sync Report (ComfyUI v0.50.0 / b1236404)](UPSTREAM_SYNC_V0_50_0.md)

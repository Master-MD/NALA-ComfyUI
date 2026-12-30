# NALA-ComfyUI-RS v1.3.0 — Desktop App (`comfy.org/download` Parity+) & `NALA-Grid` Guide

> **Version-SSOT:** `1.3.0` · **Python:** `0.0 %` · **External Crates:** `0` · **Safety:** `#![forbid(unsafe_code)]`

`NALA-ComfyUI-RS v1.3.0` delivers complete workflow and Desktop usability parity with [comfy.org/download](https://comfy.org/download/), rebuilt in **100 % Pure Safe Rust** (`< 12 MB` idle RAM, `< 25 ms` startup) with built-in crash isolation, multi-generation **NVIDIA CUDA**, **Apple Metal**, **LoRA Compatibility Guard**, and **`NALA-Grid` Distributed Rendering** with **1-Click Future-Device Hot-Onboarding**.

---

## 1. Platform Comparison vs. Legacy Desktop Packaging

| Feature | Legacy Electron/Python Desktop | `NALA-ComfyUI-RS v1.3.0` Desktop |
|---|---|---|
| **Runtime & Idle RAM** | Embedded Python + Electron (`1.5–2.8 GB`) | Pure Safe Rust Native Binary (`< 12 MB` idle) |
| **macOS Apple Silicon (M1–M5)** | `.dmg` + Python MPS | Native `WKWebView` + `nala-comfyui-metal` Shader + Engine Auto-Restart Watchdog (`⌘R` / `⌘Q`) |
| **Windows 10/11 + NVIDIA** | `.exe` NSIS + multi-GB CUDA Python wheels | `NALA-ComfyUI-RS.exe` PE32+ (`871 KB`) + Auto-Desktop on double-click + `NVSMI`/`CIM` HAL (Blackwell RTX 5090/PRO 4000, Ada, Ampere, Turing, Pascal) |
| **Linux (Ubuntu/Debian & ARM64)** | `.deb` / AppImage + Python venv | Static `musl` `.deb` (`amd64` & `arm64` Grace-Blackwell/SBC) + `--desktop` + `0W --thin-client` |
| **Double-Launch / Port Conflict** | Crash or zombie background process | **Single-Instance Port Reattach**: detects running engine and reopens UI cleanly |
| **Snapshots & Rollback** | Full venv tarball copy | Instant `1-Click` JSON+SHA256 Workspace Snapshot & Rollback (`/api/desktop/snapshot`) |
| **Shared Model Folders** | Manual `extra_model_paths.yaml` editing | Zero-YAML `/api/desktop/shared-paths` linking (`models/`, `loras/`, `checkpoints/`, `vae/`) |
| **LoRA & Plugin Safety** | Runtime tensor-shape crash / `pickle` risk | Zero-Copy `.safetensors` LoRA Inspector + Backbone Compatibility Shield + L1 Sum Clamp (`<= 1.60`) |
| **Distributed Rendering** | Cloud subscription or manual scripts | Built-in `NALA-Grid` frame/tile/shot sharding + `1-Click` New-Device Onboarding + Automatic Failover |

---

## 2. Official Desktop Packages (`dist/`)

- **macOS Apple Silicon (ARM64):** `NALA-ComfyUI-RS-1.3.0-macOS-AppleSilicon-ARM64.dmg`
- **macOS Intel (x86_64):** `NALA-ComfyUI-RS-1.3.0-macOS-Intel-x86_64.dmg`
- **Windows 10/11 (NVIDIA CUDA Portable):** `NALA-ComfyUI-RS-1.3.0-windows-x86_64-portable.zip` + `NALA-ComfyUI-RS-1.3.0-windows-x86_64.exe`
- **Ubuntu / Debian (`amd64` Static Musl):** `nala-comfyui-rs_1.3.0_amd64.deb`
- **Linux ARM64 (Grace-Blackwell / Jetson / RPi):** `nala-comfyui-rs_1.3.0_arm64.deb`
- **Verification & Provenance:** `SBOM_SLSA_v1.3.0.json` + `SHA256SUMS.txt`

- [Upstream Sync Report (ComfyUI v0.50.0 / b1236404)](UPSTREAM_SYNC_V0_50_0.md)

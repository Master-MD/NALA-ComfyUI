# 🇨🇭 NALA-ComfyUI-RS v1.3.0 — Deutsch (DE) · `ComfyUI v0.50.0` (`b1236404`) Parität

> **100 % Pure Safe Rust (`#![forbid(unsafe_code)]`, Edition 2024, `0` externe Crates, `0.0 % Python`)** — Tri-OS Desktop-App & Studio mit **40 Built-in Rust-Nodes** (`Lanczos-3`, `RAVU 2x`, `SeamlessTiling`, `Morphology`, `ImageFlip`, `ForecastCache`, `SDForcer`, `ACE Music V1 Flash`), **`OnceLock` gecachter GPU-HAL**, **40 MCP-Tools** und **3-Pass Zero-PII Triple-Check**.

## 1. Kernfunktionen im Überblick
- **ComfyUI API Kompatibilität in Rust:** `/system_stats`, `/object_info`, `/prompt`, `/queue`, `/history`, `/view`, `/upload/image` plus interaktiver Graph-Editor ohne externe CDNs.
- **Auto `Py2Rs` Plugin-Transpiler:** Python Custom Nodes werden automatisch mit `sHeriFF` geprüft (`eval`/`exec`/`os.system`/`pickle` blockiert), in `#![forbid(unsafe_code)]` Rust-Crates umgeschrieben, mit `rustc --edition 2024 -D warnings` verifiziert und sofort in `/object_info` registriert.
- **Zero-Copy `.safetensors` & `.gguf` Importer:** Liest ausschliesslich den binären Header (`< 15 ms` selbst bei riesigen Dateien), blockt unsichere `.ckpt`/`.pt` Pickle-Dateien (`SEC-03`), klassifiziert die Architektur (`FLUX 3.1`, `Wan 2.2`, `LTX-2.5`, `T5`, `CLIP`, `LoRA`, `SDXL`) und erstellt den passenden Hardware-Ausführungsplan.
- **`QualityGuard-RS` Anti-Müll-Schutz:** Klemmt `CFG > 2.0` bei FLUX/Turbo-Modellen automatisch herunter (`1.2`), schützt Referenzfotos bei fehlendem IPAdapter/ControlNet und prüft Pixel-Kontrast/Clipping nach dem Render.
- **15-View Charakterblätter:** Erzeugt `1600×1040` PNG-Tafeln (`3× Turnaround + 6× Kopf + 6× Detail + 6-Hex Farbpalette`) für Figuren und Paperclip-Teams.
- **Luke 4D Video, Storyboard & 3D Export:** Baut 4-Shot-Storyboards, 4D-Action-Reframes (`+45 %` Outpaint), SonicForge/CineSync-Interchange und `glTF 2.0` / `.obj` / Unreal-Rust Szenen.
- **Multi-OS & `0 W` Thin-Client:** Läuft nativ auf Apple Silicon Metal (`.dmg`), Intel macOS (`.dmg`), Ubuntu `amd64`/`arm64` (`static musl .deb` inkl. `--thin-client` mit `0 W` lokaler GPU-Last) sowie Windows Portable (`.exe`/`.zip`).

## 2. Schnellstart & 3-Pass Zero-PII Triple-Check
```bash
# 1. Tests, UI-Check & 3-Pass GitHub Zero-PII Triple-Check:
cargo test --release
./target/release/nala-comfyui-rs --github-triple-check .

# 2. Studio lokal starten (7 Sprachen + Sprachwunsch):
./target/release/nala-comfyui-rs --serve --port 18188

# 3. Schwache Notebooks (0 W lokale GPU-Last):
./target/release/nala-comfyui-rs --serve --thin-client --port 18188
```

## 3. Weiterführende Dokumente
- [Vollständige Feature- & Roadmap-Liste](../FEATURES_AND_ROADMAP.md)
- [Caveman Guide (7 Sprachen)](../CAVEMAN_GUIDE.md)
- [Häufige Fragen (FAQ)](../FAQ.md)
- [NALA-OS Integrations-Masterplan](NALA_OS_INTEGRATION_AND_PYTHON_COMFY_REPLACEMENT_MASTERPLAN.md)

- [Upstream Sync Report (ComfyUI v0.50.0 / b1236404)](UPSTREAM_SYNC_V0_50_0.md)

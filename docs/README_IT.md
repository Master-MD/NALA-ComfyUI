# 🇮🇹 NALA-ComfyUI-RS v1.3.0 — Italiano (IT)

> **100 % Pure Safe Rust (`#![forbid(unsafe_code)]`, Edition 2024, `0` crate esterne, `0.0 % Python`)** — Studio Tri-OS per diffusione, video 4D, transpiler automatico `Py2Rs`, importazione modelli zero-copy ed export 3D `glTF/OBJ`.

## 1. Funzionalità principali
- **Compatibilità API ComfyUI in Rust:** `/system_stats`, `/object_info`, `/prompt`, `/queue`, `/history`, `/view`, `/upload/image` con interfaccia nodi interattiva senza CDN esterni.
- **Transpiler automatico `Py2Rs`:** Scansiona i nodi Python con `sHeriFF` (blocca `eval`/`exec`/`os.system`/`pickle`), genera Rust `#![forbid(unsafe_code)]`, verifica con `rustc -D warnings` e registra a caldo.
- **Importatore zero-copy `.safetensors` & `.gguf`:** Legge solo l'header binario (`< 15 ms`), blocca i file `.ckpt`/`.pt` (`SEC-03`) e genera il piano hardware.
- **`QualityGuard-RS`:** Limita automaticamente `CFG` troppo alti su FLUX/Turbo e controlla l'immagine dopo il rendering.
- **Schede Personaggio 15 Viste & Video 4D:** Tavole PNG `1600×1040` (3 viste complete + 6 angolazioni testa + 6 dettagli + 6 colori hex), storyboard 4D ed export 3D `glTF 2.0` / `.obj`.
- **Tri-OS & Modalità Thin-Client `0 W`:** `.dmg` Apple Silicon Metal & Intel, `.deb` Ubuntu `musl` (`--thin-client` per portatili leggeri) e `.exe`/`.zip` Windows Portable.

## 2. Avvio rapido & Triplo Controllo Zero-PII
```bash
cargo test --release
./target/release/nala-comfyui-rs --github-triple-check .
./target/release/nala-comfyui-rs --serve --port 18188
```

- [Elenco completo funzionalità e roadmap](../FEATURES_AND_ROADMAP.md)
- [Guida semplice (7 lingue)](../CAVEMAN_GUIDE.md) · [FAQ](../FAQ.md) · [Richiedi una lingua](../.github/ISSUE_TEMPLATE/language_request.yml)

- [Upstream Sync Report (ComfyUI v0.50.0 / b1236404)](UPSTREAM_SYNC_V0_50_0.md)

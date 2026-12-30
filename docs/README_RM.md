# 🏔️ NALA-ComfyUI-RS v1.3.0 — Rumantsch Grischun (RM)

> **100 % Pure Safe Rust (`#![forbid(unsafe_code)]`, Edition 2024, `0` crates externs, `0.0 % Python`)** — Studio Tri-OS per diffusiun, video 4D, transpiler automatic `Py2Rs`, importader da models zero-copy ed export 3D `glTF/OBJ`.

## 1. Funcziuns principalas
- **Cumpatibilitad API ComfyUI en Rust:** `/system_stats`, `/object_info`, `/prompt`, `/queue`, `/history`, `/view`, `/upload/image` senza naginas dependenzas da Python.
- **Transpiler `Py2Rs`:** Controllescha plugins da Python cun `sHeriFF` (blocchescha `eval`/`exec`/`os.system`/`pickle`), scriva Rust segir, verifitgescha cun `rustc` e registrescha immediat.
- **Importader zero-copy `.safetensors` & `.gguf`:** Legia mo ils headers binars (`< 15 ms`), blochescha datotecas `.ckpt`/`.pt` (`SEC-03`) e planisescha il hardware.
- **`QualityGuard-RS`, Fegls 15 Vistas & 3D:** Evitescha maletgs brischads, producescha fegls da caracter `1600×1040` cun 15 vistas e 6 colurs hex, storyboards 4D ed export `glTF 2.0`.
- **Tri-OS & Thin-Client `0 W`:** `.dmg` macOS Metal & Intel, `.deb` Ubuntu `musl` (`--thin-client` per notebooks) e `.exe`/`.zip` Windows Portable.

## 2. Cumenzar spert & Controlla Tripla Zero-PII
```bash
cargo test --release
./target/release/nala-comfyui-rs --github-triple-check .
./target/release/nala-comfyui-rs --serve --port 18188
```

- [Glista da funcziuns e roadmap](../FEATURES_AND_ROADMAP.md)
- [Guida simpla (7 linguas)](../CAVEMAN_GUIDE.md) · [FAQ](../FAQ.md) · [Giavischar ina lingua](../.github/ISSUE_TEMPLATE/language_request.yml)

- [Upstream Sync Report (ComfyUI v0.50.0 / b1236404)](UPSTREAM_SYNC_V0_50_0.md)

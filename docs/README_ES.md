# 🇪🇸 NALA-ComfyUI-RS v1.3.0 — Español (ES)

> **100 % Pure Safe Rust (`#![forbid(unsafe_code)]`, Edition 2024, `0` crates externos, `0.0 % Python`)** — Estudio Tri-OS de difusión, video 4D, transpilación automática `Py2Rs`, importación zero-copy de modelos y exportación 3D `glTF/OBJ`.

## 1. Capacidades principales
- **API ComfyUI compatible en Rust puro:** `/system_stats`, `/object_info`, `/prompt`, `/queue`, `/history`, `/view`, `/upload/image` y editor visual de grafos sin CDNs externos.
- **Transpilador automático `Py2Rs`:** Analiza plugins Python con `sHeriFF` (bloquea `eval`/`exec`/`os.system`/`pickle`), genera crates Rust `#![forbid(unsafe_code)]`, compila con `rustc -D warnings` y registra los nodos al instante.
- **Importador zero-copy `.safetensors` y `.gguf`:** Lee solo la cabecera binaria (`< 15 ms`), bloquea archivos `.ckpt`/`.pt` (`SEC-03`) y genera planes de ejecución para Apple Metal, NVIDIA CUDA y AMD ROCm/Vulkan.
- **`QualityGuard-RS`, Fichas de 15 Vistas y 3D:** Evita quemados por `CFG` alto, renderiza hojas de personaje `1600×1040` (3 cuerpo + 6 cabeza + 6 detalles + 6 colores hex), storyboards 4D y escenas `glTF 2.0` / `.obj`.
- **Tri-OS y Modo Thin-Client `0 W`:** Paquetes para macOS `.dmg`, Ubuntu `.deb` (`musl` estático) con `--thin-client` (`0 W` para portátiles ligeros) y Windows Portable `.exe`/`.zip`.

## 2. Inicio rápido y Triple Verificación Zero-PII
```bash
cargo test --release
./target/release/nala-comfyui-rs --github-triple-check .
./target/release/nala-comfyui-rs --serve --port 18188
```

- [Lista completa de funciones y hoja de ruta](../FEATURES_AND_ROADMAP.md)
- [Guía simple (7 idiomas)](../CAVEMAN_GUIDE.md) · [FAQ](../FAQ.md) · [Solicitar otro idioma](../.github/ISSUE_TEMPLATE/language_request.yml)

- [Upstream Sync Report (ComfyUI v0.50.0 / b1236404)](UPSTREAM_SYNC_V0_50_0.md)

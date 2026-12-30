# 🇵🇹 NALA-ComfyUI-RS v1.3.0 — Português (PT)

> **100 % Pure Safe Rust (`#![forbid(unsafe_code)]`, Edition 2024, `0` crates externos, `0.0 % Python`)** — Estúdio Tri-OS de difusão, vídeo 4D, transpilação automática `Py2Rs`, importação zero-copy de modelos e exportação 3D `glTF/OBJ`.

## 1. Recursos principais
- **API ComfyUI compatível em Rust puro:** `/system_stats`, `/object_info`, `/prompt`, `/queue`, `/history`, `/view`, `/upload/image` e editor visual de grafos sem CDNs externos.
- **Transpilador automático `Py2Rs`:** Audita plugins Python com `sHeriFF` (bloqueia `eval`/`exec`/`os.system`/`pickle`), gera crates Rust `#![forbid(unsafe_code)]`, verifica com `rustc -D warnings` e registra os nós em tempo real.
- **Importador zero-copy `.safetensors` e `.gguf`:** Lê apenas o cabeçalho binário (`< 15 ms`), bloqueia arquivos `.ckpt`/`.pt` (`SEC-03`) e cria planos de execução para Apple Metal, NVIDIA CUDA e AMD ROCm/Vulkan.
- **`QualityGuard-RS`, Fichas em 15 Vistas e 3D:** Protege contra `CFG` destrutivo, cria folhas de personagem `1600×1040` (3 corpo + 6 cabeça + 6 detalhes + 6 cores hex), storyboards 4D e cenas `glTF 2.0` / `.obj`.
- **Tri-OS e Modo Thin-Client `0 W`:** Pacotes para macOS `.dmg`, Ubuntu `.deb` (`musl` estático) com `--thin-client` (`0 W` para notebooks simples) e Windows Portable `.exe`/`.zip`.

## 2. Início rápido e Tripla Verificação Zero-PII
```bash
cargo test --release
./target/release/nala-comfyui-rs --github-triple-check .
./target/release/nala-comfyui-rs --serve --port 18188
```

- [Lista completa de recursos e roadmap](../FEATURES_AND_ROADMAP.md)
- [Guia simples (7 idiomas)](../CAVEMAN_GUIDE.md) · [FAQ](../FAQ.md) · [Solicitar outro idioma](../.github/ISSUE_TEMPLATE/language_request.yml)

- [Upstream Sync Report (ComfyUI v0.50.0 / b1236404)](UPSTREAM_SYNC_V0_50_0.md)

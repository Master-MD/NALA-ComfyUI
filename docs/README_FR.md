# 🇫🇷 NALA-ComfyUI-RS v1.3.0 — Français (FR)

> **100 % Pure Safe Rust (`#![forbid(unsafe_code)]`, Edition 2024, `0` crate externe, `0.0 % Python`)** — Studio Tri-OS de diffusion, vidéo 4D, transpilation automatique `Py2Rs`, import zéro-copie de modèles et export 3D `glTF/OBJ`.

## 1. Fonctionnalités clés
- **Compatibilité API ComfyUI en Rust :** `/system_stats`, `/object_info`, `/prompt`, `/queue`, `/history`, `/view`, `/upload/image` et éditeur de graphe interactif sans CDN externe.
- **Transpileur automatique `Py2Rs` :** Analyse chaque nœud Python avec `sHeriFF` (bloque `eval`/`exec`/`os.system`/`pickle`), génère une crate Rust `#![forbid(unsafe_code)]`, compile via `rustc -D warnings` et enregistre le nœud à chaud.
- **Importateur zéro-copie `.safetensors` & `.gguf` :** Lit uniquement l'en-tête binaire (`< 15 ms`), bloque les fichiers `.ckpt`/`.pt` (`SEC-03`) et génère le plan matériel (Metal, CUDA, ROCm).
- **`QualityGuard-RS` :** Corrige automatiquement le `CFG` excessif sur FLUX/Turbo et vérifie la qualité pixel après rendu.
- **Planches Personnages 15 Vues & Vidéo 4D :** Rendus PNG `1600×1040` (3 vues corps + 6 angles tête + 6 détails + palette 6 hex), storyboards 4D et export `glTF 2.0` / `.obj`.
- **Tri-OS & Mode Thin-Client `0 W` :** `.dmg` Apple Silicon Metal & Intel, `.deb` Linux `musl` (`--thin-client` `0 W` pour portables légers) et `.exe`/`.zip` Windows Portable.

## 2. Démarrage rapide & Triple Contrôle Zero-PII
```bash
cargo test --release
./target/release/nala-comfyui-rs --github-triple-check .
./target/release/nala-comfyui-rs --serve --port 18188
```

- [Liste complète des fonctionnalités et feuille de route](../FEATURES_AND_ROADMAP.md)
- [Guide simple (7 langues)](../CAVEMAN_GUIDE.md) · [FAQ](../FAQ.md) · [Demander une langue](../.github/ISSUE_TEMPLATE/language_request.yml)

- [Upstream Sync Report (ComfyUI v0.50.0 / b1236404)](UPSTREAM_SYNC_V0_50_0.md)

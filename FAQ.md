# ❓ Frequently Asked Questions (`FAQ`) — `NALA-ComfyUI-RS v1.3.0`

### 1. Does `NALA-ComfyUI-RS` require Python, `pip`, or Conda?
**No — `0.0 % Python` and `0` external Cargo crates.** Every core engine, REST server, PNG rasterizer, Lanczos-3 / RAVU / Seamless / Morphology kernel, `Py2Rs` AST transpiler, Safetensors/GGUF inspector, 3D exporter, and 40-tool MCP server is written in 100 % Pure Safe Rust (`#![forbid(unsafe_code)]`).

### 2. What happens when I download a Python ComfyUI custom node plugin?
Run `--transpile-plugin <path>` or paste it into **Tab `02 · Py2Rs & Models`**:
1. **`sHeriFF` Static Security Audit** blocks dangerous sinks (`eval(`, `exec(`, `os.system(`, `shell=True`, `pickle.loads(`).
2. The parser extracts `INPUT_TYPES`, `RETURN_TYPES`, `FUNCTION`, `CATEGORY`, and `NODE_CLASS_MAPPINGS` (V1 & V3).
3. It lowers common tensor/image/3D operations into a standalone `#![forbid(unsafe_code)]` Rust crate, runs `rustc --edition 2024 -D warnings` to verify compilation, and registers the node live into `/object_info`.

### 3. Why does `QualityGuard-RS` clamp `CFG` and `denoise` automatically?
High `CFG` (`7.0+`) on distilled models (`FLUX`, `Lightning`, `Turbo`, `LTX`) or unguarded `denoise` (`0.95+`) on reference images causes burnt neon artifacts and destroys subject identity. `QualityGuard-RS` clamps destructive values pre-flight and verifies pixel luminance variance, clipping ratio, and sharpness post-render.

### 4. How does the Zero-Copy `.safetensors` / `.gguf` Model Importer work?
`--import-model` reads **only the binary header** via `BufReader` (`< 15 ms` even on 20+ GB checkpoints), validates file bounds, rejects unsafe Python Pickle files (`.ckpt`, `.pt`, `.pth`) via `SEC-03`, classifies the backbone (`FLUX`, `Wan 2.2`, `LTX`, `T5`, `CLIP`, `LoRA`, `SDXL`), and outputs a hardware-fitted Rust execution manifest.

### 5. Which GPUs and Operating Systems are supported?
- **macOS Apple Silicon (`arm64`) & Intel (`x86_64`):** Mountable `.dmg` bundles including the native **`nala-comfyui-metal`** (`Metal.framework`) GPU compute shader runner.
- **Ubuntu / Debian (`amd64` & `arm64`):** Static-PIE `musl` `.deb` packages detecting NVIDIA (`0x2c34` Blackwell hard-lock guard, Turing, Pascal), AMD ROCm/Vulkan (`0x66a1` Vega 20, `0x1586` UMA), and Intel iGPU.
- **Windows 10/11 (`x86_64`):** Portable PE32+ `.exe` + `.zip` package with zero Python runtime needed.

### 6. How does `--thin-client` protect lightweight notebooks from overheating?
Starting with `--serve --thin-client` keeps local GPU load at **`0 W`** (zero local diffusion/video compute) and routes heavy jobs over paired endpoints configured in `~/.config/nala-comfyui-rs/nala.env` (`chmod 0600`).

### 7. Which languages are supported, and how can I request a new one?
7 languages are live out of the box: **Deutsch (`DE`), Français (`FR`), Italiano (`IT`), Rumantsch (`RM`), English (`EN`), Español (`ES`), and Português (`PT`)**. Click **`+ Sprache / + Language`** in the UI (`POST /api/i18n/wish`) or submit a [Language Request Issue](.github/ISSUE_TEMPLATE/language_request.yml) on GitHub!

### 8. How does the 3-Pass GitHub Zero-PII Triple-Check protect my privacy?
Before pushing to GitHub, run `./target/release/nala-comfyui-rs --github-triple-check .` or `bash scripts/push-to-github-master-md.sh`:
- **Pass 1:** Scans all source, docs, and installers for usernames, private IPs, internal hostnames, emails, tokens, `.env`, or `.py` files.
- **Pass 2:** Audits every `.png` image to confirm **0** `tEXt`/`iTXt`/`zTXt`/`eXIf`/`tIME`/`iCCP` metadata chunks (stripped cleanly via `--sanitize-png`).
- **Pass 3:** Audits `git ls-files` and full `git log -p --all` commit diffs.

### 9. Does installing or testing `NALA-ComfyUI-RS` touch any live `NALA-OS` containers?
**No.** Standalone builds run isolated on port `18188` without touching existing services or loaded GPU models. Live cluster integration only happens after explicit 2-Click confirmation following [NALA_OS_INTEGRATION_AND_PYTHON_COMFY_REPLACEMENT_MASTERPLAN.md](docs/NALA_OS_INTEGRATION_AND_PYTHON_COMFY_REPLACEMENT_MASTERPLAN.md).

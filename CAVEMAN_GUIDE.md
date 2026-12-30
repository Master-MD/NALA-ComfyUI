# 🪨 CAVEMAN GUIDE — `NALA-ComfyUI-RS v1.3.0` (`DE · FR · IT · RM · EN · ES · PT` · `ComfyUI v0.50.0` Parity)

> **Why old ComfyUI slow? Why Python break? Why bad neon picture happen? How Pure Safe Rust make image, 4D video, character sheets & 3D worlds fast on Mac, Ubuntu & Windows!**

---

## 🇨🇭 Deutsch (DE) — Einfach erklärt

- **Das alte Problem:**
  1. Das alte ComfyUI war zu **99,8 % in Python** geschrieben — langsam, `venv`/`pip`-Chaos, riesiger Speicherverbrauch.
  2. Lädt man ein Plugin herunter, muss man hoffen, dass es keinen gefährlichen Code (`eval`, `pickle`) enthält.
  3. Falsche Werte (z. B. `CFG = 7.5` auf FLUX oder zu hoher `denoise` auf Fotos) produzieren nur ausgebrannten Neon-Müll.
  4. Schwache Laptops werden kochend heiß.
- **Die Lösung (`NALA-ComfyUI-RS v1.3.0` · `ComfyUI v0.50.0 / b1236404` Sync):**
  1. **100 % Pure Safe Rust (`0 % Python`, `#![forbid(unsafe_code)]`)**: Eine einzige kleine Datei für macOS (inkl. Metal GPU), Ubuntu (`static musl .deb`) und Windows Portable (`.exe`/`.zip`).
  2. **`Py2Rs` Auto-Umschreiber:** Du wirfst ein Python-Plugin rein → `sHeriFF` blockt Schadcode → Rust schreibt automatisch sauberen Rust-Code → kompiliert mit `rustc` → neue Node sofort einsatzbereit!
  3. **`QualityGuard-RS`:** Bremst falsches `CFG` & schützt Referenzfotos vor Überschreiben, damit kein Müll entsteht.
  4. **15-View Charakterblätter & Luke 4D:** Erzeugt komplette 15-Ansichten-Tafeln inkl. 6 Hex-Farben sowie 4D-Action-Storyboards & `glTF 2.0` 3D-Szenen.
  5. **Schwacher Laptop (`0 W`)?** Starte mit `--thin-client`: dein Laptop bleibt eiskalt und steuert deinen großen Cluster remote!
- **Nur 3 Befehle:**
  1. `./nala-comfyui-rs --serve --port 18188` → Öffnet Studio in **7 Sprachen** (`DE/FR/IT/RM/EN/ES/PT`)
  2. `./nala-comfyui-rs --transpile-plugin mein_plugin.py` → Macht Python-Plugin zu sicherem Rust
  3. `./nala-comfyui-rs --github-triple-check .` → Prüft in 3 Durchgängen auf **0 % private Daten** vor GitHub-Push

---

## 🇫🇷 Français (FR) — Guide Simple

- **Problème :** L'ancien ComfyUI dépend à `99,8 %` de Python (`venv` fragiles, crashs CUDA, artefacts néon).
- **Solution (`NALA-ComfyUI-RS v1.1.0`) :**
  - **100 % Safe Rust (`0 % Python`, `0` crate externe) :** Un exécutable léger pour macOS Metal, Ubuntu `.deb` (`musl`) et Windows Portable `.exe`.
  - **Transpileur `Py2Rs` :** Collez un plugin Python → `sHeriFF` bloque `eval`/`os.system` → conversion automatique en Rust vérifié par `rustc`.
  - **`QualityGuard-RS` & Fiches 15 Vues :** Corrige le `CFG` excessif et génère des planches personnages 15 vues + storyboards 4D + export `glTF 2.0`.
  - **Mode Thin-Client `0 W` (`--thin-client`) :** Zéro chauffe sur petit ordinateur portable.
- **3 Commandes :**
  1. `nala-comfyui-rs --serve --port 18188`
  2. `nala-comfyui-rs --transpile-plugin plugin.py`
  3. `nala-comfyui-rs --github-triple-check .`

---

## 🇮🇹 Italiano (IT) — Guida Semplice

- **Problema:** Il vecchio ComfyUI è al `99,8 %` in Python (`venv` rotti, crash, parametri CFG sbagliati che bruciano le immagini).
- **Soluzione (`NALA-ComfyUI-RS v1.1.0`) :**
  - **100 % Safe Rust (`0 % Python`, `#![forbid(unsafe_code)]`)** per macOS Metal, Ubuntu `.deb` (`musl`) e Windows Portable `.exe`.
  - **Transpiler `Py2Rs`:** Analizza i plugin Python con `sHeriFF`, li riscrive in Rust sicuro e li registra subito senza riavvio.
  - **`QualityGuard-RS` + Schede 15 Viste + Export 3D `glTF`:** Zero spazzatura grafica, schede personaggio complete e modalità `--thin-client` da `0 W` per portatili leggeri.
- **3 Comandi:**
  1. `nala-comfyui-rs --serve --port 18188`
  2. `nala-comfyui-rs --import-model modello.safetensors`
  3. `nala-comfyui-rs --github-triple-check .`

---

## 🏔️ Rumantsch Grischun (RM) — Guida Simpla

- **Problem:** Il vegl ComfyUI consista per `99,8 %` da Python (`pip`/`venv` ruts, surchargiada da laptop).
- **Soluziun (`NALA-ComfyUI-RS v1.1.0`) :**
  - **100 % Safe Rust (`0 % Python`)** per macOS Metal, Ubuntu `.deb` e Windows Portable `.exe`.
  - **`Py2Rs` + `QualityGuard-RS` + 15 Vistas:** Transpilescha plugins da Python en Rust segir, evitescha maletgs ruts, fa fegls da caracter cun 15 vistas e s'adatta cun `--thin-client` (`0 W`) per notebooks flaivels.
- **3 Cumonds:**
  1. `nala-comfyui-rs --serve --port 18188`
  2. `nala-comfyui-rs --self-test`
  3. `nala-comfyui-rs --github-triple-check .`

---

## 🇬🇧 English (EN) — Caveman Guide

- **Old Problem:** Legacy ComfyUI is `99.8%` Python (`pip`/`venv` breakage, pickle `.ckpt` risks, fried neon renders when CFG is too high, overheating laptops).
- **Solution (`NALA-ComfyUI-RS v1.1.0`):**
  - **100% Pure Safe Rust (`0.0% Python`, `#![forbid(unsafe_code)]`, `0` external crates)** across macOS Metal `.dmg`, Ubuntu static-`musl` `.deb`, and Windows Portable `.exe`/`.zip`.
  - **`Py2Rs` Auto-Transpiler:** Drop in any Python node -> `sHeriFF` blocks `eval`/`exec`/`os.system` -> emits Pure Safe Rust -> verifies with `rustc -D warnings` -> hot-registers live!
  - **Zero-Copy `.safetensors`/`.gguf` Importer + `QualityGuard-RS`:** `< 15 ms` header inspection, blocks pickle `.ckpt`, clamps bad CFG/denoise, generates **15-View Character Sheets**, 4D Storyboards & `glTF/OBJ` 3D worlds.
  - **`0W` Thin-Client (`--thin-client`):** Keep weak laptops cool while rendering remotely on your GPU cluster!
- **3 Commands:**
  1. `nala-comfyui-rs --serve --port 18188`
  2. `nala-comfyui-rs --transpile-plugin plugin.py`
  3. `nala-comfyui-rs --github-triple-check .`

---

## 🇪🇸 Español (ES) — Guía Simple (Modo Cavernícola)

- **Problema antiguo:** ComfyUI tradicional depende en un `99,8 %` de Python (`venv` rotos, archivos `.ckpt` peligrosos, imágenes quemadas si el `CFG` es alto y portátiles sobrecalentados).
- **Solución (`NALA-ComfyUI-RS v1.1.0`):**
  - **100 % Pure Safe Rust (`0 % Python`, `#![forbid(unsafe_code)]`, `0` crates externos)** para macOS Metal `.dmg`, Ubuntu `.deb` (`musl` estático) y Windows Portable `.exe`/`.zip`.
  - **Transpilador automático `Py2Rs`:** Pega un plugin Python → `sHeriFF` bloquea código malicioso → genera Rust seguro compilado con `rustc` → disponible al instante sin reiniciar.
  - **`QualityGuard-RS`, 15 Vistas y 3D `glTF`:** Protege fotos de referencia, genera fichas de **15 vistas**, storyboards 4D y escenas 3D. Con `--thin-client` (`0 W`), tu portátil ligero no se calienta.
- **3 Comandos:**
  1. `nala-comfyui-rs --serve --port 18188`
  2. `nala-comfyui-rs --transpile-plugin mi_plugin.py`
  3. `nala-comfyui-rs --github-triple-check .`

---

## 🇵🇹 Português (PT) — Guia Simples

- **Problema antigo:** O ComfyUI legado é `99,8 %` Python (ambientes `venv` quebrados, risco de `pickle`, imagens estouradas com `CFG` alto e notebooks superaquecidos).
- **Solução (`NALA-ComfyUI-RS v1.1.0`):**
  - **100 % Pure Safe Rust (`0 % Python`, `#![forbid(unsafe_code)]`, `0` crates externos)** para macOS Metal `.dmg`, Ubuntu `.deb` (`musl` estático) e Windows Portable `.exe`/`.zip`.
  - **Transpilador automático `Py2Rs`:** Analisa plugins Python com `sHeriFF`, converte para Rust seguro verificado com `rustc` e registra na hora em `/object_info`.
  - **`QualityGuard-RS`, Fichas 15 Vistas e 3D `glTF`:** Evita renders estragados, cria folhas de personagem em **15 vistas**, storyboards 4D e cenas 3D. Use `--thin-client` para rodar a `0 W` em notebooks fracos.
- **3 Comandos:**
  1. `nala-comfyui-rs --serve --port 18188`
  2. `nala-comfyui-rs --import-model modelo.safetensors`
  3. `nala-comfyui-rs --github-triple-check .`

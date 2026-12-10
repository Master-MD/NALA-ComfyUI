# SECURITY.md — sHeriFF 5-Layer Security & 3-Pass GitHub Zero-PII Policy

- `#![forbid(unsafe_code)]` enforced at crate root (`src/lib.rs`, `src/main.rs`).
- `SEC-01`: Outbound SSRF Guard blocks cloud metadata IPs and unpaired private hosts unless listed in `~/.config/nala-comfyui-rs/nala.env` (`0600`).
- `SEC-02`: HTML/SVG output escaping against script breakout (including Language-Wish inputs).
- `SEC-03`: Path traversal (`..`) lock on `/view` and `/upload/image`; Python Pickle (`.ckpt`, `.pt`, `.pth`, `.pkl`) blocked by default.
- `SEC-04`: Strict `16 MiB` JSON body limit & `64 MiB` image upload cap (`HTTP 413`).
- `SEC-05`: Mandatory HTTP security headers (`nosniff`, `SAMEORIGIN`, `no-referrer`, `no-store`).
- **Pure-Rust PNG Sanitizer (`--sanitize-png`):** Strips all `tEXt`, `zTXt`, `iTXt`, `eXIf`, `tIME`, `iCCP` chunks before publishing screenshots.
- **3-Pass Zero-PII Triple-Check (`--github-triple-check`):** Audits source/docs, PNG chunks, compiled binaries, tracked files, and full `git log -p --all` history.

#!/usr/bin/env bash
# ==============================================================================
# NALA-ComfyUI-RS — Mandatory 3-Pass GitHub Zero-PII Triple-Check
#   Pass 1: Source, Docs, Installers & 0% Python Scan
#   Pass 2: PNG EXIF/tEXt/iTXt/tIME/iCCP Metadata & Binary Strings Audit
#   Pass 3: Git Tracked Tree & Full Commit History (git log -p --all) Audit
# ==============================================================================
set -euo pipefail
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin"
cd "$(dirname "$0")/.."
ROOT="$PWD"

if [ ! -x "./target/release/nala-comfyui-rs" ]; then
  cargo build --release
fi

echo "==> [Triple-Check] Running Pure-Rust 3-Pass GitHub Zero-PII & PNG Auditor ..."
./target/release/nala-comfyui-rs --github-triple-check "$ROOT"

echo "==> [Triple-Check] Running Independent Shell Cross-Check (0 .py / 0 .env / 0 PII) ..."
PY_HITS="$(find src ui scripts macos_ui docs data .github -type f -name '*.py' | wc -l | tr -d ' ')"
if [ "$PY_HITS" != "0" ]; then
  echo "FATAL: Found $PY_HITS .py files in public repository!" >&2
  exit 1
fi
ENV_HITS="$(find . -maxdepth 4 -not -path './.git/*' -not -path './target/*' -not -path './dist/*' -name '*.env' | wc -l | tr -d ' ')"
if [ "$ENV_HITS" != "0" ]; then
  echo "FATAL: Found $ENV_HITS .env files in public repository!" >&2
  exit 1
fi

echo "TRIPLE_CHECK_GITHUB_SAFE_100_PERCENT"

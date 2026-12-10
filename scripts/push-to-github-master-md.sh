#!/usr/bin/env bash
# 2-Click / Flag-Confirmed Helper to push the Zero-Python, Triple-Checked Rust branch to GitHub
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION="$(tr -d ' \n\r' < VERSION)"
AUTO_YES="${1:-}"

echo "Repository: NALA-ComfyUI-RS v${VERSION}"
bash scripts/github-triple-check-pii.sh
echo ""
git status --short
echo ""

if [ "$AUTO_YES" != "--yes" ]; then
  read -r -p "Wollen Sie wirklich den Zero-Python Rust Branch (rust-v${VERSION}) nach origin (Master-MD/NALA-ComfyUI) pushen? [y/N] " ans
  if [[ "${ans:-N}" != "y" && "${ans:-N}" != "Y" ]]; then
    echo "Abgebrochen."
    exit 0
  fi
fi

git branch -M "rust-v${VERSION}"
git -c credential.helper= -c credential.helper=osxkeychain push -u origin "rust-v${VERSION}"
echo "Push auf rust-v${VERSION} abgeschlossen!"

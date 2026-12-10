#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin"
cd "$(dirname "$0")"

THIN=0
for arg in "$@"; do
  if [ "$arg" = "--thin-client" ]; then THIN=1; fi
done

echo "==> Building NALA-ComfyUI-RS v$(tr -d ' \n\r' < VERSION) ..."
cargo build --release
mkdir -p "$HOME/bin"
cp -f target/release/nala-comfyui-rs "$HOME/bin/nala-comfyui-rs"

if [ "$(uname -s)" = "Darwin" ]; then
  swiftc -O macos_ui/metal_compute.swift -framework Metal -framework CoreGraphics -framework ImageIO -framework UniformTypeIdentifiers -o "$HOME/bin/nala-comfyui-metal"
  cp -f "$HOME/bin/nala-comfyui-metal" target/release/nala-comfyui-metal
fi

"$HOME/bin/nala-comfyui-rs" --self-test
if [ "$THIN" -eq 1 ]; then
  echo "Thin-Client 0W mode ready: $HOME/bin/nala-comfyui-rs --serve --thin-client --port 18188"
else
  echo "Installed: $HOME/bin/nala-comfyui-rs --serve --port 18188"
fi

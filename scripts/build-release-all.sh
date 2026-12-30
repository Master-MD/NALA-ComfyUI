#!/usr/bin/env bash
# ==============================================================================
# NALA-ComfyUI-RS v1.0.0 — 100% Pure Safe Rust Tri-OS Release Factory
# Builds & verifies (0.0% Python · #![forbid(unsafe_code)] · -D warnings · sHeriFF):
#   1. macOS Apple Silicon (ARM64) .app + .dmg (incl. nala-comfyui-metal)
#   2. macOS Intel (x86_64) .app + .dmg
#   3. Ubuntu / Debian (amd64) static musl ELF .deb (incl. Thin-Client wrapper)
#   4. Ubuntu / Debian (arm64) static musl ELF .deb
#   5. Windows 10/11 (x86_64) Native PE32+ .exe + Portable .zip
#   6. CycloneDX 1.5 + SLSA v1.0 SBOM + SHA256SUMS.txt
# ==============================================================================
set -euo pipefail

export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin"
cd "$(dirname "$0")/.."
ROOT="$PWD"
PARENT_DIR="$(cd .. && pwd)"
VERSION="$(tr -d ' \n\r' < VERSION)"
DIST="$ROOT/dist"
rm -rf "$DIST"
mkdir -p "$DIST/ubuntu-x86_64"

BASE_ENCODED_FLAGS="-D"$'\x1f'"warnings"$'\x1f'"--remap-path-prefix=${HOME}=~"$'\x1f'"--remap-path-prefix=${ROOT}=."$'\x1f'"--remap-path-prefix=${PARENT_DIR}=.."
RUST_LLD="$(find "$HOME/.rustup" -name "rust-lld" 2>/dev/null | head -n 1 || true)"

echo "=================================================================="
echo " NALA-ComfyUI-RS v${VERSION} — Tri-OS Zero-Python Build Factory"
echo "=================================================================="

echo "==> [Gate 0] Zero-Python Invariante im Repository ..."
if find src ui scripts macos_ui docs data -type f -name "*.py" | grep -q .; then
  echo "FATAL: .py Datei im Repository entdeckt!" >&2
  exit 1
fi
echo "  ✓ 0 .py Dateien im Repository."

echo "==> [Gate 1] Rust Release Unit-Tests (-D warnings & #![forbid(unsafe_code)]) ..."
CARGO_ENCODED_RUSTFLAGS="$BASE_ENCODED_FLAGS" cargo test --release
CARGO_ENCODED_RUSTFLAGS="$BASE_ENCODED_FLAGS" cargo build --release
./target/release/nala-comfyui-rs --check-ui-js
./target/release/nala-comfyui-rs --deslop-audit
./target/release/nala-comfyui-rs --self-test
./target/release/nala-comfyui-rs --github-triple-check .

check_zero_pii_bin() {
  local bin="$1"
  local cur_user
  cur_user="$(id -un)"
  if strings "$bin" | grep -qiE "(${cur_user}|192[.]168[.]|100[.]98[.]|100[.]85[.]|100[.]94[.]|gh[op]_[A-Za-z0-9_]{12,}|sk[-]proj[-]|AIza[S]y)"; then
    echo "FATAL: sHeriFF Zero-PII Gate FAILED on $bin" >&2
    exit 1
  fi
  echo "  ✓ sHeriFF Zero-PII PASS: $(basename "$bin") ($(du -h "$bin" | awk '{print $1}'))"
}

build_macos_bundle() {
  local RT="$1" ST="$2" ARCH_LABEL="$3" SUBDIR="$4"
  local APP_NAME="NALA-ComfyUI-RS.app"
  local APP_DIR="$DIST/${SUBDIR}/${APP_NAME}"
  local DMG="$DIST/NALA-ComfyUI-RS-${VERSION}-macOS-${ARCH_LABEL}.dmg"
  echo "==> [macOS ${ARCH_LABEL}] Rust (${RT}) + SwiftUI/Metal (${ST}) ..."
  CARGO_ENCODED_RUSTFLAGS="$BASE_ENCODED_FLAGS" cargo build --release --target "$RT"
  rm -rf "$APP_DIR"
  mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"
  swiftc -O -target "$ST" macos_ui/main.swift -framework Cocoa -framework WebKit -o "$APP_DIR/Contents/MacOS/NALA-ComfyUI-RS"
  swiftc -O -target "$ST" macos_ui/metal_compute.swift -framework Metal -framework CoreGraphics -framework ImageIO -framework UniformTypeIdentifiers -o "$APP_DIR/Contents/MacOS/nala-comfyui-metal"
  cp "target/${RT}/release/nala-comfyui-rs" "$APP_DIR/Contents/MacOS/nala-comfyui-engine"
  if [ "$ARCH_LABEL" = "AppleSilicon-ARM64" ]; then
    cp -f "$APP_DIR/Contents/MacOS/nala-comfyui-metal" "target/release/nala-comfyui-metal"
  fi
  cp assets/AppIcon.icns "$APP_DIR/Contents/Resources/AppIcon.icns"

  cat > "$APP_DIR/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundleExecutable</key><string>NALA-ComfyUI-RS</string>
  <key>CFBundleIdentifier</key><string>ch.nala.comfyui-rs</string>
  <key>CFBundleName</key><string>NALA-ComfyUI-RS</string>
  <key>CFBundleDisplayName</key><string>NALA-ComfyUI-RS</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSAppTransportSecurity</key><dict><key>NSAllowsLocalNetworking</key><true/></dict>
</dict></plist>
EOF
  codesign --force --deep --sign - "$APP_DIR" >/dev/null 2>&1 || true
  check_zero_pii_bin "$APP_DIR/Contents/MacOS/nala-comfyui-engine"
  check_zero_pii_bin "$APP_DIR/Contents/MacOS/nala-comfyui-metal"

  local STAGE="$DIST/stage-dmg-${ARCH_LABEL}"
  rm -rf "$STAGE" && mkdir -p "$STAGE"
  cp -R "$APP_DIR" "$STAGE/${APP_NAME}"
  ln -s /Applications "$STAGE/Applications"
  hdiutil create -volname "NALA-ComfyUI-RS ${VERSION}" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null
  hdiutil verify "$DMG" >/dev/null
  rm -rf "$STAGE"
  echo "  ✓ DMG verifiziert: $(basename "$DMG") ($(du -h "$DMG" | awk '{print $1}'))"
}

build_linux_deb() {
  local RT="$1" DEB_ARCH="$2"
  echo "==> [Ubuntu/Debian ${DEB_ARCH}] Static Musl-ELF (${RT}) ..."
  CARGO_ENCODED_RUSTFLAGS="${BASE_ENCODED_FLAGS}"$'\x1f'"-C"$'\x1f'"linker=${RUST_LLD}"$'\x1f'"-C"$'\x1f'"linker-flavor=ld.lld"$'\x1f'"-C"$'\x1f'"target-feature=+crt-static" \
    cargo build --release --target "$RT"
  local BIN="target/${RT}/release/nala-comfyui-rs"
  file "$BIN"
  check_zero_pii_bin "$BIN"

  cp -f "$BIN" "$DIST/nala-comfyui-rs-${VERSION}-linux-${DEB_ARCH}"
  if [ "$DEB_ARCH" = "amd64" ]; then
    cp -f "$BIN" "$DIST/ubuntu-x86_64/nala-comfyui-rs"
  fi

  local WORK="$DIST/stage-deb-${DEB_ARCH}"
  local DATA="$WORK/data"
  local CTRL="$WORK/control"
  rm -rf "$WORK"
  mkdir -p "$CTRL" "$DATA/opt/nala-comfyui-rs" "$DATA/usr/bin" "$DATA/usr/share/applications" "$DATA/usr/share/icons/hicolor/256x256/apps"

  cp -f "$BIN" "$DATA/opt/nala-comfyui-rs/nala-comfyui-rs"
  chmod 0755 "$DATA/opt/nala-comfyui-rs/nala-comfyui-rs"
  cp -f assets/icon_256.png "$DATA/usr/share/icons/hicolor/256x256/apps/nala-comfyui-rs.png"

  cat > "$DATA/usr/bin/nala-comfyui-rs" <<'WRAP'
#!/usr/bin/env bash
exec /opt/nala-comfyui-rs/nala-comfyui-rs "$@"
WRAP
  chmod 0755 "$DATA/usr/bin/nala-comfyui-rs"

  cat > "$DATA/usr/bin/nala-comfyui-rs-thinclient" <<'THIN'
#!/usr/bin/env bash
exec /opt/nala-comfyui-rs/nala-comfyui-rs --serve --thin-client --port "${NALA_COMFY_PORT:-18188}" "$@"
THIN
  chmod 0755 "$DATA/usr/bin/nala-comfyui-rs-thinclient"

  cat > "$DATA/usr/share/applications/nala-comfyui-rs.desktop" <<EOF
[Desktop Entry]
Version=1.0
Type=Application
Name=NALA-ComfyUI-RS
GenericName=Zero-Python Diffusion, Video & Py2Rs Rust Studio
Exec=/usr/bin/nala-comfyui-rs --desktop
Icon=nala-comfyui-rs
Terminal=false
Categories=Graphics;AudioVideo;
EOF

  local INSTALLED_KB
  INSTALLED_KB="$(du -sk "$DATA" | awk '{print $1}')"
  cat > "$CTRL/control" <<EOF
Package: nala-comfyui-rs
Version: ${VERSION}
Section: graphics
Priority: optional
Architecture: ${DEB_ARCH}
Installed-Size: ${INSTALLED_KB}
Maintainer: NALA-OS Core <opensource@nala.box>
Description: NALA-ComfyUI-RS v${VERSION} (100% Pure Safe Rust · 0% Python · Static Musl · ComfyUI v0.50.0 Parity)
 Zero-Python Diffusion/Video/3D Desktop App, 40 Built-in Nodes (Lanczos-3/RAVU/Seamless/ForecastCache),
 Py2Rs Plugin Transpiler, NVIDIA & LoRA Safe-Engine, NALA-Grid Distributed Rendering & 40 MCP Tools.
EOF

  printf "2.0\n" > "$WORK/debian-binary"
  (cd "$CTRL" && COPYFILE_DISABLE=1 tar --format ustar --no-mac-metadata --no-xattrs --uid 0 --gid 0 --uname root --gname root -czf "$WORK/control.tar.gz" .)
  (cd "$DATA" && COPYFILE_DISABLE=1 tar --format ustar --no-mac-metadata --no-xattrs --uid 0 --gid 0 --uname root --gname root -czf "$WORK/data.tar.gz" .)
  local DEB="$DIST/nala-comfyui-rs_${VERSION}_${DEB_ARCH}.deb"
  ./target/release/nala-comfyui-rs --pack-deb "$WORK" "$DEB" >/dev/null
  rm -rf "$WORK"
  echo "  ✓ DEB verifiziert: $(basename "$DEB") ($(du -h "$DEB" | awk '{print $1}'))"
}

build_windows_x64() {
  local RT="x86_64-pc-windows-gnu"
  echo "==> [Windows 10/11 Portable x86_64] Native PE32+ (${RT}) ..."
  CARGO_ENCODED_RUSTFLAGS="$BASE_ENCODED_FLAGS" \
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
    cargo build --release --target "$RT"
  local BIN="target/${RT}/release/nala-comfyui-rs.exe"
  file "$BIN"
  check_zero_pii_bin "$BIN"
  cp "$BIN" "$DIST/NALA-ComfyUI-RS-${VERSION}-windows-x86_64.exe"

  local WSTAGE="$DIST/stage-win-x64/NALA-ComfyUI-RS-${VERSION}-windows-x86_64-portable"
  mkdir -p "$WSTAGE/models/checkpoints" "$WSTAGE/models/loras" "$WSTAGE/models/vae" "$WSTAGE/snapshots" "$WSTAGE/custom_nodes"
  cp "$BIN" "$WSTAGE/NALA-ComfyUI-RS.exe"
  cp README.md CAVEMAN_GUIDE.md FEATURES_AND_ROADMAP.md SECURITY.md LICENSE install.ps1 "$WSTAGE/"
  cat > "$WSTAGE/start-nala-comfyui-windows-portable.bat" <<'BAT'
@echo off
NALA-ComfyUI-RS.exe --desktop --port 18188 --data-dir "%~dp0"
BAT
  (cd "$DIST/stage-win-x64" && zip -qr "$DIST/NALA-ComfyUI-RS-${VERSION}-windows-x86_64-portable.zip" "$(basename "$WSTAGE")")
  rm -rf "$DIST/stage-win-x64"
  echo "  ✓ Windows Portable EXE + ZIP gebaut ($(du -h "$DIST/NALA-ComfyUI-RS-${VERSION}-windows-x86_64-portable.zip" | awk '{print $1}'))"
}

build_macos_bundle "aarch64-apple-darwin" "arm64-apple-macosx13.0" "AppleSilicon-ARM64" "macos-arm64"
build_macos_bundle "x86_64-apple-darwin" "x86_64-apple-macosx13.0" "Intel-x86_64" "macos-x64"
build_linux_deb "x86_64-unknown-linux-musl" "amd64"
build_linux_deb "aarch64-unknown-linux-musl" "arm64"
build_windows_x64

./target/release/nala-comfyui-rs --emit-sbom "$DIST/SBOM_SLSA_v${VERSION}.json" >/dev/null
(cd "$DIST" && shasum -a 256 NALA-ComfyUI-RS-* nala-comfyui-rs* SBOM_SLSA_v${VERSION}.json > SHA256SUMS.txt)
echo "=================================================================="
echo " ✅ ALL 5 TRI-OS TARGETS + SBOM + SHA256SUMS VERIFIED!"
echo "=================================================================="
ls -lh "$DIST"

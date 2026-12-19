#!/usr/bin/env bash
# Package Redline as a macOS .app bundle (target/Redline.app).
#
#   ./scripts/bundle-macos.sh            # use target/release/redline (your Mac's arch)
#   ./scripts/bundle-macos.sh universal  # lipo the aarch64 + x86_64 release builds
#
# Needs only the tools that ship with macOS (lipo, sips, iconutil, codesign).
set -euo pipefail
cd "$(dirname "$0")/.."

mode="${1:-native}"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
app="target/Redline.app"

case "$mode" in
  universal)
    bin="target/redline-universal"
    lipo -create \
      target/aarch64-apple-darwin/release/redline \
      target/x86_64-apple-darwin/release/redline \
      -output "$bin"
    ;;
  native)
    bin="target/release/redline"
    [ -f "$bin" ] || cargo build --release
    ;;
  *)
    echo "usage: $0 [native|universal]" >&2
    exit 1
    ;;
esac

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin" "$app/Contents/MacOS/redline"

# Icon: render every size iconutil expects from the 1024 px master.
iconset="target/Redline.iconset"
rm -rf "$iconset" && mkdir -p "$iconset"
for size in 16 32 128 256 512; do
  sips -z $size $size assets/icon-1024.png --out "$iconset/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z $double $double assets/icon-1024.png --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/Redline.icns"
rm -rf "$iconset"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Redline</string>
  <key>CFBundleDisplayName</key><string>Redline</string>
  <key>CFBundleIdentifier</key><string>dev.redline.app</string>
  <key>CFBundleExecutable</key><string>redline</string>
  <key>CFBundleIconFile</key><string>Redline</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${version}</string>
  <key>CFBundleVersion</key><string>${version}</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSHumanReadableCopyright</key><string>MIT License</string>
</dict>
</plist>
PLIST

# Ad-hoc signature so Gatekeeper sees one consistent bundle (no Apple ID needed).
codesign --force --deep --sign - "$app"
echo "Built $app ($mode, v$version)"

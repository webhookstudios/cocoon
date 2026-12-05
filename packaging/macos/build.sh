#!/usr/bin/env bash
# Builds dist/Cocoon.app and a .dmg on a Mac: one app for Apple and Intel processors, with
# FFmpeg inside. Needs micromamba (to fetch FFmpeg from conda-forge) and Rust with both Mac
# targets. The app is signed only for itself, so macOS asks before first opening it.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
APP="$ROOT/dist/Cocoon.app"
CONDA="$ROOT/target/conda"

# FFmpeg (the GPL build, with H.264) and everything under it, for each processor.
rm -rf "$CONDA/arm64" "$CONDA/x86_64"
for pair in arm64:osx-arm64 x86_64:osx-64; do
    micromamba create --yes --quiet --root-prefix "$CONDA/root" --prefix "$CONDA/${pair%%:*}" \
        --platform "${pair##*:}" --channel conda-forge --override-channels "ffmpeg=*=gpl*"
done

for target in aarch64-apple-darwin x86_64-apple-darwin; do
    cargo build --release -p cocoon --target "$target"
done
rm -rf "$ROOT/dist"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources/licenses"
lipo -create -output "$APP/Contents/MacOS/cocoon" \
    target/aarch64-apple-darwin/release/cocoon target/x86_64-apple-darwin/release/cocoon
cp LICENSE "$APP/Contents/Resources/licenses/Cocoon-GPL.txt"

ICONS="$(mktemp -d)/cocoon.iconset"
mkdir -p "$ICONS"
for size in 16 32 128 256 512; do
    sips -z $size $size packaging/icons/1024x1024.png --out "$ICONS/icon_${size}x${size}.png" >/dev/null
    sips -z $((size * 2)) $((size * 2)) packaging/icons/1024x1024.png --out "$ICONS/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONS" -o "$APP/Contents/Resources/cocoon.icns"

python3 packaging/macos/bundle_ffmpeg.py "$APP" "arm64=$CONDA/arm64" "x86_64=$CONDA/x86_64"

# The newest macOS any part of the app insists on is what the whole app needs.
NEEDS="$(for part in "$APP/Contents/MacOS/"* "$APP/Contents/Frameworks/"*.dylib; do
    otool -arch all -l "$part" | awk '
        $1 == "cmd" {kind = $2}
        kind == "LC_BUILD_VERSION" && $1 == "minos" {print $2}
        kind == "LC_VERSION_MIN_MACOSX" && $1 == "version" {print $2}'
done | sort -t. -k1,1n -k2,2n | tail -1)"
[ -n "$NEEDS" ] || { echo "couldn't read which macOS the app needs"; exit 1; }

# Every extension Cocoon reads, for "Open With" in the Finder.
EXTS="$(sed -n 's/^ *Kind::[A-Za-z]* => "\([a-z0-9 ]*\)",$/\1/p' crates/cocoon-core/src/formats.rs | tr ' ' '\n' | sort -u |
    sed 's|.*|        <string>&</string>|')"
cat >"$APP/Contents/Info.plist" <<EOT
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Cocoon</string>
  <key>CFBundleDisplayName</key><string>Cocoon</string>
  <key>CFBundleIdentifier</key><string>io.github.webhookstudios.Cocoon</string>
  <key>CFBundleExecutable</key><string>cocoon</string>
  <key>CFBundleIconFile</key><string>cocoon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${VERSION%%-*}</string>
  <key>CFBundleVersion</key><string>${VERSION%%-*}</string>
  <key>LSMinimumSystemVersion</key><string>$NEEDS</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.utilities</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key><string>File Cocoon can convert</string>
      <key>CFBundleTypeRole</key><string>Viewer</string>
      <key>LSHandlerRank</key><string>Alternate</string>
      <key>CFBundleTypeExtensions</key>
      <array>
$EXTS
      </array>
    </dict>
  </array>
</dict></plist>
EOT
plutil -lint "$APP/Contents/Info.plist"

codesign --force --sign - "$APP"

DISK="$(mktemp -d)"
cp -R "$APP" "$DISK/"
ln -s /Applications "$DISK/Applications"
hdiutil create -volname Cocoon -srcfolder "$DISK" -ov -format UDZO \
    "$ROOT/dist/Cocoon-$VERSION-macos-universal.dmg" >/dev/null
echo "Built dist/Cocoon-$VERSION-macos-universal.dmg (needs macOS $NEEDS or newer, any processor)"

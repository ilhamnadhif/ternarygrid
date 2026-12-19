#!/usr/bin/env bash
# Build TernaryGrid.app and a DMG for macOS.
#
# Usage:
#   scripts/bundle-macos.sh [--universal] [--features "<cargo features>"]
#
# Optional environment variables:
#   TERNARYGRID_SIGN_IDENTITY   "Developer ID Application: Name (TEAMID)" — sign with hardened runtime.
#                         Without it the bundle is ad-hoc signed (runs locally, not distributable).
#   TERNARYGRID_NOTARY_PROFILE  notarytool keychain profile (xcrun notarytool store-credentials ...).
#                         When set (and a signing identity is given) the DMG is notarized and stapled.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

UNIVERSAL=0
FEATURES=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --universal) UNIVERSAL=1; shift ;;
    --features) FEATURES="$2"; shift 2 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

VERSION="$(grep -m1 '^version' Cargo.toml | sed -E 's/version = "(.*)"/\1/')"
DIST="$ROOT/dist"
APP="$DIST/TernaryGrid.app"
FEATURE_ARGS=()
if [[ -n "$FEATURES" ]]; then FEATURE_ARGS=(--features "$FEATURES"); fi

echo "==> Building TernaryGrid $VERSION (release)"
if [[ $UNIVERSAL -eq 1 ]]; then
  rustup target add aarch64-apple-darwin x86_64-apple-darwin >/dev/null
  cargo build --release -p ternarygrid-app --target aarch64-apple-darwin ${FEATURE_ARGS[@]+"${FEATURE_ARGS[@]}"}
  cargo build --release -p ternarygrid-app --target x86_64-apple-darwin ${FEATURE_ARGS[@]+"${FEATURE_ARGS[@]}"}
  mkdir -p "$DIST"
  lipo -create -output "$DIST/ternarygrid" \
    target/aarch64-apple-darwin/release/ternarygrid \
    target/x86_64-apple-darwin/release/ternarygrid
  BIN="$DIST/ternarygrid"
else
  cargo build --release -p ternarygrid-app ${FEATURE_ARGS[@]+"${FEATURE_ARGS[@]}"}
  BIN="$ROOT/target/release/ternarygrid"
fi

echo "==> Creating bundle"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/ternarygrid"

# Icon: render the SVG with AppKit (transparent corners; QuickLook thumbnails
# have a white background), then build an .icns with iconutil.
ICONSET="$DIST/TernaryGrid.iconset"
rm -rf "$ICONSET" && mkdir -p "$ICONSET"
# Render each size directly, like TernaryCode. Downsampling the 1024px
# bitmap with sips adds a pixel to the inset on small Dock icons.
render_icon() {
  swift scripts/render-icon.swift crates/ternarygrid-app/assets/icon.svg "$2" "$1"
}
for size in 16 32 128 256 512; do
  render_icon "$size" "$ICONSET/icon_${size}x${size}.png"
  render_icon "$((size * 2))" "$ICONSET/icon_${size}x${size}@2x.png"
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/TernaryGrid.icns"
rm -rf "$ICONSET"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>TernaryGrid</string>
  <key>CFBundleDisplayName</key><string>TernaryGrid</string>
  <key>CFBundleIdentifier</key><string>dev.ternarygrid.TernaryGrid</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleExecutable</key><string>ternarygrid</string>
  <key>CFBundleIconFile</key><string>TernaryGrid</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
  <key>NSRequiresAquaSystemAppearance</key><false/>
  <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
  <key>NSHumanReadableCopyright</key><string>© 2026 Tommy Lumos Empire. MIT OR Apache-2.0.</string>
</dict>
</plist>
PLIST

echo "==> Signing"
if [[ -n "${TERNARYGRID_SIGN_IDENTITY:-}" ]]; then
  codesign --force --options runtime --timestamp \
    --entitlements packaging/macos/entitlements.plist \
    --sign "$TERNARYGRID_SIGN_IDENTITY" "$APP"
else
  codesign --force --sign - "$APP"
fi
codesign --verify --verbose=2 "$APP"

echo "==> Creating the update archive"
# The in-app updater downloads this (the release asset TernaryGrid-<version>.zip).
ZIP="$DIST/TernaryGrid-${VERSION}.zip"
rm -f "$ZIP"
ditto -c -k --sequesterRsrc --keepParent "$APP" "$ZIP"

echo "==> Creating DMG"
DMG="$DIST/TernaryGrid-${VERSION}.dmg"
rm -f "$DMG"
STAGE="$(mktemp -d)"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
# An explicit size: hdiutil's own estimate is sometimes too small ("No space left on device").
STAGE_MB=$(du -sm "$STAGE" | cut -f1)
hdiutil create -volname "TernaryGrid ${VERSION}" -srcfolder "$STAGE" -size "$((STAGE_MB + 64))m" -ov -format UDZO "$DMG" >/dev/null
rm -rf "$STAGE"

if [[ -n "${TERNARYGRID_SIGN_IDENTITY:-}" ]]; then
  codesign --force --sign "$TERNARYGRID_SIGN_IDENTITY" "$DMG"
  if [[ -n "${TERNARYGRID_NOTARY_PROFILE:-}" ]]; then
    echo "==> Notarizing"
    xcrun notarytool submit "$DMG" --keychain-profile "$TERNARYGRID_NOTARY_PROFILE" --wait
    xcrun stapler staple "$DMG"
  fi
fi

SIZE=$(du -h "$APP/Contents/MacOS/ternarygrid" | cut -f1)
echo "==> Done: $DMG (binary size $SIZE)"
shasum -a 256 "$DMG" "$ZIP"

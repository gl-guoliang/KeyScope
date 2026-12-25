#!/bin/bash
set -euo pipefail
export MACOSX_DEPLOYMENT_TARGET=14.0
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
dist=dist/macos
app="$dist/KeyScope.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
for arch in aarch64 x86_64; do
    cargo build --locked --release --target "$arch-apple-darwin"
done
exe="$app/Contents/MacOS/keyscope"
lipo -create target/{aarch64,x86_64}-apple-darwin/release/keyscope -output "$exe"
lipo "$exe" -verify_arch arm64 x86_64
icons=$(mktemp -d)/KeyScope.iconset
mkdir -p "$icons"
for size in 16 32 128 256 512; do
    for scale in 1 2; do
        pixels=$((size * scale))
        src="assets/keyscope-$pixels.png"
        suffix=""
        if [[ $scale -eq 2 ]]; then suffix="@2x"; fi
        if [[ ! -f $src ]]; then src="assets/keyscope-256.png"; fi
        sips -z "$pixels" "$pixels" "$src" --out "$icons/icon_${size}x${size}${suffix}.png" >/dev/null
    done
done
iconutil -c icns "$icons" -o "$app/Contents/Resources/KeyScope.icns"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>io.github.gl-guoliang.KeyScope</string>
<key>CFBundleName</key><string>KeyScope</string>
<key>CFBundleExecutable</key><string>keyscope</string>
<key>CFBundleIconFile</key><string>KeyScope.icns</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>${version%%-*}</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSMinimumSystemVersion</key><string>14.0</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSAppTransportSecurity</key><dict><key>NSAllowsLocalNetworking</key><true/></dict>
</dict></plist>
EOF
plutil -lint "$app/Contents/Info.plist"
mkdir -p "$app/Contents/Resources/en.lproj"
cp LICENSE THIRD-PARTY.md PRIVACY.md mac/README.md "$app/Contents/Resources/"
codesign --force --sign - "$app"
codesign --verify --strict --deep "$app"
ditto -c -k --sequesterRsrc --keepParent "$app" "$dist/KeyScope-$version-macos-universal.zip"

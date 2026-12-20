#!/usr/bin/env bash
set -euo pipefail
mkdir -p dist image/Kalk.app/Contents/MacOS
app=image/Kalk.app
lipo -create target/{aarch64,x86_64}-apple-darwin/release/kalk -output "$app/Contents/MacOS/Kalk"
for arch in arm64 x86_64; do
  lipo -archs "$app/Contents/MacOS/Kalk" | grep -w "$arch"
done
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Kalk</string>
<key>CFBundleName</key><string>Kalk</string>
<key>CFBundleIdentifier</key><string>io.github.almahari.kalk</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.1</string>
<key>CFBundleVersion</key><string>1</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ln -s /Applications image/Applications
hdiutil create -volname Kalk -srcfolder image -format UDZO dist/Kalk-macOS-universal.dmg
hdiutil verify dist/Kalk-macOS-universal.dmg

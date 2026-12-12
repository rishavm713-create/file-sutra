#!/bin/bash
# Installs File Sutra as an app in your Applications folder and opens it. Deletes nothing of yours.
set -euo pipefail
# the main Applications folder when we may write there, else your own
base=/Applications
[ -w "$base" ] || base="$HOME/Applications"
# an earlier copy in your own folder would show up twice
[ "$base" = /Applications ] && rm -rf "$HOME/Applications/File Sutra.app"
app="$base/File Sutra.app/Contents"
mkdir -p "$app/MacOS"
arch=$([ "$(uname -m)" = arm64 ] && echo arm64 || echo x86_64)
curl -fsSL "https://github.com/rishavm713-create/file-sutra/releases/latest/download/filesutra-macos-$arch" -o "$app/MacOS/filesutra.new"
chmod +x "$app/MacOS/filesutra.new"
mv "$app/MacOS/filesutra.new" "$app/MacOS/filesutra"
# its own window, so the Dock shows File Sutra and not a browser
curl -fsSL "https://github.com/rishavm713-create/file-sutra/releases/latest/download/filesutra-window-macos" -o "$app/MacOS/window.new"
mv "$app/MacOS/window.new" "$app/MacOS/File Sutra"
chmod +x "$app/MacOS/File Sutra"
mkdir -p "$app/Resources"
curl -fsSL https://raw.githubusercontent.com/rishavm713-create/file-sutra/main/docs/icon.icns -o "$app/Resources/icon.icns"
cat > "$app/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleName</key><string>File Sutra</string>
<key>CFBundleIdentifier</key><string>com.sutraintelligence.filesutra</string>
<key>CFBundleExecutable</key><string>File Sutra</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>1.7.4</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSAppTransportSecurity</key><dict><key>NSAllowsLocalNetworking</key><true/></dict>
<key>CFBundleIconFile</key><string>icon</string>
</dict></plist>
PLIST
# sign the whole app, so macOS remembers what you allowed instead of asking again
codesign --force --deep --sign - "$base/File Sutra.app"
touch "$base/File Sutra.app"
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$base/File Sutra.app" || true
echo "Installed. Find File Sutra in Launchpad or your Applications folder. You can close this window."
# close a copy that is still running, or "open" would only bring the old one forward.
# -a: during an in-app update the running app is this script's parent, which pkill skips otherwise
pkill -a -f 'Contents/MacO[S]/(File Sutra|filesutra)' && sleep 1 || true
open "$base/File Sutra.app"

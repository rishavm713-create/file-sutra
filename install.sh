#!/bin/bash
# Installs File Sutra as an app in your Applications folder and opens it. Deletes nothing of yours.
set -euo pipefail
app="$HOME/Applications/File Sutra.app/Contents"
mkdir -p "$app/MacOS"
arch=$([ "$(uname -m)" = arm64 ] && echo arm64 || echo x86_64)
curl -fsSL "https://github.com/rishavm713-create/file-sutra/releases/latest/download/filesutra-macos-$arch" -o "$app/MacOS/filesutra.new"
chmod +x "$app/MacOS/filesutra.new"
mv "$app/MacOS/filesutra.new" "$app/MacOS/filesutra"
cat > "$app/MacOS/File Sutra" <<'RUN'
#!/bin/bash
nohup "$(dirname "$0")/filesutra" --app >/dev/null 2>&1 &
RUN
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
<key>LSUIElement</key><true/>
<key>CFBundleIconFile</key><string>icon</string>
</dict></plist>
PLIST
touch "$HOME/Applications/File Sutra.app"
echo "Installed. Find File Sutra in Launchpad or your Applications folder. You can close this window."
open "$HOME/Applications/File Sutra.app"

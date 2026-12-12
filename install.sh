#!/bin/bash
# Downloads File Sutra into ~/FileSutra and opens it. Deletes nothing.
set -euo pipefail
command -v python3 >/dev/null || { echo "Please install Python 3 first: https://www.python.org/downloads/"; exit 1; }
dir="$HOME/FileSutra"
mkdir -p "$dir"
curl -fsSL https://github.com/rishavm713-create/file-sutra/archive/refs/heads/main.tar.gz | tar -xz -C "$dir" --strip-components 1
chmod +x "$dir/Open File Sutra.command"
echo "Installed in $dir. Next time, double-click 'Open File Sutra.command' there."
exec python3 "$dir/sorter.py"

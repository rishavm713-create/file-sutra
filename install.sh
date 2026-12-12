#!/bin/bash
# Downloads Tidyfly into ~/Tidyfly and opens it. Deletes nothing.
set -euo pipefail
command -v python3 >/dev/null || { echo "Please install Python 3 first: https://www.python.org/downloads/"; exit 1; }
dir="$HOME/Tidyfly"
mkdir -p "$dir"
curl -fsSL https://github.com/rishavm713-create/tidyfly/archive/refs/heads/main.tar.gz | tar -xz -C "$dir" --strip-components 1
chmod +x "$dir/Open Tidyfly.command"
echo "Installed in $dir. Next time, double-click 'Open Tidyfly.command' there."
exec python3 "$dir/sorter.py"

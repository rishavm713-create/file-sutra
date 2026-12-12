# Downloads Tidyfly into your home folder and opens it. Deletes nothing outside its own download.
$ErrorActionPreference = "Stop"
$py = if (Get-Command py -ErrorAction SilentlyContinue) { "py" } elseif (Get-Command python -ErrorAction SilentlyContinue) { "python" } else { $null }
if (-not $py) { Write-Host "Please install Python 3 first: https://www.python.org/downloads/"; return }
$dir = Join-Path $HOME "Tidyfly"
$temp = Join-Path $env:TEMP ("tidyfly-" + [guid]::NewGuid())
Invoke-WebRequest -UseBasicParsing https://github.com/rishavm713-create/tidyfly/archive/refs/heads/main.zip -OutFile "$temp.zip"
Expand-Archive "$temp.zip" $temp
New-Item -ItemType Directory -Force $dir | Out-Null
Copy-Item (Join-Path $temp "tidyfly-main\*") $dir -Recurse -Force
Write-Host "Installed in $dir. Next time, double-click 'Open Tidyfly.bat' there."
& $py (Join-Path $dir "sorter.py")

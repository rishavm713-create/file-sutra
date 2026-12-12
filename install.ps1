# Installs File Sutra as an app in the Start menu and on the Desktop, and opens it. Deletes nothing.
$ErrorActionPreference = "Stop"
$dir = Join-Path $HOME "FileSutra"
New-Item -ItemType Directory -Force $dir | Out-Null
$exe = Join-Path $dir "filesutra.exe"
Invoke-WebRequest -UseBasicParsing https://github.com/rishavm713-create/file-sutra/releases/latest/download/filesutra-windows.exe -OutFile "$exe.new"
Move-Item -Force "$exe.new" $exe
$icon = Join-Path $dir "icon.ico"
Invoke-WebRequest -UseBasicParsing https://raw.githubusercontent.com/rishavm713-create/file-sutra/main/docs/icon.ico -OutFile $icon
$quoted = $exe.Replace("'", "''")
$shell = New-Object -ComObject WScript.Shell
foreach ($folder in "Programs", "Desktop") {
  $link = $shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath($folder)) "File Sutra.lnk"))
  $link.TargetPath = "powershell.exe"
  $link.Arguments = "-NoProfile -WindowStyle Hidden -Command `"Start-Process -WindowStyle Hidden '$quoted' --app`""
  $link.IconLocation = $icon
  $link.WindowStyle = 7
  $link.Save()
}
Write-Host "Installed. Find File Sutra in the Start menu or on your Desktop. You can close this window."
Start-Process -WindowStyle Hidden $exe -ArgumentList "--app"

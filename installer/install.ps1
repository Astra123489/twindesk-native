# TwinDesk Native - per-user installer (unsigned, PowerShell).
# Installs into %LOCALAPPDATA%\Programs\TwinDeskNative, adds a Start Menu shortcut and
# optionally starts TwinDesk Native hidden in the tray when you sign in.
#
# Usage:
#   powershell -ExecutionPolicy Bypass -File installer\install.ps1
#   powershell -ExecutionPolicy Bypass -File installer\install.ps1 -Autostart
#   powershell -ExecutionPolicy Bypass -File installer\install.ps1 -Uninstall
param(
    [string]$Source = "",
    [switch]$Autostart,
    [switch]$Uninstall
)
$ErrorActionPreference = "Stop"
$AppName = "TwinDesk Native"
$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\TwinDeskNative"
$StartMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
$Shortcut = Join-Path $StartMenu "$AppName.lnk"
$RunKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$RunValue = "TwinDeskNative"

if ($Uninstall) {
    if (Test-Path $Shortcut) { Remove-Item $Shortcut -Force; Write-Host "Removed Start Menu shortcut" }
    if (Test-Path $RunKey) { Remove-ItemProperty -Path $RunKey -Name $RunValue -ErrorAction SilentlyContinue; Write-Host "Removed autostart entry" }
    if (Test-Path $InstallDir) { Remove-Item $InstallDir -Recurse -Force; Write-Host "Removed $InstallDir" }
    Write-Host "TwinDesk Native uninstalled. Your data in $env:APPDATA\TwinDeskNative was kept."
    exit 0
}

if ([string]::IsNullOrWhiteSpace($Source)) {
    $repo = Split-Path -Parent $PSScriptRoot
    $candidates = @(
        (Join-Path $repo "native\target\release\twindesk-native.exe"),
        (Join-Path $repo "dist\twindesk-native.exe")
    )
    $dist = Join-Path $repo "dist"
    if (Test-Path $dist) {
        $found = Get-ChildItem $dist -Recurse -Filter "twindesk-native.exe" -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($found) { $candidates = @($found.FullName) + $candidates }
    }
    foreach ($c in $candidates) { if (Test-Path $c) { $Source = $c; break } }
}
if ([string]::IsNullOrWhiteSpace($Source) -or -not (Test-Path $Source)) {
    Write-Error "twindesk-native.exe not found. Build it (cd native; cargo build --release) or pass -Source <path to exe>."
    exit 1
}

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Copy-Item $Source (Join-Path $InstallDir "twindesk-native.exe") -Force
$srcDir = Split-Path -Parent $Source
foreach ($extra in @("LICENSE", "THIRD_PARTY_NOTICES")) {
    $p = Join-Path $srcDir $extra
    if (Test-Path $p) { Copy-Item $p (Join-Path $InstallDir $extra) -Force }
}
$exe = Join-Path $InstallDir "twindesk-native.exe"
Write-Host "Installed to $exe"

New-Item -ItemType Directory -Force -Path $StartMenu | Out-Null
$shell = New-Object -ComObject WScript.Shell
$lnk = $shell.CreateShortcut($Shortcut)
$lnk.TargetPath = $exe
$lnk.WorkingDirectory = $InstallDir
$lnk.Description = "TwinDesk Native - low-RAM TwinDesk"
$lnk.Save()
Write-Host "Start Menu shortcut: $Shortcut"

if ($Autostart) {
    New-Item -Path $RunKey -Force | Out-Null
    Set-ItemProperty -Path $RunKey -Name $RunValue -Value "`"$exe`" --hidden"
    Write-Host "Autostart enabled (hidden in tray). Remove with -Uninstall."
}

Write-Host "Done. TwinDesk Native is unsigned, so SmartScreen may warn on first launch: More info -> Run anyway."

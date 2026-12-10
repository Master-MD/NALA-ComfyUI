# NALA-ComfyUI-RS Windows 10/11 Portable Installer (0% Python)
param(
  [switch]$ThinClient,
  [int]$Port = 18188
)
$ErrorActionPreference = "Stop"
$Dest = Join-Path $env:LOCALAPPDATA "NALA-ComfyUI-RS"
New-Item -ItemType Directory -Force -Path $Dest | Out-Null
$ExeSrc = Join-Path $PSScriptRoot "NALA-ComfyUI-RS.exe"
if (-not (Test-Path $ExeSrc)) {
  $ExeSrc = Join-Path $PSScriptRoot "target\x86_64-pc-windows-gnu\release\nala-comfyui-rs.exe"
}
Copy-Item $ExeSrc (Join-Path $Dest "NALA-ComfyUI-RS.exe") -Force
Write-Host "Installed NALA-ComfyUI-RS Portable to $Dest"
if ($ThinClient) {
  Write-Host "Start 0W Thin-Client: & '$Dest\NALA-ComfyUI-RS.exe' --serve --thin-client --port $Port"
} else {
  Write-Host "Start Studio: & '$Dest\NALA-ComfyUI-RS.exe' --serve --port $Port"
}

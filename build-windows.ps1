# Build Neo untuk Windows (jalankan di PowerShell pada Windows)
$ErrorActionPreference = "Stop"
cargo build --release
Write-Host "Binary: target\release\neo.exe"

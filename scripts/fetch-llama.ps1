# Windows: downloads llama-server (Vulkan) and its DLLs where Tauri expects them.
# Usage:  powershell -ExecutionPolicy Bypass -File scripts\fetch-llama.ps1
# ASCII only: Windows PowerShell 5.1 misreads UTF-8 files without a BOM.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$build = if ($env:LLAMA_BUILD) { $env:LLAMA_BUILD } else { 'b12843' }
$knownHash = @{ 'b12843' = '36c21a6f74695b573a9099cc78073d2b880e01c71faf43414c2bc3c1dea90826' }
$root = Split-Path -Parent $PSScriptRoot
$binDir = Join-Path $root 'src-tauri\binaries'
$libDir = Join-Path $root 'src-tauri\resources\llama-libs'
$sidecar = Join-Path $binDir 'ai-transkrypt-llama-server-x86_64-pc-windows-msvc.exe'
$archive = "llama-$build-bin-win-vulkan-x64.zip"
$url = "https://github.com/ggml-org/llama.cpp/releases/download/$build/$archive"

$tmp = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    Write-Host "==> Downloading $archive"
    $zip = Join-Path $tmp $archive
    Invoke-WebRequest -Uri $url -OutFile $zip -UseBasicParsing
    if ($knownHash.ContainsKey($build)) {
        if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne $knownHash[$build]) { throw "Checksum mismatch: $archive" }
    }
    $out = Join-Path $tmp 'unpacked'
    Expand-Archive -Path $zip -DestinationPath $out
    $server = Get-ChildItem $out -Recurse -Filter 'llama-server.exe' | Select-Object -First 1
    if (-not $server) { throw "llama-server.exe not found in $archive" }

    New-Item -ItemType Directory -Force -Path $binDir, $libDir | Out-Null
    Get-ChildItem $libDir -Filter '*.dll' | Remove-Item -Force
    Copy-Item $server.FullName $sidecar -Force
    # Skip DLLs that belong to other tools (bench, cli, quantize...).
    Get-ChildItem $server.DirectoryName -Filter '*.dll' |
        Where-Object { $_.Name -notlike '*-impl.dll' -or $_.Name -eq 'llama-server-impl.dll' } |
        Copy-Item -Destination $libDir
} finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

# Quick test: version and devices (stderr is normal output here).
Push-Location $libDir
try {
    $env:PATH = "$libDir;$env:PATH"
    $ErrorActionPreference = 'Continue'
    & $sidecar --version 2>&1 | ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) { throw "llama-server does not start (exit code $LASTEXITCODE)" }
    & $sidecar --list-devices 2>&1 | ForEach-Object { "$_" }
} finally { Pop-Location }
Write-Host "==> Sidecar: $sidecar"

param(
    [string]$Manifest = "rinstaller.toml",
    [string]$OutDir = "dist-rinstaller",
    [string]$Target = "",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$RootDir = Split-Path -Parent $PSScriptRoot

$Rpack = Join-Path $RootDir "target\release\rpack.exe"
$Stub = Join-Path $RootDir "target\release\rinstaller-stub.exe"
$Control = Join-Path $RootDir "target\release\rinstaller-control.exe"

if (-not $SkipBuild) {
    Write-Host "[rInstaller] Building release toolchain..."
    cargo build --manifest-path (Join-Path $RootDir "Cargo.toml") --release -p rinstaller-packer
    cargo build --manifest-path (Join-Path $RootDir "Cargo.toml") --release -p rinstaller-stub -p rinstaller-control --features gui
}

$ArgsList = @(
    "build",
    "--manifest", $Manifest,
    "--out-dir", $OutDir,
    "--stub", $Stub,
    "--control", $Control
)

if ($Target -ne "") {
    $ArgsList += @("--target", $Target)
}

Write-Host "[rInstaller] Packaging $Manifest -> $OutDir ..."
& $Rpack @ArgsList
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}
Write-Host "[rInstaller] Done. Artifacts written to $OutDir"

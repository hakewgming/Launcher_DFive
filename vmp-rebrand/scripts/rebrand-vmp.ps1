#!/usr/bin/env pwsh
<#
.SYNOPSIS
    Clones https://github.com/v-mp/vmp.git and applies DFive branding to LauncherConfig.h.
.EXAMPLE
    .\rebrand-vmp.ps1 -BrandName "DFive" -Protocol "dfive" -UpdaterUrl "https://cdn.dfive.vn/updates"
#>
param(
    [string]$RepoUrl = "https://github.com/v-mp/vmp.git",
    [string]$TargetDir = "$PSScriptRoot\..\vmp-src",
    [string]$BrandName = "DFive",
    [string]$Protocol = "dfive",
    [string]$UpdaterUrl = "https://cdn.dfive.vn/updates"
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path $TargetDir)) {
    Write-Host "[DFive] Cloning v-mp/vmp into $TargetDir ..." -ForegroundColor Cyan
    git clone --depth 1 $RepoUrl $TargetDir
} else {
    Write-Host "[DFive] Found existing source at $TargetDir" -ForegroundColor Yellow
}

$configPath = Join-Path $TargetDir "code\client\launcher\LauncherConfig.h"
if (-not (Test-Path $configPath)) {
    throw "Could not find $configPath"
}

$content = Get-Content -Path $configPath -Raw
$content = $content -replace 'https://cdn\.vmp\.ir/updates', $UpdaterUrl
$content = $content -replace '#define PRODUCT_NAME L"VMP"', "#define PRODUCT_NAME L`"$BrandName`""
$content = $content -replace '#define LINK_PROTOCOL L"vmp"', "#define LINK_PROTOCOL L`"$Protocol`""

Set-Content -Path $configPath -Value $content -Encoding UTF8
Write-Host "[DFive] Successfully rebranded LauncherConfig.h -> $BrandName ($Protocol://, $UpdaterUrl)" -ForegroundColor Green
Write-Host "[DFive] Next steps on Windows (Visual Studio 2022 + C++ workload):" -ForegroundColor Cyan
Write-Host "  cd $TargetDir"
Write-Host "  .\fxd.ps1 gen -game five"
Write-Host "  .\fxd.ps1 build -game five"

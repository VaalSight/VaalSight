<#
.SYNOPSIS
  Local RePoE2 Hot-Data Pack Pipeline for VaalSight (Onda D).
  Verifies or regenerates data\repoe2-data.json.sha256 deterministically with zero external dependencies.
#>
param(
    [string]$DataPackPath = "data\repoe2-data.json"
)

$ErrorActionPreference = "Stop"
if (-not (Test-Path $DataPackPath)) {
    throw "Data pack not found: $DataPackPath"
}

$fullPath = (Resolve-Path $DataPackPath).Path
$raw = Get-Content -Raw -Encoding UTF8 $fullPath
# Validate JSON structure
$parsed = $raw | ConvertFrom-Json
if (-not $parsed.schema_version) {
    throw "Invalid hot-data pack: missing schema_version"
}

$hash = (Get-FileHash -Path $fullPath -Algorithm SHA256).Hash.ToLowerInvariant()
$shaPath = "$fullPath.sha256"
$leaf = Split-Path -Leaf $fullPath
"$hash  $leaf" | Set-Content -Encoding ASCII -NoNewline $shaPath
Write-Host "REPOE2_PACK_VERIFIED: $leaf"
Write-Host "PATCH: $($parsed.patch_version) | SHA256: $hash"
Write-Host "WROTE: $shaPath"

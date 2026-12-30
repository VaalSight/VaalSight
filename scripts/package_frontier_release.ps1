$ErrorActionPreference = "Stop"
$Root = "C:\Users\Administrador\OneDrive\Documentos\My Games\Path of Exile 2\poe2-companion"
$ExeSrc = Join-Path $Root "vaalsight-rs\target\release\VaalSight.exe"
$DistDir = Join-Path $Root "dist"
$AuditDir = Join-Path $DistDir "visual_audit_frontier"

Get-Process -Name "VaalSight" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300

if (-not (Test-Path $ExeSrc)) { throw "Missing release exe: $ExeSrc" }
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
New-Item -ItemType Directory -Force -Path $AuditDir | Out-Null

# 1. Copy compiled portable exe to dist deliverables
$SetupExe = Join-Path $DistDir "VaalSight-v5.0.0-Setup.exe"
Copy-Item -Force $ExeSrc $SetupExe

# 2. Copy verified hot-data pack into dist\data
$DistData = Join-Path $DistDir "data"
New-Item -ItemType Directory -Force -Path $DistData | Out-Null
Copy-Item -Force (Join-Path $Root "data\repoe2-data.json") (Join-Path $DistData "repoe2-data.json")
Copy-Item -Force (Join-Path $Root "data\repoe2-data.json.sha256") (Join-Path $DistData "repoe2-data.json.sha256")

# 3. Generate all 18 visual audit screenshots (BMP -> PNG)
& $ExeSrc --visual-test $AuditDir | Out-Null

Add-Type -AssemblyName System.Drawing
$bmps = Get-ChildItem -Path $AuditDir -Filter "*.bmp" | Sort-Object Name
foreach ($b in $bmps) {
    $pngPath = [System.IO.Path]::ChangeExtension($b.FullName, ".png")
    $img = [System.Drawing.Image]::FromFile($b.FullName)
    $img.Save($pngPath, [System.Drawing.Imaging.ImageFormat]::Png)
    $img.Dispose()
    Remove-Item -Force $b.FullName
}

# 4. Compute SHA-256 and exact file sizes
$sha = (Get-FileHash -Path $SetupExe -Algorithm SHA256).Hash.ToLower()
$sizeBytes = (Get-Item $SetupExe).Length
$sizeKB = [math]::Round($sizeBytes / 1024, 1)
$pngs = Get-ChildItem -Path $AuditDir -Filter "*.png" | Sort-Object Name

$shaLine = "$sha  VaalSight-v5.0.0-Setup.exe"
Set-Content -Path (Join-Path $DistDir "SHA256SUMS.txt") -Value $shaLine -Encoding ASCII

Write-Output "PACKAGED_EXE_BYTES: $sizeBytes ($sizeKB KB)"
Write-Output "PACKAGED_EXE_SHA256: $sha"
Write-Output "AUDIT_PNG_COUNT: $($pngs.Count)"
foreach ($p in $pngs) {
    Write-Output "  PNG: $($p.Name) ($($p.Length) bytes)"
}

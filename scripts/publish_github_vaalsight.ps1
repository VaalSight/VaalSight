param(
    [string]$RepoName = "VaalSight",
    [switch]$Private
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $RepoRoot

function Resolve-GitExe {
    $cmd = Get-Command git -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $candidates = @(
        "C:\Program Files\Git\cmd\git.exe",
        "C:\Program Files\Git\bin\git.exe",
        "C:\Program Files (x86)\Git\cmd\git.exe",
        (Join-Path $env:LOCALAPPDATA "Programs\Git\cmd\git.exe")
    )
    foreach ($p in $candidates) {
        if (Test-Path $p) {
            $dir = Split-Path $p -Parent
            $env:PATH = "$dir;$env:PATH"
            return $p
        }
    }
    return $null
}

$gitExe = Resolve-GitExe
if (-not $gitExe) {
    Write-Host "==> Git not found in PATH. Installing Git for Windows via winget..." -ForegroundColor Yellow
    winget install --id Git.Git -e --source winget --accept-package-agreements --accept-source-agreements
    $gitExe = Resolve-GitExe
    if (-not $gitExe) {
        throw "Git was installed but not found yet. Close and reopen PowerShell, then re-run this script."
    }
}
Write-Host "==> Using Git: $gitExe" -ForegroundColor Green

Write-Host "==> Checking GitHub CLI authentication..." -ForegroundColor Cyan
gh auth status | Out-Host
gh auth setup-git | Out-Null

$Owner = (gh api user --jq ".login").Trim()
if (-not $Owner) {
    throw "Could not detect authenticated GitHub username via 'gh api user'."
}
$RepoUrl = "https://github.com/$Owner/$RepoName"
Write-Host "==> Target GitHub repository: $RepoUrl" -ForegroundColor Green

Write-Host "==> Syncing packaging manifests (Scoop, WinGet, Homebrew) with $RepoUrl..." -ForegroundColor Cyan
& (Join-Path $PSScriptRoot "set_release_repo.ps1") -RepoUrl $RepoUrl

if (-not (Test-Path (Join-Path $RepoRoot ".git"))) {
    Write-Host "==> Initializing clean Git repository on branch 'main'..." -ForegroundColor Cyan
    & $gitExe init -b main
}

$curName = (& $gitExe config user.name 2>$null)
if (-not $curName) {
    & $gitExe config user.name $Owner
}
$curEmail = (& $gitExe config user.email 2>$null)
if (-not $curEmail) {
    & $gitExe config user.email "$Owner@users.noreply.github.com"
}

& $gitExe add .
$status = & $gitExe status --porcelain
if ($status) {
    & $gitExe commit -m "Release VaalSight v1.0.0 (0% GPU/VRAM, 0 crates, <950 KB, Multi-OS, SLSA L3)"
}

$visFlag = if ($Private) { "--private" } else { "--public" }
$exists = $true
try {
    gh repo view "$Owner/$RepoName" 2>$null | Out-Null
    if ($LASTEXITCODE -ne 0) { $exists = $false }
} catch {
    $exists = $false
}

if (-not $exists) {
    Write-Host "==> Creating GitHub repository $Owner/$RepoName ($visFlag) and pushing main..." -ForegroundColor Cyan
    gh repo create $RepoName $visFlag --description "Native Rust 0% GPU/VRAM Path of Exile 2 (1.0+) Overlay & Command Deck (<950 KB, 0 crates, 100% GGG ToS)" --source . --remote origin --push
} else {
    Write-Host "==> Repository $Owner/$RepoName already exists; pushing main..." -ForegroundColor Yellow
    $hasOrigin = (& $gitExe remote 2>$null) -contains "origin"
    if (-not $hasOrigin) {
        & $gitExe remote add origin "$RepoUrl.git"
    }
    & $gitExe push -u origin main
}

Write-Host "==> Creating and pushing tag v1.0.0 to trigger Multi-OS SLSA L3 + SBOM Release..." -ForegroundColor Cyan
& $gitExe tag -f v1.0.0
& $gitExe push -f origin v1.0.0

Write-Host ""
Write-Host "DONE! Repository live at: $RepoUrl" -ForegroundColor Green
Write-Host "Optional: Upload assets\vaalsight.png as Social Preview in $RepoUrl/settings" -ForegroundColor Yellow

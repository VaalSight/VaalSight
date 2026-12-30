param(
    [string]$Repo = "VaalSight/VaalSight"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $RepoRoot

Write-Host "==> Configuring topics, Issues & Discussions on $Repo..." -ForegroundColor Cyan
gh repo edit $Repo `
    --enable-issues `
    --enable-discussions `
    --add-topic "path-of-exile-2" `
    --add-topic "poe2" `
    --add-topic "poe2-overlay" `
    --add-topic "rust" `
    --add-topic "zero-dependencies" `
    --add-topic "win32" `
    --add-topic "macos" `
    --add-topic "linux" `
    --add-topic "steam-deck" `
    --add-topic "gplv3"

Write-Host "==> Creating structured GitHub Issue labels..." -ForegroundColor Cyan
$labels = @(
    @{ name = "triage";          color = "D4C5F9"; desc = "Needs initial triage" },
    @{ name = "windows";         color = "0078D4"; desc = "Windows 10/11 native overlay" },
    @{ name = "macos";           color = "555555"; desc = "macOS 13+ Apple Silicon Metal" },
    @{ name = "linux-steamdeck"; color = "E95420"; desc = "Linux X11/Wayland & Steam Deck Proton" },
    @{ name = "trade2";          color = "D4AF37"; desc = "Trade 2 API, poe.ninja & anti-scam" },
    @{ name = "ggg-tos";         color = "B60205"; desc = "GGG Terms of Use compliance" }
)
foreach ($l in $labels) {
    gh label create $l.name --repo $Repo --color $l.color --description $l.desc --force | Out-Null
}

Write-Host "==> Pushing post-release docs (SignPath guide, CONTRIBUTING, PR template) to main..." -ForegroundColor Cyan
$gitCmd = Get-Command git -ErrorAction SilentlyContinue
$gitExe = if ($gitCmd) { $gitCmd.Source } else { "C:\Program Files\Git\cmd\git.exe" }
if (Test-Path $gitExe) {
    & $gitExe add docs/SIGNPATH_APPLICATION.md CONTRIBUTING.md .github/PULL_REQUEST_TEMPLATE.md scripts/configure_github_repo.ps1
    $st = & $gitExe status --porcelain
    if ($st) {
        & $gitExe commit -m "Add SignPath Foundation signing guide, CONTRIBUTING.md, PR template, and GitHub repo setup"
        & $gitExe push origin main
    }
}

Write-Host "==> Checking GitHub Actions v1.0.0 release workflow status..." -ForegroundColor Cyan
gh run list --repo $Repo --limit 3 | Out-Host

Write-Host ""
Write-Host "Post-publication setup complete for $Repo!" -ForegroundColor Green
Write-Host "Next optional steps:" -ForegroundColor Yellow
Write-Host "  1. Upload vaalsight_social_preview.png in Settings -> General -> Social preview"
Write-Host "  2. Apply for free Windows Authenticode signing using docs\SIGNPATH_APPLICATION.md"

param(
    [Parameter(Mandatory = $true)]
    [string]$OrgName,
    [string]$RepoName = "VaalSight"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $RepoRoot

$gitCmd = Get-Command git -ErrorAction SilentlyContinue
$gitExe = if ($gitCmd) { $gitCmd.Source } else { "C:\Program Files\Git\cmd\git.exe" }
if (-not (Test-Path $gitExe)) {
    throw "git.exe not found."
}

$Slug = "$OrgName/$RepoName"
$RepoUrl = "https://github.com/$Slug"

Write-Host "==> Updating local git remote 'origin' to $RepoUrl.git..." -ForegroundColor Cyan
& $gitExe remote set-url origin "$RepoUrl.git"

Write-Host "==> Updating packaging manifests (Scoop, WinGet, Homebrew)..." -ForegroundColor Cyan
& (Join-Path $PSScriptRoot "set_release_repo.ps1") -RepoUrl $RepoUrl

Write-Host "==> Updating SignPath guide and repo config script to $Slug..." -ForegroundColor Cyan
foreach ($rel in @("docs\SIGNPATH_APPLICATION.md", "scripts\configure_github_repo.ps1")) {
    $full = Join-Path $RepoRoot $rel
    if (Test-Path $full) {
        $txt = Get-Content -Raw -Path $full
        $txt = $txt -replace "Drescch/VaalSight", $Slug
        Set-Content -NoNewline -Path $full -Value $txt
    }
}

Write-Host "==> Committing CI fix + Organization URLs and pushing main + v1.0.0..." -ForegroundColor Cyan
& $gitExe add .github/workflows/release.yml .github/workflows/slsa-build-reusable.yml packaging/ docs/SIGNPATH_APPLICATION.md scripts/configure_github_repo.ps1 scripts/sync_after_org_transfer.ps1
$st = & $gitExe status --porcelain
if ($st) {
    & $gitExe commit -m "Transfer repository metadata to $Slug and fix Actions workflow"
}
& $gitExe push origin main
& $gitExe tag -f v1.0.0
& $gitExe push -f origin v1.0.0

Write-Host ""
Write-Host "DONE! Organization repo synced and v1.0.0 CI triggered at: $RepoUrl" -ForegroundColor Green

param(
    [string]$Repo = "VaalSight/VaalSight"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $RepoRoot

$gitCmd = Get-Command git -ErrorAction SilentlyContinue
$gitExe = if ($gitCmd) { $gitCmd.Source } else { "C:\Program Files\Git\cmd\git.exe" }
if (Test-Path $gitExe) {
    Write-Host "==> Committing bilingual README, llms.txt, launch posts & community script..." -ForegroundColor Cyan
    & $gitExe add README.md README.pt-BR.md llms.txt docs/LAUNCH_POSTS.md scripts/seed_community_issues.ps1
    $st = & $gitExe status --porcelain
    if ($st) {
        & $gitExe commit -m "Add English/PT-BR bilingual README, llms.txt for AI/SEO, and community launch kit"
        & $gitExe push origin main
    }
}

Write-Host "==> Ensuring 'good first issue' label exists on $Repo..." -ForegroundColor Cyan
gh label create "good first issue" --repo $Repo --color "7057FF" --description "Good for newcomers and first-time contributors" --force | Out-Null

$existingTitles = @(gh issue list --repo $Repo --limit 50 --json title --jq ".[].title")

$issues = @(
    @{
        title = '[Feature]: Add community translations (ES, DE, FR, KO, ZH) to i18n.rs'
        labels = 'enhancement,good first issue'
        body = 'VaalSight currently supports live EN-US and PT-BR switching via F10 (`vaalsight-rs/src/i18n.rs`). We welcome native-speaker PRs adding Spanish, German, French, Korean, or Chinese UI strings while keeping zero external crates and passing `cargo test --locked`.'
    },
    @{
        title = '[Testing]: macOS 13+ Apple Silicon & Linux / Steam Deck field reports (v1.0.0)'
        labels = 'macos,linux-steamdeck,good first issue'
        body = 'Help us validate v1.0.0 across native macOS Metal (`VaalSight-macOS-arm64`) and Linux/Steam Deck Proton (`VaalSight-Linux-x64`)! Please comment with your OS/compositor (macOS version, Hyprland/Sway/KDE/X11/SteamOS), whether `Client.txt` auto-detected cleanly, and any overlay or clipboard issues.'
    },
    @{
        title = '[Feature]: Additional PoE 2 1.0.1+ Waystone & Vendor 50-char Regex presets'
        labels = 'enhancement,good first issue'
        body = 'Suggest high-value 50-character Waystone danger filters or Vendor speedrun regex presets for `vaalsight-rs/src/poe2.rs`. All regexes must stay strictly <= 50 characters for the in-game PoE 2 search bar.'
    },
    @{
        title = '[Testing]: Ultrawide (21:9 / 32:9) & High-DPI (150%-200%) HUD placement feedback'
        labels = 'windows,good first issue'
        body = 'Share screenshots or feedback if any HUD card, Command Deck tab, or Campaign/Atlas Zone Bar overlaps the native PoE 2 tooltip on your monitor resolution or Windows DPI scaling.'
    }
)

foreach ($iss in $issues) {
    if ($existingTitles -contains $iss.title) {
        Write-Host "  [skip] Already exists: $($iss.title)" -ForegroundColor DarkGray
    } else {
        Write-Host "  [create] $($iss.title)" -ForegroundColor Green
        gh issue create --repo $Repo --title $iss.title --label $iss.labels --body $iss.body | Out-Null
    }
}

Write-Host ""
Write-Host "DONE! SEO/LLM docs pushed and 4 starter community issues created on $Repo." -ForegroundColor Green

param(
    [Parameter(Mandatory = $true)]
    [string]$RepoUrl
)

$clean = $RepoUrl.TrimEnd('/')
$base = "$clean/releases/download"
$files = @(
    "packaging\scoop\vaalsight.json",
    "packaging\winget\VaalSight.yaml",
    "packaging\homebrew\vaalsight.rb"
)

foreach ($f in $files) {
    if (Test-Path $f) {
        $text = Get-Content -Raw -Encoding UTF8 $f
        $text = $text.Replace("<RELEASE_REPO_URL>", $clean).Replace("<RELEASE_BASE_URL>", $base)
        Set-Content -NoNewline -Encoding UTF8 $f $text
        Write-Host "Updated $f -> $clean"
    }
}

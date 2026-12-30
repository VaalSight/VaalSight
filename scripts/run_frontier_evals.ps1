$ErrorActionPreference = "Stop"
$root = "C:\Users\Administrador\OneDrive\Documentos\My Games\Path of Exile 2\poe2-companion"

# 1. Generate SHA-256 for data\repoe2-data.json
$dh = (Get-FileHash "$root\data\repoe2-data.json" -Algorithm SHA256).Hash.ToLower()
Set-Content -Path "$root\data\repoe2-data.json.sha256" -Value "$dh  repoe2-data.json" -NoNewline

# 2. Lock evals_v4 harness if not yet locked
$lockV4 = "$root\evals_v4\harness_v4.sha256"
if (-not (Test-Path $lockV4)) {
    $h1 = (Get-FileHash "$root\evals_v4\cases_train.json" -Algorithm SHA256).Hash.ToLower()
    $h2 = (Get-FileHash "$root\evals_v4\cases_test.json" -Algorithm SHA256).Hash.ToLower()
    $h3 = (Get-FileHash "$root\evals_v4\eval_runner_v4.ps1" -Algorithm SHA256).Hash.ToLower()
    Set-Content -Path $lockV4 -Value "$h1  cases_train.json`n$h2  cases_test.json`n$h3  eval_runner_v4.ps1"
}

# 3. Run evals_v4 (Frontier 3-front suite)
& "$root\evals_v4\eval_runner_v4.ps1" -RoundName "round1_v4_frontier"

# 4. Run evals_v3 (Regression Lock: 48/48 Train + 30/30 Held-Out Test)
& "$root\evals_v3\eval_runner_v3.ps1" -RoundName "round7_v3_frontier_regression"

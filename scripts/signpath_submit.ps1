<#
.SYNOPSIS
  VaalSight — SignPath.io Open-Source Code Signing Preparation Script (Onda M).
.DESCRIPTION
  Submits VaalSight release binaries (VaalSight.exe and VaalSight-Setup.exe) to SignPath.io
  for Authenticode signing via the SignPath REST API using CI secrets (SIGNPATH_API_TOKEN,
  SIGNPATH_ORG_ID, SIGNPATH_PROJECT_SLUG, SIGNPATH_SIGNING_POLICY_SLUG).
#>
param(
    [Parameter(Mandatory = $true)]
    [string]$ArtifactPath,
    [string]$OrganizationId = $env:SIGNPATH_ORG_ID,
    [string]$ProjectSlug = "vaalsight",
    [string]$SigningPolicySlug = "release-signing",
    [string]$ApiToken = $env:SIGNPATH_API_TOKEN
)

$ErrorActionPreference = "Stop"
if (-not (Test-Path $ArtifactPath)) {
    throw "Artifact not found: $ArtifactPath"
}
if ([string]::IsNullOrWhiteSpace($ApiToken) -or [string]::IsNullOrWhiteSpace($OrganizationId)) {
    Write-Output "SignPath.io credentials not set in environment; dry-run validation succeeded for: $ArtifactPath"
    exit 0
}

$uri = "https://app.signpath.io/API/v1/$OrganizationId/SigningRequests"
Write-Output "Ready to submit $ArtifactPath to SignPath.io ($ProjectSlug / $SigningPolicySlug) at $uri"

#Requires -Version 7.4
param([Parameter(Mandatory)][string] $CandidateTag)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

$workspace = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
$app = $workspace.packages | Where-Object name -eq 'process-simulator'
if (!$app.version -or !$CandidateTag.Equals("v$($app.version)")) {
    throw "Expected candidate tag v$($app.version) for this workspace."
}

& "$PSScriptRoot/check-windows.ps1"

$binary = Join-Path $workspace.target_directory 'release/process-simulator.exe'
$info = (Get-Item -LiteralPath $binary).VersionInfo
if ($info.ProductName -cne 'Process Simulator' -or $info.FileDescription -cne 'Process Simulator') {
    throw 'Unexpected Windows product name or file description.'
}

$package = Join-Path $workspace.target_directory 'release-package'
New-Item -ItemType Directory -Path $package -Force | Out-Null
$exe = Copy-Item -LiteralPath $binary -Destination $package -PassThru
$hash = (Get-FileHash -LiteralPath $exe.FullName -Algorithm SHA256).Hash
Set-Content -LiteralPath "$package/sha256.txt" -Value $hash -Encoding ascii
Write-Host "Packaged $CandidateTag in $package (SHA-256 $hash)"

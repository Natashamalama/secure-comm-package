# PowerShell script to create a distributable ZIP of SecureComm

$ErrorActionPreference = 'Stop'

# Get version from core/Cargo.toml
$version = "unknown"
$coreCargo = Get-Content "core/Cargo.toml"
foreach ($line in $coreCargo) {
    if ($line -match '^version\s*=\s*"([^"]+)"') {
        $version = $Matches[1]
        break
    }
}

# 1. Generate documentation before packaging
Write-Host "Generating documentation..."
$docScript = Join-Path $PSScriptRoot 'docs/GENERATE_DOCS.ps1'
if (Test-Path $docScript) {
    powershell -ExecutionPolicy Bypass -File $docScript
} else {
    Write-Host "Documentation script not found. Skipping doc generation."
}

$zipName = "SecureComm_Release_v$version.zip"
$releaseDir = "_release_tmp"

# Clean up any previous temp dir
if (Test-Path $releaseDir) { Remove-Item -Recurse -Force $releaseDir }
New-Item -ItemType Directory -Path $releaseDir | Out-Null

# Copy core, capi, bindings, build/Release DLLs, docs, and examples
$include = @("core", "capi", "bindings", "build/Release", "examples", "README.md", "TUTORIAL.md", "PACKAGING.md", "LICENSE", "docs")
foreach ($item in $include) {
    if (Test-Path $item) {
        Copy-Item $item -Destination $releaseDir -Recurse -Force
    }
}

# Optionally inject version into docs/demo.html
$demoHtml = Join-Path $releaseDir "docs/demo.html"
if (Test-Path $demoHtml) {
    $content = Get-Content $demoHtml -Raw
    $newContent = $content -replace '(<title>SecureComm Demo & Overview</title>)', "`$1`n    <meta name=`"version`" content=`"$version`">"
    Set-Content $demoHtml $newContent
}

# Create the ZIP
if (Test-Path $zipName) { Remove-Item $zipName }
Compress-Archive -Path $releaseDir\* -DestinationPath $zipName

# Clean up temp dir
Remove-Item -Recurse -Force $releaseDir

Write-Host "Release package created: $zipName (version $version)"

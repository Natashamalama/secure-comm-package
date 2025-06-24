# PowerShell script to copy SecureComm DLLs to all binding output directories with version stamping and robust checks

$ErrorActionPreference = 'Stop'

# Get absolute root path
$root = Split-Path -Parent $MyInvocation.MyCommand.Definition

# Get version from core/Cargo.toml
$cargoToml = Join-Path $root 'core/Cargo.toml'
$version = (Select-String -Path $cargoToml -Pattern '^version\s*=\s*"([^"]+)"' | ForEach-Object {
    if ($_ -match 'version\s*=\s*"([^"]+)"') { $matches[1] }
})
if (-not $version) { $version = 'unknown' }

$src = Join-Path $root 'build/Release'
$dlls = @('secure_comm_capi.dll', 'secure_comm_core.dll')

$targets = @(
    'bindings/nodejs/',
    'bindings/python/',
    'bindings/csharp/examples/ConsoleApp/'
)

$copied = @()
$skipped = @()

foreach ($dll in $dlls) {
    $srcDll = Join-Path $src $dll
    if (-not (Test-Path $srcDll)) {
        Write-Warning "Source DLL not found: $srcDll. Skipping."
        $skipped += $dll
        continue
    }
    foreach ($target in $targets) {
        $dest = Join-Path $root $target
        if (-not (Test-Path $dest)) {
            Write-Warning "Target directory does not exist: $dest. Creating."
            New-Item -ItemType Directory -Path $dest -Force | Out-Null
        }
        $destDll = Join-Path $dest $dll
        Write-Host "Copying $dll to $destDll"
        Copy-Item -Path $srcDll -Destination $destDll -Force
        $copied += "$dll -> $dest"
    }
}

Write-Host "\nAll DLLs copy operation complete."
Write-Host "SecureComm version: $version"
if ($copied.Count -gt 0) {
    Write-Host "Copied:"
    $copied | ForEach-Object { Write-Host "  $_" }
}
if ($skipped.Count -gt 0) {
    Write-Warning "Some DLLs were not found and skipped: $($skipped -join ', ')"
}

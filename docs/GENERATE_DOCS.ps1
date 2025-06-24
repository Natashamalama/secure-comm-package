# PowerShell script to generate and collect HTML documentation for SecureComm

# Get project root (directory containing this script's parent)
$projectRoot = (Resolve-Path "$PSScriptRoot\..\").Path

# 1. Generate Doxygen docs for C API
$Doxyfile = Join-Path $projectRoot "capi/include/Doxyfile"
$doxygenInstalled = $false
try {
    $null = & doxygen --version 2>$null
    $doxygenInstalled = $true
} catch {
    $doxygenInstalled = $false
}

if (Test-Path $Doxyfile) {
    if ($doxygenInstalled) {
        Write-Host "Generating Doxygen docs..."
        Push-Location (Join-Path $projectRoot "capi/include")
        doxygen Doxyfile
        Pop-Location
    } else {
        Write-Host "ERROR: Doxygen is not installed or not in PATH. Please install Doxygen to generate C API docs."
    }
} else {
    Write-Host "Doxyfile not found. Please create one in capi/include/."
}

# 2. Generate Rust docs (from project root, with pal_libc_mem feature)
Write-Host "Generating Rust docs..."
Push-Location $projectRoot
cargo doc --no-deps --features pal_libc_mem
Pop-Location

# 3. Copy Rust docs to docs/rust
$rustDocSrc = Join-Path $projectRoot "target/doc"
$rustDocDst = Join-Path $PSScriptRoot "rust"
if (Test-Path $rustDocDst) { Remove-Item -Recurse -Force $rustDocDst }
if (Test-Path $rustDocSrc) {
    Copy-Item $rustDocSrc -Destination $rustDocDst -Recurse -Force
    Write-Host "Rust docs copied to docs/rust."
} else {
    Write-Host "Rust docs not found. Please check for errors above."
}

Write-Host "Documentation generated. See docs/demo.html for the demo page."

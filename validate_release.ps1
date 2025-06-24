# PowerShell script to validate SecureComm release by running example apps in each binding

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $MyInvocation.MyCommand.Definition

$results = @()

function Invoke-Step {
    param(
        [string]$Name,
        [string]$Exe,
        [string[]]$CommandArgs,
        [string]$WorkingDir
    )
    Write-Host "\n=== $Name ==="
    Push-Location $WorkingDir
    try {
        $p = Start-Process -FilePath $Exe -ArgumentList $CommandArgs -NoNewWindow -Wait -PassThru -RedirectStandardOutput output.txt -RedirectStandardError error.txt
        $exitCode = $p.ExitCode
        $stdout = Get-Content output.txt -Raw
        $stderr = Get-Content error.txt -Raw
        if ($exitCode -eq 0) {
            $results += ($Name + ': SUCCESS')
            if ($stdout) { Write-Host $stdout }
        } else {
            $results += ($Name + ': FAILED')
            if ($stderr) { Write-Warning $stderr }
        }
    } catch {
        $results += ($Name + ': FAILED (Exception: ' + $_.Exception.Message + ')')
        Write-Warning ($Name + ': Exception: ' + $_.Exception.Message)
    }
    Remove-Item output.txt,error.txt -ErrorAction SilentlyContinue
    Pop-Location
}

# Node.js Example
$nodeExample = Join-Path $root 'bindings/nodejs/examples'
if (Test-Path $nodeExample) {
    # Use relative path for index.js
    Invoke-Step 'Node.js Example' 'node' @('.\index.js') $nodeExample
} else {
    Write-Warning 'Node.js example not found.'
    $results += 'Node.js Example: SKIPPED'
}

# Python Example
$pythonExample = Join-Path $root 'bindings/python/examples'
if (Test-Path $pythonExample) {
    $pythonExe = Get-Command python -ErrorAction SilentlyContinue
    if ($pythonExe) {
        Invoke-Step 'Python Example' 'python' @('example.py') $pythonExample
    } else {
        Write-Warning 'Python not found.'
        $results += 'Python Example: SKIPPED'
    }
} else {
    Write-Warning 'Python example not found.'
    $results += 'Python Example: SKIPPED'
}

# C# Example
$csExample = Join-Path $root 'bindings/csharp/examples/ConsoleApp'
if (Test-Path $csExample) {
    Invoke-Step 'C# Build' 'dotnet' @('build','-c','Release') $csExample
    Invoke-Step 'C# Run' 'dotnet' @('run','-c','Release') $csExample
} else {
    Write-Warning 'C# example not found.'
    $results += 'C# Example: SKIPPED'
}

Write-Host "\n=== Validation Summary ==="
$results | ForEach-Object { Write-Host $_ }

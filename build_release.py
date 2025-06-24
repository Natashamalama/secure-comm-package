#!/usr/bin/env python3
"""
Cross-platform SecureComm build/release script.
- Detects OS
- Runs build, copy, doc, and package steps for Windows, macOS, Linux
- Calls the right scripts/tools for each platform
"""
import os
import sys
import subprocess
import platform
from pathlib import Path

def run(cmd, shell=False, check=True, cwd=None):
    print(f"\n>>> {cmd if isinstance(cmd, str) else ' '.join(cmd)}")
    result = subprocess.run(cmd, shell=shell, check=check, cwd=cwd)
    return result.returncode

def main():
    root = Path(__file__).parent.resolve()
    os_name = platform.system().lower()
    print(f"Detected OS: {os_name}")

    # 1. Build Rust core and C API
    run(["cargo", "build", "--release", "--features", "pal_libc_mem"])
    run(["cmake", "-B", "build", "-S", "."])
    run(["cmake", "--build", "build", "--config", "Release"])

    # 2. Copy DLLs/shared libs to all bindings
    if os_name == "windows":
        run(["powershell", "-ExecutionPolicy", "Bypass", "-File", "copy_dlls_all.ps1"])
    else:
        run(["bash", "copy_dlls_all.sh"])

    # 3. Generate documentation
    run(["powershell", "-ExecutionPolicy", "Bypass", "-File", "docs/GENERATE_DOCS.ps1"] if os_name == "windows" else ["bash", "docs/GENERATE_DOCS.sh"])

    # 4. Package release
    if os_name == "windows":
        run(["powershell", "-ExecutionPolicy", "Bypass", "-File", "package_release.ps1"])
    else:
        run(["bash", "package_release.sh"])

    # 5. (Optional) Validate release
    if (root / "validate_release.ps1").exists():
        if os_name == "windows":
            run(["powershell", "-ExecutionPolicy", "Bypass", "-File", "validate_release.ps1"])
        else:
            print("[INFO] Validation script for non-Windows not implemented.")

    print("\n[OK] Build and release workflow complete.")

if __name__ == "__main__":
    main()

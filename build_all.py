#!/usr/bin/env python3
"""
SecureComm Build Script
Builds the entire SecureComm project in the correct order:
1. Rust core with required features
2. C API with CMake
3. Copy DLLs to all bindings
4. Install/build each language binding
"""

import os
import sys
import subprocess
import platform
from pathlib import Path

def run_command(cmd, cwd=None, shell=True):
    """Run a command and handle errors"""
    print(f"\n🔨 Running: {cmd}")
    if cwd:
        print(f"   In directory: {cwd}")
    
    try:
        result = subprocess.run(
            cmd, 
            shell=shell, 
            cwd=cwd, 
            check=True,
            capture_output=True,
            text=True
        )
        print(f"✅ Success")
        if result.stdout:
            print(f"   Output: {result.stdout.strip()}")
        return True
    except subprocess.CalledProcessError as e:
        print(f"❌ Error: {e}")
        if e.stdout:
            print(f"   Stdout: {e.stdout}")
        if e.stderr:
            print(f"   Stderr: {e.stderr}")
        return False

def main():
    """Main build process"""
    print("🚀 SecureComm Build Script")
    print("=" * 50)
    
    # Get the project root directory
    project_root = Path(__file__).parent.absolute()
    print(f"📁 Project root: {project_root}")
    
    # Check if we're in the right directory
    if not (project_root / "Cargo.toml").exists():
        print("❌ Error: Cargo.toml not found. Please run this script from the project root.")
        sys.exit(1)
    
    # Step 1: Build Rust core with required features
    print("\n📦 Step 1: Building Rust core...")
    if not run_command("cargo build --release --features pal_libc_mem", cwd=project_root):
        print("❌ Failed to build Rust core")
        sys.exit(1)
    
    # Step 2: Build C API with CMake
    print("\n🔧 Step 2: Building C API with CMake...")
    if not run_command("cmake -B build -S .", cwd=project_root):
        print("❌ Failed to configure CMake")
        sys.exit(1)
    
    if not run_command("cmake --build build --config Release", cwd=project_root):
        print("❌ Failed to build with CMake")
        sys.exit(1)
    
    # Step 3: Copy DLLs to all bindings
    print("\n📋 Step 3: Copying DLLs to all bindings...")
    system = platform.system()
    
    if system == "Windows":
        copy_script = project_root / "copy_dlls_all.ps1"
        if copy_script.exists():
            if not run_command(f"powershell -ExecutionPolicy Bypass -File {copy_script}", cwd=project_root):
                print("❌ Failed to copy DLLs with PowerShell script")
                sys.exit(1)
        else:
            print("⚠️  PowerShell copy script not found, skipping DLL copy")
    else:
        copy_script = project_root / "copy_dlls_all.sh"
        if copy_script.exists():
            if not run_command(f"bash {copy_script}", cwd=project_root):
                print("❌ Failed to copy DLLs with bash script")
                sys.exit(1)
        else:
            print("⚠️  Bash copy script not found, skipping DLL copy")
    
    # Step 4: Build/install language bindings
    print("\n🔗 Step 4: Building language bindings...")
    
    # Node.js binding
    nodejs_dir = project_root / "bindings" / "nodejs"
    if nodejs_dir.exists():
        print("\n📦 Building Node.js binding...")
        if not run_command("npm install", cwd=nodejs_dir):
            print("⚠️  Failed to build Node.js binding")
        else:
            print("✅ Node.js binding built successfully")
    else:
        print("⚠️  Node.js binding directory not found")
    
    # Python binding
    python_dir = project_root / "bindings" / "python"
    if python_dir.exists():
        print("\n🐍 Building Python binding...")
        if not run_command("pip install .", cwd=python_dir):
            print("⚠️  Failed to build Python binding")
        else:
            print("✅ Python binding built successfully")
    else:
        print("⚠️  Python binding directory not found")
    
    # C# binding
    csharp_dir = project_root / "bindings" / "csharp" / "SecureComm"
    if csharp_dir.exists():
        print("\n💎 Building C# binding...")
        if not run_command("dotnet build", cwd=csharp_dir):
            print("⚠️  Failed to build C# binding")
        else:
            print("✅ C# binding built successfully")
    else:
        print("⚠️  C# binding directory not found")
    
    print("\n🎉 Build process completed!")
    print("=" * 50)
    print("You can now use SecureComm in your preferred language.")
    print("See the examples in each binding directory for usage.")

if __name__ == "__main__":
    main()

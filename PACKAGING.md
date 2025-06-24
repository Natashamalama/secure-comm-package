# SecureComm Packaging & Distribution Guide

This document describes how to package SecureComm for developer distribution, including all language bindings and native libraries.

## 1. Directory Structure

- `core/` — Rust core library
- `capi/` — C API and headers
- `bindings/`
  - `nodejs/` — Node.js binding (npm package)
  - `python/` — Python binding (pip package)
  - `csharp/` — C# binding (.NET library)
- `build/Release/` — Compiled DLLs
- `examples/` — Example apps for each language

## 2. Native Library Packaging

- Use the provided `copy_dlls_all.ps1` script to copy `secure_comm_capi.dll` and `secure_comm_core.dll` to each binding's output or install directory. The script automatically detects the SecureComm version from `core/Cargo.toml`, uses robust path handling, checks for missing DLLs and directories, and prints a summary of the operation.
- For C/C++ users, provide `capi/include/secure_comm.h` and `capi/include/secure_comm_core.h`.
- For Linux/macOS, build and distribute `.so`/`.dylib` as needed.

## 3. Node.js (npm) Package

- Package contents:
  - `index.js`, `package.json`, `README.md`
  - Prebuilt DLLs in `bin/` or instructions for building
- Add postinstall script to copy DLLs to the correct location
- Document usage and troubleshooting in `README.md`
- Examples provided are robust and require no additional installation

## 4. Python (pip) Package

- Package contents:
  - `src/`, `setup.py`, `pyproject.toml`, `README.md`
  - DLLs copied to package directory or loaded from system path
- Use `MANIFEST.in` to include DLLs and headers if needed
- Document install and usage in `README.md`
- Examples provided are robust and require no additional installation

## 5. C# (.NET) NuGet Package

- Package contents:
  - `SecureComm.cs`, `NativeMethods.cs`, `README.md`
  - DLLs copied to output directory via build script or `copy_dlls.bat`
- Document DLL placement and usage in `README.md`

## 6. Source Distribution

- Provide a `.zip` or `.tar.gz` with:
  - All source code
  - Prebuilt DLLs for Windows (and `.so`/`.dylib` for other platforms if available)
  - Documentation: `README.md`, `TUTORIAL.md`, `PACKAGING.md`, Doxygen/Rust docs
  - Example projects for each binding

## 7. Generating Documentation for Distribution

To include up-to-date HTML documentation in your package:

1. **Install Doxygen**
   - Download from https://www.doxygen.nl/download.html
   - Add Doxygen to your system PATH during installation
   - Verify with `doxygen --version`

2. **Generate Docs**
   - From the project root, run:
     ```powershell
     powershell -ExecutionPolicy Bypass -File docs/GENERATE_DOCS.ps1
     ```
   - This will generate and collect C API (Doxygen) and Rust docs in the `docs/` directory

3. **Include `docs/` in your release ZIP or distribution**
   - The `docs/` folder will contain `demo.html`, API docs, and all generated HTML documentation

## 8. Final Checklist

- [ ] All DLLs present in each binding's install/output directory
- [ ] All README.md files up to date
- [ ] Doxygen and Rust docs generated and included (optional)
- [ ] Example apps run successfully in all languages
- [ ] User guide and packaging docs included

## 9. Automated Post-Release Validation

After packaging, run the provided validation script to ensure all bindings and DLLs work end-to-end:

```
powershell -ExecutionPolicy Bypass -File validate_release.ps1
```

- This script runs the Node.js, Python, and C# example apps automatically.
- Node.js and Python examples are robust and work for all developers (no install required).
- The script prints a summary of which bindings passed or failed.

If any example fails, check DLL placement and dependencies. See each binding's `README.md` for details.

## 10. Cross-Platform Build & Release Automation

To build, document, package, and validate SecureComm on any OS, run:

```
python build_release.py
```

This script:
- Detects your OS (Windows, macOS, Linux)
- Builds the Rust core with the required `pal_libc_mem` feature for FFI:
  - Runs: `cargo build --release --features pal_libc_mem`
- Builds C/C++/C# via CMake
- Copies DLLs/shared libraries to all bindings
- Generates documentation
- Packages the release
- Runs post-release validation (all bindings)

If you see errors about `pal_libc_mem`, make sure you are using this script or always build with `--features pal_libc_mem`.

---

For questions or contributions, see the main `README.md` or contact the project maintainers.

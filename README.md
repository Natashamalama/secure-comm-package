# SecureComm: Cross-Language Secure Communication Package

## Overview

SecureComm is a cross-platform, cross-language cryptographic communication package written in Rust, with C, Node.js, Python, and C# bindings. It provides secure session management, authenticated key exchange, and authenticated encryption using modern cryptographic primitives. The package is designed for easy integration into desktop, server, and embedded applications.

- **Core:** Rust library implementing cryptographic logic and FFI interface
- **C API:** C-compatible interface for use in C, C++, and FFI bindings
- **Bindings:** Node.js (via koffi), Python (via cffi), C# (.NET via P/Invoke)
- **Examples:** End-to-end usage in each supported language

## Features

- X25519 key exchange
- AES-GCM authenticated encryption
- Secure session abstraction
- Memory-safe, robust FFI
- Cross-language interoperability
- Easy-to-use high-level APIs

## Prerequisites

- Rust (1.56+)
- CMake (for C/C++/C# builds)
- Node.js (for Node.js binding)
- Python 3.7+ (for Python binding)
- .NET 6+ SDK (for C# binding)
- A C compiler (MSVC, GCC, or Clang)

## Build Instructions

### Option 1: Automated Build (Recommended)

Run the automated build script that handles everything:

```bash
python build_all.py
```

This script will:
1. Build the Rust core with required features
2. Build the C API with CMake
3. Copy DLLs to all binding directories
4. Install/build each language binding

### Option 2: Manual Build

### 1. Build the Rust Core and C API

```
cargo build --release --features pal_libc_mem
cmake -B build -S .
cmake --build build --config Release
```

This produces DLLs in `build/Release/` and `target/release/`.

**Copy DLLs to all bindings (Windows):**

Run the provided PowerShell script to copy the DLLs to each binding's directory. The script now automatically detects the SecureComm version from `core/Cargo.toml`, uses robust path handling, checks for missing DLLs and directories, and prints a summary of the operation:

```
./copy_dlls_all.ps1
```

Sample output:
```
Copying secure_comm_capi.dll to ...
Copying secure_comm_core.dll to ...

All DLLs copy operation complete.
SecureComm version: 0.1.0
Copied:
  secure_comm_capi.dll -> ...
  secure_comm_core.dll -> ...
```

If you get a permissions error, run:

```
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
```

Then run the script again.

### 2. Build and Use Bindings

#### Node.js
- `cd bindings/nodejs`
- `npm install`
- See `README.md` in the Node.js binding for usage.

#### Python
- `cd bindings/python`
- `pip install .`
- See `README.md` in the Python binding for usage.

#### C#
- `cd bindings/csharp/examples/ConsoleApp`
- Build in Visual Studio or with `dotnet build`
- Run the example app

### 3. Running Examples

Each binding has an `examples/` directory with usage demos.

### 4. Cross-Platform Build & Release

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

## Documentation

- **C API:** Doxygen comments in `capi/include/secure_comm.h`
- **Rust:** Run `cargo doc --open` for HTML docs
- **Bindings:** See each binding's `README.md` for API and usage
- **User Guide:** See `TUTORIAL.md` (if present)

## Generating Documentation

To generate HTML documentation for the C API and Rust core:

1. **Install Doxygen**
   - Download from https://www.doxygen.nl/download.html
   - During installation, check the option to add Doxygen to your system PATH
   - Verify installation by running `doxygen --version` in a new terminal

2. **Generate Docs**
   - Run the following command from the project root:
     ```powershell
     powershell -ExecutionPolicy Bypass -File docs/GENERATE_DOCS.ps1
     ```
   - This will generate and collect C API (Doxygen) and Rust docs in the `docs/` directory

3. **View Documentation**
   - Open `docs/demo.html` in your browser for a project overview and links to API docs

## Interoperability

All bindings are tested for cross-language compatibility. You can exchange keys and encrypted messages between Node.js, Python, and C#.

## License

MIT License. See `LICENSE` for details.

## References

- [RustCrypto/AEADs](https://github.com/RustCrypto/AEADs) — AEAD cipher implementations
- [koffi](https://github.com/koffi-org/koffi) — Node.js FFI
- [RustCrypto](https://github.com/RustCrypto)

---

For more details, see the documentation in each subdirectory and the final project report.

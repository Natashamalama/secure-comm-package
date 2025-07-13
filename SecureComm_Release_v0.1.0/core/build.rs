// build.rs
// This script is part of the Rust build process.
// cbindgen is now invoked directly by CMake in the main CMakeLists.txt,
// so this build script no longer needs to run it.
// Keeping this file (even if mostly empty) can still be useful for
// telling Cargo when to re-run builds if specific files change,
// though that's not strictly necessary if CMake handles all dependencies.

// use std::process::Command; // Not needed if not running commands
// use std::env; // Not needed if not reading env vars for cbindgen
// use std::path::PathBuf; // Not needed if not constructing paths

fn main() {
    // Intentionally left mostly empty.
    // The primary cbindgen invocation is now handled by the root CMakeLists.txt file.

    // Optional: You can still tell Cargo to re-run this build script if
    // your library source or cbindgen configuration changes. This helps ensure
    // that if you were to build with `cargo build` directly in the `core`
    // directory (outside of CMake), it would still trigger a rebuild if needed.
    // However, for a CMake-driven build, CMake's `DEPENDS` on these files
    // for its custom command is more directly relevant.
    println!("cargo:rerun-if-changed=src/lib.rs");
    println!("cargo:rerun-if-changed=cbindgen.toml");

    // The previous cbindgen invocation logic has been removed from here:
    /*
    if env::var("CARGO_CFG_TARGET_ARCH").is_err() {
        return;
    }

    let crate_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let header_path = crate_dir.join("../capi/include/secure_comm_core.h");
    let config_path = crate_dir.join("cbindgen.toml");
    let package_name = env::var("CARGO_PKG_NAME").unwrap();

    // Run cbindgen to generate the header
    let status = Command::new("cbindgen")
        .arg("--crate")
        .arg(package_name)
        .arg("--config")
        .arg(config_path)
        .arg("--output")
        .arg(header_path)
        .current_dir(&crate_dir)
        .status()
        .expect("Failed to run cbindgen");

    if !status.success() {
        panic!("cbindgen failed");
    }
    */
}

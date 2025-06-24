# Attempt to find Rust compiler
find_program(RUSTC_EXECUTABLE rustc
    PATHS
    "$ENV{HOME}/.cargo/bin"
    "$ENV{USERPROFILE}/.cargo/bin"
    "C:/Users/User/.cargo/bin"
)

# Find cargo executable
find_program(CARGO_EXECUTABLE cargo
    PATHS
    "$ENV{HOME}/.cargo/bin"
    "$ENV{USERPROFILE}/.cargo/bin"
    "C:/Users/User/.cargo/bin"
)

if(RUSTC_EXECUTABLE)
    # Execute rustc --version to get the version string
    execute_process(COMMAND ${RUSTC_EXECUTABLE} --version
        OUTPUT_VARIABLE RUSTC_VERSION_OUTPUT
        ERROR_QUIET
        OUTPUT_STRIP_TRAILING_WHITESPACE)
    
    if(RUSTC_VERSION_OUTPUT MATCHES "rustc ([0-9]+\\.[0-9]+\\.[0-9]+)")
        set(RUST_VERSION "${CMAKE_MATCH_1}")
    endif()
endif()

# Handle REQUIRED and QUIET arguments
include(FindPackageHandleStandardArgs)
find_package_handle_standard_args(Rust
    REQUIRED_VARS RUSTC_EXECUTABLE CARGO_EXECUTABLE
    VERSION_VAR RUST_VERSION)

mark_as_advanced(RUSTC_EXECUTABLE CARGO_EXECUTABLE)
# Locate Rust compiler
find_package(Rust REQUIRED)

if(NOT CMAKE_Rust_COMPILER)
    set(CMAKE_Rust_COMPILER "${RUSTC_EXECUTABLE}")
endif()

# Configure variables
set(CMAKE_Rust_COMPILER_ENV_VAR "RUSTC")

# Configure the compiler using our local template
configure_file(
    ${CMAKE_CURRENT_LIST_DIR}/CMakeRustCompiler.cmake.in
    ${CMAKE_PLATFORM_INFO_DIR}/CMakeRustCompiler.cmake
    @ONLY
)

set(CMAKE_Rust_COMPILER_LOADED 1)
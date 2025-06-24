cmake_minimum_required(VERSION 3.16)

project(SecureCommPackage LANGUAGES C CXX)

# Find Rust compiler and cargo
find_program(RUSTC_EXECUTABLE rustc
    PATHS ENV PATH
    REQUIRED
)
message(STATUS "Found rustc: ${RUSTC_EXECUTABLE}")

find_program(CARGO_EXECUTABLE cargo
    PATHS ENV PATH
    REQUIRED
)
message(STATUS "Found cargo: ${CARGO_EXECUTABLE}")

# Define variables for Rust library
set(RUST_CORE_DIR           ${CMAKE_CURRENT_SOURCE_DIR}/core)
set(CARGO_BUILD_TRIPLET   "x86_64-pc-windows-msvc") 
set(RUST_LIB_NAME           secure_comm_core)
set(RUST_CORE_TARGET_DIR    ${CMAKE_CURRENT_SOURCE_DIR}/target) # Points to the workspace target directory

set(RUST_LIB_FILE           ${CMAKE_CURRENT_SOURCE_DIR}/target/${CARGO_BUILD_TRIPLET}/release/${RUST_LIB_NAME}.dll)
set(RUST_LIB_IMP_LOCATION   ${CMAKE_CURRENT_SOURCE_DIR}/target/${CARGO_BUILD_TRIPLET}/release/${RUST_LIB_NAME}.lib)
set(RUST_HEADER_FILE        ${CMAKE_CURRENT_SOURCE_DIR}/capi/include/secure_comm_core.h)

# Define Rust features to enable
set(RUST_FEATURES "pal_libc_mem,secure_memory") # Ensure these features are passed to cargo

# Create necessary directories
file(MAKE_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR}/rust_lib) 
file(MAKE_DIRECTORY ${CMAKE_CURRENT_SOURCE_DIR}/capi/include) 

# Build Rust library and generate header
add_custom_command(
    OUTPUT
        ${RUST_LIB_FILE}
        ${RUST_HEADER_FILE}
    # 1) Build the Rust core in release mode (verbose)
    COMMAND ${CMAKE_COMMAND} -E chdir ${CMAKE_CURRENT_SOURCE_DIR}/core 
            ${CARGO_EXECUTABLE} build --target ${CARGO_BUILD_TRIPLET} --release -vv --features "${RUST_FEATURES}" # Pass features to cargo
    # 2) Run cbindgen to produce secure_comm_core.h
    COMMAND ${CMAKE_COMMAND} -E chdir ${CMAKE_CURRENT_SOURCE_DIR}/core 
            cbindgen 
            --config cbindgen.toml 
            --crate    secure_comm_core 
            --output   ${RUST_HEADER_FILE} 
    DEPENDS
        ${CMAKE_CURRENT_SOURCE_DIR}/core/Cargo.toml 
        ${CMAKE_CURRENT_SOURCE_DIR}/core/src/lib.rs 
        ${CMAKE_CURRENT_SOURCE_DIR}/core/build.rs 
        ${CMAKE_CURRENT_SOURCE_DIR}/core/cbindgen.toml 
    COMMENT "Building Rust core library (with features: ${RUST_FEATURES}) and generating FFI header" 
)

# Generate import library
add_custom_command(
    OUTPUT
        ${RUST_LIB_IMP_LOCATION} 
    COMMAND lib /DEF:"${CMAKE_CURRENT_SOURCE_DIR}/secure_comm_core.def" 
                /OUT:"${RUST_LIB_IMP_LOCATION}" /MACHINE:X64 
    DEPENDS
        ${RUST_LIB_FILE} 
    COMMENT "Generating Rust import library" 
)

# Core Rust library target (combines all steps: build, header gen, import lib gen)
add_custom_target(core_rust_library ALL
    DEPENDS
        ${RUST_LIB_FILE} 
        ${RUST_HEADER_FILE} 
        ${RUST_LIB_IMP_LOCATION} 
)

# Create imported target for Rust DLL
add_library(secure_comm_core_dll SHARED IMPORTED GLOBAL) 
set_target_properties(secure_comm_core_dll PROPERTIES 
    IMPORTED_LOCATION "${RUST_LIB_FILE}" 
    IMPORTED_IMPLIB   "${RUST_LIB_IMP_LOCATION}" 
)
add_dependencies(secure_comm_core_dll core_rust_library) 

# Add include directories for the C++ build
include_directories(${CMAKE_CURRENT_SOURCE_DIR}/capi/include) 

# C API library
set(CAPI_LIB_NAME secure_comm_capi) 
set(CAPI_SOURCES
    ${CMAKE_CURRENT_SOURCE_DIR}/capi/src/capi.cpp 
)
add_library(${CAPI_LIB_NAME} SHARED ${CAPI_SOURCES}) 
target_include_directories(${CAPI_LIB_NAME} PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/capi/include) 

# Define BUILDING_SECURE_COMM when compiling the CAPI library itself.
target_compile_definitions(${CAPI_LIB_NAME} PRIVATE BUILDING_SECURE_COMM)

add_dependencies(${CAPI_LIB_NAME} core_rust_library) 

# Link the C API library to the Rust import library.
target_link_libraries(${CAPI_LIB_NAME} PRIVATE ${RUST_LIB_IMP_LOCATION}) 

# OpenSSL support
find_package(OpenSSL CONFIG REQUIRED) 
if(OpenSSL_FOUND)
    message(STATUS "Found OpenSSL: Version ${OpenSSL_VERSION}")
    # Link OpenSSL to the CAPI library if it directly uses OpenSSL functions.
    # If OpenSSL is only used by the Rust core (e.g., for PAL randomness via a crate),
    # this direct link might not be necessary for the CAPI wrapper itself,
    # as the Rust core already links what it needs.
    # However, if CAPI also makes OpenSSL calls, this is correct.
    target_link_libraries(${CAPI_LIB_NAME} PUBLIC OpenSSL::SSL OpenSSL::Crypto) 
else()
    message(WARNING "OpenSSL not found by CMake. Ensure vcpkg has installed it and the toolchain file is correct.")
endif()

# --- Installation Rules ---
install(TARGETS ${CAPI_LIB_NAME}
    RUNTIME DESTINATION bin
    LIBRARY DESTINATION lib
    ARCHIVE DESTINATION lib
)

# Install the Rust core shared library (DLL)
install(FILES ${RUST_LIB_FILE}
    DESTINATION bin # DLLs typically go to 'bin' for runtime accessibility
)
# Optionally, install the Rust import library if consumers might link against it directly
install(FILES ${RUST_LIB_IMP_LOCATION}
    DESTINATION lib
)

# Install the public C header files
install(FILES
    ${RUST_HEADER_FILE} # Generated header
    ${CMAKE_CURRENT_SOURCE_DIR}/capi/include/secure_comm.h # Manual wrapper header
    DESTINATION include
)

# Install the .def file if it's useful for consumers
install(FILES ${CMAKE_CURRENT_SOURCE_DIR}/secure_comm_core.def
    DESTINATION lib # .def files often go with .lib files
)

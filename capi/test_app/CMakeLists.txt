cmake_minimum_required(VERSION 3.10)
project(SecureCommTestApp LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

# Path to the main project's build directory (where secure_comm_capi.lib and .dll are)
# Relative to this CMakeLists.txt (which is in capi/test_app)
set(MAIN_PROJECT_BUILD_DIR ${CMAKE_CURRENT_SOURCE_DIR}/../../build)

# Path to the Rust core library's target directory
# Relative to this CMakeLists.txt
set(RUST_CORE_TARGET_DIR ${CMAKE_CURRENT_SOURCE_DIR}/../../../target) # Goes up to secure_comm_package, then into target
set(RUST_TARGET_TRIPLET "x86_64-pc-windows-msvc") # As defined in your main CMakeLists.txt

# Link directories for secure_comm_capi.lib
# CMAKE_CFG_INTDIR will be "Release", "Debug", etc. at build time.
link_directories(${MAIN_PROJECT_BUILD_DIR}/${CMAKE_CFG_INTDIR})

# Include directories for secure_comm.h
include_directories(${CMAKE_CURRENT_SOURCE_DIR}/../include)

add_executable(test_secure_comm test_secure_comm.cpp)

target_link_libraries(test_secure_comm PRIVATE secure_comm_capi)

# Post-build command to copy dependent DLLs to the test executable's directory
# $<TARGET_FILE_DIR:test_secure_comm> is the directory where test_secure_comm.exe is built.

# Copy secure_comm_capi.dll from the main project's build output
set(CAPI_DLL_SOURCE_PATH "${MAIN_PROJECT_BUILD_DIR}/${CMAKE_CFG_INTDIR}/secure_comm_capi.dll")

# Copy secure_comm_core.dll directly from the Rust target output directory.
# The Rust core DLL is always built in 'release' mode by the main CMake project.
set(CORE_DLL_SOURCE_PATH "${RUST_CORE_TARGET_DIR}/${RUST_TARGET_TRIPLET}/release/secure_comm_core.dll")


add_custom_command(TARGET test_secure_comm POST_BUILD
    COMMAND ${CMAKE_COMMAND} -E copy_if_different
        "${CAPI_DLL_SOURCE_PATH}"
        $<TARGET_FILE_DIR:test_secure_comm>
    WORKING_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR} 
    COMMENT "Copying secure_comm_capi.dll to executable directory"
)

add_custom_command(TARGET test_secure_comm POST_BUILD
    COMMAND ${CMAKE_COMMAND} -E copy_if_different
        "${CORE_DLL_SOURCE_PATH}"
        $<TARGET_FILE_DIR:test_secure_comm>
    WORKING_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR}
    COMMENT "Copying secure_comm_core.dll to executable directory"
)

# Optional: Add a message to show the paths being used for copying (at CMake configure time)
message(STATUS "Test App: Will attempt to copy CAPI DLL from (build-time path): ${MAIN_PROJECT_BUILD_DIR}/\${CMAKE_CFG_INTDIR}/secure_comm_capi.dll")
message(STATUS "Test App: Will attempt to copy Core DLL from (fixed path): ${CORE_DLL_SOURCE_PATH}")

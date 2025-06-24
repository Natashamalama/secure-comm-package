# Initialize Rust compiler flags
set(CMAKE_Rust_FLAGS_INIT "")
set(CMAKE_Rust_FLAGS_DEBUG_INIT "-g")
set(CMAKE_Rust_FLAGS_RELEASE_INIT "-O")
set(CMAKE_Rust_FLAGS_MINSIZEREL_INIT "-Os")
set(CMAKE_Rust_FLAGS_RELWITHDEBINFO_INIT "-O -g")

# Set Rust compiler
set(CMAKE_Rust_COMPILER_INIT "${RUSTC_EXECUTABLE}")

# Set Rust information
set(CMAKE_Rust_SOURCE_FILE_EXTENSIONS rs)
set(CMAKE_Rust_LINKER_PREFERENCE 40)
set(CMAKE_Rust_OUTPUT_EXTENSION .lib)
set(CMAKE_STATIC_LIBRARY_PREFIX_Rust "")
set(CMAKE_STATIC_LIBRARY_SUFFIX_Rust .lib)
set(CMAKE_SHARED_LIBRARY_PREFIX_Rust "")
set(CMAKE_SHARED_LIBRARY_SUFFIX_Rust .dll)

# Set rules for building Rust
set(CMAKE_Rust_COMPILE_OBJECT "\"${CMAKE_Rust_COMPILER}\" <FLAGS> -o <OBJECT> <SOURCE>")
set(CMAKE_Rust_CREATE_STATIC_LIBRARY "\"${CMAKE_Rust_COMPILER}\" --crate-type=staticlib <LINK_FLAGS> -o <TARGET> <OBJECTS>")
set(CMAKE_Rust_CREATE_SHARED_LIBRARY "\"${CMAKE_Rust_COMPILER}\" --crate-type=cdylib <LINK_FLAGS> -o <TARGET> <OBJECTS>")
set(CMAKE_Rust_LINK_EXECUTABLE "\"${CMAKE_Rust_COMPILER}\" <LINK_FLAGS> -o <TARGET> <OBJECTS> <LINK_LIBRARIES>")

# Include compiler information
include(CMakeLanguageInformation)

# Set this as Rust information
set(CMAKE_Rust_INFORMATION_LOADED 1)
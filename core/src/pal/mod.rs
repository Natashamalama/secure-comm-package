// This module implements the Platform Abstraction Layer (PAL).
// It handles platform-specific functionalities, primarily secure randomness
// and memory management for data passed across the FFI boundary to C.

use std::fmt;
use std::ptr;

// Use getrandom directly for filling byte buffers with random data.
use getrandom::getrandom;

// --- Error Type for PAL operations ---
// The `dead_code` warning for some variants is expected at this stage if not all are used yet.
#[allow(dead_code)] 
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PalError {
    RandomGenerationFailed,
    MemoryAllocationFailed,          // Potentially for internal PAL use if allocate_bytes_for_c returned Result
    MemoryDeallocationFailed,        // Potentially for internal PAL use if free_bytes_allocated_for_c returned Result
    RandomnessInitializationFailed,
    RandomnessCleanupFailed,
}

impl fmt::Display for PalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PalError::RandomGenerationFailed => write!(f, "PAL: Secure random number generation failed"),
            PalError::MemoryAllocationFailed => write!(f, "PAL: Memory allocation failed"),
            PalError::MemoryDeallocationFailed => write!(f, "PAL: Memory deallocation failed"),
            PalError::RandomnessInitializationFailed => write!(f, "PAL: Randomness source initialization failed"),
            PalError::RandomnessCleanupFailed => write!(f, "PAL: Randomness source cleanup failed"),
        }
    }
}

// --- Randomness Source Management ---
// These return Result<(), PalError> for consistency, though they are currently no-ops.
pub fn initialize_randomness_source() -> Result<(), PalError> {
    Ok(())
}

pub fn cleanup_randomness_source() -> Result<(), PalError> {
    Ok(())
}

// --- Secure Random Byte Generation ---
// The `dead_code` warning for this function (if it appears when compiling only the pal module)
// is acceptable because its primary user is lib.rs.
#[allow(dead_code)] // Allow dead code if not used within pal module tests directly
pub fn generate_random_bytes(buffer: &mut [u8]) -> Result<(), PalError> {
    let result = match getrandom(buffer) {
        Ok(_) => Ok(()),
        Err(_) => Err(PalError::RandomGenerationFailed),
    };
    println!("[DEBUG] generate_random_bytes: {:?}", buffer);
    result
}

// --- Memory Management for C Interop (Milestone 1.4) ---

/// Allocates memory on the C heap (using `libc::malloc`) and copies `data` into it.
/// The C caller is responsible for freeing this memory using `secure_comm_free_bytes`.
/// Returns a raw pointer to the allocated memory on success, or a null pointer on failure.
#[cfg(feature = "pal_libc_mem")]
pub fn allocate_bytes_for_c(data: &[u8]) -> *mut u8 {
    println!("[DEBUG] pal_libc_mem feature is ENABLED");
    extern crate libc;
    println!("[DEBUG] allocate_bytes_for_c: called with data.len() = {}", data.len());
    if data.is_empty() {
        let ptr = unsafe { libc::malloc(1) as *mut u8 };
        println!("[DEBUG] allocate_bytes_for_c: data is empty, malloc(1) -> {:?}", ptr);
        if !ptr.is_null() {
            unsafe { *ptr = 0; }
        }
        return ptr;
    }
    let ptr = unsafe { libc::malloc(data.len()) as *mut u8 };
    println!("[DEBUG] allocate_bytes_for_c: malloc({}) -> {:?}", data.len(), ptr);
    if ptr.is_null() {
        println!("[ERROR] allocate_bytes_for_c: malloc failed");
        return ptr::null_mut();
    }
    unsafe {
        ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len());
        // Print the first 8 bytes of the allocated memory for debug
        let debug_slice = std::slice::from_raw_parts(ptr, std::cmp::min(8, data.len()));
        println!("[DEBUG] allocate_bytes_for_c: first bytes at ptr: {:?}", debug_slice);
    }
    ptr
}

#[cfg(not(feature = "pal_libc_mem"))]
compile_error!("pal_libc_mem feature is NOT enabled! FFI memory allocation will not work.");

/// Frees memory that was allocated by `allocate_bytes_for_c` (using `libc::free`).
/// Passing a null pointer is safe (no-op).
#[cfg(feature = "pal_libc_mem")]
pub fn free_bytes_allocated_for_c(ptr: *mut u8) {
    extern crate libc; 
    if !ptr.is_null() {
        unsafe { libc::free(ptr as *mut libc::c_void) };
    }
}

#[cfg(not(feature = "pal_libc_mem"))]
pub fn free_bytes_allocated_for_c(_ptr: *mut u8) {}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initialize_randomness_source_ok() {
        assert_eq!(initialize_randomness_source(), Ok(()));
    }

    #[test]
    fn test_cleanup_randomness_source_ok() {
        assert_eq!(cleanup_randomness_source(), Ok(()));
    }

    #[test]
    fn test_generate_random_bytes_fills_buffer() {
        let mut buffer = [0u8; 32];
        let result = generate_random_bytes(&mut buffer);
        assert!(result.is_ok());
        assert!(buffer.iter().any(|&byte| byte != 0), "Buffer should not be all zeros");
    }

    #[test]
    fn test_generate_random_bytes_empty_buffer() {
        let mut buffer = [0u8; 0];
        let result = generate_random_bytes(&mut buffer);
        assert!(result.is_ok());
    }

    #[test]
    fn test_generate_random_bytes_different_calls_produce_different_data() {
        let mut buffer1 = [0u8; 16];
        let mut buffer2 = [0u8; 16];
        assert!(generate_random_bytes(&mut buffer1).is_ok());
        assert!(generate_random_bytes(&mut buffer2).is_ok());
        assert_ne!(buffer1, buffer2, "Two calls to generate_random_bytes should produce different data");
    }

    #[test]
    #[cfg(feature = "pal_libc_mem")]
    fn test_allocate_and_free_bytes_with_libc() {
        let data_to_copy: &[u8] = &[1, 2, 3, 4, 5];
        let ptr = allocate_bytes_for_c(data_to_copy);
        assert!(!ptr.is_null(), "Allocation should succeed for non-empty data");
        unsafe {
            for i in 0..data_to_copy.len() {
                assert_eq!(*(ptr.add(i)), data_to_copy[i], "Byte mismatch at index {}", i);
            }
        }
        free_bytes_allocated_for_c(ptr); 
    }

    #[test]
    #[cfg(feature = "pal_libc_mem")]
    fn test_allocate_empty_and_free_with_libc() {
        let data_to_copy: &[u8] = &[];
        let ptr = allocate_bytes_for_c(data_to_copy);
        assert!(!ptr.is_null(), "Allocation for empty data should return a non-null pointer");
        free_bytes_allocated_for_c(ptr);
    }

     #[test]
    #[cfg(feature = "pal_libc_mem")]
    fn test_free_null_pointer_with_libc() {
        free_bytes_allocated_for_c(ptr::null_mut()); 
    }

    #[test]
    fn test_allocate_bytes_for_c_nonempty() {
        let data = vec![1u8, 2, 3, 4, 5];
        let ptr = allocate_bytes_for_c(&data);
        assert!(!ptr.is_null(), "Allocation failed for non-empty data");
        unsafe {
            for i in 0..data.len() {
                assert_eq!(*ptr.add(i), data[i]);
            }
            libc::free(ptr as *mut libc::c_void);
        }
    }

    #[test]
    fn test_allocate_bytes_for_c_empty() {
        let data: Vec<u8> = vec![];
        let ptr = allocate_bytes_for_c(&data);
        assert!(!ptr.is_null(), "Allocation failed for empty data");
        unsafe {
            libc::free(ptr as *mut libc::c_void);
        }
    }
}

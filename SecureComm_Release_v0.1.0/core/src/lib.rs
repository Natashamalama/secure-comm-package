// This is the main source file for the secure_comm_core Rust library.
// It exposes functions to be called from the C API wrapper.

// Declare the modules defined in separate files
mod dh;
mod aes;
mod key_management;
mod pal; // Platform Abstraction Layer

// Import necessary crates and types for FFI and core logic
use key_management::Session;
use pal::PalError;
use std::ptr; 
use std::slice; 
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use lazy_static::lazy_static;
use threadpool::ThreadPool;
use num_cpus;
use std::os::raw::c_void;

// Define a simple error type for FFI.
#[repr(C)]
#[derive(Debug, PartialEq)]
#[allow(dead_code)] 
pub enum SecureCommError {
    Success = 0,
    InitializationError,        // 1
    DeinitializationError,      // 2
    SessionCreationError,       // 3 
    SessionFreeError,           // 4 
    KeyExchangeError,           // 5
    EncryptionError,            // 6
    DecryptionError,            // 7
    IntegrityError,             // 8 
    InvalidInput,               // 9
    MemoryAllocationError,      // 10
    SessionNotInitialized,      // 11
    RandomnessError,            // 12
}

// Helper to convert PalError to SecureCommError
fn pal_error_to_secure_comm_error(pal_err: PalError) -> SecureCommError {
    match pal_err {
        PalError::RandomGenerationFailed => SecureCommError::RandomnessError,
        PalError::MemoryAllocationFailed => SecureCommError::MemoryAllocationError,
        PalError::MemoryDeallocationFailed => SecureCommError::MemoryAllocationError,
        PalError::RandomnessInitializationFailed => SecureCommError::InitializationError,
        PalError::RandomnessCleanupFailed => SecureCommError::DeinitializationError,
    }
}

// Helper to convert SessionError to SecureCommError
fn session_error_to_secure_comm_error(err: key_management::SessionError) -> SecureCommError {
    use key_management::SessionError::*;
    match err {
        NotYetInitialized => SecureCommError::SessionNotInitialized,
        KeyPairGenerationFailed(_) => SecureCommError::KeyExchangeError, 
        SharedSecretComputationFailed(_) | KeyDerivationFailed => SecureCommError::KeyExchangeError,
        EncryptionFailed(_) => SecureCommError::EncryptionError,
        DecryptionFailed(_) => SecureCommError::DecryptionError,
        PalRandomnessError(pe) => pal_error_to_secure_comm_error(pe),
    }
}

#[repr(C)]
pub struct SecureSession; 

static LIBRARY_INITIALIZED: AtomicBool = AtomicBool::new(false);

#[no_mangle]
pub extern "C" fn TestAdd_Core(a: i32, b: i32) -> i32 {
    a + b
}

#[no_mangle]
pub extern "C" fn GetVersion_Core() -> i32 {
    println!("[DEBUG] Loaded secure_comm_core.dll version 20250617");
    1
}

#[no_mangle]
#[inline(never)]
pub extern "C" fn Initialize_Core() -> u32 {
    let err = {
        match LIBRARY_INITIALIZED.compare_exchange(false, true, Ordering::SeqCst, Ordering::Acquire) {
            Ok(_was_false_now_true) => { 
                match pal::initialize_randomness_source() {
                    Ok(_) => SecureCommError::Success,
                    Err(e) => {
                        LIBRARY_INITIALIZED.store(false, Ordering::SeqCst); 
                        pal_error_to_secure_comm_error(e)
                    }
                }
            }
            Err(_current_is_true) => { 
                SecureCommError::Success 
            }
        }
    };
    err as u32
}

#[no_mangle]
#[inline(never)]
pub extern "C" fn Deinitialize_Core() -> u32 {
    LIBRARY_INITIALIZED.store(false, Ordering::SeqCst);
    let err = match pal::cleanup_randomness_source() {
        Ok(_) => SecureCommError::Success,
        Err(e) => pal_error_to_secure_comm_error(e),
    };
    err as u32
}

#[inline]
fn check_init_state() -> Result<(), SecureCommError> {
    if !LIBRARY_INITIALIZED.load(Ordering::Relaxed) {
        Err(SecureCommError::InitializationError)
    } else {
        Ok(())
    }
}

#[no_mangle]
pub extern "C" fn CreateSession_Core() -> *mut SecureSession {
    if let Err(_) = check_init_state() { 
        return ptr::null_mut(); 
    }
    let internal_session = Session::new(); 
    Box::into_raw(Box::new(internal_session)) as *mut SecureSession
}

#[no_mangle]
pub extern "C" fn DestroySession_Core(session_ptr: *mut SecureSession) -> u32 {
    if session_ptr.is_null() {
        return SecureCommError::InvalidInput as u32;
    }
    unsafe {
        let session = &mut *(session_ptr as *mut Session);
        session.canary = 0; 
        let _ = Box::from_raw(session_ptr as *mut Session); 
    }
    SecureCommError::Success as u32
}

#[no_mangle]
pub extern "C" fn GetPublicKey_Core(
    session_ptr: *const SecureSession,
    public_key_out: *mut *mut u8,
    public_key_len_out: *mut usize,
) -> u32 {
    println!("[DEBUG] Entering GetPublicKey_Core");
    if let Err(e) = check_init_state() { println!("[ERROR] Not initialized"); return e as u32; }
    if session_ptr.is_null() || public_key_out.is_null() || public_key_len_out.is_null() {
        println!("[ERROR] Null pointer in GetPublicKey_Core: session_ptr={:?} public_key_out={:?} public_key_len_out={:?}", session_ptr, public_key_out, public_key_len_out);
        return SecureCommError::InvalidInput as u32;
    }

    let internal_session = unsafe { &*(session_ptr as *const Session) };
    if internal_session.is_destroyed() {
        println!("[ERROR] Session is destroyed in GetPublicKey_Core");
        return SecureCommError::InvalidInput as u32;
    }
    let public_key_bytes_array = internal_session.get_public_key();
    println!("[DEBUG] GetPublicKey_Core public: {:?}", public_key_bytes_array);
    let public_key_bytes_slice = &public_key_bytes_array[..];

    let buffer_ptr = pal::allocate_bytes_for_c(public_key_bytes_slice);
    if buffer_ptr.is_null() {
        println!("[ERROR] Memory allocation failed in GetPublicKey_Core");
        return SecureCommError::MemoryAllocationError as u32;
    }
    unsafe {
        *public_key_out = buffer_ptr;
        *public_key_len_out = public_key_bytes_slice.len();
    }
    println!("[DEBUG] Exiting GetPublicKey_Core: success");
    SecureCommError::Success as u32
}

#[no_mangle]
pub extern "C" fn ComputeSharedSecret_Core(
    session_ptr: *mut SecureSession,
    peer_public_key_ptr: *const u8,
    peer_public_key_len: usize,
) -> u32 {
    if let Err(e) = check_init_state() { return e as u32; }
    if session_ptr.is_null() || peer_public_key_ptr.is_null() || peer_public_key_len != 32 {
        return SecureCommError::InvalidInput as u32;
    }

    let internal_session = unsafe { &mut *(session_ptr as *mut Session) };
    if internal_session.is_destroyed() { 
        return SecureCommError::InvalidInput as u32; 
    }
    let peer_public_key_slice =
        unsafe { slice::from_raw_parts(peer_public_key_ptr, peer_public_key_len) };

    let peer_public_key_array: &[u8; 32] = match peer_public_key_slice.try_into() {
        Ok(array) => array,
        Err(_) => return SecureCommError::InvalidInput as u32,
    };

    match internal_session.compute_session_keys(peer_public_key_array) {
        Ok(_) => SecureCommError::Success as u32,
        Err(e) => session_error_to_secure_comm_error(e) as u32,
    }
}

#[no_mangle]
pub extern "C" fn Encrypt_Core(
    session_ptr: *mut SecureSession,
    data_ptr: *const u8,
    data_len: usize,
    encrypted_out: *mut *mut u8,
    encrypted_len_out: *mut usize,
    nonce_out: *mut u8,
    nonce_len: usize,
) -> u32 {
    if let Err(e) = check_init_state() { return e as u32; } 
    if session_ptr.is_null() 
        || (data_ptr.is_null() && data_len != 0) 
        || encrypted_out.is_null()
        || encrypted_len_out.is_null()
        || nonce_out.is_null()
        || nonce_len != 12 
    {
        return SecureCommError::InvalidInput as u32;
    }
    
    let internal_session = unsafe { &mut *(session_ptr as *mut Session) };

    if internal_session.is_destroyed() {
        return SecureCommError::InvalidInput as u32; 
    }
    if !internal_session.has_session_keys() {
        return SecureCommError::SessionNotInitialized as u32;
    }
    
    let data_slice = if data_len == 0 { &[] } else { unsafe { slice::from_raw_parts(data_ptr, data_len) }};

    match internal_session.encrypt(data_slice) { 
        Ok((ciphertext_vec, generated_nonce_array)) => { 
            unsafe {
                ptr::copy_nonoverlapping(generated_nonce_array.as_ptr(), nonce_out, 12);
            }
            
            let buffer_ptr = pal::allocate_bytes_for_c(&ciphertext_vec);
            if buffer_ptr.is_null() {
                return SecureCommError::MemoryAllocationError as u32;
            }
            unsafe {
                *encrypted_out = buffer_ptr;
                *encrypted_len_out = ciphertext_vec.len(); 
            }
            SecureCommError::Success as u32
        }
        Err(e) => session_error_to_secure_comm_error(e) as u32, 
    }
}

#[no_mangle]
pub extern "C" fn Decrypt_Core(
    session_ptr: *const SecureSession,
    encrypted_ptr: *const u8,
    encrypted_len: usize,
    nonce_ptr: *const u8,
    nonce_len: usize,
    decrypted_out: *mut *mut u8,
    decrypted_len_out: *mut usize,
) -> u32 {
    if let Err(e) = check_init_state() { return e as u32; } 
    if session_ptr.is_null() 
        || encrypted_ptr.is_null()
        || nonce_ptr.is_null()
        || nonce_len != 12
        || decrypted_out.is_null()
        || decrypted_len_out.is_null()
    {
        return SecureCommError::InvalidInput as u32;
    }
    
    if encrypted_len < 16 { 
        return SecureCommError::InvalidInput as u32; 
    }

    let internal_session = unsafe { &*(session_ptr as *const Session) };
    if internal_session.is_destroyed() { 
        return SecureCommError::InvalidInput as u32; 
    }
    if !internal_session.has_session_keys() { 
        return SecureCommError::SessionNotInitialized as u32;
    }

    let encrypted_slice = unsafe { slice::from_raw_parts(encrypted_ptr, encrypted_len) };
    let nonce_slice = unsafe { slice::from_raw_parts(nonce_ptr, nonce_len) };

    let nonce_array: &[u8; 12] = match nonce_slice.try_into() {
        Ok(array) => array,
        Err(_) => return SecureCommError::InvalidInput as u32, 
    };

    match internal_session.decrypt(encrypted_slice, nonce_array) {
        Ok(decrypted_data) => {
            let buffer_ptr = pal::allocate_bytes_for_c(&decrypted_data);
            if buffer_ptr.is_null() {
                if decrypted_data.is_empty() { 
                     unsafe {
                        *decrypted_out = ptr::null_mut(); 
                        *decrypted_len_out = 0;
                    }
                     return SecureCommError::Success as u32; 
                }
                return SecureCommError::MemoryAllocationError as u32;
            }
            unsafe {
                *decrypted_out = buffer_ptr;
                *decrypted_len_out = decrypted_data.len();
            }
            SecureCommError::Success as u32
        }
        Err(e) => session_error_to_secure_comm_error(e) as u32, 
    }
}

#[no_mangle]
pub extern "C" fn FreeBytes_Core(ptr: *mut u8) -> u32 {
    pal::free_bytes_allocated_for_c(ptr);
    SecureCommError::Success as u32
}

#[allow(non_camel_case_types)]
/**
 * cbindgen:type="typedef void (*SC_EncryptSuccessCallback)(void *user_data, const uint8_t *encrypted_data, size_t encrypted_len, const uint8_t *nonce);"
 */
pub type SC_EncryptSuccessCallback = extern "C" fn(user_data: *mut c_void, encrypted_data: *const u8, encrypted_len: usize, nonce: *const u8);

#[allow(non_camel_case_types)]
/**
 * cbindgen:type="typedef void (*SC_DecryptSuccessCallback)(void *user_data, const uint8_t *decrypted_data, size_t decrypted_len);"
 */
#[cfg(target_os = "windows")]
pub type SC_DecryptSuccessCallback = extern "stdcall" fn(user_data: *mut c_void, decrypted_data: *const u8, decrypted_len: usize);
#[cfg(not(target_os = "windows"))]
pub type SC_DecryptSuccessCallback = extern "C" fn(user_data: *mut c_void, decrypted_data: *const u8, decrypted_len: usize);

#[allow(non_camel_case_types)]
/**
 * cbindgen:type="typedef void (*SC_ErrorCallback)(void *user_data, uint32_t error_code);"
 */
pub type SC_ErrorCallback = extern "C" fn(user_data: *mut c_void, error_code: u32);

pub type EncryptSuccessCallback = SC_EncryptSuccessCallback;
pub type DecryptSuccessCallback = SC_DecryptSuccessCallback;
pub type ErrorCallback = SC_ErrorCallback;

lazy_static! {
    static ref ASYNC_THREAD_POOL: ThreadPool = ThreadPool::new(num_cpus::get());
}

#[no_mangle]
pub extern "C" fn Encrypt_Core_Async(
    session_ptr: *mut SecureSession,
    data_ptr: *const u8,
    data_len: usize,
    nonce_ptr: *const u8,
    nonce_len: usize,
    on_success: EncryptSuccessCallback,
    on_error: ErrorCallback,
    user_data: *mut c_void,
) -> u32 {
    println!("[DEBUG] Entering Encrypt_Core_Async");
    if let Err(e) = check_init_state() { println!("[ERROR] Not initialized"); return e as u32; }
    if session_ptr.is_null() || data_ptr.is_null() || nonce_ptr.is_null() || data_len == 0 || nonce_len == 0 {
        println!("[ERROR] Null pointer or invalid input in Encrypt_Core_Async");
        return SecureCommError::InvalidInput as u32;
    }
    let data = unsafe { std::slice::from_raw_parts(data_ptr, data_len).to_vec() };
    let _nonce = unsafe { std::slice::from_raw_parts(nonce_ptr, nonce_len).to_vec() };
    let session_arc = unsafe { Arc::new(Mutex::new(&mut *(session_ptr as *mut Session))) };
    let user_data_usize = user_data as usize;
    ASYNC_THREAD_POOL.execute(move || {
        let user_data = user_data_usize as *mut c_void;
        println!("[DEBUG] Encrypt_Core_Async: locking session");
        let session_lock = session_arc.lock();
        println!("[DEBUG] Encrypt_Core_Async: session locked");
        if let Ok(mut session) = session_lock {
            match session.encrypt(&data) {
                Ok((ciphertext_vec, generated_nonce_array)) => {
                    println!("[DEBUG] Encrypt_Core_Async: calling on_success callback");
                    on_success(user_data, ciphertext_vec.as_ptr(), ciphertext_vec.len(), generated_nonce_array.as_ptr());
                },
                Err(e) => {
                    let err_code = session_error_to_secure_comm_error(e) as u32;
                    println!("[DEBUG] Encrypt_Core_Async: calling on_error callback with code {}", err_code);
                    on_error(user_data, err_code);
                }
            }
        } else {
            println!("[DEBUG] Encrypt_Core_Async: session not initialized");
            on_error(user_data, SecureCommError::SessionNotInitialized as u32);
        }
        println!("[DEBUG] Exiting Encrypt_Core_Async (thread)");
    });
    println!("[DEBUG] Exiting Encrypt_Core_Async (main)");
    SecureCommError::Success as u32
}

#[no_mangle]
pub extern "C" fn ComputeSharedSecret_Core_Async(
    session_ptr: *mut SecureSession,
    peer_public_key_ptr: *const u8,
    peer_public_key_len: usize,
    on_success: extern "C" fn(user_data: *mut c_void),
    on_error: ErrorCallback,
    user_data: *mut c_void,
) -> u32 {
    if let Err(e) = check_init_state() { return e as u32; }
    if session_ptr.is_null() || peer_public_key_ptr.is_null() || peer_public_key_len != 32 {
        return SecureCommError::InvalidInput as u32;
    }
    let peer_pub_key = unsafe { std::slice::from_raw_parts(peer_public_key_ptr, peer_public_key_len).try_into().unwrap() };
    let session_arc = unsafe { Arc::new(Mutex::new(&mut *(session_ptr as *mut Session))) };
    let user_data_usize = user_data as usize;
    ASYNC_THREAD_POOL.execute(move || {
        let user_data = user_data_usize as *mut c_void;
        let session_lock = session_arc.lock();
        if let Ok(mut session) = session_lock {
            match session.compute_session_keys(&peer_pub_key) {
                Ok(_) => {
                    on_success(user_data);
                },
                Err(e) => {
                    let err_code = session_error_to_secure_comm_error(e) as u32;
                    on_error(user_data, err_code);
                }
            }
        } else {
            on_error(user_data, SecureCommError::SessionNotInitialized as u32);
        }
    });
    SecureCommError::Success as u32
}

#[no_mangle]
pub extern "C" fn Decrypt_Core_Async(
    session_ptr: *mut SecureSession,
    encrypted_ptr: *const u8,
    encrypted_len: usize,
    nonce_ptr: *const u8,
    nonce_len: usize,
    on_success: DecryptSuccessCallback,
    on_error: ErrorCallback,
    user_data: *mut c_void,
) -> u32 {
    println!("[DEBUG] Entering Decrypt_Core_Async");
    if let Err(e) = check_init_state() { println!("[ERROR] Not initialized"); return e as u32; }
    if session_ptr.is_null() || encrypted_ptr.is_null() || nonce_ptr.is_null() || nonce_len != 12 || encrypted_len < 16 {
        println!("[ERROR] Null pointer or invalid input in Decrypt_Core_Async");
        return SecureCommError::InvalidInput as u32;
    }
    let encrypted = unsafe { std::slice::from_raw_parts(encrypted_ptr, encrypted_len).to_vec() };
    let nonce = unsafe { std::slice::from_raw_parts(nonce_ptr, nonce_len).to_vec() };
    let session_arc = unsafe { Arc::new(Mutex::new(&mut *(session_ptr as *mut Session))) };
    let user_data_usize = user_data as usize;
    ASYNC_THREAD_POOL.execute(move || {
        let user_data = user_data_usize as *mut c_void;
        println!("[DEBUG] Decrypt_Core_Async: locking session");
        let session_lock = session_arc.lock();
        println!("[DEBUG] Decrypt_Core_Async: session locked");
        if let Ok(mut session) = session_lock {
            let nonce_array: &[u8; 12] = match nonce.as_slice().try_into() {
                Ok(arr) => arr,
                Err(_) => {
                    println!("[ERROR] Invalid nonce length in Decrypt_Core_Async");
                    on_error(user_data, SecureCommError::InvalidInput as u32);
                    println!("[DEBUG] Decrypt_Core_Async: after on_error (invalid nonce)");
                    return;
                }
            };
            match session.decrypt(&encrypted, nonce_array) {
                Ok(decrypted_vec) => {
                    let buf_ptr = crate::pal::allocate_bytes_for_c(&decrypted_vec);
                    println!("[DEBUG] Decrypt_Core_Async: before on_success callback");
                    unsafe {
                        // Catch any panics in the callback to avoid aborting the process
                        let result = std::panic::catch_unwind(|| {
                            on_success(user_data, buf_ptr, decrypted_vec.len());
                        });
                        match result {
                            Ok(_) => println!("[DEBUG] Decrypt_Core_Async: after on_success callback (no panic)"),
                            Err(_) => println!("[ERROR] Panic occurred in on_success callback!"),
                        }
                    }
                    println!("[DEBUG] Decrypt_Core_Async: after on_success callback");
                    // Python must free buf_ptr after use!
                },
                Err(e) => {
                    let err_code = session_error_to_secure_comm_error(e) as u32;
                    println!("[DEBUG] Decrypt_Core_Async: calling on_error callback with code {}", err_code);
                    on_error(user_data, err_code);
                    println!("[DEBUG] Decrypt_Core_Async: after on_error (decrypt error)");
                }
            }
        } else {
            println!("[DEBUG] Decrypt_Core_Async: session not initialized");
            on_error(user_data, SecureCommError::SessionNotInitialized as u32);
            println!("[DEBUG] Decrypt_Core_Async: after on_error (session not initialized)");
        }
        println!("[DEBUG] Exiting Decrypt_Core_Async (thread)");
    });
    println!("[DEBUG] Exiting Decrypt_Core_Async (main)");
    SecureCommError::Success as u32
}

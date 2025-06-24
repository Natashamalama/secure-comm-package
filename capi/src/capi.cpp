// capi.cpp
// Implements the C API for the secure_comm_package.
// This file defines the functions that will be exported by the secure_comm_capi DLL.
// These functions, in turn, call the FFI functions exposed by the Rust core library (secure_comm_core).

#include "secure_comm.h"      // Public C API header. This includes "secure_comm_core.h"
#include <stdio.h>           // For fprintf, fflush
#include <inttypes.h>        // For PRIuPTR
#include <stdint.h>          // For uintptr_t, uint8_t

// Ensure SC_EXPORT is defined correctly for building the DLL
#ifdef _MSC_VER
#  ifdef SECURE_COMM_CAPI_EXPORTS
#    define SC_EXPORT __declspec(dllexport)
#  else
#    define SC_EXPORT __declspec(dllimport)
#  endif
#else
#  define SC_EXPORT
#endif

// Initialize / deinitialize
SC_EXPORT uint32_t SC_Initialize(void) {
    return ::Initialize_Core();
}

SC_EXPORT uint32_t SC_Deinitialize(void) {
    return ::Deinitialize_Core();
}

// Session management
SC_EXPORT SC_SecureSession* SC_CreateSession(void) {
    return ::CreateSession_Core();
}

SC_EXPORT uint32_t SC_DestroySession(SC_SecureSession* session) {
    return ::DestroySession_Core(session);
}

// Key exchange
SC_EXPORT uint32_t SC_GetPublicKey(
    const SC_SecureSession* session,
    uint8_t** public_key_out,
    size_t* public_key_len_out
) {
    uint32_t rc = ::GetPublicKey_Core(session, public_key_out, public_key_len_out);
    if (rc == 0 && public_key_out && public_key_len_out) {
        uint8_t* ptr = *public_key_out;
        size_t   len = *public_key_len_out;
        // Debug print
        fprintf(
          stderr,
          "[C DEBUG] SC_GetPublicKey → ptr=0x%" PRIXPTR " len=%zu first_bytes=",
          (uintptr_t)ptr,
          len
        );
        for (size_t i = 0; i < len && i < 8; ++i) {
            fprintf(stderr, "%02x ", ptr[i]);
        }
        fprintf(stderr, "\n");
        fflush(stderr);
    }
    return rc;
}

SC_EXPORT uint32_t SC_ComputeSharedSecret(
    SC_SecureSession* session,
    const uint8_t* peer_public_key,
    size_t            peer_public_key_len
) {
    return ::ComputeSharedSecret_Core(session, peer_public_key, peer_public_key_len);
}

// Encryption
SC_EXPORT uint32_t SC_Encrypt(
    SC_SecureSession* session,
    const uint8_t* data,
    size_t            data_len,
    uint8_t** encrypted_out,
    size_t* encrypted_len_out,
    uint8_t* nonce_out,
    size_t            nonce_len
) {
    uint32_t rc = ::Encrypt_Core(
        session,
        data, data_len,
        encrypted_out, encrypted_len_out,
        nonce_out, nonce_len
    );
    if (rc == 0 && encrypted_out && encrypted_len_out) {
        uint8_t* ptr = *encrypted_out;
        size_t   len = *encrypted_len_out;
        // Debug print
        fprintf(
          stderr,
          "[C DEBUG] SC_Encrypt → ptr=0x%" PRIXPTR " len=%zu first_bytes=",
          (uintptr_t)ptr,
          len
        );
        for (size_t i = 0; i < len && i < 8; ++i) {
            fprintf(stderr, "%02x ", ptr[i]);
        }
        fprintf(stderr, "\n");
        fflush(stderr);
    }
    return rc;
}

// Decryption
SC_EXPORT uint32_t SC_Decrypt(
    const SC_SecureSession* session,
    const uint8_t* encrypted,
    size_t                  encrypted_len,
    const uint8_t* nonce,
    size_t                  nonce_len,
    uint8_t** decrypted_out,
    size_t* decrypted_len_out
) {
    uint32_t rc = ::Decrypt_Core(
        session,
        encrypted, encrypted_len,
        nonce, nonce_len,
        decrypted_out, decrypted_len_out
    );
    if (rc == 0 && decrypted_out && decrypted_len_out) {
        uint8_t* ptr = *decrypted_out;
        size_t   len = *decrypted_len_out;
        // Debug print
        fprintf(
          stderr,
          "[C DEBUG] SC_Decrypt → ptr=0x%" PRIXPTR " len=%zu first_bytes=",
          (uintptr_t)ptr,
          len
        );
        for (size_t i = 0; i < len && i < 8; ++i) {
            fprintf(stderr, "%02x ", ptr[i]);
        }
        fprintf(stderr, "\n");
        fflush(stderr);
    }
    return rc;
}

// Async encryption
SC_EXPORT uint32_t SC_EncryptAsync(
    SC_SecureSession* session,
    const uint8_t* data,
    size_t data_len,
    const uint8_t* nonce,
    size_t nonce_len,
    sc_encrypt_success_callback on_success,
    sc_error_callback on_error,
    void* user_data
) {
    return ::Encrypt_Core_Async(
        session,
        data,
        data_len,
        nonce,
        nonce_len,
        (SC_EncryptSuccessCallback)on_success,
        (SC_ErrorCallback)on_error,
        user_data
    );
}

// Async decryption
SC_EXPORT uint32_t SC_DecryptAsync(
    SC_SecureSession* session,
    const uint8_t* encrypted,
    size_t encrypted_len,
    const uint8_t* nonce,
    size_t nonce_len,
    sc_decrypt_success_callback on_success,
    sc_error_callback on_error,
    void* user_data
) {
    return ::Decrypt_Core_Async(
        session,
        encrypted,
        encrypted_len,
        nonce,
        nonce_len,
        (SC_DecryptSuccessCallback)on_success,
        (SC_ErrorCallback)on_error,
        user_data
    );
}

// Memory management
SC_EXPORT uint32_t SC_FreeBytes(uint8_t* ptr) {
    return ::FreeBytes_Core(ptr);
}

// Version & test
SC_EXPORT int32_t SC_GetVersion(void) {
    return ::GetVersion_Core();
}

SC_EXPORT int32_t SC_TestAdd(int32_t a, int32_t b) {
    return ::TestAdd_Core(a, b);
}

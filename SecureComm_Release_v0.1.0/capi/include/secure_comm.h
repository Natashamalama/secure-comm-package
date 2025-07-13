#ifndef SECURE_COMM_H
#define SECURE_COMM_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h> // For uint8_t, int32_t
#include <stddef.h> // For size_t

// Pull in the cbindgen‐generated core declarations:
#include "secure_comm_core.h"

// -----------------------------------------------------------------------------
// Visibility macro: use the same symbol as capi.cpp
// -----------------------------------------------------------------------------
#if defined(_WIN32) || defined(__CYGWIN__)
  #ifdef BUILDING_SECURE_COMM
    // Building the DLL:
    #define SC_EXPORT __declspec(dllexport)
  #else
    // Consuming the DLL:
    #define SC_EXPORT __declspec(dllimport)
  #endif
#else
  #if __GNUC__ >= 4
    #define SC_EXPORT __attribute__ ((visibility ("default")))
  #else
    #define SC_EXPORT
  #endif
#endif

// -----------------------------------------------------------------------------
// Error‐code aliases (optional, for C users)
// -----------------------------------------------------------------------------
#define SC_SUCCESS                    0
#define SC_INITIALIZATION_ERROR       1
#define SC_DEINITIALIZATION_ERROR     2
#define SC_SESSION_CREATION_ERROR     3
#define SC_SESSION_FREE_ERROR         4
#define SC_KEY_EXCHANGE_ERROR         5
#define SC_ENCRYPTION_ERROR           6
#define SC_DECRYPTION_ERROR           7
#define SC_INTEGRITY_ERROR            8
#define SC_INVALID_INPUT              9
#define SC_MEMORY_ALLOCATION_ERROR    10
#define SC_SESSION_NOT_INITIALIZED    11
#define SC_RANDOMNESS_ERROR           12

// -----------------------------------------------------------------------------
// Async callback typedefs
// -----------------------------------------------------------------------------
#if defined(_WIN32) || defined(__CYGWIN__)
  typedef void (__stdcall *sc_encrypt_success_callback)(void* user_data,
                                                        const uint8_t* encrypted_data,
                                                        size_t encrypted_len,
                                                        const uint8_t* nonce);
  typedef void (__stdcall *sc_decrypt_success_callback)(void* user_data,
                                                        const uint8_t* decrypted_data,
                                                        size_t decrypted_len);
  typedef void (__stdcall *sc_error_callback)(void* user_data,
                                              SC_SecureCommError error_code);
#else
  typedef void (*sc_encrypt_success_callback)(void* user_data,
                                              const uint8_t* encrypted_data,
                                              size_t encrypted_len,
                                              const uint8_t* nonce);
  typedef void (*sc_decrypt_success_callback)(void* user_data,
                                              const uint8_t* decrypted_data,
                                              size_t decrypted_len);
  typedef void (*sc_error_callback)(void* user_data,
                                    SC_SecureCommError error_code);
#endif

// -----------------------------------------------------------------------------
// Public API
// -----------------------------------------------------------------------------

// Initialize / deinitialize
SC_EXPORT uint32_t SC_Initialize(void);
SC_EXPORT uint32_t SC_Deinitialize(void);

// Session management
SC_EXPORT SC_SecureSession* SC_CreateSession(void);
SC_EXPORT uint32_t          SC_DestroySession(SC_SecureSession* session);

// Key exchange
SC_EXPORT uint32_t SC_GetPublicKey(
    const SC_SecureSession* session,
    uint8_t**               public_key_out,
    size_t*                 public_key_len_out
);
SC_EXPORT uint32_t SC_ComputeSharedSecret(
    SC_SecureSession* session,
    const uint8_t*    peer_public_key,
    size_t            peer_public_key_len
);

// Encryption / decryption
SC_EXPORT uint32_t SC_Encrypt(
    SC_SecureSession* session,
    const uint8_t*    data,
    size_t            data_len,
    uint8_t**         encrypted_out,
    size_t*           encrypted_len_out,
    uint8_t*          nonce_out,
    size_t            nonce_len  // typically 12 for AES-GCM
);
SC_EXPORT uint32_t SC_Decrypt(
    const SC_SecureSession* session,
    const uint8_t*          encrypted,
    size_t                  encrypted_len,
    const uint8_t*          nonce,
    size_t                  nonce_len, // typically 12 for AES-GCM
    uint8_t**               decrypted_out,
    size_t*                 decrypted_len_out
);

// Async operations
SC_EXPORT uint32_t SC_EncryptAsync(
    SC_SecureSession*           session,
    const uint8_t*              data,
    size_t                      data_len,
    const uint8_t*              nonce,
    size_t                      nonce_len,
    sc_encrypt_success_callback on_success,
    sc_error_callback           on_error,
    void*                       user_data
);
SC_EXPORT uint32_t SC_DecryptAsync(
    SC_SecureSession*           session,
    const uint8_t*              encrypted,
    size_t                      encrypted_len,
    const uint8_t*              nonce,
    size_t                      nonce_len,
    sc_decrypt_success_callback on_success,
    sc_error_callback           on_error,
    void*                       user_data
);

// Memory management
SC_EXPORT uint32_t SC_FreeBytes(uint8_t* ptr);

// Version & test
SC_EXPORT int32_t SC_GetVersion(void);
SC_EXPORT int32_t SC_TestAdd(int32_t a, int32_t b);

#ifdef __cplusplus
}
#endif

#endif // SECURE_COMM_H

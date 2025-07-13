/**
 * @file secure_comm.h
 * @brief C API for SecureComm: cross-language cryptographic communication package.
 *
 * This header defines the public C interface for session management, key exchange,
 * authenticated encryption, and decryption. It is designed for use from C, C++, and FFI bindings.
 *
 * @author Final Year Project Team
 * @date 2025
 *
 * @copyright MIT License
 */

/**
 * @defgroup error_codes Error Codes
 * @brief Error code definitions for SecureComm API functions.
 * @{
 */
#define SC_SUCCESS                    0 /**< Success */
#define SC_INITIALIZATION_ERROR       1 /**< Initialization failed */
#define SC_DEINITIALIZATION_ERROR     2 /**< Deinitialization failed */
#define SC_SESSION_CREATION_ERROR     3 /**< Session creation failed */
#define SC_SESSION_FREE_ERROR         4 /**< Session free failed */
#define SC_KEY_EXCHANGE_ERROR         5 /**< Key exchange failed */
#define SC_ENCRYPTION_ERROR           6 /**< Encryption failed */
#define SC_DECRYPTION_ERROR           7 /**< Decryption failed */
#define SC_INTEGRITY_ERROR            8 /**< Integrity/authentication failed */
#define SC_INVALID_INPUT              9 /**< Invalid input parameter */
#define SC_MEMORY_ALLOCATION_ERROR   10 /**< Memory allocation failed */
#define SC_SESSION_NOT_INITIALIZED   11 /**< Session not initialized */
#define SC_RANDOMNESS_ERROR          12 /**< Random number generation failed */
/** @} */

/**
 * @typedef sc_encrypt_success_callback
 * @brief Callback for successful asynchronous encryption.
 * @param user_data User-provided pointer
 * @param encrypted_data Pointer to encrypted data
 * @param encrypted_len Length of encrypted data
 * @param nonce Pointer to nonce used
 */

/**
 * @typedef sc_decrypt_success_callback
 * @brief Callback for successful asynchronous decryption.
 * @param user_data User-provided pointer
 * @param decrypted_data Pointer to decrypted data
 * @param decrypted_len Length of decrypted data
 */

/**
 * @typedef sc_error_callback
 * @brief Callback for asynchronous error reporting.
 * @param user_data User-provided pointer
 * @param error_code Error code
 */

/**
 * @brief Initialize the SecureComm library.
 * @return SC_SUCCESS on success, error code otherwise.
 */
SC_EXPORT uint32_t SC_Initialize(void);

/**
 * @brief Deinitialize the SecureComm library.
 * @return SC_SUCCESS on success, error code otherwise.
 */
SC_EXPORT uint32_t SC_Deinitialize(void);

/**
 * @brief Create a new secure session.
 * @return Pointer to new session, or NULL on failure.
 */
SC_EXPORT SC_SecureSession* SC_CreateSession(void);

/**
 * @brief Destroy a secure session and free resources.
 * @param session Session pointer
 * @return SC_SUCCESS on success, error code otherwise.
 */
SC_EXPORT uint32_t SC_DestroySession(SC_SecureSession* session);

/**
 * @brief Get the public key for a session.
 * @param session Session pointer
 * @param public_key_out [out] Pointer to output buffer (allocated)
 * @param public_key_len_out [out] Length of output buffer
 * @return SC_SUCCESS on success, error code otherwise.
 */
SC_EXPORT uint32_t SC_GetPublicKey(
    const SC_SecureSession* session,
    uint8_t**               public_key_out,
    size_t*                 public_key_len_out
);

/**
 * @brief Compute a shared secret with a peer's public key.
 * @param session Session pointer
 * @param peer_public_key Peer public key buffer
 * @param peer_public_key_len Length of peer public key
 * @return SC_SUCCESS on success, error code otherwise.
 */
SC_EXPORT uint32_t SC_ComputeSharedSecret(
    SC_SecureSession* session,
    const uint8_t*    peer_public_key,
    size_t            peer_public_key_len
);

/**
 * @brief Encrypt data using the session's shared secret.
 * @param session Session pointer
 * @param data Plaintext data buffer
 * @param data_len Length of plaintext
 * @param encrypted_out [out] Pointer to output buffer (allocated)
 * @param encrypted_len_out [out] Length of output buffer
 * @param nonce_out [out] Buffer to receive nonce
 * @param nonce_len Length of nonce buffer (typically 12 for AES-GCM)
 * @return SC_SUCCESS on success, error code otherwise.
 */
SC_EXPORT uint32_t SC_Encrypt(
    SC_SecureSession* session,
    const uint8_t*    data,
    size_t            data_len,
    uint8_t**         encrypted_out,
    size_t*           encrypted_len_out,
    uint8_t*          nonce_out,
    size_t            nonce_len
);

/**
 * @brief Decrypt data using the session's shared secret.
 * @param session Session pointer
 * @param encrypted Encrypted data buffer
 * @param encrypted_len Length of encrypted data
 * @param nonce Nonce buffer
 * @param nonce_len Length of nonce buffer
 * @param decrypted_out [out] Pointer to output buffer (allocated)
 * @param decrypted_len_out [out] Length of output buffer
 * @return SC_SUCCESS on success, error code otherwise.
 */
SC_EXPORT uint32_t SC_Decrypt(
    const SC_SecureSession* session,
    const uint8_t*          encrypted,
    size_t                  encrypted_len,
    const uint8_t*          nonce,
    size_t                  nonce_len,
    uint8_t**               decrypted_out,
    size_t*                 decrypted_len_out
);

/**
 * @brief Asynchronously encrypt data.
 * @param session Session pointer
 * @param data Plaintext data buffer
 * @param data_len Length of plaintext
 * @param nonce Nonce buffer
 * @param nonce_len Length of nonce buffer
 * @param on_success Success callback
 * @param on_error Error callback
 * @param user_data User-provided pointer
 * @return SC_SUCCESS on success, error code otherwise.
 */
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

/**
 * @brief Asynchronously decrypt data.
 * @param session Session pointer
 * @param encrypted Encrypted data buffer
 * @param encrypted_len Length of encrypted data
 * @param nonce Nonce buffer
 * @param nonce_len Length of nonce buffer
 * @param on_success Success callback
 * @param on_error Error callback
 * @param user_data User-provided pointer
 * @return SC_SUCCESS on success, error code otherwise.
 */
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

/**
 * @brief Free a buffer allocated by the library.
 * @param ptr Pointer to buffer
 * @return SC_SUCCESS on success, error code otherwise.
 */
SC_EXPORT uint32_t SC_FreeBytes(uint8_t* ptr);

/**
 * @brief Get the library version as an integer.
 * @return Version number
 */
SC_EXPORT int32_t SC_GetVersion(void);

/**
 * @brief Test function: add two integers.
 * @param a First integer
 * @param b Second integer
 * @return Sum of a and b
 */
SC_EXPORT int32_t SC_TestAdd(int32_t a, int32_t b);

/**
 * @file index.js
 * @brief Node.js binding for the SecureComm cryptographic communication package.
 *
 * This module provides a high-level JavaScript API for secure session management, key exchange,
 * encryption, and decryption, using the native C API via koffi FFI. It ensures safe memory handling
 * and exposes idiomatic Node.js interfaces for cryptographic operations.
 *
 * @author Final Year Project Team
 * @date 2025
 *
 * @copyright MIT License
 */

/**
 * @class SecureCommError
 * @brief Custom error class for SecureComm operations.
 * @extends Error
 * @property {string} name - Error name
 * @property {number} code - Error code from native library
 */

/**
 * @typedef {Object} SecureSession
 * @classdesc High-level session object for secure communication.
 * @constructor
 * @throws {SecureCommError} If session creation fails
 * @function destroy - Frees the native session handle
 * @function getPublicKey - Retrieves the public key for this session
 * @function computeSharedSecret - Computes a shared secret with a peer's public key
 * @function encrypt - Encrypts a plaintext buffer
 * @function decrypt - Decrypts a ciphertext buffer
 */

/**
 * @function initialize
 * @memberof module:secure_comm_node
 * @brief Initializes the SecureComm native library.
 * @throws {SecureCommError} If initialization fails
 */

/**
 * @function deinitialize
 * @memberof module:secure_comm_node
 * @brief Deinitializes the SecureComm native library.
 * @throws {SecureCommError} If deinitialization fails
 */

/**
 * @function decodeAndCopy
 * @private
 * @brief Decodes a pointer and length buffer from native out-params and copies the memory to a Node.js Buffer.
 * @param {Buffer} ptrBuf - Buffer containing the pointer value
 * @param {number} lenNum - Length of the memory region
 * @returns {{buffer: Buffer, rawPtr: bigint}} The copied buffer and raw pointer value
 */

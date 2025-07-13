#include <iostream>
#include <vector> 
#include <cstring>
#include <cstdio> 
#include <string> 
#include <algorithm> // Required for std::max
#include <atomic>
#include <thread>
#include <chrono>

#include "secure_comm.h" // Your C API header

#ifndef NONCE_LEN 
#define NONCE_LEN 12
#endif

#define SC_FAILURE 1 // Define a generic failure code

// Globals for async test result
std::atomic<bool> async_decrypt_done{false};
std::atomic<bool> async_decrypt_success{false};

// Function to report test results
void report_test_result(const char* test_name, uint32_t actual, uint32_t expected) {
    printf("%s: %s\n", test_name, (actual == expected) ? "PASS" : "FAIL");
    fflush(stdout);
}

void async_decrypt_success_cb(void* user_data, const uint8_t* decrypted_data, size_t decrypted_len) {
    const char* expected = static_cast<const char*>(user_data);
    if (decrypted_data && decrypted_len == strlen(expected) && memcmp(decrypted_data, expected, decrypted_len) == 0) {
        async_decrypt_success = true;
    } else {
        async_decrypt_success = false;
    }
    async_decrypt_done = true;
}

void async_decrypt_error_cb(void* user_data, SC_SecureCommError error_code) {
    printf("[Async Decrypt] Error callback called, code: %u\n", error_code);
    async_decrypt_success = false;
    async_decrypt_done = true;
}

void test_null_pointer_errors() {
    printf("\n[Edge Case] NULL pointer tests:\n"); fflush(stdout);
    SC_SecureSession* session = SC_CreateSession(); 
    
    uint8_t* pub_ptr = nullptr;
    size_t pub_len = 0;
    uint8_t dummy_data[16] = {'a','b','c'}; 
    uint8_t dummy_nonce[NONCE_LEN] = {0};

    report_test_result("SC_GetPublicKey(NULL, &ptr, &len)", SC_GetPublicKey(nullptr, &pub_ptr, &pub_len), SC_INVALID_INPUT);
    if (session) report_test_result("SC_GetPublicKey(session, NULL, &len)", SC_GetPublicKey(session, nullptr, &pub_len), SC_INVALID_INPUT);
    else printf("Skipping test, session creation failed for null pointer tests.\n");
    if (session) report_test_result("SC_GetPublicKey(session, &ptr, NULL)", SC_GetPublicKey(session, &pub_ptr, nullptr), SC_INVALID_INPUT);
    
    if (session) report_test_result("SC_ComputeSharedSecret(session, NULL, 32)", SC_ComputeSharedSecret(session, nullptr, 32), SC_INVALID_INPUT);
    report_test_result("SC_ComputeSharedSecret(NULL, data, 32)", SC_ComputeSharedSecret(nullptr, dummy_data, 32), SC_INVALID_INPUT);

    report_test_result("SC_Encrypt(NULL, data, ...)", SC_Encrypt(nullptr, dummy_data, 3, &pub_ptr, &pub_len, dummy_nonce, NONCE_LEN), SC_INVALID_INPUT);
    if (session) report_test_result("SC_Encrypt(session, NULL data, ...)", SC_Encrypt(session, nullptr, 0, &pub_ptr, &pub_len, dummy_nonce, NONCE_LEN), SC_INVALID_INPUT); 
    if (session) report_test_result("SC_Encrypt(session, data, NULL out_ptr, ...)", SC_Encrypt(session, dummy_data, 3, nullptr, &pub_len, dummy_nonce, NONCE_LEN), SC_INVALID_INPUT);
    if (session) report_test_result("SC_Encrypt(session, data, ..., NULL out_len, ...)", SC_Encrypt(session, dummy_data, 3, &pub_ptr, nullptr, dummy_nonce, NONCE_LEN), SC_INVALID_INPUT);
    if (session) report_test_result("SC_Encrypt(session, data, ..., ..., NULL nonce_out)", SC_Encrypt(session, dummy_data, 3, &pub_ptr, &pub_len, nullptr, NONCE_LEN), SC_INVALID_INPUT);

    report_test_result("SC_Decrypt(NULL, data, ...)", SC_Decrypt(nullptr, dummy_data, 16, dummy_nonce, NONCE_LEN, &pub_ptr, &pub_len), SC_INVALID_INPUT);
    if (session) report_test_result("SC_Decrypt(session, NULL data, ...)", SC_Decrypt(session, nullptr, 16, dummy_nonce, NONCE_LEN, &pub_ptr, &pub_len), SC_INVALID_INPUT);
    if (session) report_test_result("SC_Decrypt(session, data, NULL nonce, ...)", SC_Decrypt(session, dummy_data, 16, nullptr, NONCE_LEN, &pub_ptr, &pub_len), SC_INVALID_INPUT);
    if (session) report_test_result("SC_Decrypt(session, data, ..., NULL out_ptr, ...)", SC_Decrypt(session, dummy_data, 16, dummy_nonce, NONCE_LEN, nullptr, &pub_len), SC_INVALID_INPUT);
    if (session) report_test_result("SC_Decrypt(session, data, ..., ..., NULL out_len)", SC_Decrypt(session, dummy_data, 16, dummy_nonce, NONCE_LEN, &pub_ptr, nullptr), SC_INVALID_INPUT);
    
    SC_FreeBytes(nullptr); 
    printf("SC_FreeBytes(NULL): (no-op, success assumed)\n"); fflush(stdout);

    report_test_result("SC_DestroySession(NULL)", SC_DestroySession(nullptr), SC_INVALID_INPUT);
    
    if (session) { 
        SC_DestroySession(session);
        session = nullptr;
    }
}

void test_invalid_lengths() {
    printf("\n[Edge Case] Invalid length tests:\n"); fflush(stdout);
    SC_SecureSession* session = SC_CreateSession();
    if (!session) {
        printf("Critical error: Failed to create session for invalid length tests.\n");
        return;
    }
    uint8_t dummy_peer_pub_key[32] = {0}; 
    uint8_t dummy_nonce_valid_len[NONCE_LEN] = {0};
    uint8_t dummy_nonce_invalid_len[8] = {0}; 
    uint8_t dummy_ciphertext_short[3] = {'x','y','z'}; 
    uint8_t dummy_ciphertext_min_tag_size[16] = {0}; 
    uint8_t dummy_plaintext[3] = {'a','b','c'};
    uint8_t* out_buffer = nullptr;
    size_t out_len = 0;

    report_test_result("SC_ComputeSharedSecret(..., len 31)", SC_ComputeSharedSecret(session, dummy_peer_pub_key, 31), SC_INVALID_INPUT);
    report_test_result("SC_ComputeSharedSecret(..., len 0)", SC_ComputeSharedSecret(session, dummy_peer_pub_key, 0), SC_INVALID_INPUT);
    
    SC_SecureSession* peer_session_for_setup = SC_CreateSession();
    uint8_t* peer_pub_key_for_setup_ptr = nullptr;
    size_t peer_pub_key_for_setup_len = 0;
    if (peer_session_for_setup) {
        if (SC_GetPublicKey(peer_session_for_setup, &peer_pub_key_for_setup_ptr, &peer_pub_key_for_setup_len) == SC_SUCCESS && peer_pub_key_for_setup_ptr) {
             if(session) SC_ComputeSharedSecret(session, peer_pub_key_for_setup_ptr, peer_pub_key_for_setup_len);
        } else {
            printf("Warning: Could not set up shared secret for invalid length Encrypt/Decrypt tests.\n");
        }
        SC_FreeBytes(peer_pub_key_for_setup_ptr);
        SC_DestroySession(peer_session_for_setup);
    } else {
         printf("Warning: Could not create peer session for invalid length Encrypt/Decrypt tests setup.\n");
    }

    report_test_result("SC_Encrypt(..., nonce_len 8)", SC_Encrypt(session, dummy_plaintext, 3, &out_buffer, &out_len, dummy_nonce_invalid_len, 8), SC_INVALID_INPUT);
    SC_FreeBytes(out_buffer); out_buffer = nullptr; 

    report_test_result("SC_Decrypt(..., nonce_len 8)", SC_Decrypt(session, dummy_ciphertext_min_tag_size, 16, dummy_nonce_invalid_len, 8, &out_buffer, &out_len), SC_INVALID_INPUT);
    SC_FreeBytes(out_buffer); out_buffer = nullptr;

    report_test_result("SC_Decrypt(..., ciphertext_len 3)", SC_Decrypt(session, dummy_ciphertext_short, 3, dummy_nonce_valid_len, NONCE_LEN, &out_buffer, &out_len), SC_INVALID_INPUT);
    SC_FreeBytes(out_buffer); out_buffer = nullptr;
    
    if (session) SC_DestroySession(session);
}

void test_state_violations() {
    printf("\n[Edge Case] State violation tests:\n"); fflush(stdout);
    SC_Initialize(); 
    SC_SecureSession* session = SC_CreateSession();
    if (!session) {
        printf("Critical error: Failed to create session for state violation tests (1).\n");
        return;
    }
    uint8_t* out_buffer = nullptr;
    size_t out_len = 0;
    uint8_t nonce[NONCE_LEN] = {0};
    uint8_t plaintext[3] = {'a','b','c'};

    report_test_result("SC_Encrypt before shared secret", SC_Encrypt(session, plaintext, 3, &out_buffer, &out_len, nonce, NONCE_LEN), SC_SESSION_NOT_INITIALIZED);
    SC_FreeBytes(out_buffer); out_buffer = nullptr;

    SC_DestroySession(session);
    session = nullptr; 
    report_test_result("SC_Encrypt after destroy (with NULL session)", SC_Encrypt(session, plaintext, 3, &out_buffer, &out_len, nonce, NONCE_LEN), SC_INVALID_INPUT);
    SC_FreeBytes(out_buffer); out_buffer = nullptr;

    SC_Initialize(); 
    session = SC_CreateSession(); 
    if (!session) {
        printf("Critical error: Failed to create session for state violation tests (2).\n");
        return;
    }
    
    SC_Deinitialize(); 
    report_test_result("SC_Encrypt after deinit (using old session)", SC_Encrypt(session, plaintext, 3, &out_buffer, &out_len, nonce, NONCE_LEN), SC_INITIALIZATION_ERROR); 
    SC_FreeBytes(out_buffer); out_buffer = nullptr;
    
    SC_SecureSession* session_after_deinit = SC_CreateSession();
    report_test_result("SC_CreateSession after deinit", session_after_deinit == nullptr ? SC_INITIALIZATION_ERROR : SC_SUCCESS , SC_INITIALIZATION_ERROR);
    if(session_after_deinit) SC_DestroySession(session_after_deinit);
    
    SC_Initialize(); 
}

void test_crypto_failures() {
    printf("\n[Edge Case] Crypto failure tests:\n"); fflush(stdout);
    SC_SecureSession* alice = SC_CreateSession();
    SC_SecureSession* bob = SC_CreateSession();
    if (!alice || !bob) {
        printf("Critical error: Failed to create sessions for crypto failure tests.\n");
        if(alice) SC_DestroySession(alice);
        if(bob) SC_DestroySession(bob);
        return;
    }

    uint8_t *alice_pub = nullptr, *bob_pub = nullptr;
    size_t alice_pub_len = 0, bob_pub_len = 0;
    SC_GetPublicKey(alice, &alice_pub, &alice_pub_len);
    SC_GetPublicKey(bob, &bob_pub, &bob_pub_len);
    
    if (!alice_pub || !bob_pub) {
        printf("Critical error: Failed to get public keys for crypto failure tests.\n");
        SC_FreeBytes(alice_pub); SC_FreeBytes(bob_pub);
        SC_DestroySession(alice); SC_DestroySession(bob);
        return;
    }

    SC_ComputeSharedSecret(alice, bob_pub, bob_pub_len);
    SC_ComputeSharedSecret(bob, alice_pub, alice_pub_len);

    const char* plaintext_str = "Test message for crypto failures";
    size_t plaintext_len = strlen(plaintext_str);
    uint8_t* ciphertext = nullptr;
    size_t ciphertext_len = 0;
    uint8_t nonce[NONCE_LEN] = {0};
    uint8_t* decrypted = nullptr;
    size_t decrypted_len = 0;
    uint32_t err;

    err = SC_Encrypt(alice, (const uint8_t*)plaintext_str, plaintext_len, &ciphertext, &ciphertext_len, nonce, NONCE_LEN);
    if (err != SC_SUCCESS) {
        printf("Initial encryption failed in crypto_failures test, aborting sub-tests. Error: %d\n", err);
        SC_FreeBytes(alice_pub); SC_FreeBytes(bob_pub); SC_FreeBytes(ciphertext); 
        SC_DestroySession(alice); SC_DestroySession(bob);
        return;
    }

    if (ciphertext && ciphertext_len > 0) { 
        uint8_t* tampered_ciphertext = new uint8_t[ciphertext_len]; 
        memcpy(tampered_ciphertext, ciphertext, ciphertext_len);
        tampered_ciphertext[0] ^= 0xFF; 
        err = SC_Decrypt(bob, tampered_ciphertext, ciphertext_len, nonce, NONCE_LEN, &decrypted, &decrypted_len);
        report_test_result("SC_Decrypt with tampered ciphertext", err, SC_DECRYPTION_ERROR);
        SC_FreeBytes(decrypted); decrypted = nullptr;
        delete[] tampered_ciphertext; 
    } else {
         printf("Skipping tampered ciphertext test: initial ciphertext is NULL or empty.\n");
    }

    SC_FreeBytes(ciphertext); ciphertext = nullptr; 
    err = SC_Encrypt(alice, (const uint8_t*)plaintext_str, plaintext_len, &ciphertext, &ciphertext_len, nonce, NONCE_LEN);
     if (err != SC_SUCCESS || !ciphertext) { 
        printf("Re-encryption for wrong nonce test failed. Error: %d\n", err);
        SC_FreeBytes(alice_pub); SC_FreeBytes(bob_pub); SC_FreeBytes(ciphertext); 
        SC_DestroySession(alice); SC_DestroySession(bob);
        return;
    }

    uint8_t wrong_nonce[NONCE_LEN];
    memcpy(wrong_nonce, nonce, NONCE_LEN);
    if (NONCE_LEN > 0) wrong_nonce[0] ^= 0xFF; 
    
    err = SC_Decrypt(bob, ciphertext, ciphertext_len, wrong_nonce, NONCE_LEN, &decrypted, &decrypted_len);
    report_test_result("SC_Decrypt with wrong nonce", err, SC_DECRYPTION_ERROR);
    SC_FreeBytes(decrypted); decrypted = nullptr;

    SC_FreeBytes(alice_pub);
    SC_FreeBytes(bob_pub);
    SC_FreeBytes(ciphertext); 
    SC_DestroySession(alice);
    SC_DestroySession(bob);
}

void test_stability_and_memory(int iterations) {
    uint32_t err_code_loop = SC_SUCCESS;

    for (int i = 0; i < iterations; ++i) {
        SC_SecureSession* alice = SC_CreateSession();
        SC_SecureSession* bob = SC_CreateSession();

        if (!alice || !bob) {
            err_code_loop = SC_FAILURE;
            break;
        }

        uint8_t *alice_pub = nullptr, *bob_pub = nullptr;
        size_t alice_pub_len = 0, bob_pub_len = 0;

        err_code_loop = SC_GetPublicKey(alice, &alice_pub, &alice_pub_len);
        if (err_code_loop != SC_SUCCESS) break;

        err_code_loop = SC_GetPublicKey(bob, &bob_pub, &bob_pub_len);
        if (err_code_loop != SC_SUCCESS) break;

        if (!alice_pub || !bob_pub) {
            err_code_loop = SC_FAILURE;
            break;
        }

        err_code_loop = SC_ComputeSharedSecret(alice, bob_pub, bob_pub_len);
        if (err_code_loop != SC_SUCCESS) break;

        err_code_loop = SC_ComputeSharedSecret(bob, alice_pub, alice_pub_len);
        if (err_code_loop != SC_SUCCESS) break;

        const char* plaintext = "Loop test message for stability and memory check.";
        size_t plaintext_len = strlen(plaintext);
        uint8_t* ciphertext = nullptr;
        size_t ciphertext_len = 0;
        uint8_t nonce[NONCE_LEN] = {0};

        err_code_loop = SC_Encrypt(alice, (const uint8_t*)plaintext, plaintext_len, &ciphertext, &ciphertext_len, nonce, NONCE_LEN);
        if (err_code_loop != SC_SUCCESS) break;

        uint8_t* decrypted = nullptr;
        size_t decrypted_len = 0;
        if (ciphertext) {
            err_code_loop = SC_Decrypt(bob, ciphertext, ciphertext_len, nonce, NONCE_LEN, &decrypted, &decrypted_len);
            if (err_code_loop != SC_SUCCESS || decrypted_len != plaintext_len || memcmp(plaintext, decrypted, plaintext_len) != 0) {
                err_code_loop = SC_FAILURE;
                SC_FreeBytes(ciphertext);
                SC_FreeBytes(decrypted);
                break;
            }
        } else {
            err_code_loop = SC_FAILURE;
            break;
        }

        SC_FreeBytes(ciphertext);
        SC_FreeBytes(decrypted);
        SC_FreeBytes(alice_pub);
        SC_FreeBytes(bob_pub);
        SC_DestroySession(alice);
        SC_DestroySession(bob);

        if (err_code_loop != SC_SUCCESS) break;
    }

    if (err_code_loop == SC_SUCCESS) {
        printf("[Stability Test] Completed %d iterations successfully.\n", iterations);
    } else {
        printf("[Stability Test] Failed during execution.\n");
    }
}

void test_async_decrypt() {
    printf("\n[Test] SC_DecryptAsync basic roundtrip:\n"); fflush(stdout);
    SC_SecureSession* alice = SC_CreateSession();
    SC_SecureSession* bob = SC_CreateSession();
    if (!alice || !bob) {
        printf("Failed to create sessions for async decrypt test.\n");
        return;
    }
    uint8_t *alice_pub = nullptr, *bob_pub = nullptr;
    size_t alice_pub_len = 0, bob_pub_len = 0;
    if (SC_GetPublicKey(alice, &alice_pub, &alice_pub_len) != SC_SUCCESS ||
        SC_GetPublicKey(bob, &bob_pub, &bob_pub_len) != SC_SUCCESS) {
        printf("Failed to get public keys for async decrypt test.\n");
        SC_DestroySession(alice); SC_DestroySession(bob);
        return;
    }
    if (SC_ComputeSharedSecret(alice, bob_pub, bob_pub_len) != SC_SUCCESS ||
        SC_ComputeSharedSecret(bob, alice_pub, alice_pub_len) != SC_SUCCESS) {
        printf("Failed to compute shared secrets for async decrypt test.\n");
        SC_DestroySession(alice); SC_DestroySession(bob);
        return;
    }
    const char* plaintext = "Async test message";
    size_t plaintext_len = strlen(plaintext);
    uint8_t* ciphertext = nullptr;
    size_t ciphertext_len = 0;
    uint8_t nonce[NONCE_LEN] = {0};
    if (SC_Encrypt(alice, (const uint8_t*)plaintext, plaintext_len, &ciphertext, &ciphertext_len, nonce, NONCE_LEN) != SC_SUCCESS) {
        printf("Encryption failed in async decrypt test.\n");
        SC_DestroySession(alice); SC_DestroySession(bob);
        return;
    }
    async_decrypt_done = false;
    async_decrypt_success = false;
    // Call async decrypt
    SC_DecryptAsync(bob, ciphertext, ciphertext_len, nonce, NONCE_LEN, async_decrypt_success_cb, async_decrypt_error_cb, (void*)plaintext);
    // Wait for callback (with timeout)
    int wait_ms = 0;
    while (!async_decrypt_done && wait_ms < 2000) {
        std::this_thread::sleep_for(std::chrono::milliseconds(10));
        wait_ms += 10;
    }
    if (async_decrypt_done && async_decrypt_success) {
        printf("SC_DecryptAsync: PASS\n");
    } else {
        printf("SC_DecryptAsync: FAIL\n");
    }
    SC_FreeBytes(ciphertext);
    SC_FreeBytes(alice_pub);
    SC_FreeBytes(bob_pub);
    SC_DestroySession(alice);
    SC_DestroySession(bob);
}

int main() {
    int overall_error_count = 0;
    uint32_t api_status;

    api_status = SC_Initialize();
    if (api_status != SC_SUCCESS) {
        return 1;
    }

    SC_SecureSession* alice_main = SC_CreateSession();
    SC_SecureSession* bob_main = SC_CreateSession();

    if (!alice_main || !bob_main) {
        overall_error_count++;
    } else {
        uint8_t *alice_pub = nullptr, *bob_pub = nullptr;
        size_t alice_pub_len = 0, bob_pub_len = 0;

        if (SC_GetPublicKey(alice_main, &alice_pub, &alice_pub_len) != SC_SUCCESS) { overall_error_count++; }
        if (SC_GetPublicKey(bob_main, &bob_pub, &bob_pub_len) != SC_SUCCESS) { overall_error_count++; }

        if (alice_pub && bob_pub) { 
            if (SC_ComputeSharedSecret(alice_main, bob_pub, bob_pub_len) != SC_SUCCESS) { overall_error_count++; }
            if (SC_ComputeSharedSecret(bob_main, alice_pub, alice_pub_len) != SC_SUCCESS) { overall_error_count++; }

            const char* plaintext = "Hello, Bob! This is Alice.";
            size_t plaintext_len = strlen(plaintext);
            uint8_t* ciphertext = nullptr;
            size_t ciphertext_len = 0;
            uint8_t nonce[NONCE_LEN] = {0};

            if (SC_Encrypt(alice_main, (const uint8_t*)plaintext, plaintext_len, &ciphertext, &ciphertext_len, nonce, NONCE_LEN) == SC_SUCCESS) {
                uint8_t* decrypted = nullptr;
                size_t decrypted_len = 0;
                if (SC_Decrypt(bob_main, ciphertext, ciphertext_len, nonce, NONCE_LEN, &decrypted, &decrypted_len) == SC_SUCCESS) {
                    if (decrypted && plaintext_len > 0 && (decrypted_len != plaintext_len || memcmp(plaintext, decrypted, plaintext_len) != 0)) {
                        overall_error_count++;
                    }
                } else { overall_error_count++; }
                SC_FreeBytes(decrypted);
            } else { overall_error_count++; }
            SC_FreeBytes(ciphertext);
        }
        SC_FreeBytes(alice_pub);
        SC_FreeBytes(bob_pub);
    }
    if(alice_main) { SC_DestroySession(alice_main); alice_main = nullptr; }
    if(bob_main) { SC_DestroySession(bob_main); bob_main = nullptr; }

    test_null_pointer_errors();
    test_invalid_lengths();
    test_state_violations();
    test_crypto_failures();
    test_stability_and_memory(10000); 
    test_async_decrypt();

    api_status = SC_Deinitialize();
    if (api_status != SC_SUCCESS) {
        overall_error_count++;
    }

    if (overall_error_count > 0) {
        printf("\nTest suite encountered %d error(s) in main flow.\n", overall_error_count);
        return 1;
    }
    printf("\nAll tests completed.\n");
    return 0;
}
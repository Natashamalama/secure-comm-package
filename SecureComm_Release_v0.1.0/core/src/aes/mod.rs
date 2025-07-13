//! AES-GCM encryption and decryption operations.

// Imports from the aes-gcm crate for AEAD (Authenticated Encryption with Associated Data) operations.
use aes_gcm::aead::{Aead, KeyInit}; // Removed unused OsRng, AeadCore
use aes_gcm::{Aes256Gcm, Key, Nonce}; // Using AES-256-GCM variant
use std::fmt;

// Define an error type for AES operations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // Suppress warnings about never-constructed enum variants
pub enum AesError {
    EncryptionFailed,
    DecryptionFailed,       // This error from aes_gcm::Error typically means authentication (tag) failure
    InvalidKeyLength,       // Should be caught by KeyInit if key is wrong size
    InvalidNonceLength,     // Should be caught by Nonce::from_slice if nonce is wrong size
}

impl fmt::Display for AesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AesError::EncryptionFailed => write!(f, "AES: Encryption failed"),
            AesError::DecryptionFailed => write!(f, "AES: Decryption failed (authentication tag mismatch or other error)"),
            AesError::InvalidKeyLength => write!(f, "AES: Invalid key length provided for AES-256-GCM (must be 32 bytes)"),
            AesError::InvalidNonceLength => write!(f, "AES: Invalid nonce length provided for AES-GCM (must be 12 bytes)"),
        }
    }
}

/// Represents an AES-GCM cipher instance, initialized with a 32-byte key.
pub struct AesGcmKey {
    cipher: Aes256Gcm,
}

impl AesGcmKey {
    /// Creates a new AES-GCM cipher instance from a 32-byte key.
    /// Panics if the key length is incorrect (though `Key::<Aes256Gcm>::from_slice` handles this).
    pub fn new(key_bytes: &[u8; 32]) -> Self {
        let key = Key::<Aes256Gcm>::from_slice(key_bytes);
        AesGcmKey {
            cipher: Aes256Gcm::new(key),
        }
    }

    /// Encrypts the given plaintext using AES-GCM with the provided 12-byte nonce.
    /// Returns the ciphertext (which includes the 16-byte authentication tag appended).
    /// The nonce MUST be unique for every encryption operation performed with the same key.
    pub fn encrypt(&self, plaintext: &[u8], nonce_bytes: &[u8; 12]) -> Result<Vec<u8>, AesError> {
        let nonce = Nonce::from_slice(nonce_bytes); // Converts [u8; 12] into Nonce type
        
        // The `encrypt` method from the `Aead` trait takes a nonce and a payload.
        // The payload can be just the plaintext, or plaintext + associated data.
        // For simplicity, we're not using AAD here, but it could be added.
        // It returns a Vec<u8> containing ciphertext + tag.
        self.cipher.encrypt(nonce, plaintext)
            .map_err(|_e| AesError::EncryptionFailed) // Map aes_gcm::Error to our AesError
    }

    /// Decrypts the given ciphertext (which should include the appended authentication tag)
    /// using AES-GCM with the provided 12-byte nonce.
    /// Verifies the authentication tag.
    /// Returns the plaintext if decryption and authentication are successful.
    pub fn decrypt(&self, ciphertext_with_tag: &[u8], nonce_bytes: &[u8; 12]) -> Result<Vec<u8>, AesError> {
        let nonce = Nonce::from_slice(nonce_bytes);
        
        // The `decrypt` method verifies the tag and returns plaintext if successful.
        // If the tag is invalid or any other decryption error occurs, it returns an error.
        self.cipher.decrypt(nonce, ciphertext_with_tag)
            .map_err(|_e| AesError::DecryptionFailed) // Map aes_gcm::Error to our AesError
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pal; // For generating random key and nonce in tests

    #[test]
    fn test_aes_gcm_encrypt_decrypt_roundtrip() {
        let mut key_bytes = [0u8; 32];
        pal::generate_random_bytes(&mut key_bytes).expect("Failed to generate random key for AES test");
        
        let aes_key = AesGcmKey::new(&key_bytes);
        let plaintext = b"This is a secret message for AES-GCM.";

        let mut nonce_bytes = [0u8; 12];
        pal::generate_random_bytes(&mut nonce_bytes).expect("Failed to generate nonce for AES test");

        match aes_key.encrypt(plaintext, &nonce_bytes) {
            Ok(ciphertext) => {
                assert_ne!(plaintext.to_vec(), ciphertext, "Ciphertext should not be same as plaintext");
                // AES-GCM ciphertext is typically plaintext.len() + 16 bytes (for the tag)
                assert_eq!(ciphertext.len(), plaintext.len() + 16, "Ciphertext length is incorrect");

                match aes_key.decrypt(&ciphertext, &nonce_bytes) {
                    Ok(decrypted_plaintext) => {
                        assert_eq!(plaintext.to_vec(), decrypted_plaintext, "Decrypted plaintext should match original");
                    }
                    Err(e) => panic!("AES decryption failed: {}", e),
                }
            }
            Err(e) => panic!("AES encryption failed: {}", e),
        }
    }

    #[test]
    fn test_aes_gcm_decrypt_tampered_ciphertext() {
        let mut key_bytes = [0u8; 32];
        pal::generate_random_bytes(&mut key_bytes).expect("Failed to generate random key");
        let aes_key = AesGcmKey::new(&key_bytes);
        let plaintext = b"Another secret to be tampered with.";

        let mut nonce_bytes = [0u8; 12];
        pal::generate_random_bytes(&mut nonce_bytes).expect("Failed to generate nonce");

        let mut ciphertext = aes_key.encrypt(plaintext, &nonce_bytes).expect("Encryption failed");
        
        // Tamper with the ciphertext (e.g., flip a bit in the ciphertext part, not the tag)
        if ciphertext.len() > 1 { // Ensure there's something to tamper before the tag
            ciphertext[0] ^= 0x01; 
        } else if !ciphertext.is_empty() { // If only tag exists (unlikely for non-empty plaintext)
             ciphertext[0] ^= 0x01;
        }


        match aes_key.decrypt(&ciphertext, &nonce_bytes) {
            Ok(_) => panic!("Decryption should have failed for tampered ciphertext"),
            Err(e) => assert_eq!(e, AesError::DecryptionFailed, "Expected DecryptionFailed error for tampered data"),
        }
    }

     #[test]
    fn test_aes_gcm_decrypt_wrong_nonce() {
        let mut key_bytes = [0u8; 32];
        pal::generate_random_bytes(&mut key_bytes).expect("Failed to generate random key");
        let aes_key = AesGcmKey::new(&key_bytes);
        let plaintext = b"Secret with wrong nonce test.";

        let mut nonce_bytes1 = [0u8; 12];
        pal::generate_random_bytes(&mut nonce_bytes1).expect("Failed to generate nonce 1");
        
        let mut nonce_bytes2 = [0u8; 12];
        loop { 
            pal::generate_random_bytes(&mut nonce_bytes2).expect("Failed to generate nonce 2");
            if nonce_bytes1 != nonce_bytes2 { // Ensure nonce2 is different
                break;
            }
        }

        let ciphertext = aes_key.encrypt(plaintext, &nonce_bytes1).expect("Encryption failed");
        
        match aes_key.decrypt(&ciphertext, &nonce_bytes2) { // Try decrypting with wrong nonce
            Ok(_) => panic!("Decryption should have failed with wrong nonce"),
            Err(e) => assert_eq!(e, AesError::DecryptionFailed),
        }
    }

    #[test]
    fn test_empty_plaintext_encryption() {
        let mut key_bytes = [0u8; 32];
        pal::generate_random_bytes(&mut key_bytes).expect("Failed to generate random key");
        let aes_key = AesGcmKey::new(&key_bytes);
        let plaintext = b""; // Empty plaintext

        let mut nonce_bytes = [0u8; 12];
        pal::generate_random_bytes(&mut nonce_bytes).expect("Failed to generate nonce");

        let ciphertext = aes_key.encrypt(plaintext, &nonce_bytes).expect("Encryption of empty plaintext failed");
        assert_eq!(ciphertext.len(), 16, "Ciphertext for empty plaintext should be just the 16-byte tag");

        let decrypted_plaintext = aes_key.decrypt(&ciphertext, &nonce_bytes).expect("Decryption of empty plaintext's ciphertext failed");
        assert_eq!(plaintext.to_vec(), decrypted_plaintext, "Decrypted empty plaintext should be empty");
    }
}

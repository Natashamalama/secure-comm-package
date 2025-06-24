//! Diffie-Hellman Key Exchange (X25519) operations.

use crate::pal::{self, PalError};
use x25519_dalek::{StaticSecret, PublicKey, SharedSecret};
use std::fmt;

// Define an error type for DH operations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum DhError {
    RandomnessGenerationFailed,
    SharedSecretComputationFailed, // Kept for consistency, though x25519-dalek handles this internally
    InvalidPeerKey,
}

impl fmt::Display for DhError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DhError::RandomnessGenerationFailed => write!(f, "DH: Failed to generate random bytes for key"),
            DhError::SharedSecretComputationFailed => write!(f, "DH: Shared secret computation failed (should not typically occur with x25519-dalek if keys are valid)"),
            DhError::InvalidPeerKey => write!(f, "DH: Invalid peer public key provided"),
        }
    }
}

impl From<PalError> for DhError {
    fn from(err: PalError) -> Self {
        match err {
            PalError::RandomGenerationFailed => DhError::RandomnessGenerationFailed,
            _ => DhError::RandomnessGenerationFailed, // Default or map other PalErrors as needed
        }
    }
}

/// Represents an X25519 key pair for a single session.
/// Renamed from EphemeralKeyPair to DHKeyPair to match usage in key_management.
pub struct DHKeyPair {
    secret: StaticSecret, // Use StaticSecret for deterministic construction
    public: PublicKey,
}

impl DHKeyPair {
    /// Generates a new X25519 ephemeral key pair.
    /// Renamed from new() to generate() to match usage in key_management.
    pub fn generate() -> Result<Self, DhError> {
        let mut private_key_bytes = [0u8; 32];
        pal::generate_random_bytes(&mut private_key_bytes)?;
        println!("[DEBUG] DHKeyPair::generate private: {:?}", private_key_bytes);

        let secret = StaticSecret::from(private_key_bytes);
        let public = PublicKey::from(&secret);
        println!("[DEBUG] DHKeyPair::generate public: {:?}", public.as_bytes());
        Ok(DHKeyPair { secret, public })
    }

    /// Returns the public key part of the key pair as a byte array.
    pub fn public_key_bytes(&self) -> [u8; 32] {
        *self.public.as_bytes()
    }

    /// Computes the shared secret with a peer's public key bytes.
    /// Returns the raw 32-byte shared secret.
    pub fn compute_shared_secret(&self, peer_public_key_bytes: &[u8; 32]) -> Result<[u8; 32], DhError> {
        let peer_public_key = PublicKey::from(*peer_public_key_bytes);
        let shared_secret_obj: SharedSecret = self.secret.diffie_hellman(&peer_public_key);
        Ok(*shared_secret_obj.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_new_dh_keypair() {
        let keypair = DHKeyPair::generate().unwrap();
        assert!(keypair.public_key_bytes().iter().any(|&b| b != 0));
    }

    #[test]
    fn test_different_dh_keypairs_are_different() {
        let keypair1 = DHKeyPair::generate().unwrap();
        let keypair2 = DHKeyPair::generate().unwrap();
        assert_ne!(keypair1.public_key_bytes(), keypair2.public_key_bytes());
    }

    #[test]
    fn test_dh_shared_secret_computation() {
        let alice_keypair = DHKeyPair::generate().unwrap();
        let bob_keypair = DHKeyPair::generate().unwrap();
        let shared_secret_alice = alice_keypair.compute_shared_secret(&bob_keypair.public_key_bytes()).unwrap();
        let shared_secret_bob = bob_keypair.compute_shared_secret(&alice_keypair.public_key_bytes()).unwrap();
        assert_eq!(shared_secret_alice, shared_secret_bob);
        assert!(shared_secret_alice.iter().any(|&b| b != 0));
    }

    #[test]
    fn test_x25519_rfc7748_test_vector() {
        let alice_private = [
            0x77, 0x07, 0x6d, 0x0a, 0x73, 0x18, 0xa5, 0x7d,
            0x3c, 0x16, 0xc1, 0x72, 0x51, 0xb2, 0x66, 0x45,
            0xdf, 0x4c, 0x2f, 0x87, 0xeb, 0xc0, 0x99, 0x2a,
            0xb1, 0x77, 0xfb, 0xa5, 0x1d, 0xb9, 0x2c, 0x2a
        ];
        let bob_private = [
            0x5d, 0xab, 0x08, 0x7e, 0x62, 0x4a, 0x8a, 0x4b,
            0x79, 0xe1, 0x7f, 0x8b, 0x83, 0x80, 0x0e, 0xe6,
            0x6f, 0x3b, 0xb1, 0x29, 0x26, 0x18, 0xb6, 0xfd,
            0x1c, 0x2f, 0x8b, 0x27, 0xff, 0x88, 0xe0, 0xeb
        ];
        let basepoint = [9u8; 1].iter().cloned().chain([0u8; 31]).collect::<Vec<u8>>().try_into().unwrap();
        let alice_public = x25519_dalek::x25519(alice_private, basepoint);
        let bob_public = x25519_dalek::x25519(bob_private, basepoint);
        let alice_shared = x25519_dalek::x25519(alice_private, bob_public);
        let bob_shared = x25519_dalek::x25519(bob_private, alice_public);
        let expected_shared = [
            0x4a, 0x5d, 0x9d, 0x5b, 0xa4, 0xce, 0x2d, 0xe1,
            0x72, 0x8e, 0x3b, 0xf4, 0x80, 0x35, 0x0f, 0x25,
            0xe0, 0x7e, 0x21, 0xc9, 0x47, 0xd1, 0x9e, 0x33,
            0x76, 0xf0, 0x9b, 0x3c, 0x1e, 0x16, 0x17, 0x42
        ];
        assert_eq!(alice_shared, expected_shared);
        assert_eq!(bob_shared, expected_shared);
        assert_eq!(alice_shared, bob_shared);
    }
}

//! Session management for secure communication.
use crate::dh::{DHKeyPair, DhError}; 
use crate::aes::{self, AesError};   
use crate::pal::PalError; 
use hkdf::Hkdf;
use rand::{thread_rng, RngCore}; 
use sha2::Sha256;
use std::fmt;

// Import base Zeroize trait which is always needed
use zeroize::Zeroize;
// Additional zeroize features when secure_memory is enabled
#[cfg(feature = "secure_memory")]
use zeroize::{Zeroizing, ZeroizeOnDrop};


/// Errors that can occur during session management or cryptographic operations within a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionError {
    KeyPairGenerationFailed(DhError),
    SharedSecretComputationFailed(DhError),
    KeyDerivationFailed, 
    EncryptionFailed(AesError),    
    DecryptionFailed(AesError),    
    NotYetInitialized,   
    PalRandomnessError(PalError), 
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionError::KeyPairGenerationFailed(e) => write!(f, "Session: Key pair generation failed - {}", e),
            SessionError::SharedSecretComputationFailed(e) => write!(f, "Session: Shared secret computation failed - {}", e),
            SessionError::KeyDerivationFailed => write!(f, "Session: AES key derivation failed"),
            SessionError::EncryptionFailed(e) => write!(f, "Session: Encryption failed - {}", e),
            SessionError::DecryptionFailed(e) => write!(f, "Session: Decryption failed - {}", e),
            SessionError::NotYetInitialized => write!(f, "Session: Operation attempted on uninitialized session"),
            SessionError::PalRandomnessError(e) => write!(f, "Session: PAL randomness error - {}", e),
        }
    }
}

impl From<DhError> for SessionError {
    fn from(err: DhError) -> Self {
        match err { 
            DhError::RandomnessGenerationFailed => SessionError::KeyPairGenerationFailed(err),
            _ => SessionError::SharedSecretComputationFailed(err),
        }
    }
}
impl From<AesError> for SessionError {
    fn from(err: AesError) -> Self {
        match err {
            AesError::EncryptionFailed => SessionError::EncryptionFailed(err),
            AesError::DecryptionFailed => SessionError::DecryptionFailed(err),
            _ => SessionError::EncryptionFailed(err), 
        }
    }
}
impl From<PalError> for SessionError {
    fn from(err: PalError) -> Self {
        SessionError::PalRandomnessError(err)
    }
}

// FIX: Derive Default and conditionally derive Zeroize. The `zeroize_derive` feature,
// when combined with Default on a struct where all fields are DefaultIsZeroes,
// should correctly satisfy the bounds for Zeroizing<SessionKeys>.
#[derive(Default, Zeroize)]
#[cfg_attr(feature = "secure_memory", derive(ZeroizeOnDrop))]
pub struct SessionKeys {
    // The nonce_counter does not need to be zeroized.
    nonce_counter: u64,
    encryption_key: [u8; 32],
}

impl SessionKeys {
    pub fn new(shared_secret_bytes: &[u8; 32]) -> Result<Self, SessionError> {
        let hk = Hkdf::<Sha256>::new(None, shared_secret_bytes);
        let mut encryption_key = [0u8; 32];
        if hk.expand(b"secure_comm_aes_256_gcm_key", &mut encryption_key).is_err() {
            return Err(SessionError::KeyDerivationFailed);
        }
        Ok(Self {
            encryption_key,
            nonce_counter: 0,
        })
    }

    pub fn get_encryption_key(&self) -> &[u8; 32] {
        &self.encryption_key
    }

    pub fn generate_nonce(&mut self) -> [u8; 12] {
        let mut nonce = [0u8; 12];
        let counter_bytes = self.nonce_counter.to_le_bytes(); 
        nonce[0..8].copy_from_slice(&counter_bytes);
        thread_rng().fill_bytes(&mut nonce[8..12]); 
        self.nonce_counter = self.nonce_counter.wrapping_add(1);        if self.nonce_counter == 0 { }
        nonce
    }
}

// FIX: This unsafe impl is no longer needed if we rely on the derive macro for Zeroize.
// If the compiler still complains, it can be re-added, but derive is preferred.
// #[cfg(feature = "secure_memory")]
// unsafe impl DefaultIsZeroes for SessionKeys {}

pub struct Session {
    pub canary: u64,
    dh_keys: DHKeyPair, 
    
    #[cfg(feature = "secure_memory")]
    session_keys: Option<Zeroizing<SessionKeys>>, 
    #[cfg(not(feature = "secure_memory"))]
    session_keys: Option<SessionKeys>,
}

impl Session {
    pub fn new() -> Self {
        Self {
            canary: 0xDEADC0DECAFEBABE,
            dh_keys: DHKeyPair::generate().expect("DH key pair generation failed in Session::new"),
            session_keys: None,
        }
    }

    pub fn get_public_key(&self) -> [u8; 32] {
        self.dh_keys.public_key_bytes()
    }

    pub fn compute_session_keys(&mut self, peer_public_key_bytes: &[u8; 32]) -> Result<(), SessionError> {
        let shared_secret_bytes = self.dh_keys.compute_shared_secret(peer_public_key_bytes)?;
        let new_session_keys = SessionKeys::new(&shared_secret_bytes)?; 
        
        #[cfg(feature = "secure_memory")]
        {
            self.session_keys = Some(Zeroizing::new(new_session_keys));
        }
        #[cfg(not(feature = "secure_memory"))]
        {
            self.session_keys = Some(new_session_keys);
        }
        Ok(())
    } 

    pub fn has_session_keys(&self) -> bool {
        self.session_keys.is_some()
    }

    pub fn is_destroyed(&self) -> bool {
        self.canary != 0xDEADC0DECAFEBABE
    }
    
    #[allow(dead_code)] 
    fn get_session_keys_mut(&mut self) -> Option<&mut SessionKeys> {
        #[cfg(feature = "secure_memory")]
        { self.session_keys.as_deref_mut() }
        #[cfg(not(feature = "secure_memory"))]
        { self.session_keys.as_mut() }
    }
    
    #[allow(dead_code)] 
    pub fn get_session_keys_ref(&self) -> Option<&SessionKeys> { 
        #[cfg(feature = "secure_memory")]
        { self.session_keys.as_deref() }
        #[cfg(not(feature = "secure_memory"))]
        { self.session_keys.as_ref() }
    }

    pub fn encrypt(&mut self, data: &[u8]) -> Result<(Vec<u8>, [u8; 12]), SessionError> {
        if let Some(session_keys_instance) = self.get_session_keys_mut() {
            let cipher = aes::AesGcmKey::new(session_keys_instance.get_encryption_key());
            let nonce = session_keys_instance.generate_nonce(); 
            
            cipher.encrypt(data, &nonce)
                .map(|ct| (ct, nonce)) 
                .map_err(SessionError::from)
        } else {
            Err(SessionError::NotYetInitialized)
        }
    }

    pub fn decrypt(&self, data: &[u8], nonce: &[u8; 12]) -> Result<Vec<u8>, SessionError> {
        if let Some(session_keys_instance) = self.get_session_keys_ref() {
            let cipher = aes::AesGcmKey::new(session_keys_instance.get_encryption_key());
            cipher.decrypt(data, nonce)
                .map_err(SessionError::from)
        } else {
            Err(SessionError::NotYetInitialized)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_key_generation_and_retrieval() {
        let mut alice_session = Session::new();
        let mut bob_session = Session::new();

        let alice_public = alice_session.get_public_key();
        let bob_public = bob_session.get_public_key();

        alice_session.compute_session_keys(&bob_public).expect("Alice failed to compute session keys");
        bob_session.compute_session_keys(&alice_public).expect("Bob failed to compute session keys");

        let alice_sk = alice_session.get_session_keys_ref().expect("Alice session keys not set");
        let bob_sk = bob_session.get_session_keys_ref().expect("Bob session keys not set");
        
        assert_eq!(alice_sk.get_encryption_key(), bob_sk.get_encryption_key());
    }

    #[test]
    fn test_encrypt_decrypt_flow() {
        let mut alice_session = Session::new();
        let mut bob_session = Session::new();

        let alice_public = alice_session.get_public_key();
        let bob_public = bob_session.get_public_key();

        alice_session.compute_session_keys(&bob_public).unwrap();
        bob_session.compute_session_keys(&alice_public).unwrap();

        let plaintext = b"Hello, secure world!";
        
        let (ciphertext, nonce) = alice_session.encrypt(plaintext).expect("Alice encryption failed");
        let decrypted_plaintext = bob_session.decrypt(&ciphertext, &nonce).expect("Bob decryption failed");

        assert_eq!(plaintext.to_vec(), decrypted_plaintext);
    }

     #[test]
    fn test_nonce_generation_changes() {
        let mut session_keys = SessionKeys::new(&[0u8;32]).unwrap(); 
        let nonce1 = session_keys.generate_nonce();
        let nonce2 = session_keys.generate_nonce();
        assert_ne!(nonce1, nonce2, "Nonces should be different");
        assert_ne!(&nonce1[0..8], &nonce2[0..8], "Counter part of nonces should differ");
    }

    #[test]
    fn test_kdf_in_sessionkeys_new() {
        let shared_secret1 = [1u8; 32];
        let shared_secret2 = [2u8; 32];
        let key1 = SessionKeys::new(&shared_secret1).unwrap();
        let key2 = SessionKeys::new(&shared_secret2).unwrap();
        let key1_repeat = SessionKeys::new(&shared_secret1).unwrap();
        assert_eq!(key1.encryption_key, key1_repeat.encryption_key, "KDF should be deterministic");
        assert_ne!(key1.encryption_key, key2.encryption_key, "Different shared secrets should yield different keys");
    }
}

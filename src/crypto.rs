use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use anyhow::{anyhow, Result};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::RngCore;
use serde::{Deserialize, Serialize};

/// Represents the enclave's cryptographic identity
#[derive(Debug, Serialize, Deserialize)]
pub struct EnclaveKeys {
    #[serde(with = "hex::serde")]
    pub signing_key: [u8; 32],
    #[serde(with = "hex::serde")]
    pub encryption_key: [u8; 32],
}

impl EnclaveKeys {
    /// Generate a new set of enclave keys
    pub fn generate() -> Self {
        let mut signing_key = [0u8; 32];
        let mut encryption_key = [0u8; 32];
        
        OsRng.fill_bytes(&mut signing_key);
        OsRng.fill_bytes(&mut encryption_key);
        
        EnclaveKeys {
            signing_key,
            encryption_key,
        }
    }

    /// Get the public verification key (for attestation)
    pub fn verification_key(&self) -> VerifyingKey {
        let signing_key = SigningKey::from_bytes(&self.signing_key);
        signing_key.verifying_key()
    }

    /// Sign data with the enclave's signing key
    pub fn sign(&self, data: &[u8]) -> Signature {
        let signing_key = SigningKey::from_bytes(&self.signing_key);
        signing_key.sign(data)
    }

    /// Encrypt data using the enclave's encryption key
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<SealedData> {
        let cipher = Aes256Gcm::new_from_slice(&self.encryption_key)
            .map_err(|e| anyhow!("Failed to create cipher: {}", e))?;

        // Generate random nonce
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = cipher
            .encrypt(nonce, plaintext)
            .map_err(|e| anyhow!("Encryption failed: {}", e))?;

        Ok(SealedData {
            nonce: nonce_bytes,
            ciphertext,
        })
    }

    /// Decrypt sealed data using the enclave's encryption key
    pub fn decrypt(&self, sealed: &SealedData) -> Result<Vec<u8>> {
        let cipher = Aes256Gcm::new_from_slice(&self.encryption_key)
            .map_err(|e| anyhow!("Failed to create cipher: {}", e))?;

        let nonce = Nonce::from_slice(&sealed.nonce);

        cipher
            .decrypt(nonce, sealed.ciphertext.as_ref())
            .map_err(|e| anyhow!("Decryption failed: {}", e))
    }
}

/// Encrypted data with authentication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SealedData {
    #[serde(with = "hex::serde")]
    pub nonce: [u8; 12],
    #[serde(with = "hex::serde")]
    pub ciphertext: Vec<u8>,
}

/// Verify a signature against a public key
pub fn verify_signature(
    public_key: &VerifyingKey,
    message: &[u8],
    signature: &Signature,
) -> Result<()> {
    public_key
        .verify(message, signature)
        .map_err(|e| anyhow!("Signature verification failed: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_generation() {
        let keys = EnclaveKeys::generate();
        assert_eq!(keys.signing_key.len(), 32);
        assert_eq!(keys.encryption_key.len(), 32);
    }

    #[test]
    fn test_encryption_decryption() {
        let keys = EnclaveKeys::generate();
        let plaintext = b"secret bid: 1000";

        let sealed = keys.encrypt(plaintext).unwrap();
        let decrypted = keys.decrypt(&sealed).unwrap();

        assert_eq!(plaintext, &decrypted[..]);
    }

    #[test]
    fn test_signing_verification() {
        let keys = EnclaveKeys::generate();
        let message = b"auction data";

        let signature = keys.sign(message);
        let public_key = keys.verification_key();

        assert!(verify_signature(&public_key, message, &signature).is_ok());
    }
}


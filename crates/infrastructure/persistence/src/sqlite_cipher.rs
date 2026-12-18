use base64::{Engine as _, engine::general_purpose::URL_SAFE};
use fernet::Fernet;
use sha2::{Digest, Sha256};

use crate::errors::CredentialError;

pub struct SqliteCipher {
    fernet: Fernet,
}

impl SqliteCipher {
    pub fn new(key: &str) -> Result<Self, CredentialError> {
        let digest = (!key.is_empty())
            .then(|| Sha256::digest(key.as_bytes()))
            .ok_or(CredentialError::InvalidKey)?;
        let encoded_key = URL_SAFE.encode(digest);
        let fernet = Fernet::new(&encoded_key).ok_or(CredentialError::InvalidKey)?;

        Ok(Self { fernet })
    }

    pub fn encrypt(&self, plaintext: &str) -> Vec<u8> {
        self.fernet.encrypt(plaintext.as_bytes()).into_bytes()
    }

    pub fn decrypt(&self, ciphertext: &[u8]) -> Result<String, CredentialError> {
        let token =
            std::str::from_utf8(ciphertext).map_err(|_| CredentialError::DecryptionFailed)?;
        let plaintext = self
            .fernet
            .decrypt(token)
            .map_err(|_| CredentialError::DecryptionFailed)?;
        String::from_utf8(plaintext).map_err(|_| CredentialError::InvalidUtf8)
    }
}

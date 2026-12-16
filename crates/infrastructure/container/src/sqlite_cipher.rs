use base64::{Engine as _, engine::general_purpose::URL_SAFE};
use fernet::Fernet;
use sha2::{Digest, Sha256};

use crate::errors::CredentialError;

pub struct SqliteCipher {
    fernet: Fernet,
}

impl SqliteCipher {
    pub fn new(key: &str) -> Result<Self, CredentialError> {
        if key.is_empty() {
            return Err(CredentialError::InvalidKey);
        }

        let digest = Sha256::digest(key.as_bytes());
        let encoded_key = URL_SAFE.encode(digest);
        let fernet = Fernet::new(&encoded_key).ok_or(CredentialError::InvalidKey)?;

        Ok(Self { fernet })
    }

    #[cfg(test)]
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

#[cfg(test)]
mod tests {
    use super::SqliteCipher;

    const KEY: &str = "test encryption key";
    const PLAINTEXT: &str = "credential-token";

    #[test]
    fn encrypts_and_decrypts_utf8_plaintext() {
        let cipher = SqliteCipher::new(KEY).expect("valid key");
        let ciphertext = cipher.encrypt(PLAINTEXT);

        assert_ne!(ciphertext, PLAINTEXT.as_bytes());
        assert_eq!(cipher.decrypt(&ciphertext).expect("decrypts"), PLAINTEXT);
    }

    #[test]
    fn rejects_a_missing_key_without_revealing_it() {
        let missing_key = "";
        let error = match SqliteCipher::new(missing_key) {
            Ok(_) => panic!("missing key must fail"),
            Err(error) => error,
        };

        let message = error.to_string();
        assert!(!message.contains(PLAINTEXT));
        assert!(!message.contains(KEY));
    }

    #[test]
    fn rejects_ciphertext_from_a_different_key_without_revealing_values() {
        let key = SqliteCipher::new(KEY).expect("valid key");
        let wrong_key = SqliteCipher::new("different key").expect("valid key");
        let ciphertext = key.encrypt(PLAINTEXT);
        let error = wrong_key
            .decrypt(&ciphertext)
            .expect_err("wrong key must fail");

        let message = error.to_string();
        assert!(!message.contains(KEY));
        assert!(!message.contains(PLAINTEXT));
    }
}

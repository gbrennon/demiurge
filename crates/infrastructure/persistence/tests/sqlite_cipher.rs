#[cfg(test)]
mod tests {
    use persistence::SqliteCipher;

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

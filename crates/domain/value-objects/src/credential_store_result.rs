#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialStoreResult {
    verified: bool,
}

impl CredentialStoreResult {
    pub fn new(verified: bool) -> Self {
        Self { verified }
    }

    pub fn is_verified(&self) -> bool {
        self.verified
    }
}

#[cfg(test)]
mod tests {
    use super::CredentialStoreResult;

    #[test]
    fn preserves_verified_state() {
        assert!(CredentialStoreResult::new(true).is_verified());
        assert!(!CredentialStoreResult::new(false).is_verified());
    }
}

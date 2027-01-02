#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreCredentialResponse {
    verified: bool,
}

impl StoreCredentialResponse {
    pub fn new(verified: bool) -> Self {
        Self { verified }
    }

    pub fn is_verified(&self) -> bool {
        self.verified
    }
}

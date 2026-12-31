#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseReviewWorktreeResponse;

impl ReleaseReviewWorktreeResponse {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ReleaseReviewWorktreeResponse {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::ReleaseReviewWorktreeResponse;

    #[test]
    fn constructs_a_release_response() {
        let response = ReleaseReviewWorktreeResponse::new();

        assert_eq!(response, ReleaseReviewWorktreeResponse);
    }
}

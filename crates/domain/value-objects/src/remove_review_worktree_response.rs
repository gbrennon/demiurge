#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveReviewWorktreeResponse;

impl RemoveReviewWorktreeResponse {
    pub fn new() -> Self {
        Self
    }
}

impl Default for RemoveReviewWorktreeResponse {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::RemoveReviewWorktreeResponse;

    #[test]
    fn constructs_a_remove_response() {
        let response = RemoveReviewWorktreeResponse::new();

        assert_eq!(response, RemoveReviewWorktreeResponse);
    }
}

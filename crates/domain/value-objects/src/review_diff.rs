#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewDiff(String);

impl ReviewDiff {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::ReviewDiff;

    #[test]
    fn preserves_exact_diff_text() {
        let diff = ReviewDiff::new("diff --git a/README.md b/README.md\n+updated\n");

        assert_eq!(
            diff.as_str(),
            "diff --git a/README.md b/README.md\n+updated\n"
        );
    }
}

use demiurge_domain_errors::{DomainError, EmptyText};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonEmptyText(String);

impl NonEmptyText {
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();
        match value.trim().is_empty() {
            true => Err(DomainError::EmptyText(EmptyText)),
            false => Ok(Self(value)),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::NonEmptyText;
    use demiurge_domain_errors::{DomainError, EmptyText};

    #[test]
    fn accepts_non_empty_text() {
        let text = NonEmptyText::new("title").expect("text should be valid");

        assert_eq!(text.as_str(), "title");
    }

    #[test]
    fn rejects_whitespace_only_text() {
        assert_eq!(
            NonEmptyText::new("  "),
            Err(DomainError::EmptyText(EmptyText))
        );
    }
}

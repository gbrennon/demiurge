#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FindingSeverity(FindingSeverityKind);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FindingSeverityKind {
    Informational,
    Low,
    Medium,
    High,
    Critical,
}

impl FindingSeverity {
    pub const INFORMATIONAL: Self = Self(FindingSeverityKind::Informational);
    pub const LOW: Self = Self(FindingSeverityKind::Low);
    pub const MEDIUM: Self = Self(FindingSeverityKind::Medium);
    pub const HIGH: Self = Self(FindingSeverityKind::High);
    pub const CRITICAL: Self = Self(FindingSeverityKind::Critical);

    pub fn is_blocking(self) -> bool {
        matches!(
            self.0,
            FindingSeverityKind::High | FindingSeverityKind::Critical
        )
    }
}

#[cfg(test)]
mod tests {
    use super::FindingSeverity;

    #[test]
    fn only_high_and_critical_findings_are_blocking() {
        assert!(!FindingSeverity::INFORMATIONAL.is_blocking());
        assert!(!FindingSeverity::LOW.is_blocking());
        assert!(!FindingSeverity::MEDIUM.is_blocking());
        assert!(FindingSeverity::HIGH.is_blocking());
        assert!(FindingSeverity::CRITICAL.is_blocking());
    }
}

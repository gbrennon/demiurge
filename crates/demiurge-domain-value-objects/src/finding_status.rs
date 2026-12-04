#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FindingStatus(FindingStatusKind);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FindingStatusKind {
    Open,
    Resolved,
}

impl FindingStatus {
    pub const OPEN: Self = Self(FindingStatusKind::Open);
    pub const RESOLVED: Self = Self(FindingStatusKind::Resolved);

    pub fn is_resolved(self) -> bool {
        matches!(self.0, FindingStatusKind::Resolved)
    }
}

#[cfg(test)]
mod tests {
    use super::FindingStatus;

    #[test]
    fn reports_resolution_state() {
        assert!(!FindingStatus::OPEN.is_resolved());
        assert!(FindingStatus::RESOLVED.is_resolved());
    }
}

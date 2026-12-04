#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReviewVerdict(ReviewVerdictKind);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReviewVerdictKind {
    Pending,
    Approved,
    ChangesRequested,
    Commented,
}

impl ReviewVerdict {
    pub const PENDING: Self = Self(ReviewVerdictKind::Pending);
    pub const APPROVED: Self = Self(ReviewVerdictKind::Approved);
    pub const CHANGES_REQUESTED: Self = Self(ReviewVerdictKind::ChangesRequested);
    pub const COMMENTED: Self = Self(ReviewVerdictKind::Commented);

    pub fn is_terminal(self) -> bool {
        !matches!(self.0, ReviewVerdictKind::Pending)
    }
}

#[cfg(test)]
mod tests {
    use super::ReviewVerdict;

    #[test]
    fn pending_is_not_terminal() {
        assert!(!ReviewVerdict::PENDING.is_terminal());
    }

    #[test]
    fn submitted_verdicts_are_terminal() {
        assert!(ReviewVerdict::APPROVED.is_terminal());
        assert!(ReviewVerdict::CHANGES_REQUESTED.is_terminal());
        assert!(ReviewVerdict::COMMENTED.is_terminal());
    }
}

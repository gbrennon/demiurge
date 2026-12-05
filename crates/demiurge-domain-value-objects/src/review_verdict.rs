use demiurge_domain_errors::{DomainError, InvalidReviewVerdictTransition};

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

    pub fn transition_to(self, next: Self) -> Result<Self, DomainError> {
        match (self.0, next.0) {
            (
                ReviewVerdictKind::Pending,
                ReviewVerdictKind::Approved
                | ReviewVerdictKind::ChangesRequested
                | ReviewVerdictKind::Commented,
            ) => Ok(next),
            _ => Err(DomainError::InvalidReviewVerdictTransition(
                InvalidReviewVerdictTransition,
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ReviewVerdict;
    use demiurge_domain_errors::{DomainError, InvalidReviewVerdictTransition};

    fn transition_error() -> DomainError {
        DomainError::InvalidReviewVerdictTransition(InvalidReviewVerdictTransition)
    }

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

    #[test]
    fn accepts_each_pending_to_terminal_transition() {
        assert_eq!(
            ReviewVerdict::PENDING.transition_to(ReviewVerdict::APPROVED),
            Ok(ReviewVerdict::APPROVED)
        );
        assert_eq!(
            ReviewVerdict::PENDING.transition_to(ReviewVerdict::CHANGES_REQUESTED),
            Ok(ReviewVerdict::CHANGES_REQUESTED)
        );
        assert_eq!(
            ReviewVerdict::PENDING.transition_to(ReviewVerdict::COMMENTED),
            Ok(ReviewVerdict::COMMENTED)
        );
    }

    #[test]
    fn rejects_pending_to_pending() {
        assert_eq!(
            ReviewVerdict::PENDING.transition_to(ReviewVerdict::PENDING),
            Err(transition_error())
        );
    }

    #[test]
    fn rejects_every_terminal_verdict_replacement() {
        let terminal_verdicts = [
            ReviewVerdict::APPROVED,
            ReviewVerdict::CHANGES_REQUESTED,
            ReviewVerdict::COMMENTED,
        ];

        for current in terminal_verdicts {
            for next in terminal_verdicts {
                assert_eq!(current.transition_to(next), Err(transition_error()));
            }
        }
    }
}

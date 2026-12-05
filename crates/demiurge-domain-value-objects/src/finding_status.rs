use demiurge_domain_errors::{DomainError, InvalidFindingStatusTransition};

use crate::NonEmptyText;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindingStatus(FindingStatusKind);

#[derive(Debug, Clone, PartialEq, Eq)]
enum FindingStatusKind {
    Open,
    Resolved,
    Regressed { reason: NonEmptyText },
}

impl FindingStatus {
    pub const OPEN: Self = Self(FindingStatusKind::Open);
    pub const RESOLVED: Self = Self(FindingStatusKind::Resolved);

    pub fn is_resolved(&self) -> bool {
        matches!(self.0, FindingStatusKind::Resolved)
    }

    pub fn is_regressed(&self) -> bool {
        matches!(self.0, FindingStatusKind::Regressed { .. })
    }

    pub fn regression_reason(&self) -> Option<&NonEmptyText> {
        match &self.0 {
            FindingStatusKind::Regressed { reason } => Some(reason),
            FindingStatusKind::Open | FindingStatusKind::Resolved => None,
        }
    }

    pub fn regress(self, reason: NonEmptyText) -> Result<Self, DomainError> {
        match self.0 {
            FindingStatusKind::Resolved => Ok(Self(FindingStatusKind::Regressed { reason })),
            FindingStatusKind::Open | FindingStatusKind::Regressed { .. } => Err(
                DomainError::InvalidFindingStatusTransition(InvalidFindingStatusTransition),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FindingStatus;
    use crate::NonEmptyText;
    use demiurge_domain_errors::{DomainError, InvalidFindingStatusTransition};

    #[test]
    fn reports_resolution_and_regression_state() {
        assert!(!FindingStatus::OPEN.is_resolved());
        assert!(FindingStatus::RESOLVED.is_resolved());
        assert!(!FindingStatus::OPEN.is_regressed());
        assert!(!FindingStatus::RESOLVED.is_regressed());
    }

    #[test]
    fn regresses_a_resolved_status_with_its_reason() {
        let reason = NonEmptyText::new("the issue returned").expect("reason should be valid");

        let regressed = FindingStatus::RESOLVED
            .regress(reason.clone())
            .expect("resolved findings should regress");

        assert!(regressed.is_regressed());
        assert_eq!(regressed.regression_reason(), Some(&reason));
    }

    #[test]
    fn rejects_regression_of_an_open_status() {
        let reason = NonEmptyText::new("the issue returned").expect("reason should be valid");

        assert_eq!(
            FindingStatus::OPEN.regress(reason),
            Err(DomainError::InvalidFindingStatusTransition(
                InvalidFindingStatusTransition
            ))
        );
    }

    #[test]
    fn rejects_regression_of_an_already_regressed_status() {
        let reason = NonEmptyText::new("the issue returned").expect("reason should be valid");
        let regressed = FindingStatus::RESOLVED
            .regress(reason.clone())
            .expect("resolved findings should regress");

        assert_eq!(
            regressed.regress(reason),
            Err(DomainError::InvalidFindingStatusTransition(
                InvalidFindingStatusTransition
            ))
        );
    }
}

use demiurge_domain_errors::DomainError;
use demiurge_domain_value_objects::{FindingId, FindingSeverity, FindingStatus, NonEmptyText};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewFinding {
    id: FindingId,
    title: NonEmptyText,
    body: NonEmptyText,
    severity: FindingSeverity,
    status: FindingStatus,
}

impl ReviewFinding {
    pub fn new(
        id: FindingId,
        title: NonEmptyText,
        body: NonEmptyText,
        severity: FindingSeverity,
    ) -> Self {
        Self {
            id,
            title,
            body,
            severity,
            status: FindingStatus::OPEN,
        }
    }

    pub fn id(&self) -> &FindingId {
        &self.id
    }

    pub fn severity(&self) -> FindingSeverity {
        self.severity
    }

    pub fn status(&self) -> &FindingStatus {
        &self.status
    }

    pub fn regress(self, reason: NonEmptyText) -> Result<Self, DomainError> {
        let status = self.status.regress(reason)?;

        Ok(Self { status, ..self })
    }

    pub fn resolve(self) -> Self {
        Self {
            status: FindingStatus::RESOLVED,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ReviewFinding;
    use demiurge_domain_errors::{DomainError, InvalidFindingStatusTransition};
    use demiurge_domain_value_objects::{FindingId, FindingSeverity, FindingStatus, NonEmptyText};

    fn finding() -> ReviewFinding {
        ReviewFinding::new(
            FindingId::new("finding-1").expect("identifier should be valid"),
            NonEmptyText::new("Missing test").expect("title should be valid"),
            NonEmptyText::new("Add coverage").expect("body should be valid"),
            FindingSeverity::HIGH,
        )
    }

    #[test]
    fn creates_an_open_finding_with_its_values() {
        let finding = finding();

        assert_eq!(finding.id().as_str(), "finding-1");
        assert_eq!(finding.severity(), FindingSeverity::HIGH);
        assert_eq!(finding.status(), &FindingStatus::OPEN);
    }

    #[test]
    fn resolves_a_finding() {
        let finding = finding().resolve();

        assert_eq!(finding.status(), &FindingStatus::RESOLVED);
    }

    #[test]
    fn regresses_a_resolved_finding_with_its_reason() {
        let reason = NonEmptyText::new("the issue returned").expect("reason should be valid");

        let finding = finding()
            .resolve()
            .regress(reason.clone())
            .expect("resolved findings should regress");

        assert!(finding.status().is_regressed());
        assert_eq!(finding.status().regression_reason(), Some(&reason));
    }

    #[test]
    fn rejects_regression_of_an_open_finding_without_mutating_it() {
        let original = finding();
        let reason = NonEmptyText::new("the issue returned").expect("reason should be valid");

        let result = original.clone().regress(reason);

        assert_eq!(
            result,
            Err(DomainError::InvalidFindingStatusTransition(
                InvalidFindingStatusTransition
            ))
        );
        assert_eq!(original.status(), &FindingStatus::OPEN);
    }
}

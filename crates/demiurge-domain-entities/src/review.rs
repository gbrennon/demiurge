use demiurge_domain_errors::DomainError;
use demiurge_domain_value_objects::{FindingId, ReviewId, ReviewVerdict, ReviewerId};
use crate::ReviewFinding;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    id: ReviewId,
    reviewer: ReviewerId,
    verdict: ReviewVerdict,
    findings: Vec<ReviewFinding>,
}

impl Review {
    pub fn new(id: ReviewId, reviewer: ReviewerId) -> Self {
        Self {
            id,
            reviewer,
            verdict: ReviewVerdict::PENDING,
            findings: Vec::new(),
        }
    }

    pub fn id(&self) -> &ReviewId {
        &self.id
    }

    pub fn add_finding(self, finding: ReviewFinding) -> Result<Self, DomainError> {
        if self
            .findings
            .iter()
            .any(|existing| existing.id() == finding.id())
        {
            return Err(DomainError::DUPLICATE_FINDING_ID);
        }

        let Self {
            id,
            reviewer,
            verdict,
            findings,
        } = self;
        let findings = findings.into_iter().chain([finding]).collect();

        Ok(Self {
            id,
            reviewer,
            verdict,
            findings,
        })
    }

    pub fn resolve_finding(self, id: &FindingId) -> Result<Self, DomainError> {
        if !self.findings.iter().any(|finding| finding.id() == id) {
            return Err(DomainError::FINDING_NOT_FOUND);
        }

        let Self {
            id: review_id,
            reviewer,
            verdict,
            findings,
        } = self;
        let findings = findings
            .into_iter()
            .map(|finding| {
                if finding.id() == id {
                    finding.resolve()
                } else {
                    finding
                }
            })
            .collect();

        Ok(Self {
            id: review_id,
            reviewer,
            verdict,
            findings,
        })
    }

    pub fn submit_verdict(self, verdict: ReviewVerdict) -> Self {
        Self { verdict, ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::Review;
    use crate::ReviewFinding;
    use demiurge_domain_value_objects::{
        FindingId, FindingSeverity, NonEmptyText, ReviewId, ReviewVerdict, ReviewerId,
    };

    fn review() -> Review {
        Review::new(
            ReviewId::new("review-1").expect("identifier should be valid"),
            ReviewerId::new("reviewer-1").expect("identifier should be valid"),
        )
    }

    fn finding(id: &str) -> ReviewFinding {
        ReviewFinding::new(
            FindingId::new(id).expect("identifier should be valid"),
            NonEmptyText::new("Missing test").expect("title should be valid"),
            NonEmptyText::new("Add coverage").expect("body should be valid"),
            FindingSeverity::HIGH,
        )
    }

    #[test]
    fn exposes_its_identifier() {
        let review = review();

        assert_eq!(review.id().as_str(), "review-1");
    }

    #[test]
    fn adds_a_unique_finding() {
        let review = review()
            .add_finding(finding("finding-1"))
            .expect("finding should be accepted");

        assert_eq!(review.id().as_str(), "review-1");
    }

    #[test]
    fn rejects_duplicate_findings() {
        let review = review()
            .add_finding(finding("finding-1"))
            .expect("first finding should be accepted");

        assert_eq!(
            review.add_finding(finding("finding-1")),
            Err(demiurge_domain_errors::DomainError::DUPLICATE_FINDING_ID)
        );
    }

    #[test]
    fn resolves_an_existing_finding() {
        let review = review()
            .add_finding(finding("finding-1"))
            .expect("finding should be accepted");
        let id = FindingId::new("finding-1").expect("identifier should be valid");

        assert!(review.resolve_finding(&id).is_ok());
    }

    #[test]
    fn rejects_resolution_of_an_unknown_finding() {
        let review = review();
        let id = FindingId::new("missing").expect("identifier should be valid");

        assert_eq!(
            review.resolve_finding(&id),
            Err(demiurge_domain_errors::DomainError::FINDING_NOT_FOUND)
        );
    }

    #[test]
    fn changes_and_returns_the_verdict() {
        let submitted = review().submit_verdict(ReviewVerdict::APPROVED);

        assert_eq!(
            submitted,
            review().submit_verdict(ReviewVerdict::APPROVED)
        );
    }
}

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

    pub fn add_finding(&self, finding: ReviewFinding) -> Result<Self, DomainError> {
        match self
            .findings
            .iter()
            .find(|existing| existing.id() == finding.id())
        {
            Some(_) => Err(DomainError::DUPLICATE_FINDING_ID),
            None => Ok(Self {
                id: self.id.clone(),
                reviewer: self.reviewer.clone(),
                verdict: self.verdict,
                findings: self.findings.iter().cloned().chain([finding]).collect(),
            }),
        }
    }

    pub fn resolve_finding(&self, id: &FindingId) -> Result<Self, DomainError> {
        match self.findings.iter().find(|finding| finding.id() == id) {
            None => Err(DomainError::FINDING_NOT_FOUND),
            Some(_) => Ok(Self {
                id: self.id.clone(),
                reviewer: self.reviewer.clone(),
                verdict: self.verdict,
                findings: self
                    .findings
                    .iter()
                    .map(|finding| match finding.id() == id {
                        true => finding.clone().resolve(),
                        false => finding.clone(),
                    })
                    .collect(),
            }),
        }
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

    #[test]
    fn preserves_the_review_after_rejecting_a_duplicate_finding() {
        let submitted_review = review()
            .add_finding(finding("finding-1"))
            .expect("first finding should be accepted");

        let result = submitted_review.add_finding(finding("finding-1"));

        assert_eq!(
            result,
            Err(demiurge_domain_errors::DomainError::DUPLICATE_FINDING_ID)
        );
        assert_eq!(
            submitted_review,
            review().add_finding(finding("finding-1")).unwrap()
        );
    }

    #[test]
    fn preserves_the_review_after_rejecting_an_unknown_finding_resolution() {
        let original_review = review();
        let id = FindingId::new("missing").expect("identifier should be valid");

        let result = original_review.resolve_finding(&id);

        assert_eq!(
            result,
            Err(demiurge_domain_errors::DomainError::FINDING_NOT_FOUND)
        );
        assert_eq!(original_review, review());
    }
}

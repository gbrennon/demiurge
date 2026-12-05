use demiurge_domain_entities::Review;
use demiurge_domain_errors::{DomainError, DuplicateReviewId, ReviewNotFound};
use demiurge_domain_value_objects::{
    BranchName, CommitSha, FindingId, NonEmptyText, PullRequestId, ReviewId, ReviewVerdict,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequest {
    id: PullRequestId,
    title: NonEmptyText,
    source_branch: BranchName,
    target_branch: BranchName,
    head_commit: CommitSha,
    reviews: Vec<Review>,
}

impl PullRequest {
    pub fn new(
        id: PullRequestId,
        title: NonEmptyText,
        source_branch: BranchName,
        target_branch: BranchName,
        head_commit: CommitSha,
    ) -> Self {
        Self {
            id,
            title,
            source_branch,
            target_branch,
            head_commit,
            reviews: Vec::new(),
        }
    }

    pub fn submit_review(&self, review: Review) -> Result<Self, DomainError> {
        match self
            .reviews
            .iter()
            .find(|existing| existing.id() == review.id())
        {
            Some(_) => Err(DomainError::DuplicateReviewId(DuplicateReviewId)),
            None => Ok(Self {
                id: self.id.clone(),
                title: self.title.clone(),
                source_branch: self.source_branch.clone(),
                target_branch: self.target_branch.clone(),
                head_commit: self.head_commit.clone(),
                reviews: self.reviews.iter().cloned().chain([review]).collect(),
            }),
        }
    }
    pub fn resolve_finding(
        &self,
        review_id: &ReviewId,
        finding_id: &FindingId,
    ) -> Result<Self, DomainError> {
        let review = self
            .reviews
            .iter()
            .find(|review| review.id() == review_id)
            .ok_or(DomainError::ReviewNotFound(ReviewNotFound))?;
        let updated_review = review.resolve_finding(finding_id)?;

        Ok(Self {
            id: self.id.clone(),
            title: self.title.clone(),
            source_branch: self.source_branch.clone(),
            target_branch: self.target_branch.clone(),
            head_commit: self.head_commit.clone(),
            reviews: self
                .reviews
                .iter()
                .map(|review| {
                    if review.id() == review_id {
                        updated_review.clone()
                    } else {
                        review.clone()
                    }
                })
                .collect(),
        })
    }

    pub fn regress_finding(
        &self,
        review_id: &ReviewId,
        finding_id: &FindingId,
        reason: NonEmptyText,
    ) -> Result<Self, DomainError> {
        let review = self
            .reviews
            .iter()
            .find(|review| review.id() == review_id)
            .ok_or(DomainError::ReviewNotFound(ReviewNotFound))?;
        let updated_review = review.regress_finding(finding_id, reason)?;

        Ok(Self {
            id: self.id.clone(),
            title: self.title.clone(),
            source_branch: self.source_branch.clone(),
            target_branch: self.target_branch.clone(),
            head_commit: self.head_commit.clone(),
            reviews: self
                .reviews
                .iter()
                .map(|review| {
                    if review.id() == review_id {
                        updated_review.clone()
                    } else {
                        review.clone()
                    }
                })
                .collect(),
        })
    }

    pub fn submit_verdict(
        &self,
        review_id: &ReviewId,
        verdict: ReviewVerdict,
    ) -> Result<Self, DomainError> {
        let review = self
            .reviews
            .iter()
            .find(|review| review.id() == review_id)
            .ok_or(DomainError::ReviewNotFound(ReviewNotFound))?;
        let updated_review = review.submit_verdict(verdict)?;

        Ok(Self {
            id: self.id.clone(),
            title: self.title.clone(),
            source_branch: self.source_branch.clone(),
            target_branch: self.target_branch.clone(),
            head_commit: self.head_commit.clone(),
            reviews: self
                .reviews
                .iter()
                .map(|review| {
                    if review.id() == review_id {
                        updated_review.clone()
                    } else {
                        review.clone()
                    }
                })
                .collect(),
        })
    }

    pub fn review(&self, id: &ReviewId) -> Option<&Review> {
        self.reviews.iter().find(|review| review.id() == id)
    }

    pub fn reviews(&self) -> &[Review] {
        &self.reviews
    }
}

#[cfg(test)]
mod tests {
    use super::PullRequest;
    use demiurge_domain_entities::{Review, ReviewFinding};
    use demiurge_domain_value_objects::{
        BranchName, CommitSha, FindingId, FindingSeverity, NonEmptyText, PullRequestId, ReviewId,
        ReviewVerdict, ReviewerId,
    };

    fn pull_request() -> PullRequest {
        PullRequest::new(
            PullRequestId::new("pr-1").expect("identifier should be valid"),
            NonEmptyText::new("Add review tracking").expect("title should be valid"),
            BranchName::new("feature/reviews").expect("branch should be valid"),
            BranchName::new("main").expect("branch should be valid"),
            CommitSha::new("abc123").expect("commit should be valid"),
        )
    }

    fn review(id: &str) -> Review {
        Review::new(
            ReviewId::new(id).expect("identifier should be valid"),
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

    fn review_with_finding(id: &str) -> Review {
        review(id)
            .add_finding(finding("finding-1"))
            .expect("finding should be accepted")
    }

    fn aggregate_with_review(review: Review) -> PullRequest {
        pull_request()
            .submit_review(review)
            .expect("review should be accepted")
    }

    #[test]
    fn starts_without_reviews() {
        assert!(pull_request().reviews().is_empty());
    }

    #[test]
    fn submits_and_retrieves_a_review() {
        let id = ReviewId::new("review-1").expect("identifier should be valid");
        let pull_request = pull_request()
            .submit_review(review("review-1"))
            .expect("review should be accepted");

        assert!(pull_request.review(&id).is_some());
        assert_eq!(pull_request.reviews().len(), 1);
    }

    #[test]
    fn rejects_duplicate_reviews() {
        let pull_request = pull_request()
            .submit_review(review("review-1"))
            .expect("first review should be accepted");

        assert_eq!(
            pull_request.submit_review(review("review-1")),
            Err(demiurge_domain_errors::DomainError::DuplicateReviewId(
                demiurge_domain_errors::DuplicateReviewId,
            ))
        );
    }

    #[test]
    fn preserves_the_pull_request_after_rejecting_a_duplicate_review() {
        let pull_request = pull_request()
            .submit_review(review("review-1"))
            .expect("first review should be accepted");

        let result = pull_request.submit_review(review("review-1"));

        assert_eq!(
            result,
            Err(demiurge_domain_errors::DomainError::DuplicateReviewId(
                demiurge_domain_errors::DuplicateReviewId,
            ))
        );
        assert_eq!(pull_request.reviews().len(), 1);
    }

    #[test]
    fn resolves_a_finding_in_the_targeted_review() {
        let review_id = ReviewId::new("review-1").expect("identifier should be valid");
        let finding_id = FindingId::new("finding-1").expect("identifier should be valid");
        let original = aggregate_with_review(review_with_finding("review-1"));

        let updated = original
            .resolve_finding(&review_id, &finding_id)
            .expect("finding should be resolved");
        let expected = aggregate_with_review(
            review_with_finding("review-1")
                .resolve_finding(&finding_id)
                .expect("finding should be resolved"),
        );

        assert_eq!(updated, expected);
        assert_eq!(
            original,
            aggregate_with_review(review_with_finding("review-1"))
        );
    }

    #[test]
    fn regresses_a_resolved_finding_in_the_targeted_review() {
        let review_id = ReviewId::new("review-1").expect("identifier should be valid");
        let finding_id = FindingId::new("finding-1").expect("identifier should be valid");
        let reason = NonEmptyText::new("the issue returned").expect("reason should be valid");
        let resolved_review = review_with_finding("review-1")
            .resolve_finding(&finding_id)
            .expect("finding should be resolved");
        let original = aggregate_with_review(resolved_review.clone());

        let updated = original
            .regress_finding(&review_id, &finding_id, reason.clone())
            .expect("finding should regress");
        let expected = aggregate_with_review(
            resolved_review
                .regress_finding(&finding_id, reason)
                .expect("finding should regress"),
        );

        assert_eq!(updated, expected);
        assert_eq!(original, aggregate_with_review(resolved_review));
    }

    #[test]
    fn submits_a_verdict_in_the_targeted_review() {
        let review_id = ReviewId::new("review-1").expect("identifier should be valid");
        let original = aggregate_with_review(review("review-1"));

        let updated = original
            .submit_verdict(&review_id, ReviewVerdict::APPROVED)
            .expect("pending review should accept a verdict");
        let expected = aggregate_with_review(
            review("review-1")
                .submit_verdict(ReviewVerdict::APPROVED)
                .expect("pending review should accept a verdict"),
        );

        assert_eq!(updated, expected);
        assert_eq!(original, aggregate_with_review(review("review-1")));
    }

    #[test]
    fn rejects_an_unknown_review_for_each_transition() {
        let original = aggregate_with_review(review("review-1"));
        let missing_review_id = ReviewId::new("missing").expect("identifier should be valid");
        let finding_id = FindingId::new("finding-1").expect("identifier should be valid");
        let reason = NonEmptyText::new("the issue returned").expect("reason should be valid");

        assert_eq!(
            original.resolve_finding(&missing_review_id, &finding_id),
            Err(demiurge_domain_errors::DomainError::ReviewNotFound(
                demiurge_domain_errors::ReviewNotFound,
            ))
        );
        assert_eq!(
            original.regress_finding(&missing_review_id, &finding_id, reason),
            Err(demiurge_domain_errors::DomainError::ReviewNotFound(
                demiurge_domain_errors::ReviewNotFound,
            ))
        );
        assert_eq!(
            original.submit_verdict(&missing_review_id, ReviewVerdict::APPROVED),
            Err(demiurge_domain_errors::DomainError::ReviewNotFound(
                demiurge_domain_errors::ReviewNotFound,
            ))
        );
        assert_eq!(original, aggregate_with_review(review("review-1")));
    }

    #[test]
    fn rejects_unknown_finding_ids() {
        let original = aggregate_with_review(review_with_finding("review-1"));
        let review_id = ReviewId::new("review-1").expect("identifier should be valid");
        let missing_finding_id = FindingId::new("missing").expect("identifier should be valid");
        let reason = NonEmptyText::new("the issue returned").expect("reason should be valid");

        assert_eq!(
            original.resolve_finding(&review_id, &missing_finding_id),
            Err(demiurge_domain_errors::DomainError::FindingNotFound(
                demiurge_domain_errors::FindingNotFound,
            ))
        );
        assert_eq!(
            original.regress_finding(&review_id, &missing_finding_id, reason),
            Err(demiurge_domain_errors::DomainError::FindingNotFound(
                demiurge_domain_errors::FindingNotFound,
            ))
        );
        assert_eq!(
            original,
            aggregate_with_review(review_with_finding("review-1"))
        );
    }

    #[test]
    fn rejects_regression_of_an_open_finding_without_mutating_the_aggregate() {
        let original = aggregate_with_review(review_with_finding("review-1"));
        let review_id = ReviewId::new("review-1").expect("identifier should be valid");
        let finding_id = FindingId::new("finding-1").expect("identifier should be valid");
        let reason = NonEmptyText::new("the issue returned").expect("reason should be valid");

        assert_eq!(
            original.regress_finding(&review_id, &finding_id, reason),
            Err(
                demiurge_domain_errors::DomainError::InvalidFindingStatusTransition(
                    demiurge_domain_errors::InvalidFindingStatusTransition,
                )
            )
        );
        assert_eq!(
            original,
            aggregate_with_review(review_with_finding("review-1"))
        );
    }

    #[test]
    fn rejects_terminal_verdict_replacement_without_mutating_the_aggregate() {
        let review_id = ReviewId::new("review-1").expect("identifier should be valid");
        let original = aggregate_with_review(
            review("review-1")
                .submit_verdict(ReviewVerdict::APPROVED)
                .expect("pending review should accept a verdict"),
        );

        assert_eq!(
            original.submit_verdict(&review_id, ReviewVerdict::COMMENTED),
            Err(
                demiurge_domain_errors::DomainError::InvalidReviewVerdictTransition(
                    demiurge_domain_errors::InvalidReviewVerdictTransition,
                )
            )
        );
        assert_eq!(
            original,
            aggregate_with_review(
                review("review-1")
                    .submit_verdict(ReviewVerdict::APPROVED)
                    .expect("pending review should accept a verdict"),
            )
        );
    }
}

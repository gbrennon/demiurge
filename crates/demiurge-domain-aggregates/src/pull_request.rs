use demiurge_domain_errors::DomainError;
use demiurge_domain_entities::Review;
use demiurge_domain_value_objects::{BranchName, CommitSha, NonEmptyText, PullRequestId, ReviewId};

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
            Some(_) => Err(DomainError::DUPLICATE_REVIEW_ID),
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
    use demiurge_domain_entities::Review;
    use demiurge_domain_value_objects::{
        BranchName, CommitSha, NonEmptyText, PullRequestId, ReviewId, ReviewerId,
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
            Err(demiurge_domain_errors::DomainError::DUPLICATE_REVIEW_ID)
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
            Err(demiurge_domain_errors::DomainError::DUPLICATE_REVIEW_ID)
        );
        assert_eq!(pull_request.reviews().len(), 1);
    }
}

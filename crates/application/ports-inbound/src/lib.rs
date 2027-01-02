mod command_handler;
mod discover_review_candidates_port;
mod errors;
mod event_handler;
mod execute_review_port;
mod generate_pull_request_review;
mod message_handler_error;
mod plan_review_port;
mod platform_review_port;
mod platform_review_request;
mod platform_review_response;
mod publish_pull_request_review;
mod pull_request_fetched;
mod pull_request_review_generated;
mod pull_request_review_published;
mod review_port;
mod review_pull_request;
mod store_credential_port;
mod webhook_review_port;

pub use command_handler::CommandHandler;
pub use discover_review_candidates_port::DiscoverReviewCandidatesPort;
pub use errors::ReviewApplicationError;
pub use event_handler::EventHandler;
pub use execute_review_port::ExecuteReviewPort;
pub use generate_pull_request_review::GeneratePullRequestReview;
pub use message_handler_error::MessageHandlerError;
pub use plan_review_port::PlanReviewPort;
pub use platform_review_port::PlatformReviewPort;
pub use platform_review_request::PlatformReviewRequest;
pub use platform_review_response::PlatformReviewResponse;
pub use publish_pull_request_review::PublishPullRequestReview;
pub use pull_request_fetched::PullRequestFetched;
pub use pull_request_review_generated::PullRequestReviewGenerated;
pub use pull_request_review_published::PullRequestReviewPublished;
pub use request_dtos::{
    DiscoverReviewCandidatesRequest, ExecuteReviewRequest, PlanReviewRequest, ReviewRequest,
    StoreCredentialRequest, WebhookReviewRequest,
};
pub use response_dtos::{
    DiscoverReviewCandidatesResponse, ExecuteReviewResponse, PlanReviewResponse, ReviewResponse,
    StoreCredentialResponse, WebhookReviewResponse, WebhookReviewStatus,
};
pub use review_port::ReviewPort;
pub use review_pull_request::ReviewPullRequest;
pub use store_credential_port::StoreCredentialPort;
pub use webhook_review_port::WebhookReviewPort;

pub fn execute_store_credential(
    port: &dyn StoreCredentialPort,
    provider: String,
    repository: Option<String>,
    credential: String,
) -> Result<StoreCredentialResponse, ReviewApplicationError> {
    port.execute(StoreCredentialRequest::new(
        provider, repository, credential,
    ))
}

pub fn execute_webhook_review(
    port: &dyn WebhookReviewPort,
    delivery_id: String,
    action: String,
    repository: String,
    pull_request_number: u64,
) -> Result<WebhookReviewResponse, ReviewApplicationError> {
    port.execute(WebhookReviewRequest::new(
        delivery_id,
        action,
        repository,
        pull_request_number,
    ))
}

pub fn execute_platform_review(
    port: &dyn PlatformReviewPort,
    repository: String,
    pull_request_number: u64,
) -> Result<String, ReviewApplicationError> {
    let request = PlatformReviewRequest::new(repository, pull_request_number);
    port.execute(request)
        .map(|response| response.content().to_owned())
}

pub fn execute_review(
    port: &dyn ReviewPort,
    repository: String,
    pull_request_number: u64,
    title: String,
    diff: String,
) -> Result<String, ReviewApplicationError> {
    let request = ReviewRequest::new(repository, pull_request_number, title, diff);
    port.execute(request)
        .map(|response| response.content().to_owned())
}

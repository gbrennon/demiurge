use ports_inbound::{ReviewApplicationError, ReviewPort};
use request_dtos::ReviewRequest;
use response_dtos::ReviewResponse;

struct EchoReview;

impl ReviewPort for EchoReview {
    fn execute(&self, request: ReviewRequest) -> Result<ReviewResponse, ReviewApplicationError> {
        Ok(ReviewResponse::new(request.title().to_owned()))
    }
}

#[test]
fn review_port_accepts_request_and_returns_response() {
    let response = EchoReview
        .execute(ReviewRequest::new(
            "gbrennon/demiurge".to_owned(),
            45,
            "Review changes".to_owned(),
            "diff".to_owned(),
        ))
        .expect("review should succeed");

    assert_eq!(response.content(), "Review changes");
}

use ports_inbound::{DiscoverReviewCandidatesPort, ReviewApplicationError};
use request_dtos::DiscoverReviewCandidatesRequest;
use response_dtos::DiscoverReviewCandidatesResponse;

struct Discovery;

impl DiscoverReviewCandidatesPort for Discovery {
    fn execute(
        &self,
        request: DiscoverReviewCandidatesRequest,
    ) -> Result<DiscoverReviewCandidatesResponse, ReviewApplicationError> {
        Ok(DiscoverReviewCandidatesResponse::new(
            request.criteria_json().to_owned(),
        ))
    }
}

#[test]
fn discovery_port_accepts_request_and_returns_response() {
    let response = Discovery
        .execute(DiscoverReviewCandidatesRequest::new(
            "gbrennon/demiurge".to_owned(),
            "{}".to_owned(),
        ))
        .expect("discovery should succeed");

    assert_eq!(response.candidates_json(), "{}");
}

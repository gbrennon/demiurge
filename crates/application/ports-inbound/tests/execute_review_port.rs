use ports_inbound::{ExecuteReviewPort, ReviewApplicationError};
use request_dtos::ExecuteReviewRequest;
use response_dtos::ExecuteReviewResponse;

struct Executor;

impl ExecuteReviewPort for Executor {
    fn execute(
        &self,
        request: ExecuteReviewRequest,
    ) -> Result<ExecuteReviewResponse, ReviewApplicationError> {
        Ok(ExecuteReviewResponse::new(request.plan_json().to_owned()))
    }
}

#[test]
fn execution_port_accepts_request_and_returns_response() {
    let response = Executor
        .execute(ExecuteReviewRequest::new(
            "{}".to_owned(),
            "{\"agents\":[]}".to_owned(),
        ))
        .expect("execution should succeed");

    assert_eq!(response.review_json(), "{\"agents\":[]}");
}

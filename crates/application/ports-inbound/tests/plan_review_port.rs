use ports_inbound::{PlanReviewPort, ReviewApplicationError};
use request_dtos::PlanReviewRequest;
use response_dtos::PlanReviewResponse;

struct Planner;

impl PlanReviewPort for Planner {
    fn execute(
        &self,
        request: PlanReviewRequest,
    ) -> Result<PlanReviewResponse, ReviewApplicationError> {
        Ok(PlanReviewResponse::new(request.policy_json().to_owned()))
    }
}

#[test]
fn planning_port_accepts_request_and_returns_response() {
    let response = Planner
        .execute(PlanReviewRequest::new(
            "{}".to_owned(),
            "{\"agents\":[]}".to_owned(),
        ))
        .expect("planning should succeed");

    assert_eq!(response.plan_json(), "{\"agents\":[]}");
}

use dtos::{
    DiscoverReviewCandidatesRequest, DiscoverReviewCandidatesResponse, ExecuteReviewRequest,
    ExecuteReviewResponse, PlanReviewRequest, PlanReviewResponse,
};
use ports_inbound::{
    DiscoverReviewCandidatesPort, ExecuteReviewPort, PlanReviewPort, ReviewApplicationError,
};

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

struct Planner;

impl PlanReviewPort for Planner {
    fn execute(
        &self,
        request: PlanReviewRequest,
    ) -> Result<PlanReviewResponse, ReviewApplicationError> {
        Ok(PlanReviewResponse::new(request.policy_json().to_owned()))
    }
}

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
fn discovery_port_accepts_request_and_returns_response() {
    let response = Discovery
        .execute(DiscoverReviewCandidatesRequest::new(
            "gbrennon/demiurge".to_owned(),
            "{}".to_owned(),
        ))
        .expect("discovery should succeed");

    assert_eq!(response.candidates_json(), "{}");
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

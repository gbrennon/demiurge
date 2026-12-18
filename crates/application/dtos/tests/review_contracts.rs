use dtos::{
    DiscoverReviewCandidatesRequest, DiscoverReviewCandidatesResponse, ExecuteReviewRequest,
    ExecuteReviewResponse, PlanReviewRequest, PlanReviewResponse,
};

#[test]
fn preserves_candidate_discovery_request_payloads() {
    let request = DiscoverReviewCandidatesRequest::new(
        "gbrennon/demiurge".to_owned(),
        r#"{"include_drafts":false}"#.to_owned(),
    );

    assert_eq!(request.repository(), "gbrennon/demiurge");
    assert_eq!(request.criteria_json(), r#"{"include_drafts":false}"#);
}

#[test]
fn preserves_candidate_discovery_response_payload() {
    let response = DiscoverReviewCandidatesResponse::new(
        r#"[{"number":45,"head_commit":"abc123"}]"#.to_owned(),
    );

    assert_eq!(
        response.candidates_json(),
        r#"[{"number":45,"head_commit":"abc123"}]"#
    );
}

#[test]
fn preserves_review_plan_request_payloads() {
    let request = PlanReviewRequest::new(
        r#"{"number":45}"#.to_owned(),
        r#"{"severity":"high"}"#.to_owned(),
    );

    assert_eq!(request.candidate_json(), r#"{"number":45}"#);
    assert_eq!(request.policy_json(), r#"{"severity":"high"}"#);
}

#[test]
fn preserves_review_plan_response_payload() {
    let response = PlanReviewResponse::new(r#"{"agents":["architect"]}"#.to_owned());

    assert_eq!(response.plan_json(), r#"{"agents":["architect"]}"#);
}

#[test]
fn preserves_review_execution_request_payloads() {
    let request = ExecuteReviewRequest::new(
        r#"{"number":45}"#.to_owned(),
        r#"{"agents":["architect"]}"#.to_owned(),
    );

    assert_eq!(request.candidate_json(), r#"{"number":45}"#);
    assert_eq!(request.plan_json(), r#"{"agents":["architect"]}"#);
}

#[test]
fn preserves_review_execution_response_payload() {
    let response = ExecuteReviewResponse::new(r#"{"verdict":"commented"}"#.to_owned());

    assert_eq!(response.review_json(), r#"{"verdict":"commented"}"#);
}

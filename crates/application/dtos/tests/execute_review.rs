use dtos::{ExecuteReviewRequest, ExecuteReviewResponse};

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

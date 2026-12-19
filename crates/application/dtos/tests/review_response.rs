use dtos::ReviewResponse;

#[test]
fn preserves_review_response_content() {
    let response = ReviewResponse::new("No blocking findings.".to_owned());

    assert_eq!(response.content(), "No blocking findings.");
}

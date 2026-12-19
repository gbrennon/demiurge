use dtos::ReviewRequest;

#[test]
fn preserves_review_request_fields() {
    let request = ReviewRequest::new(
        "gbrennon/demiurge".to_owned(),
        45,
        "Review changes".to_owned(),
        "diff".to_owned(),
    );

    assert_eq!(request.repository(), "gbrennon/demiurge");
    assert_eq!(request.pull_request_number(), 45);
    assert_eq!(request.title(), "Review changes");
    assert_eq!(request.diff(), "diff");
}

#[test]
fn renders_review_request_prompt() {
    let request = ReviewRequest::new(
        "gbrennon/demiurge".to_owned(),
        45,
        "Review changes".to_owned(),
        "diff".to_owned(),
    );

    assert!(request.to_prompt().contains("#45"));
    assert!(request.to_prompt().contains("Review changes"));
    assert!(request.to_prompt().contains("diff"));
}

struct ReviewRequest {
    // ruleid: rust-related-dto-fields-must-use-primitives
    value: NonEmptyText,
}

// ruleid: rust-related-dto-fields-must-use-primitives
struct ReviewResponse(DomainResult);

// ruleid: rust-related-dto-fields-must-use-primitives
struct PublicResponse(pub DomainResult);

struct NestedResponse {
    // ruleid: rust-related-dto-fields-must-use-primitives
    value: Option<Vec<Option<DomainResult>>>,
}

// ok: rust-related-dto-fields-must-use-primitives
struct CompliantRequest {
    body: String,
    retry: Option<Vec<u64>>,
}

struct CompliantResponse(Vec<Option<String>>);

// ruleid: rust-related-dto-fields-must-use-primitives
struct MultiFieldResponse(String, DomainResult);

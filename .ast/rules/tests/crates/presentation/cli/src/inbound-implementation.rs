use ports_inbound::ReviewPort;

struct Adapter;
// ruleid: rust-related-inbound-ports-implemented-only-in-application-services
impl ReviewPort for Adapter {
    fn execute(&self) {}
}

// ruleid: rust-related-inbound-ports-implemented-only-in-application-services
impl ports_inbound::ReviewPort for QualifiedAdapter {
    fn execute(&self) {}
}

// ruleid: rust-related-dto-reexports-no-outside-service-contract
use ports_inbound::ReviewRequest;

// ruleid: rust-related-dto-reexports-no-outside-service-contract
fn forward(request: ports_inbound::ReviewResponse) {
    let _ = request;
}
use ports_inbound::ReviewPort as AliasedReviewPort;
// ruleid: rust-related-inbound-ports-implemented-only-in-application-services
impl AliasedReviewPort for AliasedAdapter {
    fn execute(&self) {}
}
use ports_inbound::AuditPort as AliasedAuditPort;
// ruleid: rust-related-inbound-ports-implemented-only-in-application-services
impl AliasedAuditPort for AliasedAuditAdapter {
    fn execute(&self) {}
}
use ports_inbound::{ReviewPort as GroupedReviewPort, AuditPort};
// ruleid: rust-related-inbound-ports-implemented-only-in-application-services
impl GroupedReviewPort for GroupedInboundAdapter {
    fn execute(&self) {}
}
use ports_inbound::{AuditPort as SingleGroupedPort};
// ruleid: rust-related-inbound-ports-implemented-only-in-application-services
impl SingleGroupedPort for SingleGroupedInboundAdapter {
    fn execute(&self) {}
}

// ruleid: rust-related-dto-reexports-no-outside-service-contract
use ports_inbound as inbound;
fn alias_forward(request: inbound::ReviewRequest) {
    let _ = request;
}


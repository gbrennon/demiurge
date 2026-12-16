// ruleid: rust-related-inbound-port-implementations-no-other-inbound-port-dependencies
use ports_inbound::{ReviewPort, AuditPort};

struct Service;
impl ReviewPort for Service {
    fn execute(&self) {}
}

use ports_inbound::ReviewPort;
// ok: rust-related-inbound-port-implementations-no-other-inbound-port-dependencies
struct CompliantService;
impl ReviewPort for CompliantService {
    fn execute(&self) {}
}
mod review_service {
    // ok: rust-related-inbound-port-implementations-no-other-inbound-port-dependencies
    use ports_inbound::ReviewPort;

    struct ReviewService;
    // ok: rust-related-inbound-port-implementations-no-other-inbound-port-dependencies
    impl ReviewPort for ReviewService {
        fn execute(&self) {}
    }
}

mod audit_service {
    // ok: rust-related-inbound-port-implementations-no-other-inbound-port-dependencies
    use ports_inbound::AuditPort;

    struct AuditService;
    // ok: rust-related-inbound-port-implementations-no-other-inbound-port-dependencies
    impl AuditPort for AuditService {
        fn execute(&self) {}
    }
}


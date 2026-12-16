use ports_inbound::AuditPort;

struct AuditAdapter;
// ruleid: rust-related-inbound-ports-implemented-only-in-application-services
impl AuditPort for AuditAdapter {
    fn execute_audit(&self) {}
}

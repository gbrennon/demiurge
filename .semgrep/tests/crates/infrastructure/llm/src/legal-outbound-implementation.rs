// ok: rust-related-outbound-ports-implemented-only-in-infrastructure
use ports_outbound::LlmPort;

struct Adapter;
impl LlmPort for Adapter {
    fn request_completion(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
        todo!()
    }
}

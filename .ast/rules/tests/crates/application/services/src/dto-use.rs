// ruleid: rust-related-dto-use-only-at-application-port-boundaries
use request_dtos::ReviewRequest;

// ruleid: rust-related-dto-use-only-at-application-port-boundaries
fn forward(request: request_dtos::ReviewRequest) {
    let _ = request;
}

use ports_inbound::ReviewPort;
// ok: rust-related-dto-use-only-at-application-port-boundaries
fn invoke(port: &dyn ReviewPort) {
    let _ = port;
}

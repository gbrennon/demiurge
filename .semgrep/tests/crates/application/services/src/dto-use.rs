// ruleid: rust-related-dto-use-only-at-inbound-boundaries
use dtos::ReviewRequest;

// ruleid: rust-related-dto-use-only-at-inbound-boundaries
fn forward(request: dtos::ReviewRequest) {
    let _ = request;
}

use ports_inbound::ReviewPort;
// ok: rust-related-dto-use-only-at-inbound-boundaries
fn invoke(port: &dyn ReviewPort) {
    let _ = port;
}

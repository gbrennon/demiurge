// ok: rust-related-outbound-ports-implemented-only-in-infrastructure
#[cfg(test)]
mod tests {
    use ports_outbound::LlmPort;

    struct Fake;
    impl LlmPort for Fake {
        fn request_completion(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
            todo!()
        }
    }
}

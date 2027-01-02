#[cfg(test)]
mod tests {
    // ok: rust-related-inbound-ports-implemented-only-in-application-services
    use ports_inbound::ReviewPort;

    struct Fake;
    impl ReviewPort for Fake {
        fn execute(&self) {}
    }
}

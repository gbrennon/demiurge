// ok: rust-related-inbound-ports-implemented-only-in-application-services
#[cfg(test)]
mod tests {
    struct Fake;
    impl crate::ports_inbound::ReviewPort for Fake {
        fn execute(&self) {}
    }
}

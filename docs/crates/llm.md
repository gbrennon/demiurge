# `llm`

Path: `crates/infrastructure/llm` · package: `llm`

[Back to the workspace architecture](../application-architecture.md)

[Application crates](application.md)

`llm` provides the OpenAI-compatible provider adapter used by the current
runtime. It implements the domain-facing `ports-outbound::LlmPort` contract
and performs the network exchange with the configured provider.

## Responsibility

The adapter accepts a domain `LlmRequest`, sends it to the configured
OpenAI-compatible server, and returns a domain `LlmResponse` or `LlmError`.
The application service owns review coordination and response validation; this
crate owns only the provider transport and mapping.

The root composition creates this adapter for `services::ReviewService`, so it
is part of the implemented `review`, `daemon`, and `tui` runtime path. Provider
failures are returned through the outbound port rather than being converted
into structured domain findings.

This crate is an infrastructure adapter, not the owner of review lifecycle
state. Structured finding parsing and persistence remain open in the
application/domain boundary.

Support for other LLM providers is planned and would require additional
infrastructure adapters behind the outbound LLM contract.

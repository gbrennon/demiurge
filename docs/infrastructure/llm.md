# `llm`

Path: `crates/infrastructure/llm` · package: `llm`

`OpenAiCompatibleLlm` implements the domain-facing `ports_outbound::LlmPort` contract. It maps a domain `LlmRequest` to the configured OpenAI-compatible completion request, performs the network exchange, and maps the response to `LlmResponse` or `LlmError`.

The container constructs this adapter for `services::ReviewService`, so it participates in the active `review`, `daemon`, and compatibility `tui` path. Transport failures and invalid provider responses remain outbound/application errors; this adapter does not create structured domain findings.

See the [active application interaction](../application/interaction.md) and [canonical architecture](../architecture.md) instead of duplicating the full runtime boundary here.

# `demiurge-infrastructure-llm`

[Back to the workspace architecture](../application-architecture.md)

[Application crate](demiurge-application.md)

`demiurge-infrastructure-llm` provides the OpenAI-compatible provider adapter
used by the current runtime. It implements the outbound LLM boundary owned by
the application layer and performs the network exchange with the configured
provider.

## Responsibility

The adapter turns the application review request into a provider request,
sends it to the configured OpenAI-compatible server, and turns the provider
completion into the application's text-oriented response value.

The root composition creates this adapter for `ReviewService`, so it is part of
the implemented `review`, `daemon`, and `tui` runtime path. Provider failures
are returned through the application boundary rather than being converted into
structured domain findings.

This crate is an infrastructure adapter, not the owner of review lifecycle
state. Structured finding parsing and persistence remain open in the
application/domain boundary.

Support for other LLM providers is planned and would require additional
adapters behind the application boundary.

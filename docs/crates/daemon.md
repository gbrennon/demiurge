# `daemon`

Path: `crates/presentation/daemon` · package: `daemon`

[Back to the workspace architecture](../application-architecture.md)

[Project README](../../README.md)

`daemon` provides the line-oriented standard-input/output mode for automation.
It accepts one review request per input line and emits one result line for each
request.

Each request is tab-separated and contains four values in order: repository,
pull-request number, title, and diff. A valid line passes those primitive values
to `ports_inbound::execute_review` with the injected `ReviewPort`; the adapter
consumes the returned plain-text `String`. It does not import or construct
application DTOs. Malformed input and application failures are emitted as
`error:` lines.

The daemon is a transport adapter only. It does not add persistence, structured
finding management, or Git-host fetching to the current review flow.

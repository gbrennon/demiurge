# `demiurge-presentation-daemon`

[Back to the workspace architecture](../application-architecture.md)

[Project README](../../README.md)

`demiurge-presentation-daemon` provides the line-oriented standard-input/output
mode for automation. It accepts one review request per input line and emits one
result line for each request.

Each request is tab-separated and contains four values in order: repository,
pull-request number, title, and diff. A valid line is submitted to the same
application review boundary used by the CLI. The current result is the
plain-text LLM response; malformed input and application failures are emitted
as `error:` lines.

The daemon is a transport adapter only. It does not add persistence, structured
finding management, or Git-host fetching to the current review flow.

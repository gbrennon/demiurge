# `cli`

Path: `crates/presentation/cli` · package: `cli`

[Back to the workspace architecture](../application-architecture.md)

[Project README](../../README.md)

`cli` is the command-line presentation adapter for a single review request.
Its user-facing entrypoint is the `review` mode.

A user supplies a repository name, pull-request number, title, and diff. The
adapter passes those primitive values to
`ports_inbound::execute_review(&dyn ReviewPort, String, u64, String, String)`,
consumes the returned `String`, and prints the plain-text response. It does not
import or construct application DTOs. Argument and application failures are
reported as command-line errors.

This crate presents the current one-shot review use case. It does not fetch
pull requests, persist findings, or coordinate multiple agents.

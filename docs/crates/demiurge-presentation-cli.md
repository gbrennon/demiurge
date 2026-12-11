# `demiurge-presentation-cli`

[Back to the workspace architecture](../application-architecture.md)

[Project README](../../README.md)

`demiurge-presentation-cli` is the command-line presentation adapter for a
single review request. Its user-facing entrypoint is the `review` mode.

A user supplies a repository name, pull-request number, title, and diff. The
adapter turns those values into the application review request, invokes the
review boundary, and prints the returned plain-text response. Argument and
application failures are reported as command-line errors.

This crate presents the current one-shot review use case. It does not fetch
pull requests, persist findings, or coordinate multiple agents.

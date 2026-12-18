# `daemon`

Path: `crates/presentation/daemon` · package: `daemon`

The daemon is a line-oriented standard-I/O adapter. Each tab-separated input line contains repository, pull-request number, title, and diff in that order. Valid input passes primitive values to `ports_inbound::execute_review`; one plain-text result line is emitted for each request. Malformed input and application failures are emitted as `error:` lines.

The daemon does not construct DTOs or add Git-host fetching, VCS operations, persistence, or structured finding management. See the [active interaction](../application/interaction.md) and [canonical architecture](../architecture.md).

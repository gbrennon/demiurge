# `cli`

Path: `crates/presentation/cli` · package: `cli`

The `review` command accepts `--repository`, `--pull-request`, `--title`, and `--diff`. It passes those primitive values to `ports_inbound::execute_review`, consumes the returned `String`, and prints the plain-text LLM response. Argument and application failures are reported as command-line errors.

The adapter does not import DTOs, fetch from Forgejo, use VCS, persist findings, or coordinate multiple agents. See the [active interaction](../application/interaction.md) and [canonical architecture](../architecture.md).

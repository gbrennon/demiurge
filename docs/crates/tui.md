# `tui`

Path: `crates/presentation/tui` · package: `tui`

[Back to the workspace architecture](../application-architecture.md)

[Project README](../../README.md)

`tui` provides the interactive terminal presentation for the current review
request. The root binary initializes its screen from the TUI environment values
for repository, pull-request number, title, and diff.

When the user presses Enter, the adapter passes those primitive values to
`ports_inbound::execute_review` with the injected `ReviewPort`, then displays
the returned plain-text `String` or an error. It does not import or construct
application DTOs. Escape leaves the interactive screen.

This presentation mode submits the same one-shot request as the CLI and daemon.
It does not fetch from Forgejo or create structured, persisted review findings.

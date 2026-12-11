# `demiurge-presentation-tui`

[Back to the workspace architecture](../application-architecture.md)

[Project README](../../README.md)

`demiurge-presentation-tui` provides the interactive terminal presentation for
the current review request. The root binary initializes its screen from the
TUI environment values for repository, pull-request number, title, and diff.

The user presses Enter to submit the displayed request through the application
review boundary. The TUI displays the returned plain-text response or an error;
Escape leaves the interactive screen.

This presentation mode submits the same one-shot request as the CLI and daemon.
It does not fetch from Forgejo or create structured, persisted review findings.

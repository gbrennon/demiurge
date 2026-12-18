# `tui`

Path: `crates/presentation/tui` · package: `tui`

The compatibility TUI displays the current review request, submits it on Enter through `ports_inbound::execute_review`, and displays the returned plain text or error. Escape exits the screen.

The composition layer supplies the initial model from these environment variables:

| Variable | Missing value | Failure behavior |
| --- | --- | --- |
| `DEMIURGE_REPOSITORY` | `""` | None |
| `DEMIURGE_PULL_REQUEST` | `0` | A present non-integer returns an input error |
| `DEMIURGE_TITLE` | `""` | None |
| `DEMIURGE_DIFF` | `""` | None |

The TUI does not construct DTOs, fetch from Forgejo, call `VcsPort`, persist findings, or orchestrate agents. See the [active interaction](../application/interaction.md) and [canonical architecture](../architecture.md).

# `composition`

Path: `crates/presentation/composition` · package: `composition`

[Back to the workspace architecture](../application-architecture.md)

[Project README](../../README.md)

`composition` is the runtime composition boundary for the root binary. It
loads configuration, builds the infrastructure container, creates the current
application review service, and dispatches the selected presentation mode.

## Current responsibilities

- Accept the root command-line arguments and extract the global `--config PATH`
  option.
- Use `.config/demiurge/config.toml` when no alternate settings path is given.
- Build one container and one `services::ReviewService` for normal execution.
- Wire `ReviewService` as the `ReviewPort` implementation and pass it to the
  presentation adapters.
- Dispatch `review`, `daemon`, and the compatibility `tui` modes through the
  same primitive-facing `ports_inbound::execute_review` adapter.
- Handle review help before loading settings, so `review --help` does not need
  a settings file, encryption key, or LLM server.

The root binary depends on this composition crate rather than wiring adapters
itself. The composition layer connects presentation crates to the application
service and the infrastructure container; it does not change the one-request,
plain-text review behavior. Presentation crates receive primitive values and do
not import DTOs.

## Configuration boundary

Normal execution requires a TOML settings file with `[llm]` and `[git_host]`
endpoint settings. The container also requires an externally supplied
`DEMIURGE_ENCRYPTION_KEY` for encrypted Git-host credential storage. The key and
credential values are not configuration-file examples or source-controlled
values.

The review-mode TUI remains a compatibility presentation: it initializes the
current request from `DEMIURGE_REPOSITORY`, `DEMIURGE_PULL_REQUEST`,
`DEMIURGE_TITLE`, and `DEMIURGE_DIFF`, submits on Enter, and exits on Escape.
Interactive TUI settings management is deferred.

The composition layer currently sends every mode through `ReviewService` to the
OpenAI-compatible LLM adapter. Forgejo construction is available through the
container, but Git-host fetching, structured findings, and persisted review
lifecycle behavior are not connected to this flow.

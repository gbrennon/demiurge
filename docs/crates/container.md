# `container`

Path: `crates/infrastructure/container` · package: `container`

[Back to the workspace architecture](../application-architecture.md)

[Application crates](application.md)

`container` is the infrastructure composition boundary. It loads runtime
settings, opens the encrypted credential store, and provides the concrete
infrastructure services that the presentation-composition crate wires into the
application review flow.

## Responsibilities

- Load the TOML settings selected by the composition layer.
- Read the LLM endpoint and model, plus the Forgejo endpoint.
- Require the externally supplied `DEMIURGE_ENCRYPTION_KEY` before opening the
  encrypted Git-host credential store.
- Provide the OpenAI-compatible `llm` adapter and the `services::ReviewService`
  built with that adapter.
- Provide the `git-host` adapter for a future application connection.

The default settings path is owned by the composition layer:
`.config/demiurge/config.toml` relative to the working directory. A caller can
select another path with `--config PATH`. The settings file contains `[llm]`
(`endpoint` and `model`) and `[git_host]` (`endpoint`) sections. The encryption
key is an external environment input, not a TOML setting. Credential values are
kept out of this documentation and source control; the encrypted store lives
under `XDG_CONFIG_HOME` when set, or `$HOME/.config/demiurge/credentials.sqlite3`
otherwise.

## Current runtime connection

The container's LLM provider is used by the current one-request review path.
The Forgejo adapter is implemented and can be provided by the container, but
review execution currently receives repository, title, and diff values from the
CLI, daemon, or compatibility TUI instead of fetching them from Forgejo.
Structured finding persistence and Git-host fetching remain open application
boundaries. Concrete outbound-port implementations remain infrastructure-only;
the container performs wiring rather than owning the port contracts.

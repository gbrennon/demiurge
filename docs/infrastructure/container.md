# `container`

Path: `crates/infrastructure/container` · package: `container`

The container loads runtime settings, opens the encrypted credential store, and constructs concrete infrastructure providers. It is a constructor boundary, not the owner of application contracts.

## Providers

- `Container::provide_llm` constructs `OpenAiCompatibleLlm` from `[llm].endpoint` and `[llm].model`.
- `Container::provide_git_host` constructs `ForgejoGitHost` with the configured `[git_host].endpoint` and credential provider.
- `Container::provide_vcs` constructs `GitVcs` with a `GitCommandExecutor`.
- `Container::provide_review_service` constructs `services::ReviewService` using the LLM provider.

Construction does not imply runtime use: the current review path uses the LLM provider and review service, while the Git-host and VCS providers are available but disconnected.

## Settings and credentials

The composition layer selects `.config/demiurge/config.toml` by default or the path supplied by `--config PATH`. The file contains `[llm]` (`endpoint`, `model`) and `[git_host]` (`endpoint`) sections. `DEMIURGE_ENCRYPTION_KEY` must be supplied through the external environment before the encrypted credential store is opened. Credentials are stored under `XDG_CONFIG_HOME` when set, otherwise `$HOME/.config/demiurge/credentials.sqlite3`.

See the [infrastructure index](README.md) and [canonical architecture](../architecture.md).

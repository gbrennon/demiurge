# `composition`

Path: `crates/presentation/composition` · package: `composition`

`composition` is the composition root for the thin `demiurge` binary. It is the only presentation crate permitted to consume `infrastructure/container` so the runtime can be wired without exposing concrete adapters to ordinary presentation crates.

## Responsibilities

1. Extract `--config PATH` (or `--config=PATH`) from the argument vector. The default is `.config/demiurge/config.toml`.
2. Handle `review --help` before settings, credential, or LLM loading.
3. Construct `Container`; obtain `ReviewService` for `review`/`tui`, or obtain runtime webhook settings and `WebhookReviewService` for `daemon`.
4. Dispatch `review`, signed Forgejo `daemon`, or compatibility `tui` while keeping concrete infrastructure adapters inside the composition root.
5. Run the daemon HTTP server with the configured bind address, endpoint path, and external webhook secret.

The ordinary presentation crates receive primitive values and call the appropriate inbound contract (`execute_review` or `execute_webhook_review`); they do not construct DTOs or import concrete services.

## Compatibility TUI environment

The TUI model is initialized from:

- `DEMIURGE_REPOSITORY` — missing means `""`.
- `DEMIURGE_PULL_REQUEST` — missing means `0`; a present non-integer returns an input error.
- `DEMIURGE_TITLE` — missing means `""`.
- `DEMIURGE_DIFF` — missing means `""`.

The TUI submits on Enter and exits on Escape. These defaults are compatibility behavior, not a separate settings system.

See the [presentation index](README.md) and [canonical architecture](../architecture.md).

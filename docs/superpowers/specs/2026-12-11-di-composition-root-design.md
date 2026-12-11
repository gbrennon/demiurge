# DI Container and Composition Root Design

This design covers the new infrastructure container, presentation composition root,
and their root-binary integration.

## Goal

Separate infrastructure implementation selection from presentation composition. Add
one infrastructure crate that builds the current adapters and application service,
and one presentation crate that owns the runtime entrypoint and injects the service
into the existing presentation handlers.

## Dependency graph

The dependency direction is:

```text
root binary
  -> demiurge-presentation-composition
       -> demiurge-infrastructure-container
            -> demiurge-application
            -> demiurge-infrastructure-llm
            -> demiurge-infrastructure-git-host
```

The root package will no longer depend directly on application, infrastructure
adapter, or individual presentation crates. `demiurge-presentation-composition`
is the only consumer of `demiurge-infrastructure-container`. The container crate
will not depend on presentation crates.

## Infrastructure container

Create `demiurge-infrastructure-container` as the implementation-selection
boundary. Its public API exposes `Container` and application-facing provider
methods only; concrete adapter types do not cross the composition crate's public
API.

`Container` will:

- Load non-secret settings from `.config/demiurge/config.toml` by default, or from
  a composition-level `--config <path>` override.
- Select and construct the current `OpenAiCompatibleLlm` and `ForgejoGitHost`
  implementations.
- Provide an owned LLM port, an owned Git-host port, and a ready-to-use
  `ReviewService` provider.
- Inject a repository-aware encrypted credential resolver into `ForgejoGitHost`
  rather than storing one optional token.
- Keep future implementation selection inside the container crate without
  introducing a strategy trait or registry in this change.

The current application has one service, `ReviewService`; the provider contract
covers that service now and can expand as application services are added.

## Presentation composition

Create `demiurge-presentation-composition` as the runtime composition root. It will
own the current mode dispatch and terminal I/O currently implemented in the root
binary.

Its public API will provide an application entrypoint equivalent to
`Application::from_args().run()`. The application will own one `ReviewService` for
its lifetime and pass borrowed `&dyn ReviewPort` references to `Cli`, `Daemon`, and
the compatibility `TuiModel`.

The composition layer will extract the global `--config <path>` option before
delegating review arguments to the existing CLI parser. It must preserve
`review --help`, daemon mode selection, and existing review argument behavior.
Config loading must occur after help handling so `cargo run -- review --help` does
not require a settings file or LLM server.

The existing review-mode TUI remains a compatibility path in this change. Its
current request-input behavior is preserved temporarily; TUI settings management
is deferred to a later feature and is not represented in the TOML schema.

## Configuration

The default local settings file is `.config/demiurge/config.toml`, relative to the
current working directory. `--config <path>` overrides it. Missing or invalid TOML
is a clear error. Environment variables are not used for application settings.

The initial non-secret schema is:

```toml
[llm]
endpoint = "http://127.0.0.1:8080"
model = "default"

[git_host]
endpoint = "https://codeberg.org"
```

The deferred TUI settings are intentionally absent. Review and daemon request
values remain invocation/input data, not persisted settings.

## Encrypted credentials

Git-host credentials are stored outside the local TOML file in a global SQLite
database:

- `$XDG_CONFIG_HOME/demiurge/credentials.sqlite3` when `XDG_CONFIG_HOME` is set.
- Otherwise `~/.config/demiurge/credentials.sqlite3`.

The database stores encrypted ciphertext only. The schema uses a provider and
repository scope with a `ciphertext BLOB`; a null/empty repository scope
represents the provider-global token, while an exact `owner/repository` scope
represents a repository override. Resolution checks the exact repository first,
then the provider-global token.

The unlock key is supplied externally as `DEMIURGE_ENCRYPTION_KEY`, including
through a systemd user-service environment setting. It is never persisted with
the database. Encryption mirrors the local `pr-auto-reviewer` approach: SHA-256
the configured key, encode the digest as a URL-safe Fernet key, and encrypt UTF-8
token values. Missing keys, wrong keys, corrupt ciphertext, and invalid UTF-8 fail
closed with an application error. Tokens and key material must not appear in logs
or error messages.

`ForgejoGitHost` will receive a credential resolver/store and resolve the token at
request time using provider plus repository identity. The current review execution
does not yet fetch through the Git-host port; this refactor wires the correct
boundary without expanding review behavior.

## Verification

Tests will be written first for each new behavior and must fail before
implementation:

- Container loads valid TOML and rejects missing/invalid settings files.
- The composition-level config option is removed before review argument parsing,
  while help remains usable without configuration.
- The container builds a ready-to-use review service without exposing concrete
  adapters through the composition API.
- Encrypted credential lookup prefers an exact repository over the provider-global
  value.
- Missing encryption key, wrong key, and corrupt ciphertext fail closed.
- Real temporary SQLite databases and generated test keys are used; no real
  credential store or secret is read.
- Existing CLI, daemon, and compatibility TUI behavior remains covered.

After implementation, run the repository's documented quality gates, including
`just ci`, plus focused CLI/config and credential tests. Verify the dependency graph
and relative documentation links as applicable.

## Out of scope

- A strategy trait or runtime adapter registry.
- New Git-host providers or a publishing abstraction.
- TUI settings-management screens.
- Persisting review request fields in TOML.
- Moving structured review mapping or Git-host fetching into the current review
  execution path.

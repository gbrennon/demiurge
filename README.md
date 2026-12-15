# demiurge — Pull Request Review Tool

> [!NOTE]
> If you are viewing this repository elsewhere, please be aware that it may be
> a read-only mirror. The original repository lives on Codeberg:
> [https://codeberg.org/gbrennon/demiurge](https://codeberg.org/gbrennon/demiurge).

Demiurge is a Rust workspace for reviewing pull requests with an
OpenAI-compatible large-language-model provider. The current program performs
one review request at a time, sends it to the configured LLM, and returns the
provider's plain-text response.

The workspace currently exposes three presentation modes:

- `review` runs one review from command-line arguments and prints the text
  response.
- `daemon` reads tab-separated review requests from standard input and writes
  one response per line.
- `tui` enters an interactive terminal screen, submits the configured review
  request, and displays its response.

Multi-agent orchestration, structured findings, a persisted review lifecycle,
issue conversion, and suggestion management are planned capabilities. They are
not current runtime behavior: the application boundary currently returns plain
text, and does not persist structured findings into the domain aggregate.

See the [workspace architecture map](docs/application-architecture.md) for the
crate responsibilities, runtime path, and implemented versus open boundaries.

## Current runtime path

Each mode uses the same application service. The presentation-composition crate
owns mode dispatch and builds the infrastructure container. The container
supplies `ReviewService` with the configured LLM adapter for the current path.
The Forgejo Git-host adapter is implemented and available from the container,
but it is not connected to this review path yet.

## Usage

Run a single review with the required repository, pull-request number, title,
and diff values:

```text
cargo run -- review \
  --repository acme/demo \
  --pull-request 7 \
  --title "Improve review" \
  --diff "@@ -1 +1 @@"
```

Run the line-oriented daemon with one tab-separated request per input line:

```text
printf 'acme/demo\t7\tImprove review\t@@ -1 +1 @@\n' | cargo run -- daemon
```

The daemon request fields are repository, pull-request number, title, and diff.
Successful requests print the plain-text LLM response; malformed requests and
application failures are printed as `error:` lines.

Run the compatibility TUI with the request values supplied through environment
variables:

```text
DEMIURGE_REPOSITORY=acme/demo \
DEMIURGE_PULL_REQUEST=7 \
DEMIURGE_TITLE="Improve review" \
DEMIURGE_DIFF="@@ -1 +1 @@" \
cargo run -- tui
```

Press Enter to submit the current request and Escape to leave the TUI. Settings
management in the TUI is deferred.

## Configuration

Normal execution loads a TOML settings file before building the application
service. If no path is supplied, Demiurge reads
`.config/demiurge/config.toml` relative to the current working directory.
Pass an alternate file with the global `--config PATH` option, either before
or after the mode:

```text
cargo run -- --config ./settings.toml review \
  --repository acme/demo \
  --pull-request 7 \
  --title "Improve review" \
  --diff "@@ -1 +1 @@"
```

The file contains the LLM and Git-host endpoints:

```toml
[llm]
endpoint = "http://127.0.0.1:8080"
model = "default"

[git_host]
endpoint = "https://codeberg.org"
```

Normal execution also requires `DEMIURGE_ENCRYPTION_KEY`, supplied externally
through the environment. It protects the encrypted Git-host credential store;
the key and credential values do not belong in the TOML file or in source
control. The store is located below `XDG_CONFIG_HOME` when set, or
`$HOME/.config/demiurge/credentials.sqlite3` otherwise.

`review --help` is handled before settings loading, so it does not require a
settings file, encryption key, or LLM server. The compatibility TUI still
initializes its current request from `DEMIURGE_REPOSITORY`,
`DEMIURGE_PULL_REQUEST`, `DEMIURGE_TITLE`, and `DEMIURGE_DIFF`; interactive
settings management remains deferred.

The LLM adapter sends requests to the provider's OpenAI-compatible chat
completion endpoint. The Git-host settings do not affect the current review
execution because Git-host fetching is not wired into `ReviewService`.

## Domain workspace

The domain model is organized as independently reviewable workspace crates:

- `demiurge-domain-errors` defines domain failures.
- `demiurge-domain-value-objects` defines validated domain values.
- `demiurge-domain-entities` defines entities owned by aggregates.
- `demiurge-domain-aggregates` defines aggregate roots and lifecycle behavior.

Dependencies point inward from aggregates to entities, value objects, and errors.
The domain crates contain business behavior only; persistence, transport, CLI,
and agent integrations belong in outer layers. The current runtime has not yet
mapped the plain-text review response into these structured domain objects.

See the [domain crates architecture map](docs/domain-crates.md) for the domain
boundaries and the [detailed domain behavior](docs/demiurge-domain.md) for the
implemented lifecycle model.

## Planned capabilities

The product language still describes a broader review system. These items remain
planned until the runtime has the corresponding application and domain
boundaries:

- Multi-agent review orchestration.
- Structured findings and persisted review lifecycle state.
- Creating issues from review findings, or dismissing non-blocking findings.
- Suggestion management and finding follow-up across review turns.
- Providers beyond the current OpenAI-compatible LLM interface.
- Git hosts beyond Forgejo, including GitHub, Bitbucket, GitLab, and AWS
  CodeCommit.

## Testing

The workspace uses Cargo's default integration-test discovery. Each crate with
integration or end-to-end coverage has one `tests/integration.rs` entrypoint,
which loads modules from `tests/integration/mod.rs`. The individual test files
are nested below that directory so Cargo treats the entrypoint as one
integration-test target.

Run the complete workspace suite with:

```text
cargo test --workspace --all-targets
```

The canonical local task commands are:

| Command | Purpose |
| --- | --- |
| `just test-local` | Run workspace tests without coverage. |
| `just test` or `just coverage` | Run tests and print coverage. |
| `just lint` | Run Clippy with warnings denied. |
| `just semgrep` | Run architecture and dependency rules. |
| `just build` | Build every workspace package. |
| `just ci` | Run formatting, coverage, lint, build, and workflow checks. |

The root end-to-end test that contacts a live llama.cpp-compatible server is
opt-in and uses a separate default endpoint:

```text
DEMIURGE_LLAMA_CPP_E2E=1 \
DEMIURGE_LLAMA_CPP_ENDPOINT=http://192.168.0.2:8080 \
cargo test --workspace --all-targets
```

Set `DEMIURGE_LLAMA_CPP_ENDPOINT` explicitly when the server is elsewhere. Without
`DEMIURGE_LLAMA_CPP_E2E=1`, that test exits without contacting the server.

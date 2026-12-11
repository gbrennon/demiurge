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

Each mode builds the same application service. The presentation layer creates a
review request, `ReviewService` makes one LLM request through the
OpenAI-compatible adapter, and the selected mode emits the returned text. The
Forgejo Git-host adapter is implemented and constructed at startup, but it is
not connected to this review path yet.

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

Run the interactive terminal mode with the request values supplied through the
same environment variables used to initialize its screen:

```text
DEMIURGE_REPOSITORY=acme/demo \
DEMIURGE_PULL_REQUEST=7 \
DEMIURGE_TITLE="Improve review" \
DEMIURGE_DIFF="@@ -1 +1 @@" \
cargo run -- tui
```

Press Enter to submit the current request and Escape to leave the TUI.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `DEMIURGE_LLM_ENDPOINT` | `http://127.0.0.1:8080` | LLM server endpoint. |
| `DEMIURGE_LLM_MODEL` | `default` | Model name sent to the provider. |
| `DEMIURGE_GIT_HOST_ENDPOINT` | `https://codeberg.org` | Forgejo endpoint. |
| `DEMIURGE_GIT_HOST_TOKEN` | unset | Optional Git-host token. |
| `DEMIURGE_REPOSITORY` | empty | TUI repository value. |
| `DEMIURGE_PULL_REQUEST` | `0` | TUI pull-request number. |
| `DEMIURGE_TITLE` | empty | TUI title value. |
| `DEMIURGE_DIFF` | empty | TUI diff value. |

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
DEMIURGE_LLM_ENDPOINT=http://192.168.0.2:8080 \
cargo test --workspace --all-targets
```

Set `DEMIURGE_LLM_ENDPOINT` explicitly when the server is elsewhere. Without
`DEMIURGE_LLAMA_CPP_E2E=1`, that test exits without contacting the server.

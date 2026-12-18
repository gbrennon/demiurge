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
not current runtime behavior: the inbound application boundary currently
returns plain text, and does not persist structured findings into the domain
aggregate.

See the [workspace architecture map](docs/application-architecture.md) for the
crate responsibilities, runtime path, and implemented versus open boundaries.

## Current runtime path

Each mode uses the same application service. The presentation-composition crate
owns mode dispatch and builds the infrastructure container. Each presentation
adapter passes primitive command values to
`ports_inbound::execute_review(&dyn ReviewPort, String, u64, String, String)`;
the adapter constructs the inbound DTO, invokes the service, and returns the
response text. The container supplies `services::ReviewService` with the
configured LLM adapter.

The `ports-outbound` crate owns domain-facing `LlmPort` and `GitHostPort`
contracts. Their parameters and successful results use domain value objects,
entities, or provider-neutral exchange values from the domain crates. Concrete
outbound-port implementations live only in the infrastructure layer. The
Forgejo Git-host adapter is implemented and available from the container, but
it is not connected to this review path yet.

## Usage

Install Rust through [rustup](https://rustup.rs/) and run the command-line
presentation from the workspace root:

```text
cargo run -- review --help
```

The `review` mode accepts the repository, pull-request number, title, and diff.
The `daemon` mode accepts those same values as tab-separated input lines. The
compatibility `tui` mode reads equivalent initial values from its environment.

## Configuration

Normal execution reads `.config/demiurge/config.toml` unless `--config PATH`
selects another settings file. The file contains `[llm]` (`endpoint` and
`model`) and `[git_host]` (`endpoint`) sections. Encrypted Git-host credentials
require `DEMIURGE_ENCRYPTION_KEY` in the environment. Credential values and
keys are never committed to this repository.

`review --help` is handled before settings loading, so help does not require a
configuration file, encryption key, or running LLM server.

## Domain workspace

The domain model is organized as independently reviewable workspace crates:

- `crates/domain/errors` (`errors`) defines domain failures.
- `crates/domain/value-objects` (`value-objects`) defines validated domain
  values and provider-neutral LLM exchange values.
- `crates/domain/entities` (`entities`) defines entities owned by aggregates,
  including the Git-host pull-request result.
- `crates/domain/aggregates` (`aggregates`) defines aggregate roots and
  lifecycle behavior.

Dependencies point inward from aggregates to entities, value objects, and
errors. The domain crates contain business behavior only; persistence,
transport, CLI, and agent integrations belong in outer layers. The current
runtime has not yet mapped the plain-text review response into these structured
domain objects.

## Application workspace

The application boundary is split by responsibility:

- `crates/application/dtos` (`dtos`) contains `ReviewRequest` and
  `ReviewResponse`. No other production crate consumes this DTO crate.
- `crates/application/ports-inbound` (`ports-inbound`) owns `ReviewPort`,
  `ReviewApplicationError`, and the primitive-facing `execute_review` adapter.
  It is the sole production consumer of `dtos`.
- `crates/application/ports-outbound` (`ports-outbound`) owns the
  domain-facing `LlmPort` and `GitHostPort` contracts and their port errors. It
  does not depend on `dtos`.
- `crates/application/services` (`services`) contains `ReviewService`, the
  sole production implementation of `ReviewPort`.

Presentation adapters pass primitives to `execute_review`; they do not import
or construct DTOs. Infrastructure adapters implement outbound ports and remain
outside the application layer.

See the [domain crates architecture map](docs/domain-crates.md) for the
layer boundaries and the [detailed domain behavior](docs/demiurge-domain.md)
for the implemented lifecycle model.

## Planned capabilities

The product language still describes a broader review system. These items
remain planned until the runtime has the corresponding application and domain
boundaries:

- Multi-agent review orchestration.
- Structured findings and persisted review lifecycle state.
- Creating issues from review findings, or dismissing non-blocking findings.
- Suggestion management and finding follow-up across review turns.
- Providers beyond the current OpenAI-compatible LLM interface.
- Git hosts beyond Forgejo, including GitHub, Bitbucket, GitLab, and AWS
  CodeCommit.

## License

Demiurge is licensed under either of the following, at your option:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

## Testing

The workspace uses Cargo's default test discovery. Unit tests live beside
production code in the same source file. Integration tests live directly in
the `tests/` directory of application, infrastructure, and presentation
crates. End-to-end tests live directly in the root crate's `tests/` directory.
There are no `integration/` or `e2e/` subdirectories inside `tests/`.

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

Set `DEMIURGE_LLAMA_CPP_ENDPOINT` explicitly when the server is elsewhere.
Without `DEMIURGE_LLAMA_CPP_E2E=1`, that test exits without contacting the
server.

# Workspace architecture

This page maps the complete Demiurge workspace at a product and architecture
level. It complements the [domain crates map](domain-crates.md), which focuses
on the domain model and its lifecycle rules.

## Workspace map

The workspace contains four domain crates, four application crates, three
infrastructure crates, four presentation crates, and the root binary. Every
crate directory is named after its Cargo package.

### Domain

- [`errors`](domain-crates.md) at `crates/domain/errors` defines domain failure
  categories.
- [`value-objects`](domain-crates.md) at `crates/domain/value-objects` defines
  validated domain values and provider-neutral LLM exchange values.
- [`entities`](domain-crates.md) at `crates/domain/entities` defines entities
  owned by domain aggregates and Git-host pull-request results.
- [`aggregates`](domain-crates.md) at `crates/domain/aggregates` defines
  aggregate roots and lifecycle behavior.

### Application

- [`dtos`](crates/application.md) at `crates/application/dtos` owns
  `ReviewRequest` and `ReviewResponse`.
- [`ports-inbound`](crates/application.md) at `crates/application/ports-inbound`
  owns `ReviewPort`, `ReviewApplicationError`, and primitive-facing
  `execute_review`.
- [`ports-outbound`](crates/application.md) at
  `crates/application/ports-outbound` owns domain-facing `LlmPort`,
  `GitHostPort`, and `VcsPort` contracts and port errors.
- [`services`](crates/application.md) at `crates/application/services` owns
  `ReviewService`, the sole production implementation of `ReviewPort`.

The `ports-inbound` crate is the only production consumer of `dtos`.
Presentation adapters pass primitive values to `execute_review`; they do not
construct DTOs. The outbound ports use domain value objects/entities and are
implemented only by infrastructure adapters.

### Infrastructure

- [`container`](crates/container.md) at `crates/infrastructure/container`
  loads settings and composes infrastructure providers.
- [`llm`](crates/llm.md) at `crates/infrastructure/llm` provides the
  OpenAI-compatible LLM adapter.
- [`git-host`](crates/git-host.md) at `crates/infrastructure/git-host` provides
  the Forgejo pull-request adapter.
- `vcs` at `crates/infrastructure/vcs` provides the Git CLI adapter for local
  repository operations.

### Presentation

- [`composition`](crates/composition.md) at `crates/presentation/composition`
  owns runtime composition and mode dispatch.
- [`cli`](crates/cli.md) at `crates/presentation/cli` provides the command-line
  review entrypoint.
- [`daemon`](crates/daemon.md) at `crates/presentation/daemon` provides
  line-oriented standard-input/output mode.
- [`tui`](crates/tui.md) at `crates/presentation/tui` provides the interactive
  terminal presentation.

### Dependency direction

The intended dependency matrix is:

- Ordinary presentation members depend on `ports-inbound` traits and the
  primitive-facing `execute_review` adapter.
- `composition` may depend on `ports-inbound` and `container` to wire concrete
  implementations into the runtime.
- `services` implements the inbound `ReviewPort` contract and may depend on
  outbound-port traits plus domain crates.
- `infrastructure` adapters implement outbound-port traits and may depend on
  domain crates; they do not move contracts into presentation or services.
  `git-host` owns remote pull-request identification/submission, while `vcs`
  owns local Git commands after a repository is cloned.
- `dtos` is consumed only by `ports-inbound`.
- No implementation imports a concrete adapter from another layer; callers
  depend on ports, not adapter implementations.

The composition exception is specific to `crates/presentation/composition`; it
is not a wildcard permission for every presentation crate. The architecture
rules enforce this matrix at both Rust source-import and `Cargo.toml`
manifest-dependency boundaries.

The root binary delegates startup to `composition`, which owns mode dispatch
and receives infrastructure providers from `container`. `ForgejoGitHost`
remains available through the container but is not yet connected to review
execution.

### Root binary

- [`demiurge`](../README.md) delegates startup to the composition crate.

## Implemented runtime path

The root binary delegates to `composition`. That crate loads the settings file,
builds `container`, creates one `services::ReviewService`, and dispatches the
selected mode. Each presentation adapter passes primitive values to
`ports_inbound::execute_review`, which constructs `ReviewRequest`, calls
`ReviewPort`, and extracts the response text:

```text
root binary
    |
    v
presentation composition
    |
    +--> cli / daemon / tui
    |        |
    |        | primitive repository, number, title, diff
    |        v
    |  ports-inbound::execute_review
    |        |
    |        | ReviewRequest / ReviewResponse (DTO boundary)
    |        v
    |  services::ReviewService
    |        |
    |        | domain LlmRequest
    |        v
    |  ports-outbound::LlmPort
    |        |
    |        v
    |  infrastructure::llm::OpenAiCompatibleLlm
    |        |
    |        | domain LlmResponse
    |        v
    |  plain-text response to cli / daemon / tui
```

Normal execution reads `.config/demiurge/config.toml` unless `--config PATH`
selects another settings file. The container reads the LLM and Git-host
endpoints from that TOML and requires `DEMIURGE_ENCRYPTION_KEY` from the
external environment for encrypted credential storage. `review --help` is
handled before settings loading.

## Implemented versus open boundaries

- The CLI, daemon, TUI, composition crate, container, application service,
  inbound and outbound ports, and OpenAI-compatible LLM adapter participate in
  the current review path.
- `ForgejoGitHost` is implemented and can be provided by the container, but it
  is not currently connected to review execution. The current modes receive
  repository, title, and diff as input rather than fetching them from Forgejo.
- `GitVcs` is implemented and can be provided by the container, but it is not
  currently connected to review execution. It runs local commands through
  `git -C <repository> ...` without invoking a shell.
- Mapping a plain-text LLM completion into structured domain reviews and
  findings remains open. No persisted review lifecycle is created by the
  current application flow.
- TUI settings management, multi-agent orchestration, issue conversion,
  suggestion management, support for other LLM providers, and support for
  other Git hosts remain planned.

For domain-only dependency direction and aggregate boundaries, see the [domain
crates map](domain-crates.md) and its [application interaction](domain-crates/application-interaction.md) page.

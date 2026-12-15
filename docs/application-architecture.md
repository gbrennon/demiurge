# Workspace architecture

This page maps the complete Demiurge workspace at a product and architecture
level. It complements the [domain crates map](domain-crates.md), which focuses
on the domain model and its lifecycle rules.

## Workspace map

The workspace contains four domain crates, one application crate, three
infrastructure crates, four presentation crates, and the root binary.

### Domain

- [`demiurge-domain-errors`](demiurge-domain.md) defines domain failure
  categories.
- [`demiurge-domain-value-objects`](demiurge-domain.md) defines validated
  domain values and lifecycle values.
- [`demiurge-domain-entities`](demiurge-domain.md) defines entities owned by
  domain aggregates.
- [`demiurge-domain-aggregates`](demiurge-domain.md) defines aggregate roots
  and lifecycle behavior.

### Application

- [`demiurge-application`](crates/demiurge-application.md) coordinates the
  review use case and owns the application boundaries.

### Infrastructure

- [`demiurge-infrastructure-container`](crates/demiurge-infrastructure-container.md)
  loads settings and composes infrastructure providers.
- [`demiurge-infrastructure-llm`](crates/demiurge-infrastructure-llm.md)
  provides the OpenAI-compatible LLM adapter.
- [`demiurge-infrastructure-git-host`](crates/demiurge-infrastructure-git-host.md)
  provides the Forgejo pull-request adapter.

### Presentation

- [`demiurge-presentation-composition`](crates/demiurge-presentation-composition.md)
  owns runtime composition and mode dispatch.
- [`demiurge-presentation-cli`](crates/demiurge-presentation-cli.md) provides
  the command-line review entrypoint.
- [`demiurge-presentation-daemon`](crates/demiurge-presentation-daemon.md)
  provides line-oriented standard-input/output mode.
- [`demiurge-presentation-tui`](crates/demiurge-presentation-tui.md) provides
  the interactive terminal presentation.

### Dependency direction

The intended dependency matrix is:

- Ordinary presentation members depend on application inbound-port traits.
- `demiurge-presentation-composition` may depend on application inbound-port
  traits and `demiurge-infrastructure-container`.
- Implementations of application inbound ports may depend on application
  outbound-port traits.
- Infrastructure adapters implement those outbound-port traits.
- No implementation imports a concrete adapter; implementations depend on ports,
  not adapter implementations.

The composition exception is specific to
`demiurge-presentation-composition`; it is not a wildcard permission for every
presentation crate. The Semgrep architecture rules enforce this matrix at both
Rust source-import and `Cargo.toml` manifest-dependency boundaries.

This checkout contains `demiurge-presentation-composition` and
`demiurge-infrastructure-container`. The root binary delegates startup to the
composition crate, which owns mode dispatch and receives infrastructure
providers from the container. `ForgejoGitHost` remains available through the
container but is not yet connected to review execution.

### Root binary

- [`demiurge`](../README.md) delegates startup to the composition crate.

## Implemented runtime path

The root binary delegates to the presentation-composition crate. That crate
loads the settings file, builds the infrastructure container, creates one
`ReviewService`, and dispatches the selected mode:

```text
root binary
    |
    v
presentation composition
    |
    v
review CLI / daemon / compatibility TUI
    |
    v
ReviewService
    |
    | one LLM request
    v
LlmPort
    |
    v
OpenAiCompatibleLlm
    |
    | plain-text completion
    v
review CLI / daemon / compatibility TUI response
```

Normal execution reads `.config/demiurge/config.toml` unless `--config PATH`
selects another settings file. The container reads the LLM and Git-host
endpoints from that TOML and requires `DEMIURGE_ENCRYPTION_KEY` from the
external environment for encrypted credential storage. `review --help` is
handled before settings loading.

## Implemented versus open boundaries

- The CLI, daemon, compatibility TUI, composition crate, container,
  application service, and OpenAI-compatible LLM adapter participate in the
  current review path.
- `ForgejoGitHost` is implemented and can be provided by the container, but it
  is not currently connected to review execution. The current modes receive the
  repository, title, and diff as input rather than fetching them from Forgejo.
- Mapping a plain-text LLM completion into structured domain reviews and
  findings remains open. No persisted review lifecycle is created by the
  current application flow.
- TUI settings management, multi-agent orchestration, issue conversion,
  suggestion management, support for other LLM providers, and support for
  other Git hosts remain planned.

For the domain-only dependency direction and aggregate boundaries, see the
[domain crates map](domain-crates.md) and its
[application interaction](domain-crates/application-interaction.md) page.

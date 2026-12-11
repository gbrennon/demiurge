# Workspace architecture

This page maps the complete Demiurge workspace at a product and architecture
level. It complements the [domain crates map](domain-crates.md), which focuses
on the domain model and its lifecycle rules.

## Workspace map

The workspace contains four domain crates, one application crate, two
infrastructure adapters, three presentation crates, and the root binary.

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

- [`demiurge-infrastructure-llm`](crates/demiurge-infrastructure-llm.md)
  provides the OpenAI-compatible LLM adapter.
- [`demiurge-infrastructure-git-host`](crates/demiurge-infrastructure-git-host.md)
  provides the Forgejo pull-request adapter.

### Presentation

- [`demiurge-presentation-cli`](crates/demiurge-presentation-cli.md) provides
  the command-line review entrypoint.
- [`demiurge-presentation-daemon`](crates/demiurge-presentation-daemon.md)
  provides line-oriented standard-input/output mode.
- [`demiurge-presentation-tui`](crates/demiurge-presentation-tui.md) provides
  the interactive terminal presentation.

### Root binary

- [`demiurge`](../README.md) selects a mode, builds the runtime composition,
  and starts the process.

## Implemented runtime path

All three presentation modes submit the same kind of review request to the
application service:

```text
review CLI / daemon / TUI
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
 review CLI / daemon / TUI response
```

`ReviewService` validates the completion shape needed for a usable text result
and returns a plain-text response to the presentation layer. The root binary
constructs this service with `OpenAiCompatibleLlm`, using the configured
endpoint and model.

## Implemented versus open boundaries

- The CLI, daemon, TUI, application service, and OpenAI-compatible LLM adapter
  participate in the current review path.
- `ForgejoGitHost` is implemented and constructed by the composition root, but
  it is not currently connected to review execution. The current modes receive
  the repository, title, and diff as input rather than fetching them from
  Forgejo.
- Mapping a plain-text LLM completion into structured domain reviews and
  findings remains open. No persisted review lifecycle is created by the
  current application flow.
- Multi-agent orchestration, issue conversion, suggestion management, support
  for other LLM providers, and support for other Git hosts remain planned.

For the domain-only dependency direction and aggregate boundaries, see the
[domain crates map](domain-crates.md) and its
[application interaction](domain-crates/application-interaction.md) page.

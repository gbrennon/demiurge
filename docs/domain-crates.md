# Domain crates

This page is the navigable map of Demiurge's domain workspace and its
application boundary.

## Navigation

- [Workspace architecture](application-architecture.md)
- [Dependency direction](domain-crates/dependency-direction.md)
- [Aggregate ownership](domain-crates/aggregate-ownership.md)
- [Application interaction](domain-crates/application-interaction.md)
- [Architecture glossary](domain-crates/glossary.md)
- [Detailed domain behavior](demiurge-domain.md)
- [Project README](../README.md)

## Surface architecture

```text
                      OUTER LAYERS

  +------------------------------------------------------+
  | presentation/composition, cli, daemon, tui            |
  | primitive-facing adapters                            |
  +----------------------------+-------------------------+
                               |
                               | execute_review(primitives)
                               v
  +----------------------------+-------------------------+
  | application/ports-inbound                          |
  | ReviewPort + execute_review + inbound DTO boundary  |
  +----------------------------+-------------------------+
                               |
                               v
  +----------------------------+-------------------------+
  | application/services                               |
  | ReviewService                                      |
  +----------------------------+-------------------------+
                               |
                               | domain LlmRequest
                               v
  +----------------------------+-------------------------+
  | application/ports-outbound                         |
  | LlmPort + GitHostPort + VcsPort (domain-facing)  |
  +----------------------------+-------------------------+
                               |
                               | infrastructure implements ports
                               v
  +------------------------------------------------------+
  | infrastructure/container, llm, git-host, vcs         |
  +------------------------------------------------------+

                      DOMAIN CORE

  aggregates ---> entities ---> value-objects ---> errors
```

The `dtos` crate sits beside the application ports at
`crates/application/dtos`. It contains `ReviewRequest` and `ReviewResponse`
and is consumed only by `ports-inbound`; presentation adapters pass primitive
values to `execute_review` instead of constructing DTOs. Outbound contracts
use domain value objects/entities and are implemented only in infrastructure.

The CLI, daemon, TUI, and OpenAI-compatible LLM adapter are implemented parts
of the current runtime. The application-to-domain structured review mapping is
still open: the application currently returns plain text rather than creating
or updating a domain review aggregate.

The domain points inward toward simpler domain concepts. Infrastructure and
transport concerns stay outside the domain crates. The container provides the
implemented Git-host adapter without connecting it to review execution.

## Crate responsibilities

| Layer and path | Package | Responsibility | Owns I/O? |
| --- | --- | --- | --- |
| `crates/domain/errors` | `errors` | Domain failure categories | No |
| `crates/domain/value-objects` | `value-objects` | Validated domain and LLM exchange values | No |
| `crates/domain/entities` | `entities` | Entities and Git-host pull-request result | No |
| `crates/domain/aggregates` | `aggregates` | Aggregate roots and invariant-preserving transitions | No |
| `crates/application/dtos` | `dtos` | Inbound request/response DTOs | No |
| `crates/application/ports-inbound` | `ports-inbound` | Inbound port, errors, and `execute_review` | No |
| `crates/application/ports-outbound` | `ports-outbound` | Domain-facing outbound contracts and errors, including `VcsPort` | No |
| `crates/application/services` | `services` | `ReviewService`, the inbound-port implementation | No |
| `crates/infrastructure/container` | `container` | Infrastructure provider composition | Process |
| `crates/infrastructure/llm` | `llm` | OpenAI-compatible LLM adapter | Network |
| `crates/infrastructure/git-host` | `git-host` | Forgejo Git-host adapter for remote PR operations | Network |
| `crates/infrastructure/vcs` | `vcs` | Git CLI adapter for local repository operations | Process |
| `crates/presentation/composition` | `composition` | Runtime composition and mode dispatch | Process |
| `crates/presentation/cli` | `cli` | CLI parsing and review output | Terminal |
| `crates/presentation/daemon` | `daemon` | Line-oriented daemon presentation | Standard I/O |
| `crates/presentation/tui` | `tui` | Ratatui model and rendering | Terminal |
| root | `demiurge` | Thin binary entrypoint | Process |

## Current review boundary

The `services` application service converts the inbound `ReviewRequest` into a
domain `LlmRequest`, calls `ports-outbound::LlmPort`, validates the domain
`LlmResponse`, and returns an inbound `ReviewResponse`. The adapter
`ports_inbound::execute_review` extracts the response text for presentation.

The flow performs one request and returns plain text. It does not yet persist a
completed review into the `PullRequest` aggregate, and structured review
parsing is not implemented. These are shown as open boundaries in the
[application interaction diagram](domain-crates/application-interaction.md),
not as completed behavior.

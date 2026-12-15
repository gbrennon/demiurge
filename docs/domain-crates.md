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

  +---------------------------------------------+
  | demiurge-presentation-composition           |
  | demiurge-presentation-cli                   |
  | demiurge-presentation-daemon                |
  | demiurge-presentation-tui                   |
  | implemented inbound presentation adapters   |
  +----------------------+----------------------+
                         |
                         v
  +----------------------+       +----------------------+
  | demiurge-application |------>| OpenAiCompatibleLlm  |
  | use case + ports     |       | implemented LLM      |
  +----------+-----------+       | infrastructure       |
             |                   +----------------------+
             | structured mapping remains open
             v
  +----------------------------------+
  | demiurge-domain-aggregates       |
  | PullRequest and lifecycle rules  |
  +----------------------------------+

  The infrastructure container provides `ForgejoGitHost`, but it is not
  connected to the current review execution path.

                      DOMAIN CORE

  demiurge-domain-aggregates
              |
              v
  demiurge-domain-entities
              |
              v
  demiurge-domain-value-objects
              |
              v
  demiurge-domain-errors
```

The CLI, daemon, TUI, and OpenAI-compatible LLM adapter are implemented parts
of the current runtime. The application-to-domain structured review mapping is
still open: the application currently returns plain text rather than creating
or updating a domain review aggregate.

The domain points inward toward simpler domain concepts. Infrastructure and
transport concerns stay outside the domain crates. The container provides the
implemented Git-host adapter without connecting it to review execution.

## Crate responsibilities

| Crate | Responsibility | Owns I/O? |
| --- | --- | --- |
| `demiurge-domain-errors` | Domain failure categories | No |
| `demiurge-domain-value-objects` | Validated domain values and lifecycle values | No |
| `demiurge-domain-entities` | Entities owned by an aggregate | No |
| `demiurge-domain-aggregates` | Aggregate roots and invariant-preserving transitions | No |
| `demiurge-application` | Use cases, DTOs, and inbound/outbound ports | No |
| `demiurge-infrastructure-container` | Infrastructure provider composition | Process |
| `demiurge-infrastructure-llm` | OpenAI-compatible LLM adapter | Network |
| `demiurge-infrastructure-git-host` | Forgejo Git-host adapter | Network |
| `demiurge-presentation-composition` | Runtime composition and mode dispatch | Process |
| `demiurge-presentation-cli` | CLI parsing and review output | Terminal |
| `demiurge-presentation-daemon` | Line-oriented daemon presentation | Standard I/O |
| `demiurge-presentation-tui` | Ratatui model and rendering | Terminal |
| root `demiurge` | Thin binary entrypoint | Process |

## Current review boundary

The application LLM seam currently models primitive `LlmRequest` and
`LlmResponse` DTOs. It performs one request and returns a plain-text
`ReviewResponse`. It does not yet persist a completed review into the
`PullRequest` aggregate, and structured review parsing is not implemented.
These are shown as open boundaries in the
[application interaction diagram](domain-crates/application-interaction.md),
not as completed behavior.

# Domain crates

This page is the navigable map of Demiurge's domain workspace and its application boundary.

## Navigation

- [Dependency direction](domain-crates/dependency-direction.md)
- [Aggregate ownership](domain-crates/aggregate-ownership.md)
- [Application interaction](domain-crates/application-interaction.md)
- [Architecture glossary](domain-crates/glossary.md)
- [Detailed domain behavior](demiurge-domain.md)
- [Project README](../README.md)

## Surface architecture

```text
                      OUTER LAYERS

  inbound adapter (conceptual)
        |
        v
  +----------------------+       +----------------------+
  | demiurge-application |------>| LLM adapter          |
  | use cases + ports    |       | conceptual / open    |
  +----------------------+       +----------------------+

  The application-to-domain use-case dependency is currently open:

  +----------------------+       +----------------------------------+
  | demiurge-application |  . .> | demiurge-domain-aggregates       |
  +----------------------+       | PullRequest and lifecycle rules  |
                                  +----------------------------------+

                      DOMAIN CORE

  +-----------------------------------------------+
  | demiurge-domain-aggregates                   |
  |            |                                  |
  |            v                                  |
  | demiurge-domain-entities                     |
  |            |                                  |
  |            v                                  |
  | demiurge-domain-value-objects                |
  |            |                                  |
  |            v                                  |
  | demiurge-domain-errors                       |
  +-----------------------------------------------+
```

The domain points inward toward simpler domain concepts. Infrastructure and
transport concerns stay outside the domain crates.

## Crate responsibilities

| Crate | Responsibility | Owns I/O? |
| --- | --- | --- |
| `demiurge-domain-errors` | Domain failure categories | No |
| `demiurge-domain-value-objects` | Validated domain values and lifecycle values | No |
| `demiurge-domain-entities` | Entities owned by an aggregate | No |
| `demiurge-domain-aggregates` | Aggregate roots and invariant-preserving transitions | No |
| `demiurge-application` | Use cases, DTOs, and inbound/outbound ports | No |
| `demiurge-infrastructure-llm` | OpenAI-compatible LLM adapter | Network |
| `demiurge-infrastructure-git-host` | Forgejo Git-host adapter | Network |
| `demiurge-presentation-cli` | CLI parsing and review output | Terminal |
| `demiurge-presentation-daemon` | Line-oriented daemon presentation | Standard I/O |
| `demiurge-presentation-tui` | Ratatui model and rendering | Terminal |
| root `demiurge` | Composition root and binary entrypoint | Process/terminal |

## Current review boundary

The application LLM seam currently models primitive `LlmRequest` and
`LlmResponse` DTOs. It does not yet persist a completed review into the
`PullRequest` aggregate, and structured review parsing is not implemented.
These are shown as open boundaries in the
[application interaction diagram](domain-crates/application-interaction.md),
not as completed behavior.

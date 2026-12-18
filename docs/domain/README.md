# Domain layer

This page maps the four domain crates and links to their focused references. The [canonical architecture](../architecture.md) owns the workspace/runtime matrix; the [application interaction](../application/interaction.md) page owns the active use-case flow.

## Navigation

- [Canonical workspace architecture](../architecture.md)
- [Dependency direction](../architecture/dependency-direction.md)
- [Domain behavior](behavior.md)
- [Aggregate ownership](aggregate-ownership.md)
- [Domain glossary](glossary.md)

## Domain crate table

| Path | Package | Responsibility |
| --- | --- | --- |
| `crates/domain/errors` | `errors` | Domain error categories and error-kind values |
| `crates/domain/value-objects` | `value-objects` | Validated business values and provider/VCS exchange wrappers |
| `crates/domain/entities` | `entities` | `PullRequest`, `Review`, `ReviewFinding`, `Agent`, and `GitPullRequest` |
| `crates/domain/aggregates` | `aggregates` | Aggregate roots and lifecycle-preserving transitions |

The domain layer contains business concepts and behavior only. It does not own CLI, persistence, transport, Git-host, or agent-runtime integration. Its dependencies point inward toward simpler domain concepts, while the exact Cargo graph may include direct lower-level dependencies.

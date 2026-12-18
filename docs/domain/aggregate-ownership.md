# Aggregate ownership

See [domain behavior](behavior.md) for lifecycle rules and the [canonical architecture](../architecture.md) for layer/runtime status.

`PullRequest` is the current aggregate root. It owns the nested review entities:

```text
PullRequest (aggregate root)
└── Review (entity)
    └── ReviewFinding (entity)
```

Aggregate operations submit reviews, resolve or regress findings, and submit verdicts. Nested entities also expose immutable copy-returning transitions, so a failed transition leaves the original value unchanged.

## Agent status

`Agent` exists as an entity with `AgentId`, `AgentRole`, `AgentCapability`, and `AgentStatus` values, but it is currently unowned:

```text
PullRequest -> Review -> ReviewFinding

Agent (currently unowned)
├── AgentId
├── AgentRole
├── AgentCapability*
└── AgentStatus
```

Ownership and integration of `Agent` remain open architectural decisions.

# Aggregate ownership

[Back to Domain crates](../domain-crates.md) · [Detailed domain behavior](../demiurge-domain.md)

`PullRequest` is the current aggregate root. It owns the review lifecycle and
contains the nested review entities.

```text
PullRequest (aggregate root)
|
+-- Review (entity)
    |
    +-- ReviewFinding (entity)
```

Aggregate-level operations are available through `PullRequest`:

```text
submit_review
      |
      v
+-------------+       +----------+       +----------------+
| PullRequest |------>| Review   |------>| ReviewFinding  |
+------+------+       +----+-----+       +----------------+
       |                   |
       | resolve/regress   | submit verdict
       +-------------------+
```

Nested entities also expose copy-returning transition methods. The domain model
therefore provides immutable transitions at both the aggregate and nested
entity levels; visibility does not enforce that every state change must enter
through `PullRequest`.

Each transition returns a new value and preserves the original value when a
transition fails.

## Agent model status

The current worktree also contains an implemented `Agent` entity with role,
capability, and status values. It is not yet owned by `PullRequest` or another
aggregate:

```text
PullRequest  ---> Review ---> ReviewFinding

Agent (currently unowned)
  +-- AgentId
  +-- AgentRole
  +-- AgentCapability*
  +-- AgentStatus
```

That unowned `Agent` model is an open architectural decision, not part of the
implemented aggregate tree. It must either gain an owning aggregate and domain
invariants or remain outside the domain entity layer.

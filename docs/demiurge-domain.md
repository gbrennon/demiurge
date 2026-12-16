# `demiurge` Domain Architecture

This document describes the initial domain model implemented by the
`demiurge` workspace.

## Boundary

The domain layer contains business concepts and behavior only. It must not
depend on the CLI, databases, filesystems, Git hosting, agent runtimes,
operating-system APIs, or serialization frameworks.

The domain is split into focused workspace crates under `crates/domain`:

- `errors` contains the `DomainError` enum and its public unit-struct
  error-kind payloads.
- `value-objects` contains validated domain values and provider-neutral LLM
  exchange values.
- `entities` contains entities owned by aggregates and the Git-host
  `GitPullRequest` result entity.
- `aggregates` contains aggregate roots and lifecycle rules.

Each crate exposes its public types from `src/lib.rs`. Individual source files
own one domain type or one closely related value-object type.

## Dependency direction

```text
 crates/domain/aggregates  (package `aggregates`)
          |
          v
 crates/domain/entities    (package `entities`)
          |
          v
 crates/domain/value-objects (package `value-objects`)
          |
          v
 crates/domain/errors      (package `errors`)
```

Each domain failure is represented by one `DomainError` enum variant carrying
its dedicated public error-kind value. This keeps result types aggregated while
allowing callers to match a precise failure category.

## Aggregate model

`PullRequest` is the aggregate root. It owns the review lifecycle and contains
`Review` entities, which contain `ReviewFinding` entities.

```text
PullRequest (aggregate root)
└── Review (entity)
    └── ReviewFinding (entity)
```

The model uses value objects instead of raw strings and unvalidated primitives:

- `PullRequestId`, `ReviewId`, and `FindingId` identify domain objects.
- `ReviewerId` identifies the reviewer submitting a review.
- `BranchName` represents a validated branch name.
- `CommitSha` represents a validated commit identifier.
- `NonEmptyText` represents required human-readable text.
- `ReviewVerdict` represents review outcome.
- `FindingSeverity` and `FindingStatus` represent finding classification and
  lifecycle.
- `AgentId`, `AgentRole`, `AgentCapability`, and `AgentStatus` support the
  implemented `Agent` entity model.
- `LlmRequest` and `LlmResponse` represent provider-neutral completion
  exchange values at the domain-facing outbound boundary.

The agent value objects and `Agent` entity exist in the domain crates, but they
are not integrated into the current review runtime or owned by the
`PullRequest` aggregate. Their ownership and application integration remain
open.

## Lifecycle and behavior

`FindingStatus` starts in `Open` (the new/open state). An open finding may be
resolved. A resolved finding may regress with a required `NonEmptyText` reason,
and a regressed finding may be resolved again. Regression is rejected from an
open or already regressed finding.

`ReviewVerdict` starts as `Pending`. It may transition once to `Approved`,
`ChangesRequested`, or `Commented`; pending-to-pending and every replacement
of a terminal verdict are rejected.

- `PullRequest::submit_review` rejects duplicate review identifiers.
- `PullRequest::review` retrieves a review by identifier.
- `PullRequest::reviews` exposes an immutable view of submitted reviews.
- `PullRequest::resolve_finding`, `regress_finding`, and `submit_verdict`
  return a new aggregate with only the targeted nested review changed.
- `Review::add_finding` rejects duplicate finding identifiers.
- `Review::resolve_finding` and `Review::regress_finding` return immutable
  copies while preserving all other findings.
- `Review::submit_verdict` enforces the terminal verdict transition rule.
- Value-object constructors reject invalid identifiers and text values.

State-changing behavior consumes or borrows the current value and returns a new
value; failed transitions leave the original value unchanged. Constructors and
behaviors return domain errors instead of panicking on invalid input.
Persistence, transport, and external side effects remain outside these
crates.

## Testing

Domain tests are colocated with their source types. The full domain workspace
is verified with:

```text
cargo test --workspace
```

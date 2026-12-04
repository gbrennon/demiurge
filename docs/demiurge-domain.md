# `demiurge` Domain Architecture

This document describes the initial domain model implemented by the
`demiurge` workspace.

## Boundary

The domain layer contains business concepts and behavior only. It must not
depend on the CLI, databases, filesystems, Git hosting, agent runtimes,
operating-system APIs, or serialization frameworks.

The domain is split into focused workspace crates:

- `demiurge-domain-errors` contains domain error values.
- `demiurge-domain-value-objects` contains validated domain values.
- `demiurge-domain-entities` contains entities owned by aggregates.
- `demiurge-domain-aggregates` contains aggregate roots and lifecycle rules.

Each crate exposes its public types from `src/lib.rs`. Individual source files
own one domain type or one closely related value-object type.

## Dependency direction

```text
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

The aggregate and entity crates use the lower-level crates through explicit
Cargo dependencies. Lower-level crates do not depend on higher-level behavior.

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

## Behavior

- `PullRequest::submit_review` rejects duplicate review identifiers.
- `PullRequest::review` retrieves a review by identifier.
- `PullRequest::reviews` exposes an immutable view of submitted reviews.
- `Review::add_finding` rejects duplicate finding identifiers.
- `Review::resolve_finding` marks a finding resolved by identifier.
- `Review::submit_verdict` records a review verdict.
- Value-object constructors reject invalid identifiers and text values.

State-changing behavior consumes the current value and returns a new value.
Constructors and behaviors return domain errors instead of panicking on invalid
input. Persistence, transport, and external side effects remain outside these
crates.

## Testing

Domain tests are colocated with their source types. The full domain workspace is
verified with:

```text
cargo test --workspace
```

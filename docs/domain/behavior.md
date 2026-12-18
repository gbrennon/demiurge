# Domain behavior

The domain layer contains business concepts and transitions independent of transport, persistence, and infrastructure.

## Entities and aggregate

`PullRequest` is the current aggregate root. It owns `Review` entities, and each `Review` owns `ReviewFinding` entities:

```text
PullRequest (aggregate root)
└── Review (entity)
    └── ReviewFinding (entity)
```

`Agent` is an implemented entity with identifier, role, capability, and status values, but it is currently unowned by an aggregate. `GitPullRequest` is a domain entity boundary for Git-host results. Its current fields are provider-mapped strings and identifiers; this does not mean every field is represented by a validated business value object.

## Lifecycle transitions

- `FindingStatus` starts `Open`; an open finding may be resolved.
- A resolved finding may regress with a required non-empty reason; a regressed finding may be resolved again.
- Regression from an open or already regressed finding is rejected.
- `ReviewVerdict` starts `Pending` and may transition once to `Approved`, `ChangesRequested`, or `Commented`.
- Pending-to-pending and replacement of a terminal verdict are rejected.
- `PullRequest::submit_review` rejects duplicate review identifiers.
- Review lookup and immutable review views preserve aggregate state.
- `Review::add_finding` rejects duplicate finding identifiers.
- Aggregate and nested transition methods return new values; failed transitions leave the original value unchanged.

## Value boundaries

Validated business value objects include identifiers and lifecycle concepts such as `PullRequestId`, `ReviewId`, `FindingId`, `ReviewerId`, `BranchName`, `CommitSha`, `NonEmptyText`, `ReviewVerdict`, `FindingSeverity`, and `FindingStatus`. Their constructors enforce domain rules and return domain errors for invalid input.

`RepositoryPath` and `RevisionId` reject empty text for VCS commands. `LlmRequest`, `LlmResponse`, and `VcsCommandOutput` are provider/VCS exchange wrappers at outbound boundaries. Their constructors package transport data and do not perform the same business validation as lifecycle value objects.

## Domain test boundary

Unit tests are colocated with the domain types. They cover value-object validation, duplicate protection, and lifecycle transition rules without network, filesystem, Git, or LLM calls. The application runtime currently returns plain LLM text and does not materialize a persisted review aggregate from it.

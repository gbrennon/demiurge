# `demiurge-application`

[Back to the workspace architecture](../application-architecture.md)

[Domain crates](../domain-crates.md)

`demiurge-application` coordinates the current review use case. It owns the
application boundary between presentation inputs and infrastructure services,
without owning terminal or network I/O.

## Responsibilities

- Accept a review request from an inbound application boundary.
- Build the provider-neutral LLM request for that review.
- Call the outbound LLM boundary and validate that the completion is a usable
  stopped text response.
- Return a plain-text review response to the presentation adapter.
- Define the Git-host and LLM boundaries that infrastructure adapters can
  implement.

## Current flow

The implemented use case is one request followed by one LLM completion:

```text
presentation request
        |
        v
application review service
        |
        v
LLM boundary -> text response
```

The service does not fetch a pull request from a Git host, parse structured
findings, persist a review, or coordinate multiple review agents. Those are open
or planned boundaries, not hidden application behavior.

## Planned application capabilities

The broader application is intended to support:

- creating issues from findings or dismissing non-blocking findings sent in a
  review;
- providers beyond the current OpenAI-compatible LLM boundary; and
- Git hosts beyond Forgejo, including GitHub, Bitbucket, GitLab, and AWS
  CodeCommit.

These capabilities require explicit application ports and runtime connections;
they are not part of the current one-request flow.

The [workspace architecture map](../application-architecture.md) shows how this
crate connects to the presentation and infrastructure crates.

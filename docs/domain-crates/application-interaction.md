# Application interaction

[Back to Domain crates](../domain-crates.md)

[Workspace architecture](../application-architecture.md)

The implemented application seam performs one synchronous LLM call and returns
its plain-text response. Presentation adapters pass primitive values to the
inbound adapter; only `ports-inbound` constructs or consumes the request and
response DTOs:

```text
presentation/cli / daemon / tui
                |
                | repository: String, number: u64,
                | title: String, diff: String
                v
       +---------------------------+
       | ports-inbound              | primitive adapter
       | execute_review             |
       +-------------+-------------+
                     |
                     | ReviewRequest / ReviewResponse DTOs
                     v
       +---------------------------+
       | ReviewPort                 | inbound contract
       +-------------+-------------+
                     v
       +---------------------------+
       | services::ReviewService    | application coordination
       +-------------+-------------+
                     |
                     | domain LlmRequest
                     v
       +---------------------------+
       | ports-outbound::LlmPort    | domain-facing contract
       +-------------+-------------+
                     v
       +-------------------------------+
       | infrastructure::llm adapter   | implementation
       +-------------------------------+
                     |
                     | domain LlmResponse
                     v
       execute_review -> response text
```

The `dtos` crate is consumed only by `ports-inbound`. `services` receives the
inbound contract through `ReviewPort`, converts request data to domain
`LlmRequest`, and returns the inbound `ReviewResponse`. Outbound ports do not
mention DTOs, and concrete outbound implementations live only in
infrastructure.

## Current result handling

```text
LLM completion
   |
   +-- finish_reason == "stop" + content -> ReviewResponse plain text
   |
   +-- finish_reason != "stop" ---------> rejected as incomplete
   |
   +-- absent content ------------------> rejected as invalid
```

`LlmRequest` and `LlmResponse` are provider-neutral domain exchange values.
They are not domain entities and do not own review lifecycle state.

## Open connections

The current path does not connect either of these capabilities:

- structured review output is not mapped into `PullRequest`, `Review`, or
  `ReviewFinding` domain objects;
- Git-host fetching is not connected to review execution, so the current modes
  receive the repository, title, and diff directly.

The implemented `ForgejoGitHost` remains an available infrastructure adapter,
but `ReviewService` currently depends only on the LLM boundary.

## Intended future boundary

```text
LLM completion
      |
      v
application parser/validator
      |
      v
PullRequest aggregate operation
      |
      v
Review + ReviewFinding entities
```

The future path requires explicit parsing, validation, tool continuation, and an
aggregate/repository boundary before a review can be considered persisted.

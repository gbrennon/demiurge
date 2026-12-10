# Application interaction

[Back to Domain crates](../domain-crates.md)

[Workspace architecture](../application-architecture.md)

The implemented application seam performs one synchronous LLM call and returns
its plain-text response:

```text
 demiurge-presentation-cli / daemon / tui
                |
                | ReviewRequest
                v
       +-------------------+
       | ReviewPort        |  inbound application contract
       +---------+---------+
                 v
       +-------------------+
       | ReviewService     |  application coordination
       +---------+---------+
                 |
                 | one LlmRequest
                 v
       +-------------------+
       | LlmPort           |  outbound application contract
       +---------+---------+
                 |
                 v
       +-------------------------------+
       | OpenAiCompatibleLlm           |  implemented adapter
       +-------------------------------+
                 |
                 | one LlmResponse
                 v
       ReviewService -> ReviewResponse text
```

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

The LLM exchange types are application-boundary protocol values. They are not
domain entities and do not own review lifecycle state.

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

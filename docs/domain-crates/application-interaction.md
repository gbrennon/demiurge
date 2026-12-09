# Application interaction

[Back to Domain crates](../domain-crates.md) · [Detailed domain behavior](../demiurge-domain.md)

The current application seam follows this interaction path:

```text
Inbound adapter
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
          | LlmRequest
          v
+-------------------+
| LlmPort           |  outbound application contract
+---------+---------+
          |
          | conceptual adapter / open
          v
+-------------------+
| LLM provider      |
+---------+---------+
          |
          | LlmResponse
          v
+-------------------+
| ReviewService     |
+---------+---------+
          |
          | ReviewResponse text
          v
Inbound adapter
```

## Current open paths

```text
LlmResponse
   |
   +-- finish_reason == "stop" + content -> ReviewResponse
   |
   +-- finish_reason != "stop" ---------> rejected as incomplete
   |
   +-- absent content ------------------> rejected as invalid
   |
   +-- structured review result --------> NOT MAPPED TO PullRequest YET
```

The LLM exchange types are application-boundary protocol values. They are not
domain entities and do not own review lifecycle state.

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

The future path requires explicit parsing, validation, tool continuation, and
an aggregate/repository boundary before a review can be considered persisted.

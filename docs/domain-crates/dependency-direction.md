# Dependency direction

[Back to Domain crates](../domain-crates.md) · [Detailed domain behavior](../demiurge-domain.md)

The domain dependency direction moves from aggregate roots toward smaller,
more stable concepts.

```text
+----------------------------------+
| crates/domain/aggregates         |
| package `aggregates`             |
+----------------+-----------------+
                 |
                 v
+----------------------------------+
| crates/domain/entities           |
| package `entities`               |
+----------------+-----------------+
                 |
                 v
+----------------------------------+
| crates/domain/value-objects      |
| package `value-objects`          |
+----------------+-----------------+
                 |
                 v
+----------------------------------+
| crates/domain/errors             |
| package `errors`                 |
+----------------------------------+
```

The application boundary is outside this chain:

```text
+----------------------------------+       +------------------------------+
| presentation/cli, daemon, tui   |------>| application/ports-inbound     |
| primitive values only            |       | execute_review + ReviewPort  |
+----------------------------------+       +---------------+--------------+
                                                            |
                                                            v
                                             +------------------------------+
                                             | application/services         |
                                             | ReviewService                |
                                             +---------------+--------------+
                                                            |
                                                            | domain values
                                                            v
                                             +------------------------------+
                                             | application/ports-outbound   |
                                             | LlmPort + GitHostPort        |
                                             +---------------+--------------+
                                                            |
                                                            | implemented by
                                                            v
                                             +------------------------------+
                                             | infrastructure/container,   |
                                             | llm, and git-host            |
                                             +------------------------------+
```

`application/dtos` contains the inbound request and response DTOs and is
consumed only by `application/ports-inbound`. Presentation adapters never
import DTOs. Outbound-port parameters and successful results use domain crate
types; infrastructure owns the concrete implementations.

The application layer must not import infrastructure implementations. The
infrastructure layer implements outbound ports owned by the application
boundary and uses domain types for their contracts.

# Dependency direction

[Back to Domain crates](../domain-crates.md) · [Detailed domain behavior](../demiurge-domain.md)

The domain dependency direction moves from aggregate roots toward smaller,
more stable concepts.

```text
+----------------------------------+
| demiurge-domain-aggregates       |
| PullRequest                      |
+----------------+-----------------+
                 |
                 v
+----------------------------------+
| demiurge-domain-entities         |
| Review, ReviewFinding            |
+----------------+-----------------+
                 |
                 v
+----------------------------------+
| demiurge-domain-value-objects    |
| IDs, status, verdict, text       |
+----------------+-----------------+
                 |
                 v
+----------------------------------+
| demiurge-domain-errors           |
| DomainError + error kinds        |
+----------------------------------+
```

The application boundary is outside this chain:

```text
+--------------------------+       +----------------------------+
| inbound adapters         |------>| demiurge-application       |
| CLI / HTTP / Forge       |       | use cases + ports + DTOs   |
+--------------------------+       +-------------+--------------+
                                                |
                                                | depends on contracts,
                                                | not implementations
                                                v
                                  +----------------------------+
                                  | infrastructure adapters    |
                                  | LLM / Git / persistence     |
                                  +----------------------------+
```

The application layer must not import infrastructure implementations. The
infrastructure layer implements outbound ports owned by the application or
inner boundary.

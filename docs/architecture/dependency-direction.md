# Dependency direction

These diagrams express architectural rules. They are not an exact transitive Cargo graph.

## Layer rules

```text
presentation/cli, daemon, tui
              |
              v
presentation/composition -----> infrastructure/container
              |
              v
application/ports-inbound -----> application/services
              |                         |
              |                         v
              +-----------------> application/ports-outbound
                                           ^
                                           |
                         infrastructure/llm, git-host, vcs
```

- Domain crates are the innermost layer. They do not depend on application, infrastructure, or presentation crates.
- Application crates own DTOs, inbound ports, outbound ports, and use-case services. Application code may use domain types and port-owned errors, but not concrete infrastructure adapters.
- Infrastructure implements outbound ports. `llm`, `git-host`, and `vcs` are outer adapters; `container` constructs them and supplies settings/credentials.
- Ordinary presentation crates consume inbound-port APIs and presentation-facing values. They do not import concrete services, outbound ports, or infrastructure adapters.
- `presentation/composition` is the composition-root exception: it may consume `infrastructure/container` to wire the runtime. That exception does not make infrastructure available to ordinary presentation crates.

## Domain dependencies

```text
aggregates -> entities, value-objects, errors
entities   -> value-objects, errors
value-objects -> errors
```

The manifests may contain direct dependencies from aggregates or entities to lower-level domain crates. The arrows describe permitted direction, not a claim that every dependency passes through exactly one adjacent crate.

## Application and adapter boundary

`application/request-dtos` and `application/response-dtos` are consumed by
`application/ports-inbound`; presentation adapters pass primitive values to
`ports_inbound::execute_review` rather than constructing DTOs.
`application/ports-outbound` owns `LlmPort`, `GitHostPort`, and `VcsPort`;
concrete implementations remain in infrastructure. `ports-inbound` also uses
the port-owned `ReviewModelError` in its application error enum, so its direct
dependency on `ports-outbound` is intentional and limited to that shared
contract error.

The current runtime uses only `ReviewPort` and `LlmPort`. `GitHostPort` and `VcsPort` are constructible contracts/adapters but are not connected to review execution.

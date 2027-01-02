# Domain glossary

These terms describe the current architecture. **Open** marks a concept that is not yet connected to production review orchestration.

- **Inbound port** — application use-case contract invoked by a presentation adapter. `ReviewPort` is active; the discovery, planning, and execution ports are declared but not production-wired.
- **Outbound port** — application contract for an external capability, expressed with domain types. `LlmPort` is active; `GitHostPort` and `VcsPort` are constructible but disconnected from review execution.
- **DTO** — application-boundary data-transfer object. Request DTOs live in
  `application/request-dtos`, response DTOs live in `application/response-dtos`;
  the JSON-string pairs beyond `ReviewRequest`/`ReviewResponse` are
  contract/test scaffolding.
- **Adapter** — outer-layer implementation of a port, such as `OpenAiCompatibleLlm`, `ForgejoGitHost`, or `GitVcs`.
- **VCS capability** — local repository operations exposed by `VcsPort`: clone, show differences, and pull the latest commit.
- **Exchange value** — provider/VCS boundary wrapper such as `LlmRequest`, `LlmResponse`, or `VcsCommandOutput`. These package exchange data; they are not uniformly validated business values.
- **Entity** — domain object with identity and behavior, including `Review`, `ReviewFinding`, `Agent`, and the provider-mapped `GitPullRequest` boundary entity.
- **Aggregate** — consistency boundary with an aggregate root. `PullRequest` owns `Review` and `ReviewFinding`.
- **Reviewer** — identity associated with a submitted review, represented by `ReviewerId`.
- **Agent** — entity with identity, role, capabilities, and status. It is currently unowned and not orchestrated by the runtime.
- **Review agent** — **open product term** for a possible specialized reviewer; it is not established as existing README terminology and is not mapped to a production runtime concept.

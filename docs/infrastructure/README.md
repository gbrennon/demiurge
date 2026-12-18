# Infrastructure layer

Infrastructure is the outer adapter layer. It implements application-owned outbound ports and performs settings, credential, network, or process I/O. The [canonical architecture](../architecture.md) owns the full runtime/status matrix.

- [Container](container.md) — settings, encrypted credentials, and concrete provider construction.
- [LLM adapter](llm.md) — OpenAI-compatible `LlmPort` implementation.
- [Git-host adapter](git-host.md) — fetch-only Forgejo `GitHostPort` implementation.
- [VCS adapter](vcs.md) — `GitVcs` implementation of clone, diff, and fast-forward pull.

## Status

| Capability | Construction | Current review runtime |
| --- | --- | --- |
| LLM | `Container::provide_llm` constructs `OpenAiCompatibleLlm`. | Active through `ReviewService`. |
| Git host | `Container::provide_git_host` constructs `ForgejoGitHost`. | Not connected; review input is supplied directly. |
| VCS | `Container::provide_vcs` constructs `GitVcs`. | Not connected to review execution. |

The application layer depends on these capabilities only through outbound ports; the concrete adapters remain here.

# `vcs`

Path: `crates/infrastructure/vcs` · package: `vcs`

`GitVcs` implements `ports_outbound::VcsPort` through `GitCommandExecutor`. The executor invokes the Git binary directly with argument vectors; it does not invoke a shell.

## Operations

- `clone_repository(source, destination)` runs `git clone <source> <destination>`. Clone does **not** use `git -C` because the destination does not exist as the command's working repository yet.
- `show_differences(repository, base, head)` runs `git -C <repository> diff <base> <head>`.
- `pull_latest_commit(repository)` runs `git -C <repository> pull --ff-only`.

Successful commands return `VcsCommandOutput` containing the exit code, stdout, and stderr. An unavailable Git process maps to `VcsError::Unavailable`; a non-successful Git exit maps to `VcsError::Provider` with the operation, exit code, and trimmed stderr.

`GitVcs` is constructible through `Container::provide_vcs`, but no current review execution calls `VcsPort`. The active path receives the repository, title, and diff directly and uses only `LlmPort`.

See the [application outbound contracts](../application/README.md) and [canonical architecture](../architecture.md).

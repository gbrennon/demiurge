# `git-host`

Path: `crates/infrastructure/git-host` · package: `git-host`

`ForgejoGitHost` implements the fetch-only `ports_outbound::GitHostPort` contract. Its operation is `fetch_pull_request`, which accepts domain repository/owner values and a `PullRequestId`, resolves a credential through the injected provider, calls the configured Forgejo API, and maps the response to the domain `GitPullRequest` entity.

Credentials are read from the encrypted SQLite store through `DEMIURGE_ENCRYPTION_KEY`. The container can construct this adapter, but the current review flow receives repository, pull-request number, title, and diff directly from presentation adapters and does not call `fetch_pull_request`.

This adapter is therefore constructible but disconnected from review execution. Its contract does not include submission, comments, publishing, or other write operations.

See the [canonical architecture](../architecture.md) for active versus constructed capabilities.

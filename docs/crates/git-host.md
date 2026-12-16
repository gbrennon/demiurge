# `git-host`

Path: `crates/infrastructure/git-host` · package: `git-host`

[Back to the workspace architecture](../application-architecture.md)

[Application crates](application.md)

`git-host` provides the Forgejo pull-request adapter. It is responsible for the
network-facing Git-host capability exposed by the domain-facing
`ports-outbound::GitHostPort` contract.

## Current status

The adapter is implemented, and `container` can provide it on demand with an
injected credential provider. Credentials are stored in encrypted SQLite
storage in the XDG configuration directory; the encryption key is supplied
externally through `DEMIURGE_ENCRYPTION_KEY`. The provider resolves the
credential at request time. The current review flow does not call it: the CLI,
daemon, and TUI receive the repository, title, and diff as input, and
`services::ReviewService` calls only the LLM boundary.

`GitHostPort` accepts domain values (`NonEmptyText` and `PullRequestId`) and
returns the domain `GitPullRequest` entity in a port-owned `Result`. Git-host
fetching is therefore an infrastructure implementation of a domain-facing
application contract, not an application DTO boundary.

Git-host fetching is an intended application connection, not a current source
of review input. Connecting fetched pull-request data to the review use case
remains open.

Support for other Git hosts is planned, including GitHub, Bitbucket, GitLab,
and AWS CodeCommit. Each provider would need an infrastructure adapter behind
the outbound Git-host boundary.

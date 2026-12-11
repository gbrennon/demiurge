# `demiurge-infrastructure-git-host`

[Back to the workspace architecture](../application-architecture.md)

[Application crate](demiurge-application.md)

`demiurge-infrastructure-git-host` provides a Forgejo pull-request adapter. It
is responsible for the network-facing Git-host capability that the application
boundary can use when review execution needs pull-request metadata.

## Current status

The adapter is implemented, and the container can provide it on demand with
an injected credential provider. Credentials are stored in encrypted SQLite
storage in the XDG configuration directory; the encryption key is supplied
externally through `DEMIURGE_ENCRYPTION_KEY`. The provider resolves the
credential at request time. The current review flow does
not call it: the CLI, daemon, and TUI receive the repository, title, and diff
as input, and `ReviewService` calls only the LLM boundary.

Git-host fetching is therefore an intended application connection, not a
current source of review input. Connecting fetched pull-request data to the
review use case remains open.

Support for other Git hosts is planned, including GitHub, Bitbucket, GitLab,
and AWS CodeCommit. Each provider would need an adapter behind an application
Git-host boundary.

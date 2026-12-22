use ports_outbound::PullRequestError;

pub trait GitHostCredentialProvider: Send + Sync {
    fn token_for(&self, repository: &str) -> Result<Option<String>, PullRequestError>;
}

mod forgejo_git_host;

pub use forgejo_git_host::ForgejoGitHost;

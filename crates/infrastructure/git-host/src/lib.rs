use ports_outbound::GitHostError;

pub trait GitHostCredentialProvider {
    fn token_for(&self, repository: &str) -> Result<Option<String>, GitHostError>;
}

mod forgejo_git_host;

pub use forgejo_git_host::ForgejoGitHost;

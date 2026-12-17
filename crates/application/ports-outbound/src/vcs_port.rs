use value_objects::{NonEmptyText, RepositoryPath, RevisionId, VcsCommandOutput};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VcsError {
    Unavailable(String),
    Provider(String),
}

pub trait VcsPort {
    fn clone_repository(
        &self,
        source: &NonEmptyText,
        destination: &RepositoryPath,
    ) -> Result<VcsCommandOutput, VcsError>;

    fn show_differences(
        &self,
        repository: &RepositoryPath,
        base: &RevisionId,
        head: &RevisionId,
    ) -> Result<VcsCommandOutput, VcsError>;

    fn pull_latest_commit(&self, repository: &RepositoryPath)
    -> Result<VcsCommandOutput, VcsError>;
}

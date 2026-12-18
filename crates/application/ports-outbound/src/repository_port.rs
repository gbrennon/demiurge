use value_objects::{NonEmptyText, RepositoryOperationResult, RepositoryPath, RevisionId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepositoryError {
    Unavailable(String),
    Provider(String),
}

pub trait RepositoryPort {
    fn clone_repository(
        &self,
        source: &NonEmptyText,
        destination: &RepositoryPath,
    ) -> Result<RepositoryOperationResult, RepositoryError>;

    fn show_differences(
        &self,
        repository: &RepositoryPath,
        base: &RevisionId,
        head: &RevisionId,
    ) -> Result<RepositoryOperationResult, RepositoryError>;

    fn pull_latest_commit(
        &self,
        repository: &RepositoryPath,
    ) -> Result<RepositoryOperationResult, RepositoryError>;
}

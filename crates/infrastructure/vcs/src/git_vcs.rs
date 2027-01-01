use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Output;

use ports_outbound::{ReleaseReviewWorktreePort, RepositoryError, RepositoryPort, VcsError};
use value_objects::{
    NonEmptyText, PullRequestTarget, ReleaseReviewWorktreeResponse, RepositoryOperationResult,
    RepositoryPath, RevisionId,
};

use crate::GitCommandExecutor;

pub struct GitVcs {
    executor: GitCommandExecutor,
    repository_root: Option<RepositoryPath>,
}

impl GitVcs {
    pub fn new(executor: GitCommandExecutor) -> Self {
        Self {
            executor,
            repository_root: None,
        }
    }

    pub fn with_repository_root(
        executor: GitCommandExecutor,
        repository_root: RepositoryPath,
    ) -> Self {
        Self {
            executor,
            repository_root: Some(repository_root),
        }
    }

    fn output_result(
        output: Output,
        description: String,
    ) -> Result<RepositoryOperationResult, RepositoryError> {
        let result = RepositoryOperationResult::new(
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        );

        match output.status.success() {
            true => Ok(result),
            false => Err(RepositoryError::Provider(format!(
                "{description} failed with exit code {:?}: {}",
                result.exit_code(),
                result.stderr().trim()
            ))),
        }
    }

    fn execute(
        &self,
        args: impl IntoIterator<Item = OsString>,
        description: String,
    ) -> Result<RepositoryOperationResult, RepositoryError> {
        self.executor
            .execute(args)
            .and_then(|output| Self::output_result(output, description))
    }
}

impl RepositoryPort for GitVcs {
    fn clone_repository(
        &self,
        source: &NonEmptyText,
        destination: &RepositoryPath,
    ) -> Result<RepositoryOperationResult, RepositoryError> {
        self.execute(
            [
                OsString::from("clone"),
                OsString::from(source.as_str()),
                OsString::from(destination.as_str()),
            ],
            format!("git clone {} {}", source.as_str(), destination.as_str()),
        )
    }

    fn show_differences(
        &self,
        repository: &RepositoryPath,
        base: &RevisionId,
        head: &RevisionId,
    ) -> Result<RepositoryOperationResult, RepositoryError> {
        self.execute(
            [
                OsString::from("-C"),
                OsString::from(repository.as_str()),
                OsString::from("diff"),
                OsString::from(base.as_str()),
                OsString::from(head.as_str()),
            ],
            format!(
                "git -C {} diff {} {}",
                repository.as_str(),
                base.as_str(),
                head.as_str()
            ),
        )
    }

    fn pull_latest_commit(
        &self,
        repository: &RepositoryPath,
    ) -> Result<RepositoryOperationResult, RepositoryError> {
        self.execute(
            [
                OsString::from("-C"),
                OsString::from(repository.as_str()),
                OsString::from("pull"),
                OsString::from("--ff-only"),
            ],
            format!("git -C {} pull --ff-only", repository.as_str()),
        )
    }
}

impl ReleaseReviewWorktreePort for GitVcs {
    fn close_review_worktree(
        &self,
        target: &PullRequestTarget,
    ) -> Result<ReleaseReviewWorktreeResponse, VcsError> {
        let (repository_root, worktree_path) = self.worktree_path(target)?;
        if !worktree_path.exists() {
            return Ok(ReleaseReviewWorktreeResponse::new());
        }

        let output = self
            .executor
            .execute([
                OsString::from("-C"),
                OsString::from(repository_root.as_str()),
                OsString::from("worktree"),
                OsString::from("remove"),
                OsString::from("--force"),
                worktree_path.as_os_str().to_os_string(),
            ])
            .map_err(|error| VcsError::Unavailable(format!("{error:?}")))?;

        if output.status.success() {
            Ok(ReleaseReviewWorktreeResponse::new())
        } else {
            Err(VcsError::Provider(format!(
                "git worktree remove failed with exit code {:?}: {}",
                output.status.code(),
                String::from_utf8_lossy(&output.stderr).trim()
            )))
        }
    }
}

impl GitVcs {
    fn worktree_path(
        &self,
        target: &PullRequestTarget,
    ) -> Result<(RepositoryPath, PathBuf), VcsError> {
        let repository_root = self
            .repository_root
            .as_ref()
            .ok_or_else(|| VcsError::Unavailable("repository root is not configured".to_owned()))?;

        let repository = sanitize_path_component(target.repository().as_str());
        let pull_request = sanitize_path_component(target.pull_request_id().as_str());
        let worktree_path = Path::new(repository_root.as_str())
            .join(".worktrees")
            .join(format!("review-{repository}-{pull_request}"));

        Ok((repository_root.clone(), worktree_path))
    }
}

fn sanitize_path_component(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.') {
                character
            } else {
                '_'
            }
        })
        .collect()
}

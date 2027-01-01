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

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::process::Command;

    use ports_outbound::{ReleaseReviewWorktreePort, VcsError};
    use tempfile::TempDir;
    use value_objects::{
        BranchName, CommitSha, PullRequestId, PullRequestTarget, Repository, RepositoryPath,
    };

    use super::{GitCommandExecutor, GitVcs};

    fn target() -> PullRequestTarget {
        PullRequestTarget::new(
            Repository::new("acme/demo").expect("repository should be valid"),
            PullRequestId::new("42").expect("PR id should be valid"),
            BranchName::new("main").expect("base branch should be valid"),
            BranchName::new("feature/review").expect("head branch should be valid"),
            [
                CommitSha::new("abc123").expect("base SHA should be valid"),
                CommitSha::new("def456").expect("head SHA should be valid"),
            ],
        )
    }

    fn git(repository: &Path, args: &[&str]) {
        let output = Command::new("git")
            .args(args)
            .current_dir(repository)
            .output()
            .expect("git should execute");

        assert!(
            output.status.success(),
            "git command failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn repository() -> TempDir {
        let repository = tempfile::tempdir().expect("temporary repository should be created");
        git(repository.path(), &["init", "--quiet"]);
        git(
            repository.path(),
            &["config", "user.email", "test@example.com"],
        );
        git(repository.path(), &["config", "user.name", "Test User"]);
        fs::write(repository.path().join("README.md"), "review").expect("file should be written");
        git(repository.path(), &["add", "README.md"]);
        git(repository.path(), &["commit", "--quiet", "-m", "initial"]);
        repository
    }

    #[test]
    fn removes_an_existing_review_worktree() {
        let repository = repository();
        let worktree = repository
            .path()
            .join(".worktrees")
            .join("review-acme_demo-42");
        fs::create_dir_all(worktree.parent().expect("worktree parent should exist"))
            .expect("worktree directory should be created");
        git(
            repository.path(),
            &[
                "worktree",
                "add",
                "--detach",
                worktree.to_str().expect("worktree path should be UTF-8"),
                "HEAD",
            ],
        );

        let vcs = GitVcs::with_repository_root(
            GitCommandExecutor::new(),
            RepositoryPath::new(repository.path().to_string_lossy()).expect("path should be valid"),
        );

        vcs.close_review_worktree(&target())
            .expect("existing worktree should be released");

        assert!(!worktree.exists());
    }

    #[test]
    fn releasing_a_missing_worktree_is_idempotent() {
        let repository = repository();
        let vcs = GitVcs::with_repository_root(
            GitCommandExecutor::new(),
            RepositoryPath::new(repository.path().to_string_lossy()).expect("path should be valid"),
        );

        vcs.close_review_worktree(&target())
            .expect("missing worktree should be treated as already released");
    }

    #[test]
    fn reports_release_failure_when_repository_is_not_a_git_checkout() {
        let repository = tempfile::tempdir().expect("temporary directory should be created");
        let worktree = repository
            .path()
            .join(".worktrees")
            .join("review-acme_demo-42");
        fs::create_dir_all(&worktree).expect("worktree directory should be created");

        let vcs = GitVcs::with_repository_root(
            GitCommandExecutor::new(),
            RepositoryPath::new(repository.path().to_string_lossy()).expect("path should be valid"),
        );

        let error = vcs
            .close_review_worktree(&target())
            .expect_err("non-repository release should fail");

        assert!(matches!(error, VcsError::Provider(_)));
    }
}

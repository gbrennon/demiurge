use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Output;

use ports_outbound::{ReleaseReviewWorktreePort, RepositoryError, RepositoryPort, VcsError};
use value_objects::{
    NonEmptyText, ReleaseReviewWorktreeResponse, RepositoryOperationResult, RepositoryPath,
    RevisionId, WorktreeId,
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

    fn run_git_command(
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
        self.run_git_command(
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
        self.run_git_command(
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
        self.run_git_command(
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
    fn execute(&self, worktree_id: &WorktreeId) -> Result<ReleaseReviewWorktreeResponse, VcsError> {
        let (repository_root, worktree_path) = self.worktree_path(worktree_id)?;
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
        worktree_id: &WorktreeId,
    ) -> Result<(RepositoryPath, PathBuf), VcsError> {
        let repository_root = self
            .repository_root
            .as_ref()
            .ok_or_else(|| VcsError::Unavailable("repository root is not configured".to_owned()))?;

        let worktree_id = worktree_id.as_str();
        if worktree_id.is_empty()
            || worktree_id == "."
            || worktree_id == ".."
            || worktree_id.contains('/')
            || worktree_id.contains('\\')
        {
            return Err(VcsError::Provider(
                "worktree id must be a single safe path component".to_owned(),
            ));
        }

        let worktree_path = Path::new(repository_root.as_str())
            .join(".worktrees")
            .join(worktree_id);

        Ok((repository_root.clone(), worktree_path))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::process::Command;

    use ports_outbound::{ReleaseReviewWorktreePort, VcsError};
    use tempfile::TempDir;
    use value_objects::{RepositoryPath, WorktreeId};

    use super::{GitCommandExecutor, GitVcs};

    fn worktree_id() -> WorktreeId {
        WorktreeId::new("review-acme-demo-42").expect("worktree id should be valid")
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
            .join("review-acme-demo-42");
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

        ReleaseReviewWorktreePort::execute(&vcs, &worktree_id())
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

        ReleaseReviewWorktreePort::execute(&vcs, &worktree_id())
            .expect("missing worktree should be treated as already released");
    }

    #[test]
    fn reports_release_failure_when_repository_is_not_a_git_checkout() {
        let repository = tempfile::tempdir().expect("temporary directory should be created");
        let worktree = repository
            .path()
            .join(".worktrees")
            .join("review-acme-demo-42");
        fs::create_dir_all(&worktree).expect("worktree directory should be created");

        let vcs = GitVcs::with_repository_root(
            GitCommandExecutor::new(),
            RepositoryPath::new(repository.path().to_string_lossy()).expect("path should be valid"),
        );

        let error = ReleaseReviewWorktreePort::execute(&vcs, &worktree_id())
            .expect_err("non-repository release should fail");

        assert!(matches!(error, VcsError::Provider(_)));
    }

    #[test]
    fn rejects_unsafe_worktree_ids() {
        let repository = repository();
        let vcs = GitVcs::with_repository_root(
            GitCommandExecutor::new(),
            RepositoryPath::new(repository.path().to_string_lossy()).expect("path should be valid"),
        );
        let unsafe_id = WorktreeId::new("../escape").expect("identifier should be non-empty");

        let error = ReleaseReviewWorktreePort::execute(&vcs, &unsafe_id)
            .expect_err("unsafe worktree ids should fail");

        assert!(matches!(error, VcsError::Provider(_)));
    }
}

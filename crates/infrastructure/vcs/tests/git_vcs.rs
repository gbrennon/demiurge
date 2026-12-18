use std::path::{Path, PathBuf};
use std::process::Command;

use ports_outbound::RepositoryPort;
use tempfile::TempDir;
use value_objects::{NonEmptyText, RepositoryPath, RevisionId};
use vcs::{GitCommandExecutor, GitVcs};

fn run_git(repository: &Path, args: &[&str]) {
    let output = Command::new("git")
        .arg("-C")
        .arg(repository)
        .args(args)
        .output()
        .expect("git should start");
    assert!(
        output.status.success(),
        "git command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn git_revision(repository: &Path, reference: &str) -> RevisionId {
    let output = Command::new("git")
        .arg("-C")
        .arg(repository)
        .args(["rev-parse", reference])
        .output()
        .expect("git should start");
    assert!(output.status.success(), "git rev-parse should succeed");
    RevisionId::new(String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .expect("revision should be valid")
}

fn source_repository() -> (TempDir, PathBuf, RepositoryPath) {
    let directory = tempfile::tempdir().expect("temporary directory should be created");
    let repository = directory.path().join("source");
    std::fs::create_dir(&repository).expect("source directory should be created");
    run_git(&repository, &["init"]);
    run_git(&repository, &["config", "user.email", "test@example.com"]);
    run_git(&repository, &["config", "user.name", "Test User"]);
    std::fs::write(repository.join("README.md"), "review me\n")
        .expect("fixture file should be written");
    run_git(&repository, &["add", "README.md"]);
    run_git(&repository, &["commit", "-m", "initial"]);
    let repository_path = RepositoryPath::new(repository.to_string_lossy().into_owned())
        .expect("repository path should be valid");
    (directory, repository, repository_path)
}

fn text(value: &str) -> NonEmptyText {
    NonEmptyText::new(value).expect("fixture text should be valid")
}

#[test]
fn clones_a_repository_into_the_destination() {
    let (_source_directory, source, _source_path) = source_repository();
    let destination_directory = tempfile::tempdir().expect("temporary directory should exist");
    let destination = destination_directory.path().join("clone");
    let destination_path = RepositoryPath::new(destination.to_string_lossy().into_owned())
        .expect("destination path should be valid");

    let output = GitVcs::new(GitCommandExecutor::new())
        .clone_repository(&text(&source.to_string_lossy()), &destination_path)
        .expect("clone should succeed");

    assert_eq!(output.exit_code(), Some(0));
    assert_eq!(
        std::fs::read_to_string(destination.join("README.md")).unwrap(),
        "review me\n"
    );
}

#[test]
fn shows_differences_between_revisions() {
    let (_directory, repository, repository_path) = source_repository();
    let base = git_revision(&repository, "HEAD");
    std::fs::write(repository.join("README.md"), "review me\nupdated\n")
        .expect("fixture file should be updated");
    run_git(&repository, &["add", "README.md"]);
    run_git(&repository, &["commit", "-m", "update"]);
    let head = git_revision(&repository, "HEAD");

    let output = GitVcs::new(GitCommandExecutor::new())
        .show_differences(&repository_path, &base, &head)
        .expect("diff should succeed");

    assert_eq!(output.exit_code(), Some(0));
    assert!(output.stdout().contains("+updated"));
}

#[test]
fn pulls_the_latest_commit_with_fast_forward_only() {
    let (_source_directory, source, _source_path) = source_repository();
    let destination_directory = tempfile::tempdir().expect("temporary directory should exist");
    let destination = destination_directory.path().join("clone");
    let destination_path = RepositoryPath::new(destination.to_string_lossy().into_owned())
        .expect("destination path should be valid");
    GitVcs::new(GitCommandExecutor::new())
        .clone_repository(&text(&source.to_string_lossy()), &destination_path)
        .expect("clone should succeed");

    std::fs::write(source.join("README.md"), "review me\nlatest\n")
        .expect("fixture file should be updated");
    run_git(&source, &["add", "README.md"]);
    run_git(&source, &["commit", "-m", "latest"]);

    let output = GitVcs::new(GitCommandExecutor::new())
        .pull_latest_commit(&destination_path)
        .expect("pull should succeed");

    assert_eq!(output.exit_code(), Some(0));
    assert_eq!(
        std::fs::read_to_string(destination.join("README.md")).unwrap(),
        "review me\nlatest\n"
    );
}

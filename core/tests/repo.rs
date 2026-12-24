//! Tests that build small temporary git repos and read them back.

use first_merge_core::error::Error;
use first_merge_core::model::HeadState;
use first_merge_core::repo::Repo;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

/// Runs a git command in `folder` and panics if it fails.
fn git(folder: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(folder)
        .output()
        .expect("git should be installed");

    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Creates an empty repo on the branch `main`. The folder is deleted when `TempDir` is dropped.
fn empty_repo() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    git(folder.path(), &["init", "-b", "main"]);
    folder
}

/// Creates a repo on the branch `main` with one commit.
fn repo_with_commit() -> TempDir {
    let folder = empty_repo();
    git(folder.path(), &["commit", "--allow-empty", "-m", "First"]);
    folder
}

#[test]
fn new_repo_is_unborn_and_empty() {
    let folder = empty_repo();
    let summary = Repo::open(folder.path()).unwrap().summary().unwrap();

    let name = String::from("main");
    assert_eq!(summary.head_state, HeadState::Unborn { name });
    assert!(summary.branches.is_empty());
    assert!(summary.remotes.is_empty());
}

#[test]
fn lists_branches_sorted_by_name() {
    let folder = repo_with_commit();
    git(folder.path(), &["branch", "zebra"]);
    git(folder.path(), &["branch", "feature/login"]);
    let summary = Repo::open(folder.path()).unwrap().summary().unwrap();

    let name = String::from("main");
    assert_eq!(summary.head_state, HeadState::Branch { name });
    assert_eq!(summary.branches.len(), 3);
    assert_eq!(summary.branches[0].name, "feature/login");
    assert_eq!(summary.branches[1].name, "main");
    assert_eq!(summary.branches[2].name, "zebra");
}

#[test]
fn detached_head_reports_the_commit() {
    let folder = repo_with_commit();
    git(folder.path(), &["checkout", "--detach"]);
    let head = Repo::open(folder.path()).unwrap().head_state().unwrap();

    match head {
        HeadState::Detached { commit } => assert_eq!(commit.len(), 40),
        other => panic!("expected a detached HEAD, got {other:?}"),
    }
}

#[test]
fn lists_remotes_with_their_url() {
    let folder = empty_repo();
    let url = "https://example.com/project.git";
    git(folder.path(), &["remote", "add", "origin", url]);
    let remotes = Repo::open(folder.path()).unwrap().remotes().unwrap();

    assert_eq!(remotes.len(), 1);
    assert_eq!(remotes[0].name, "origin");
    assert_eq!(remotes[0].url.as_deref(), Some(url));
}

#[test]
fn never_exposes_a_password_in_a_remote_url() {
    let folder = empty_repo();
    let url = "https://user:secret@example.com/project.git";
    git(folder.path(), &["remote", "add", "origin", url]);
    let remotes = Repo::open(folder.path()).unwrap().remotes().unwrap();

    let shown = remotes[0].url.as_deref().unwrap();
    assert!(!shown.contains("secret"), "password leaked: {shown}");
}

#[test]
fn opens_from_a_subfolder() {
    let folder = empty_repo();
    let subfolder = folder.path().join("src").join("deep");
    std::fs::create_dir_all(&subfolder).unwrap();
    let repo = Repo::open(&subfolder).unwrap();

    assert_eq!(
        repo.path().canonicalize().unwrap(),
        folder.path().canonicalize().unwrap()
    );
}

#[test]
fn folder_without_a_repo_is_an_open_error() {
    let folder = tempfile::tempdir().unwrap();

    assert!(matches!(Repo::open(folder.path()), Err(Error::Open(_))));
}

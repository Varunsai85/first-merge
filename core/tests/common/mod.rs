//! Helpers shared by the test files.

use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

/// Runs a git command in `folder` and panics if it fails.
pub fn git(folder: &Path, args: &[&str]) {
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
pub fn empty_repo() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    git(folder.path(), &["init", "-b", "main"]);
    folder
}

/// Creates a repo on the branch `main` with one commit.
pub fn repo_with_commit() -> TempDir {
    let folder = empty_repo();
    git(folder.path(), &["commit", "--allow-empty", "-m", "First"]);
    folder
}

/// Writes `text` to a file in the repo, creating its folders if needed.
#[allow(dead_code)] // Not every test file needs it.
pub fn write(repo: &Path, file: &str, text: &str) {
    let path = repo.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

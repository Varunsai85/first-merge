//! Tests for reading a file from the latest commit.

mod common;

use common::{change, empty_repo, git, write};
use first_merge_core::repo::Repo;
use std::path::Path;

/// Reads `file` from the repo in `folder`.
fn read(folder: &Path, file: &str) -> Option<String> {
    Repo::open(folder).unwrap().read_file(file).unwrap()
}

#[test]
fn reads_the_committed_text() {
    let folder = empty_repo();
    change(folder.path(), &["docs/setup.md"], "committed");
    write(folder.path(), "docs/setup.md", "not committed yet");

    let text = read(folder.path(), "docs/setup.md");
    assert_eq!(text.as_deref(), Some("committed"));
}

#[test]
fn only_text_files_can_be_read() {
    let folder = empty_repo();
    write(folder.path(), "docs/logo.png", "\0\u{1}\u{2}");
    git(folder.path(), &["add", "."]);
    git(folder.path(), &["commit", "-m", "Logo"]);

    assert_eq!(read(folder.path(), "docs/logo.png"), None);
    assert_eq!(read(folder.path(), "docs"), None);
    assert_eq!(read(folder.path(), "missing.md"), None);
}

#[test]
fn repo_without_commits_has_no_files() {
    let folder = empty_repo();
    write(folder.path(), "README.md", "not committed yet");
    assert_eq!(read(folder.path(), "README.md"), None);
}

#[cfg(unix)]
#[test]
fn follows_symbolic_links() {
    use std::os::unix::fs::symlink;

    let folder = empty_repo();
    let path = folder.path();
    write(path, "docs/guide.md", "how to help");
    symlink("docs/guide.md", path.join("CONTRIBUTING.md")).unwrap();
    symlink("b.md", path.join("a.md")).unwrap();
    symlink("a.md", path.join("b.md")).unwrap();
    git(path, &["add", "."]);
    git(path, &["commit", "-m", "Link"]);

    let text = read(path, "CONTRIBUTING.md");
    assert_eq!(text.as_deref(), Some("how to help"));
    assert_eq!(read(path, "a.md"), None);
}

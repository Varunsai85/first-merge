//! Tests for finding merges and counting what they brought in.

mod common;

use common::{empty_repo, git, repo_with_commit};
use first_merge_core::repo::Repo;
use std::path::Path;

/// Adds an empty commit to the current branch.
fn commit(folder: &Path, title: &str) {
    git(folder, &["commit", "--allow-empty", "-m", title]);
}

#[test]
fn repo_without_merges_gives_an_empty_list() {
    let empty = empty_repo();
    let one_commit = repo_with_commit();

    assert!(
        Repo::open(empty.path())
            .unwrap()
            .merges(10)
            .unwrap()
            .is_empty()
    );
    assert!(
        Repo::open(one_commit.path())
            .unwrap()
            .merges(10)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn counts_only_the_commits_from_the_merged_branch() {
    let folder = repo_with_commit();
    let path = folder.path();
    commit(path, "B");
    git(path, &["checkout", "-b", "feature/x"]);
    commit(path, "D");
    commit(path, "E");
    commit(path, "F");
    git(path, &["checkout", "main"]);
    commit(path, "C");
    git(path, &["merge", "--no-edit", "feature/x"]);
    let merges = Repo::open(path).unwrap().merges(10).unwrap();

    assert_eq!(merges.len(), 1);
    assert_eq!(merges[0].commit_count, 3);
    assert_eq!(merges[0].source_branch.as_deref(), Some("feature/x"));
}

#[test]
fn fast_forward_merge_is_not_found() {
    let folder = repo_with_commit();
    let path = folder.path();
    git(path, &["checkout", "-b", "feature/x"]);
    commit(path, "D");
    git(path, &["checkout", "main"]);
    git(path, &["merge", "--ff-only", "feature/x"]);

    assert!(Repo::open(path).unwrap().merges(10).unwrap().is_empty());
}

#[test]
fn stops_at_the_limit() {
    let folder = repo_with_commit();
    let path = folder.path();
    for name in ["one", "two", "three"] {
        git(path, &["checkout", "-b", name]);
        commit(path, name);
        git(path, &["checkout", "main"]);
        git(path, &["merge", "--no-ff", "--no-edit", name]);
    }
    let merges = Repo::open(path).unwrap().merges(2).unwrap();

    assert_eq!(merges.len(), 2);
    assert_eq!(merges[0].source_branch.as_deref(), Some("three"));
    assert_eq!(merges[1].source_branch.as_deref(), Some("two"));
}

//! Tests for finding the files that change most.

mod common;

use common::{empty_repo, git, repo_with_commit, write};
use first_merge_core::repo::Repo;
use std::path::Path;

/// Writes `text` to each of the files and commits them.
fn change(repo: &Path, files: &[&str], text: &str) {
    for file in files {
        write(repo, file, text);
    }
    git(repo, &["add", "."]);
    git(repo, &["commit", "-m", text]);
}

/// The hotspots as pairs of path and count.
fn hotspots(repo: &Path, commit_limit: usize) -> Vec<(String, usize)> {
    let mut pairs = Vec::new();
    for hotspot in Repo::open(repo).unwrap().hotspots(commit_limit).unwrap() {
        pairs.push((hotspot.path, hotspot.change_count));
    }
    pairs
}

#[test]
fn repo_without_files_has_no_hotspots() {
    assert_eq!(hotspots(empty_repo().path(), 10), []);
    assert_eq!(hotspots(repo_with_commit().path(), 10), []);
}

#[test]
fn counts_changes_and_leaves_out_lock_files() {
    let folder = empty_repo();
    let path = folder.path();
    change(path, &["src/main.rs", "README.md", "Cargo.lock"], "one");
    change(path, &["src/main.rs", "Cargo.lock"], "two");

    let expected = [("src/main.rs".to_string(), 2), ("README.md".to_string(), 1)];
    assert_eq!(hotspots(path, 10), expected);
}

#[test]
fn only_looks_at_the_latest_commits() {
    let folder = empty_repo();
    let path = folder.path();
    change(path, &["old.rs"], "one");
    change(path, &["new.rs"], "two");

    assert_eq!(hotspots(path, 1), [("new.rs".to_string(), 1)]);
}

#[test]
fn merge_commits_are_not_counted_twice() {
    let folder = empty_repo();
    let path = folder.path();
    change(path, &["main.rs"], "one");
    git(path, &["checkout", "-b", "feature"]);
    change(path, &["feature.rs"], "two");
    git(path, &["checkout", "main"]);
    git(path, &["merge", "--no-ff", "--no-edit", "feature"]);

    let expected = [("feature.rs".to_string(), 1), ("main.rs".to_string(), 1)];
    assert_eq!(hotspots(path, 10), expected);
}

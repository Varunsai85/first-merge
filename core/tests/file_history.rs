//! Tests for reading the history of one file.

mod common;

use common::{change, empty_repo, git};
use first_merge_core::repo::Repo;
use std::path::Path;

/// The titles of the commits that changed `file`.
fn titles(repo: &Path, file: &str, limit: usize) -> Vec<String> {
    let mut titles = Vec::new();
    for commit in Repo::open(repo).unwrap().file_history(file, limit).unwrap() {
        titles.push(commit.title);
    }
    titles
}

#[test]
fn repo_without_commits_has_no_history() {
    assert!(titles(empty_repo().path(), "a.rs", 10).is_empty());
}

#[test]
fn lists_only_commits_that_changed_the_file() {
    let folder = empty_repo();
    let path = folder.path();
    change(path, &["src/a.rs", "b.rs"], "Add both");
    change(path, &["b.rs"], "Change b");
    change(path, &["src/a.rs"], "Change a");

    assert_eq!(titles(path, "src/a.rs", 10), ["Change a", "Add both"]);
    assert_eq!(titles(path, "b.rs", 10), ["Change b", "Add both"]);
}

#[test]
fn unknown_file_has_no_history() {
    let folder = empty_repo();
    change(folder.path(), &["a.rs"], "Add a");

    assert!(titles(folder.path(), "missing.rs", 10).is_empty());
}

#[test]
fn deleting_a_file_is_part_of_its_history() {
    let folder = empty_repo();
    let path = folder.path();
    change(path, &["a.rs", "b.rs"], "Add both");
    git(path, &["rm", "a.rs"]);
    git(path, &["commit", "-m", "Delete a"]);

    assert_eq!(titles(path, "a.rs", 10), ["Delete a", "Add both"]);
}

#[test]
fn stops_at_the_limit() {
    let folder = empty_repo();
    let path = folder.path();
    change(path, &["a.rs"], "One");
    change(path, &["a.rs"], "Two");
    change(path, &["a.rs"], "Three");

    assert_eq!(titles(path, "a.rs", 2), ["Three", "Two"]);
}

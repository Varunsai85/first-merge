//! Tests for reading the history.

mod common;

use common::{empty_repo, git, repo_with_commit};
use first_merge_core::repo::Repo;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn repo_without_commits_has_an_empty_history() {
    let folder = empty_repo();
    let commits = Repo::open(folder.path()).unwrap().commits(10).unwrap();

    assert!(commits.is_empty());
}

#[test]
fn lists_newest_commit_first() {
    let folder = repo_with_commit();
    git(folder.path(), &["commit", "--allow-empty", "-m", "Second"]);
    let commits = Repo::open(folder.path()).unwrap().commits(10).unwrap();

    assert_eq!(commits.len(), 2);
    assert_eq!(commits[0].title, "Second");
    assert_eq!(commits[1].title, "First");
}

#[test]
fn stops_at_the_limit() {
    let folder = repo_with_commit();
    git(folder.path(), &["commit", "--allow-empty", "-m", "Second"]);
    git(folder.path(), &["commit", "--allow-empty", "-m", "Third"]);
    let commits = Repo::open(folder.path()).unwrap().commits(2).unwrap();

    assert_eq!(commits.len(), 2);
    assert_eq!(commits[0].title, "Third");
    assert_eq!(commits[1].title, "Second");
}

#[test]
fn reads_the_details_of_a_commit() {
    let folder = empty_repo();
    let message = "Short title\n\nA longer explanation.";
    git(folder.path(), &["commit", "--allow-empty", "-m", message]);
    let commits = Repo::open(folder.path()).unwrap().commits(1).unwrap();
    let commit = &commits[0];

    assert_eq!(commit.title, "Short title");
    assert_eq!(commit.author, "Test");
    assert_eq!(commit.id.len(), 40);
    assert!(commit.id.starts_with(&commit.short_id));

    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let age = now.as_secs() as i64 - commit.timestamp;
    assert!((0..60).contains(&age), "unexpected age: {age} seconds");
}

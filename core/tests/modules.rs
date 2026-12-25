//! Tests for finding a project's modules.

mod common;

use common::{empty_repo, git, repo_with_commit};
use first_merge_core::model::Language;
use first_merge_core::repo::Repo;
use std::fs;
use std::path::Path;

/// Writes an empty file, creating its folders if needed.
fn write(repo: &Path, file: &str) {
    let path = repo.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "").unwrap();
}

#[test]
fn repo_without_modules_gives_an_empty_list() {
    let empty = empty_repo();
    let one_commit = repo_with_commit();

    assert!(
        Repo::open(empty.path())
            .unwrap()
            .modules()
            .unwrap()
            .is_empty()
    );
    assert!(
        Repo::open(one_commit.path())
            .unwrap()
            .modules()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn finds_modules_and_counts_their_files() {
    let folder = empty_repo();
    let path = folder.path();
    write(path, "README.md");
    write(path, "core/Cargo.toml");
    write(path, "core/src/lib.rs");
    write(path, "core/src/model.rs");
    write(path, "web/package.json");
    write(path, "web/pyproject.toml");
    git(path, &["add", "."]);
    git(path, &["commit", "-m", "First"]);
    let modules = Repo::open(path).unwrap().modules().unwrap();

    assert_eq!(modules.len(), 2);
    assert_eq!(modules[0].path, "core");
    assert_eq!(modules[0].languages, [Language::Rust]);
    assert_eq!(modules[0].file_count, 3);
    assert_eq!(modules[1].path, "web");
    assert_eq!(
        modules[1].languages,
        [Language::JavaScript, Language::Python]
    );
    assert_eq!(modules[1].file_count, 2);
}

#[test]
fn files_that_are_not_committed_are_left_out() {
    let folder = repo_with_commit();
    write(folder.path(), "node_modules/thing/package.json");

    assert!(
        Repo::open(folder.path())
            .unwrap()
            .modules()
            .unwrap()
            .is_empty()
    );
}

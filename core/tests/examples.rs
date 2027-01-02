mod common;
use common::{change, empty_repo, git, write};
use first_merge_core::repo::Repo;

#[test]
fn counts_both_sides_and_identifies_tests() {
    let folder = empty_repo();
    let path = folder.path();
    assert!(
        Repo::open(path)
            .unwrap()
            .small_changes(100)
            .unwrap()
            .is_empty()
    );
    change(path, &["lib.rs"], "old");
    change(
        path,
        &["lib.rs", "Tests/Check.swift", "FooTests.swift"],
        "new",
    );
    let examples = Repo::open(path).unwrap().small_changes(100).unwrap();
    assert_eq!(examples.len(), 1);
    let example = &examples[0];
    assert_eq!(example.paths.len(), 3);
    assert_eq!(example.tests, ["FooTests.swift", "Tests/Check.swift"]);
    assert_eq!((example.added, example.removed), (3, 1));
}

#[test]
fn excludes_whole_commits_and_limits_history_before_filtering() {
    let folder = common::repo_with_commit();
    let path = folder.path();
    write(path, "lines", &"a\n".repeat(50));
    git(path, &["add", "."]);
    git(path, &["commit", "-m", "boundary"]);
    change(path, &["lines"], "replacement");
    change(path, &["a", "b", "c", "d"], "many");
    change(path, &["a", "Cargo.lock"], "lock");
    write(path, "image", "a\0b");
    change(path, &["a"], "mixed");
    let repo = Repo::open(path).unwrap();
    assert!(repo.small_changes(4).unwrap().is_empty());
    let examples = repo.small_changes(5).unwrap();
    assert_eq!(examples.len(), 1);
    assert_eq!(examples[0].added, 50);
}

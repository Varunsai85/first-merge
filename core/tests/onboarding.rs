//! Tests for finding what to read before contributing, and which files to start with.

mod common;

use common::{change, empty_repo, repo_with_commit, write};
use first_merge_core::model::{GuideFile, GuideKind, StarterFile};
use first_merge_core::repo::Repo;

#[test]
fn repo_without_files_has_no_guides() {
    for folder in [empty_repo(), repo_with_commit()] {
        let guides = Repo::open(folder.path()).unwrap().guides().unwrap();
        assert_eq!(guides, []);
    }
}

#[test]
fn guides_are_in_reading_order() {
    let folder = empty_repo();
    let files = [
        ".github/CONTRIBUTING.md",
        "LICENSE-APACHE",
        "LICENSE-MIT",
        "README.md",
        "core/README.md",
        "src/main.rs",
    ];
    change(folder.path(), &files, "one");

    let guide = |kind, path: &str| GuideFile {
        kind,
        path: path.to_string(),
    };
    let expected = [
        guide(GuideKind::Contributing, ".github/CONTRIBUTING.md"),
        guide(GuideKind::Readme, "README.md"),
        guide(GuideKind::License, "LICENSE-APACHE"),
        guide(GuideKind::License, "LICENSE-MIT"),
    ];
    let guides = Repo::open(folder.path()).unwrap().guides().unwrap();
    assert_eq!(guides, expected);
}

#[test]
fn repo_without_files_has_no_starter_files() {
    for folder in [empty_repo(), repo_with_commit()] {
        let starters = Repo::open(folder.path()).unwrap().starter_files(10);
        assert_eq!(starters.unwrap(), []);
    }
}

#[test]
fn starter_files_are_source_files_with_tests() {
    let folder = empty_repo();
    let path = folder.path();
    let files = ["src/parser.go", "src/parser_test.go", "src/untested.go"];
    change(path, &files, &"old\n".repeat(30));
    change(path, &["src/parser.go", "notes.txt"], &"new\n".repeat(40));
    change(path, &["src/clock.rs"], &"#[test]\n".repeat(25));

    let starter = |path: &str, line_count, change_count| StarterFile {
        path: path.to_string(),
        line_count,
        change_count,
        has_tests: true,
    };
    let expected = [
        starter("src/clock.rs", 25, 1),
        starter("src/parser.go", 40, 2),
    ];
    let starters = Repo::open(path).unwrap().starter_files(10).unwrap();
    assert_eq!(starters, expected);
}

#[test]
fn python_file_that_a_test_imports_is_a_starter() {
    let folder = empty_repo();
    let path = folder.path();
    let test = "from shop._cart import add\nfrom types import TracebackType\n";
    write(path, "tests/test_orders.py", test);
    write(path, "tests/test_menu.py", "");
    let files = [
        "src/shop/__init__.py",
        "src/shop/_cart.py",
        "src/shop/types.py",
        "examples/menu.py",
    ];
    change(path, &files, &"x = 1\n".repeat(30));

    let mut found = Vec::new();
    for file in Repo::open(path).unwrap().starter_files(10).unwrap() {
        found.push(file.path);
    }
    assert_eq!(found, ["src/shop/_cart.py"]);
}

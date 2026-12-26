//! Tests for finding what to read before contributing.

mod common;

use common::{change, empty_repo, repo_with_commit};
use first_merge_core::model::{GuideFile, GuideKind};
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

//! Helping a beginner find where to start.

use crate::error::Result;
use crate::model::{GuideFile, GuideKind, StarterFile};
use crate::modules::{language_of, split_path};
use crate::python::{add_imports, module_name};
use crate::repo::{Repo, read_error};
use std::collections::HashSet;

/// Files shorter than this have too little in them to learn from.
const MIN_LINES: usize = 20;

/// Files longer than this take too long to understand.
const MAX_LINES: usize = 200;

impl Repo {
    /// Lists the files to read before contributing, in the order to read them.
    ///
    /// Looks at the files in the latest commit. A repo with no such files gives an empty list.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`](crate::error::Error::Read) if the files can't be read.
    pub fn guides(&self) -> Result<Vec<GuideFile>> {
        let mut guides = Vec::new();
        for path in self.files()? {
            if let Some(kind) = guide_kind(&path) {
                guides.push(GuideFile { kind, path });
            }
        }

        guides.sort_by(|a, b| a.kind.cmp(&b.kind).then(a.path.cmp(&b.path)));
        Ok(guides)
    }

    /// Lists source files that are good to start working on, the best first.
    ///
    /// Only looks at files that changed in the latest `commit_limit` commits, so code that nobody
    /// works on any more is left out. Tests in a separate file are found by name, so
    /// `parser_test.go` counts for every `parser.go` that isn't an example. In Python, a file also
    /// counts as tested if a test imports it.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`](crate::error::Error::Read) if the history or a file can't be read.
    pub fn starter_files(&self, commit_limit: usize) -> Result<Vec<StarterFile>> {
        let mut all_files = HashSet::new();
        let mut tested = HashSet::new();
        let mut imported = HashSet::new();
        for path in self.files()? {
            if is_test_file(&path) {
                if !is_common_name(tested_name(&path)) {
                    tested.insert(tested_name(&path).to_string());
                }
                if path.ends_with(".py") {
                    add_imports(&self.file_text(&path)?, &mut imported);
                }
            }
            all_files.insert(path);
        }

        let mut files = Vec::new();
        for hotspot in self.hotspots(commit_limit)? {
            let path = hotspot.path;
            if language_of(&path).is_none() || is_test_file(&path) {
                continue;
            }

            let text = self.file_text(&path)?;
            let named_in_tests = tested.contains(file_stem(&path)) && !is_example(&path);
            let imported_in_tests =
                module_name(&path, &all_files).is_some_and(|name| imported.contains(&name));
            files.push(StarterFile {
                line_count: text.lines().count(),
                change_count: hotspot.change_count,
                has_tests: has_inline_tests(&path, &text) || named_in_tests || imported_in_tests,
                path,
            });
        }

        Ok(choose_starters(files))
    }

    /// Reads a file as it is in the latest commit. Gives an empty text if it isn't there.
    fn file_text(&self, path: &str) -> Result<String> {
        let tree = self.inner.head_tree().map_err(read_error)?;
        let Some(entry) = tree.lookup_entry_by_path(path).map_err(read_error)? else {
            return Ok(String::new());
        };

        let object = entry.object().map_err(read_error)?;
        Ok(String::from_utf8_lossy(&object.data).into_owned())
    }
}

/// Keeps the files that suit a beginner, the best first.
///
/// - A file must have tests, and from [`MIN_LINES`] to [`MAX_LINES`] lines.
/// - The shortest comes first, because it's the quickest to understand.
/// - If two are equally long, the one that changed more comes first, then sort by path.
fn choose_starters(mut files: Vec<StarterFile>) -> Vec<StarterFile> {
    files.retain(|file| {
        file.has_tests && file.line_count >= MIN_LINES && file.line_count <= MAX_LINES
    });

    files.sort_by(|a, b| {
        let shortest_first = a.line_count.cmp(&b.line_count);
        let most_changed_first = b.change_count.cmp(&a.change_count);
        shortest_first.then(most_changed_first.then(a.path.cmp(&b.path)))
    });

    files
}

/// The file's name without its extension.
fn file_stem(path: &str) -> &str {
    let (_, name) = split_path(path);
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// Tells whether a file only contains tests, judging by its folder and name.
fn is_test_file(path: &str) -> bool {
    let (folder, _) = split_path(path);
    let in_test_folder = folder
        .split('/')
        .any(|part| ["test", "tests", "__tests__", "testdata"].contains(&part));

    let stem = file_stem(path);
    in_test_folder || ["test", "tests"].contains(&stem) || tested_name(path) != stem
}

/// Tells whether a file is an example. Examples often share a name with the code they show, so a
/// test with that name is usually for the code.
fn is_example(path: &str) -> bool {
    let (folder, _) = split_path(path);
    folder
        .split('/')
        .any(|part| ["example", "examples"].contains(&part))
}

/// The name of the file that a test file tests: `parser` for `parser_test.go`.
///
/// Gives the test file's own name if nothing in it says "test".
fn tested_name(path: &str) -> &str {
    let stem = file_stem(path);
    if let Some(name) = stem.strip_prefix("test_") {
        return name;
    }
    for ending in ["_test", ".test", ".spec", "Test", "Tests"] {
        if let Some(name) = stem.strip_suffix(ending) {
            return name;
        }
    }
    stem
}

/// Tells whether many unrelated files share this name, so it doesn't show which one is tested.
fn is_common_name(stem: &str) -> bool {
    ["main", "lib", "mod", "index", "__init__"].contains(&stem)
}

/// Tells whether a source file contains its own tests, which is common in Rust.
fn has_inline_tests(path: &str, text: &str) -> bool {
    path.ends_with(".rs") && text.contains("#[test]")
}

/// Tells which kind of guide the file at `path` is, or `None` if it isn't one.
///
/// - Only the top-level folder, `.github` and `docs` count. A README deeper down describes just
///   one part of the project.
/// - Upper and lower case don't matter.
/// - The extension must be `md`, `txt` or `rst`, or there must be none.
/// - A license can also be called `LICENCE` or `COPYING`, and can have an ending that starts with
///   `-`, such as `LICENSE-MIT`.
fn guide_kind(path: &str) -> Option<GuideKind> {
    let (folder, name) = split_path(path);
    if !["", ".github", "docs"].contains(&folder) {
        return None;
    }

    let name = name.to_lowercase();

    let (stem, ext) = name.rsplit_once(".").unwrap_or((name.as_str(), ""));

    if !["", "md", "txt", "rst"].contains(&ext) {
        return None;
    }

    match stem {
        "contributing" => Some(GuideKind::Contributing),
        "readme" => Some(GuideKind::Readme),
        "code_of_conduct" => Some(GuideKind::CodeOfConduct),
        "pull_request_template" => Some(GuideKind::PullRequestTemplate),
        "license" | "licence" | "copying" => Some(GuideKind::License),
        _ if stem.starts_with("licence-") || stem.starts_with("license-") => {
            Some(GuideKind::License)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks that every one of `paths` is recognised as `expected`.
    fn check(paths: &[&str], expected: Option<GuideKind>) {
        for path in paths {
            assert_eq!(guide_kind(path), expected, "kind of {path}");
        }
    }

    #[test]
    fn recognises_each_kind() {
        check(&["CONTRIBUTING.md"], Some(GuideKind::Contributing));
        check(&["README.md"], Some(GuideKind::Readme));
        check(&["LICENSE"], Some(GuideKind::License));
        check(&["CODE_OF_CONDUCT.md"], Some(GuideKind::CodeOfConduct));
        let template = Some(GuideKind::PullRequestTemplate);
        check(&["PULL_REQUEST_TEMPLATE.md"], template);
    }

    #[test]
    fn case_does_not_matter() {
        check(&["readme.md", "Readme.MD"], Some(GuideKind::Readme));
    }

    #[test]
    fn extension_must_be_text_or_missing() {
        let readmes = ["README", "README.txt", "README.rst"];
        check(&readmes, Some(GuideKind::Readme));
        check(&["license.rs", "readme.py", "README.zh-CN.md"], None);
    }

    #[test]
    fn only_some_folders_count() {
        let guides = [".github/CONTRIBUTING.md", "docs/CONTRIBUTING.md"];
        check(&guides, Some(GuideKind::Contributing));
        check(&["core/README.md", "docs/api/README.md"], None);
    }

    #[test]
    fn license_has_several_names() {
        let licenses = ["LICENCE.md", "COPYING", "LICENSE-MIT", "LICENSE-APACHE.txt"];
        check(&licenses, Some(GuideKind::License));
    }

    #[test]
    fn other_files_are_not_guides() {
        check(&["Cargo.toml", "licenses.md", ".gitignore", "docs"], None);
    }

    /// Runs `choose_starters` on files given as path, lines, changes and has_tests. Checks which
    /// paths are left, in order.
    fn check_starters(files: &[(&str, usize, usize, bool)], expected: &[&str]) {
        let mut starters = Vec::new();
        for (path, line_count, change_count, has_tests) in files {
            starters.push(StarterFile {
                path: path.to_string(),
                line_count: *line_count,
                change_count: *change_count,
                has_tests: *has_tests,
            });
        }

        let mut found = Vec::new();
        for file in choose_starters(starters) {
            found.push(file.path);
        }
        assert_eq!(found, expected);
    }

    #[test]
    fn starter_is_short_and_tested() {
        let files = [("a.rs", 2000, 150, true), ("b.rs", 90, 8, true)];
        check_starters(&files, &["b.rs"]);
        check_starters(&[("untested.rs", 90, 8, false)], &[]);
    }

    #[test]
    fn starter_line_limits_are_included() {
        let files = [
            ("a.rs", MIN_LINES - 1, 1, true),
            ("b.rs", MIN_LINES, 1, true),
            ("c.rs", MAX_LINES, 1, true),
            ("d.rs", MAX_LINES + 1, 1, true),
        ];
        check_starters(&files, &["b.rs", "c.rs"]);
    }

    #[test]
    fn shortest_starter_comes_first() {
        let files = [("a.rs", 90, 50, true), ("b.rs", 40, 1, true)];
        check_starters(&files, &["b.rs", "a.rs"]);
    }

    #[test]
    fn equally_long_starters_are_sorted_by_changes_then_path() {
        let files = [
            ("c.rs", 50, 2, true),
            ("b.rs", 50, 2, true),
            ("a.rs", 50, 1, true),
            ("d.rs", 50, 9, true),
        ];
        check_starters(&files, &["d.rs", "b.rs", "c.rs", "a.rs"]);
    }

    #[test]
    fn recognises_test_files() {
        let tests = ["tests/repo.rs", "args_test.go", "web/app.spec.ts"];
        for path in tests {
            assert!(is_test_file(path), "{path}");
        }
        for path in ["src/latest.rs", "src/contest/main.go", "attest.py"] {
            assert!(!is_test_file(path), "{path}");
        }
    }

    #[test]
    fn recognises_examples() {
        assert!(is_example("examples/termui/termui.py"));
        assert!(!is_example("src/examples.py"));
    }

    #[test]
    fn finds_the_name_a_test_file_tests() {
        assert_eq!(tested_name("args_test.go"), "args");
        assert_eq!(tested_name("tests/test_args.py"), "args");
        assert_eq!(tested_name("web/args.test.ts"), "args");
        assert_eq!(tested_name("src/ArgsTest.java"), "Args");
        assert_eq!(tested_name("tests/args.rs"), "args");
    }
}

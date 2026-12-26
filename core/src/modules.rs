//! Finding the modules a project is made of.

use crate::error::Result;
use crate::model::{Language, ModuleInfo};
use crate::repo::{Repo, read_error};
use std::collections::HashMap;

impl Repo {
    /// Lists the project's modules, the ones with the most files first.
    ///
    /// Looks at the files in the latest commit, so ignored folders such as `target` or
    /// `node_modules` are left out. Files outside every package belong to the top-level folder, so
    /// each file is counted exactly once. A repo with no files yet gives an empty list.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`](crate::error::Error::Read) if the files can't be read.
    pub fn modules(&self) -> Result<Vec<ModuleInfo>> {
        let files = self.files()?;
        let mut modules = find_modules(&files);

        // How many files each module has per language, in the same order as `modules`.
        let mut language_counts = vec![HashMap::new(); modules.len()];
        for file in &files {
            let Some(index) = owner(file, &modules) else {
                continue;
            };

            modules[index].file_count += 1;
            if let Some(language) = language_of(file) {
                *language_counts[index].entry(language).or_insert(0) += 1;
            }
        }

        for (module, counts) in modules.iter_mut().zip(language_counts) {
            module.languages = most_used_first(counts);
        }

        modules.retain(|module| module.file_count > 0);
        modules.sort_by(|a, b| {
            let most_files_first = b.file_count.cmp(&a.file_count);
            most_files_first.then(a.path.cmp(&b.path))
        });
        Ok(modules)
    }

    /// Lists the paths of all files in the latest commit. Paths use `/` on every system.
    pub(crate) fn files(&self) -> Result<Vec<String>> {
        let head = self.inner.head().map_err(read_error)?;
        if head.id().is_none() {
            return Ok(Vec::new());
        }

        let tree = self.inner.head_tree().map_err(read_error)?;
        let entries = tree.traverse().breadthfirst.files().map_err(read_error)?;

        let mut files = Vec::new();
        for entry in entries {
            // Skip submodules: those are other repos, not files.
            if entry.mode.is_blob_or_symlink() {
                files.push(entry.filepath.to_string());
            }
        }
        Ok(files)
    }
}

/// Finds the folders that are modules, including the top level. Their languages and file counts are still empty.
fn find_modules(files: &[String]) -> Vec<ModuleInfo> {
    // Always start with the top level, to catch the files that no package contains.
    let mut modules = vec![empty_module("")];

    for file in files {
        let (folder, name) = split_path(file);
        if is_manifest(name) && find_module(folder, &modules).is_none() {
            modules.push(empty_module(folder));
        }
    }

    modules
}

/// Creates a module whose files haven't been counted yet.
fn empty_module(path: &str) -> ModuleInfo {
    ModuleInfo {
        path: path.to_string(),
        languages: Vec::new(),
        file_count: 0,
    }
}

/// Splits a path into its folder and file name. The folder is empty for a top-level file.
pub(crate) fn split_path(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

/// Tells whether a file marks its folder as a module.
fn is_manifest(name: &str) -> bool {
    match name {
        "Cargo.toml" | "package.json" | "go.mod" => true,
        "pom.xml" | "build.gradle" | "build.gradle.kts" => true,
        "pyproject.toml" | "setup.py" => true,
        "CMakeLists.txt" | "meson.build" | "configure.ac" => true,
        _ => name.ends_with(".rockspec"),
    }
}

/// Tells which language a file is written in, judging by its extension.
///
/// Returns `None` for `.h` files, because C and C++ both use them, and for `.kts` files, because
/// Java projects use them for their build scripts.
pub(crate) fn language_of(path: &str) -> Option<Language> {
    let (_, name) = split_path(path);
    let (_, extension) = name.rsplit_once('.')?;

    match extension {
        "c" => Some(Language::C),
        "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" => Some(Language::Cpp),
        "go" => Some(Language::Go),
        "java" => Some(Language::Java),
        "js" | "jsx" | "mjs" | "cjs" => Some(Language::JavaScript),
        "kt" => Some(Language::Kotlin),
        "lua" => Some(Language::Lua),
        "py" => Some(Language::Python),
        "rs" => Some(Language::Rust),
        "sh" | "bash" | "zsh" => Some(Language::Shell),
        "ts" | "tsx" | "mts" | "cts" => Some(Language::TypeScript),
        _ => None,
    }
}

/// Lists the languages from the most files to the fewest. Ties are in alphabetical order.
fn most_used_first(counts: HashMap<Language, usize>) -> Vec<Language> {
    let mut counts: Vec<(Language, usize)> = counts.into_iter().collect();
    counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    counts.into_iter().map(|(language, _)| language).collect()
}

/// Finds which module `file` belongs to, as an index into `modules`.
///
/// Modules can be nested, so more than one can contain the file. The innermost one owns it.
/// Returns `None` if no module contains the file.
fn owner(file: &str, modules: &[ModuleInfo]) -> Option<usize> {
    // The top-level module, if there is one, contains every file.
    let mut best = find_module("", modules);
    let mut folders = Vec::new();
    let mut rest = file;

    // Go one folder deeper each time, so the last match is the innermost module.
    while let Some((folder, after)) = rest.split_once('/') {
        folders.push(folder);
        rest = after;

        let found = find_module(&folders.join("/"), modules);
        if found.is_some() {
            best = found;
        }
    }

    best
}

/// Finds the index of the module whose folder is exactly `path`.
fn find_module(path: &str, modules: &[ModuleInfo]) -> Option<usize> {
    modules.iter().position(|module| module.path == path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks which of the modules at `paths` owns `file`.
    fn check(file: &str, paths: &[&str], expected: Option<&str>) {
        let mut modules = Vec::new();
        for path in paths {
            modules.push(empty_module(path));
        }

        let found = owner(file, &modules).map(|index| paths[index]);
        assert_eq!(found, expected, "owner of {file} in {paths:?}");
    }

    #[test]
    fn file_belongs_to_the_module_that_contains_it() {
        check("core/src/lib.rs", &["cli", "core"], Some("core"));
        check("core/Cargo.toml", &["cli", "core"], Some("core"));
    }

    #[test]
    fn file_outside_every_module_has_no_owner() {
        check("docs/guide.md", &["cli", "core"], None);
        check("README.md", &["cli", "core"], None);
    }

    #[test]
    fn similar_folder_names_are_not_mixed_up() {
        check("core-utils/src/lib.rs", &["core"], None);
        check(
            "core-utils/src/lib.rs",
            &["core", "core-utils"],
            Some("core-utils"),
        );
    }

    #[test]
    fn innermost_module_wins() {
        let paths = ["app", "app/plugins/login", "app/plugins"];
        check(
            "app/plugins/login/main.rs",
            &paths,
            Some("app/plugins/login"),
        );
        check("app/plugins/README.md", &paths, Some("app/plugins"));
        check("app/main.rs", &paths, Some("app"));
    }

    #[test]
    fn top_level_module_owns_what_is_left() {
        check("README.md", &["", "core"], Some(""));
        check("docs/guide.md", &["core", ""], Some(""));
        check("core/src/lib.rs", &["", "core"], Some("core"));
    }
    #[test]
    fn tells_similar_languages_apart() {
        assert_eq!(language_of("web/app.ts"), Some(Language::TypeScript));
        assert_eq!(language_of("web/app.js"), Some(Language::JavaScript));
        assert_eq!(language_of("src/Main.java"), Some(Language::Java));
        assert_eq!(language_of("src/Main.kt"), Some(Language::Kotlin));
        assert_eq!(language_of("src/main.c"), Some(Language::C));
        assert_eq!(language_of("src/main.cpp"), Some(Language::Cpp));
    }

    #[test]
    fn unclear_files_have_no_language() {
        assert_eq!(language_of("include/list.h"), None);
        assert_eq!(language_of("build.gradle.kts"), None);
        assert_eq!(language_of("folder.rs/README"), None);
        assert_eq!(language_of("Makefile"), None);
    }

    #[test]
    fn languages_are_sorted_by_use() {
        let counts = HashMap::from([(Language::Shell, 1), (Language::Lua, 7), (Language::C, 1)]);
        let expected = [Language::Lua, Language::C, Language::Shell];
        assert_eq!(most_used_first(counts), expected);
    }
}

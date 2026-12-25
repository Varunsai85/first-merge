//! Finding the modules a project is made of.

use crate::error::Result;
use crate::model::{Language, ModuleInfo};
use crate::repo::{Repo, read_error};

impl Repo {
    /// Lists the project's modules, the ones with the most files first.
    ///
    /// Looks at the files in the latest commit, so ignored folders such as `target` or
    /// `node_modules` are left out. A repo with no commits yet gives an empty list.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`](crate::error::Error::Read) if the files can't be read.
    pub fn modules(&self) -> Result<Vec<ModuleInfo>> {
        let files = self.files()?;
        let mut modules: Vec<ModuleInfo> = Vec::new();

        for file in &files {
            let (folder, name) = split_path(file);
            let Some(language) = manifest_language(name) else {
                continue;
            };

            match modules.iter_mut().find(|module| module.path == folder) {
                Some(module) if module.languages.contains(&language) => {}
                Some(module) => module.languages.push(language),
                None => modules.push(ModuleInfo {
                    path: folder.to_string(),
                    languages: vec![language],
                    file_count: 0,
                }),
            }
        }

        for file in &files {
            if let Some(index) = owner(file, &modules) {
                modules[index].file_count += 1;
            }
        }

        modules.sort_by(|a, b| {
            let most_files_first = b.file_count.cmp(&a.file_count);
            most_files_first.then(a.path.cmp(&b.path))
        });
        Ok(modules)
    }

    /// Lists the paths of all files in the latest commit. Paths use `/` on every system.
    fn files(&self) -> Result<Vec<String>> {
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

/// Splits a path into its folder and file name. The folder is empty for a top-level file.
fn split_path(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

/// Tells which language a package file belongs to, or `None` if it's an ordinary file.
fn manifest_language(file_name: &str) -> Option<Language> {
    match file_name {
        "Cargo.toml" => Some(Language::Rust),
        "package.json" => Some(Language::JavaScript),
        "go.mod" => Some(Language::Go),
        "pom.xml" | "build.gradle" | "build.gradle.kts" => Some(Language::Java),
        "pyproject.toml" | "setup.py" => Some(Language::Python),
        _ => None,
    }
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
            modules.push(ModuleInfo {
                path: path.to_string(),
                languages: vec![Language::Rust],
                file_count: 0,
            });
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
}

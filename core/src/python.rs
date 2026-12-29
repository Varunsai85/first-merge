//! Working out which Python files a test uses, from the lines that import them.

use crate::modules::split_path;
use std::collections::HashSet;

/// The module that a line of Python code imports, such as `click.utils`.
///
/// - Both `import click.utils` and `from click.utils import echo` count, also when indented.
/// - What comes after the module doesn't matter: `import click.utils as u` gives `click.utils`.
/// - If a line imports several modules, only the first counts: `import os, sys` gives `os`.
/// - A module that starts with a dot belongs to the tests themselves, so it gives `None`.
/// - Any other line gives `None`.
fn imported_module(line: &str) -> Option<&str> {
    let line = line.trim_start();
    let rest = line
        .strip_prefix("import ")
        .or_else(|| line.strip_prefix("from "))?;

    let (module, _) = rest.split_once(' ').unwrap_or((rest, ""));
    if module.starts_with('.') {
        return None;
    }
    Some(module.trim_end_matches(','))
}

/// Adds every module that the Python code in `text` imports to `modules`.
pub(crate) fn add_imports(text: &str, modules: &mut HashSet<String>) {
    for line in text.lines() {
        if let Some(module) = imported_module(line) {
            modules.insert(module.to_string());
        }
    }
}

/// The name that other Python files import the file at `path` by, or `None` if it isn't Python.
///
/// A folder is part of the name only if it has an `__init__.py`, so `src/click/utils.py` is
/// `click.utils`. `files` are all the files in the repo.
pub(crate) fn module_name(path: &str, files: &HashSet<String>) -> Option<String> {
    let (mut folder, file) = split_path(path);
    let mut name = file.strip_suffix(".py")?.to_string();

    while !folder.is_empty() && files.contains(&format!("{folder}/__init__.py")) {
        let (parent, package) = split_path(folder);
        name = format!("{package}.{name}");
        folder = parent;
    }
    Some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks which module each line imports.
    fn check(lines: &[(&str, Option<&str>)]) {
        for (line, expected) in lines {
            assert_eq!(imported_module(line), *expected, "module in {line:?}");
        }
    }

    #[test]
    fn reads_both_kinds_of_import() {
        check(&[
            ("import click", Some("click")),
            ("import click.types", Some("click.types")),
            ("from click._utils import UNSET", Some("click._utils")),
        ]);
    }

    #[test]
    fn indented_imports_count() {
        check(&[("    from click.core import Group", Some("click.core"))]);
    }

    #[test]
    fn text_after_the_module_does_not_matter() {
        check(&[
            ("import click.utils as u", Some("click.utils")),
            ("import click.utils  # for echo", Some("click.utils")),
        ]);
    }

    #[test]
    fn only_the_first_of_several_modules_counts() {
        check(&[("import os, sys", Some("os"))]);
    }

    #[test]
    fn modules_that_start_with_a_dot_are_left_out() {
        check(&[
            ("from . import helpers", None),
            ("from .helpers import run", None),
        ]);
    }

    #[test]
    fn other_lines_import_nothing() {
        check(&[
            ("", None),
            ("x = 5", None),
            ("important = True", None),
            ("from_date = today()", None),
            ("# import click", None),
        ]);
    }

    #[test]
    fn module_name_starts_at_the_outermost_package() {
        let mut files = HashSet::new();
        for file in ["src/click/__init__.py", "src/click/ext/__init__.py"] {
            files.insert(file.to_string());
        }

        let name = |path| module_name(path, &files);
        assert_eq!(name("src/click/types.py").unwrap(), "click.types");
        assert_eq!(name("src/click/ext/a.py").unwrap(), "click.ext.a");
        assert_eq!(name("scripts/build.py").unwrap(), "build");
        assert_eq!(name("setup.py").unwrap(), "setup");
        assert_eq!(name("src/main.rs"), None);
    }
}

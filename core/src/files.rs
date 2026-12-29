//! Reading single files from the latest commit.

use crate::error::Result;
use crate::modules::split_path;
use crate::repo::{Repo, read_error};
use gix::object::tree::EntryKind;

/// How many symbolic links to follow before giving up, in case they point at each other.
const MAX_LINKS: usize = 5;

impl Repo {
    /// Reads a text file as it is in the latest commit.
    ///
    /// `path` starts at the repo's top-level folder. If a symbolic link is there, this reads the
    /// file it points to. Gives `None` if there's no file at `path`, or if it isn't text.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`](crate::error::Error::Read) if the commit or the file can't be read.
    pub fn read_file(&self, path: &str) -> Result<Option<String>> {
        if self.inner.head().map_err(read_error)?.id().is_none() {
            return Ok(None);
        }

        let tree = self.inner.head_tree().map_err(read_error)?;
        let mut path = path.to_string();
        for _ in 0..MAX_LINKS {
            let Some(entry) = tree.lookup_entry_by_path(&path).map_err(read_error)? else {
                return Ok(None);
            };

            let kind = entry.mode().kind();
            // Anything else is a folder or a submodule.
            if !matches!(
                kind,
                EntryKind::Blob | EntryKind::BlobExecutable | EntryKind::Link
            ) {
                return Ok(None);
            }

            let object = entry.object().map_err(read_error)?;
            // Text never contains a zero byte, while images and programs nearly always do.
            if object.data.contains(&0) {
                return Ok(None);
            }

            let text = String::from_utf8_lossy(&object.data).into_owned();
            if kind != EntryKind::Link {
                return Ok(Some(text));
            }
            // Git stores a symbolic link as a file that contains the path it points to.
            match resolve_link(&path, &text) {
                Some(target) => path = target,
                None => return Ok(None),
            }
        }
        Ok(None)
    }
}

/// Finds the path that a relative link inside `file` points to.
///
/// In `docs/setup.md`, the link `../README.md` gives `README.md`. A link that starts with `/`
/// starts at the repo's top-level folder. Gives `None` if the link leaves the repo.
pub fn resolve_link(file: &str, link: &str) -> Option<String> {
    let (folder, _) = split_path(file);
    let start = if link.starts_with('/') { "" } else { folder };

    let mut parts = Vec::new();
    for part in start.split('/').chain(link.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }

    if parts.is_empty() {
        return None;
    }
    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks where a link in `docs/dev/setup.md` leads.
    fn check(link: &str, expected: Option<&str>) {
        let found = resolve_link("docs/dev/setup.md", link);
        assert_eq!(found.as_deref(), expected, "target of {link}");
    }

    #[test]
    fn link_starts_in_the_folder_of_the_file() {
        check("tests.md", Some("docs/dev/tests.md"));
        check("./tests.md", Some("docs/dev/tests.md"));
        check("api/index.md", Some("docs/dev/api/index.md"));
        assert_eq!(resolve_link("README.md", "a.md").as_deref(), Some("a.md"));
    }

    #[test]
    fn two_dots_go_up_a_folder() {
        check("../intro.md", Some("docs/intro.md"));
        check("../../README.md", Some("README.md"));
    }

    #[test]
    fn slash_starts_at_the_top() {
        check("/LICENSE", Some("LICENSE"));
    }

    #[test]
    fn link_cannot_leave_the_repo() {
        check("../../../secret.txt", None);
        check("../..", None);
    }
}

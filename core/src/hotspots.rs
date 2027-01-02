//! Finding the files that change most often.

use crate::error::Result;
use crate::model::Hotspot;
use crate::repo::{Repo, read_error};
use gix::diff::Options;
use std::collections::{HashMap, HashSet};

impl Repo {
    /// Lists the files that changed in the latest `commit_limit` commits, most changed first.
    ///
    /// Leaves out deleted files, lock files and README.md at any depth. A file that was
    /// renamed only counts the changes made under its current name.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`](crate::error::Error::Read) if the history can't be read.
    pub fn hotspots(&self, commit_limit: usize) -> Result<Vec<Hotspot>> {
        let commits = self.changed_files(commit_limit)?;

        let mut readable = HashSet::new();
        for file in self.files()? {
            if !excluded_from_hotspots(&file) {
                readable.insert(file);
            }
        }

        Ok(rank(&commits, &readable))
    }

    /// Lists which files each of the latest `limit` commits changed, one list per commit.
    ///
    /// Merge commits are skipped, because the commits they brought in are already counted.
    fn changed_files(&self, limit: usize) -> Result<Vec<Vec<String>>> {
        let mut commits = Vec::new();
        let Some(history) = self.history()? else {
            return Ok(commits);
        };

        for entry in history {
            if commits.len() == limit {
                break;
            }

            let entry = entry.map_err(read_error)?;
            let mut parents = entry.parent_ids();
            let parent = parents.next();
            if parents.next().is_some() {
                continue;
            }

            // A commit is a snapshot of all files, so what it changed is the difference between
            // its snapshot and its parent's. The very first commit has no parent to compare with.
            let new = entry
                .object()
                .map_err(read_error)?
                .tree()
                .map_err(read_error)?;
            let old = match parent {
                Some(id) => {
                    let commit = self.inner.find_commit(id).map_err(read_error)?;
                    commit.tree().map_err(read_error)?
                }
                None => self.inner.empty_tree(),
            };

            let changes = self
                .inner
                .diff_tree_to_tree(&old, &new, Options::default())
                .map_err(read_error)?;

            let mut files = Vec::new();
            for change in changes {
                // Folders are listed too, but we only want files.
                if change.entry_mode().is_blob_or_symlink() {
                    files.push(change.location().to_string());
                }
            }
            commits.push(files);
        }

        Ok(commits)
    }
}

/// Exclude README.md and package manager lock files from the ranking.
fn excluded_from_hotspots(path: &str) -> bool {
    path.rsplit('/')
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case("README.md"))
        || is_lock_file(path)
}

pub(crate) fn is_lock_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let known = ["package-lock.json", "pnpm-lock.yaml", "go.sum"];
    name.ends_with(".lock") || known.contains(&name)
}

/// Counts how many commits changed each file, and sorts them from most to fewest.
///
/// `commits` holds the list of changed files for each commit. Files that aren't in `readable` are
/// left out. Files with the same count are sorted by path.
fn rank(commits: &[Vec<String>], readable: &HashSet<String>) -> Vec<Hotspot> {
    let mut counts: HashMap<&str, usize> = HashMap::new();

    for items in commits {
        for entry in items {
            if readable.contains(entry) {
                *counts.entry(entry).or_insert(0) += 1;
            }
        }
    }

    let mut hotspot = Vec::new();
    for (path, change_count) in counts {
        hotspot.push(Hotspot {
            path: path.to_string(),
            change_count,
        });
    }

    hotspot.sort_by(|a, b| {
        let most_changes_first = b.change_count.cmp(&a.change_count);
        most_changes_first.then(a.path.cmp(&b.path))
    });

    hotspot
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `rank` and turns the result into pairs that are easy to compare.
    fn check(commits: &[&[&str]], readable: &[&str], expected: &[(&str, usize)]) {
        let mut lists = Vec::new();
        for commit in commits {
            lists.push(commit.iter().map(|file| file.to_string()).collect());
        }
        let readable = readable.iter().map(|file| file.to_string()).collect();

        let mut found = Vec::new();
        let hotspots = rank(&lists, &readable);
        for hotspot in &hotspots {
            found.push((hotspot.path.as_str(), hotspot.change_count));
        }
        assert_eq!(found, expected);
    }

    #[test]
    fn no_commits_gives_an_empty_list() {
        check(&[], &["a.rs"], &[]);
    }

    #[test]
    fn counts_the_commits_that_changed_a_file() {
        let commits: &[&[&str]] = &[&["a.rs"], &["a.rs"], &["a.rs"]];
        check(commits, &["a.rs"], &[("a.rs", 3)]);
    }

    #[test]
    fn most_changed_file_comes_first() {
        let commits: &[&[&str]] = &[&["a.rs", "b.rs"], &["b.rs"], &["b.rs", "c.rs"], &["c.rs"]];
        let expected = [("b.rs", 3), ("c.rs", 2), ("a.rs", 1)];
        check(commits, &["a.rs", "b.rs", "c.rs"], &expected);
    }

    #[test]
    fn same_count_is_sorted_by_path() {
        let commits: &[&[&str]] = &[&["d.rs", "b.rs", "a.rs", "c.rs"]];
        let expected = [("a.rs", 1), ("b.rs", 1), ("c.rs", 1), ("d.rs", 1)];
        check(commits, &["a.rs", "b.rs", "c.rs", "d.rs"], &expected);
    }

    #[test]
    fn files_that_are_not_readable_are_left_out() {
        let commits: &[&[&str]] = &[&["deleted.rs", "a.rs"], &["deleted.rs"]];
        check(commits, &["a.rs"], &[("a.rs", 1)]);
    }

    #[test]
    fn recognises_lock_files() {
        assert!(excluded_from_hotspots("Cargo.lock"));
        assert!(excluded_from_hotspots("web/package-lock.json"));
        assert!(!excluded_from_hotspots("src/lock.rs"));
        assert!(!excluded_from_hotspots("package.json"));
    }
}

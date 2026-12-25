//! Finding merge commits and working out what they brought in.

use crate::commits::describe;
use crate::error::Result;
use crate::model::MergeInfo;
use crate::repo::{Repo, read_error};

impl Repo {
    /// Lists the merge commits reachable from HEAD, newest first, returning at most `limit`.
    ///
    /// Fast-forward and squash merges leave no merge commit behind, so they can't be found.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`](crate::error::Error::Read) if the history can't be read.
    pub fn merges(&self, limit: usize) -> Result<Vec<MergeInfo>> {
        let mut merges = Vec::new();
        let Some(history) = self.history()? else {
            return Ok(merges);
        };

        for entry in history {
            if merges.len() == limit {
                break;
            }

            let entry = entry.map_err(read_error)?;
            if entry.parent_ids().count() < 2 {
                continue;
            }

            let commit = entry.object().map_err(read_error)?;
            let info = describe(&commit)?;
            merges.push(MergeInfo {
                source_branch: source_branch(&info.title),
                commit_count: count_merged(&commit)?,
                commit: info,
            });
        }

        Ok(merges)
    }
}

/// Counts the commits that `merge` brought in.
///
/// Those are the ones we can reach from the merge, but not from its first parent, which is
/// where the target branch was before the merge.
fn count_merged(merge: &gix::Commit<'_>) -> Result<usize> {
    let mut count = 0;
    let walk = merge
        .ancestors()
        .with_hidden(merge.parent_ids().take(1))
        .all()
        .map_err(read_error)?;

    for entry in walk {
        let entry = entry.map_err(read_error)?;
        if entry.id() != merge.id() {
            count += 1;
        }
    }

    Ok(count)
}

/// Finds the name of the merged branch in the title of a merge commit.
///
/// Understands the titles that git and GitHub write:
///
/// - `Merge branch 'feature/x'`, with or without more text after it
/// - `Merge remote-tracking branch 'origin/main'`
/// - `Merge pull request #42 from sam/fix-typo`, where `sam` is the owner, not the branch
///
/// Returns `None` for anything else.
fn source_branch(title: &str) -> Option<String> {
    if title.starts_with("Merge branch") || title.starts_with("Merge remote-tracking branch") {
        let title = title.split_once("branch ")?;
        let source_branch = title.1.strip_prefix("'")?.split_once("'")?.0.to_string();
        return Some(source_branch);
    }

    if title.starts_with("Merge pull request") && title.contains("from") {
        let title = title.split_once("from ")?;
        let source_branch = title.1.split_once("/")?.1.to_string();
        return Some(source_branch);
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks that `title` gives the branch name `expected`.
    fn check(title: &str, expected: &str) {
        assert_eq!(source_branch(title).as_deref(), Some(expected), "{title}");
    }

    #[test]
    fn reads_a_local_branch() {
        check("Merge branch 'login'", "login");
        check("Merge branch 'feature/login'", "feature/login");
    }

    #[test]
    fn ignores_text_after_the_branch() {
        check("Merge branch 'login' into main", "login");
        check("Merge branch 'login' of https://example.com/app", "login");
    }

    #[test]
    fn reads_a_remote_tracking_branch() {
        check("Merge remote-tracking branch 'origin/main'", "origin/main");
    }

    #[test]
    fn reads_a_pull_request_without_the_owner() {
        check("Merge pull request #42 from sam/fix-typo", "fix-typo");
        check("Merge pull request #7 from sam/docs/readme", "docs/readme");
    }

    #[test]
    fn other_titles_have_no_branch() {
        assert_eq!(source_branch("Release 2.0"), None);
        assert_eq!(source_branch("Don't use 'main' here"), None);
        assert_eq!(source_branch("Merge pull request #42"), None);
        assert_eq!(source_branch("Merge branch 'unfinished"), None);
        assert_eq!(source_branch(""), None);
    }

    #[test]
    fn branch_name_can_contain_the_word_branch() {
        check(
            "Merge pull request #9 from sam/branch-cleanup",
            "branch-cleanup",
        );
    }

    #[test]
    fn only_reads_titles_written_by_git_or_github() {
        assert_eq!(source_branch("Copy docs from src/main"), None);
    }
}

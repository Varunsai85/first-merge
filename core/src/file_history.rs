//! The history of a single file.

use crate::commits::describe;
use crate::error::Result;
use crate::model::CommitInfo;
use crate::repo::{Repo, read_error};
use gix::ObjectId;

impl Repo {
    /// Lists the commits that changed `file`, newest first, returning at most `limit` of them.
    ///
    /// `file` is the path from the repo's top-level folder, with `/` between folders. It can also
    /// be a folder. If the file was renamed, the list starts at the rename. Merge commits are
    /// left out.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`](crate::error::Error::Read) if the history can't be read.
    pub fn file_history(&self, file: &str, limit: usize) -> Result<Vec<CommitInfo>> {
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

            // The file's content in this commit, and in the commit before it.
            let commit = entry.object().map_err(read_error)?;
            let new = content_id(&commit, file)?;
            let old = match parent {
                Some(id) => {
                    let parent = self.inner.find_commit(id).map_err(read_error)?;
                    content_id(&parent, file)?
                }
                None => None,
            };

            if old != new {
                commits.push(describe(&commit)?);
            }
        }

        Ok(commits)
    }
}

/// Returns the ID of the file's content in `commit`, or `None` if the file isn't there.
///
/// Git calculates the ID from the content, so the same content always has the same ID.
fn content_id(commit: &gix::Commit<'_>, file: &str) -> Result<Option<ObjectId>> {
    let tree = commit.tree().map_err(read_error)?;
    let entry = tree.lookup_entry_by_path(file).map_err(read_error)?;
    Ok(entry.map(|entry| entry.object_id()))
}

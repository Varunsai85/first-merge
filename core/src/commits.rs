//! Walking through a repo's history.

use crate::error::Result;
use crate::model::CommitInfo;
use crate::repo::{Repo, read_error};
use gix::revision::Walk;
use gix::revision::walk::Sorting;
use gix::traverse::commit::simple::CommitTimeOrder;

impl Repo {
    /// Lists the commits reachable from HEAD, newest first, returning at most `limit` of them.
    ///
    /// A repo with no commits yet gives an empty list.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`](crate::error::Error::Read) if HEAD or a commit can't be read.
    pub fn commits(&self, limit: usize) -> Result<Vec<CommitInfo>> {
        let Some(history) = self.history()? else {
            return Ok(Vec::new());
        };

        // The walk reads commits one at a time, so stopping early keeps this fast on big repos.
        let mut commits = Vec::new();
        for entry in history.take(limit) {
            let commit = entry.map_err(read_error)?.object().map_err(read_error)?;
            commits.push(describe(&commit)?);
        }

        Ok(commits)
    }

    /// Starts a walk from HEAD back through the history, newest first.
    ///
    /// Returns `None` if the repo has no commits yet.
    pub(crate) fn history(&self) -> Result<Option<Walk<'_>>> {
        let head = self.inner.head().map_err(read_error)?;
        let Some(head_id) = head.id() else {
            return Ok(None);
        };

        let newest_first = Sorting::ByCommitTime(CommitTimeOrder::NewestFirst);
        let history = head_id
            .ancestors()
            .sorting(newest_first)
            .all()
            .map_err(read_error)?;

        Ok(Some(history))
    }
}

/// Copies the parts we need out of a gix commit.
pub(crate) fn describe(commit: &gix::Commit<'_>) -> Result<CommitInfo> {
    let message = commit.message().map_err(read_error)?;
    let author = commit.author().map_err(read_error)?;
    let time = commit.time().map_err(read_error)?;

    Ok(CommitInfo {
        id: commit.id().to_string(),
        short_id: commit.short_id().map_err(read_error)?.to_string(),
        title: message.summary().to_string(),
        author: author.name.to_string(),
        timestamp: time.seconds,
    })
}

//! Commit metadata and on-demand access to the blobs in a change.
use crate::error::Result;
use crate::model::{BlobText, ChangedFile, CommitDetail};
use crate::repo::{Repo, read_error};
use gix::ObjectId;
use gix::object::tree::diff::ChangeDetached as Change;

impl Repo {
    /// Compare with the first parent, or the empty tree for a root commit.
    pub fn commit_detail(&self, id: &str) -> Result<CommitDetail> {
        let id = ObjectId::from_hex(id.as_bytes()).map_err(read_error)?;
        let commit = self.inner.find_commit(id).map_err(read_error)?;
        let parent = commit.parent_ids().next();
        let old = match parent {
            Some(id) => self
                .inner
                .find_commit(id)
                .map_err(read_error)?
                .tree()
                .map_err(read_error)?,
            None => self.inner.empty_tree(),
        };
        let new = commit.tree().map_err(read_error)?;
        // Disable similarity searches so moves appear as delete/add pairs.
        let mut options = gix::diff::Options::default();
        options.track_rewrites(None);
        let changes = self
            .inner
            .diff_tree_to_tree(&old, &new, options)
            .map_err(read_error)?;
        let mut files = Vec::new();
        for change in changes {
            let mode = change.entry_mode();
            if mode.is_tree() {
                continue;
            }
            let (before, after) = match &change {
                Change::Addition { id, .. } => (None, Some(id)),
                Change::Deletion { id, .. } => (Some(id), None),
                Change::Modification {
                    previous_id, id, ..
                } => (Some(previous_id), Some(id)),
                Change::Rewrite { source_id, id, .. } => (Some(source_id), Some(id)),
            };
            files.push(ChangedFile {
                path: change.location().to_string(),
                before: before.map(ToString::to_string),
                after: after.map(ToString::to_string),
                submodule: !mode.is_blob_or_symlink(),
            });
        }
        Ok(CommitDetail {
            message: commit.message_raw().map_err(read_error)?.to_string(),
            parent: parent.map(|id| id.to_string()),
            files,
        })
    }

    /// Read one historical blob, checking its size before decompressing its contents.
    pub fn blob_text(&self, id: &str, max_bytes: u64) -> Result<BlobText> {
        let id = ObjectId::from_hex(id.as_bytes()).map_err(read_error)?;
        if self.inner.find_header(id).map_err(read_error)?.size() > max_bytes {
            return Ok(BlobText::TooLarge);
        }
        let blob = self.inner.find_blob(id).map_err(read_error)?;
        Ok(match std::str::from_utf8(&blob.data) {
            Ok(text) if !text.contains('\0') => BlobText::Text(text.to_owned()),
            _ => BlobText::Binary,
        })
    }
}

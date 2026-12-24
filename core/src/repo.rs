//! Opening a git repository and reading basic facts about it.

use crate::error::{Error, Result};
use crate::model::HeadState;
use std::path::Path;

/// An open git repository.
#[derive(Debug)]
pub struct Repo {
    inner: gix::Repository,
}

impl Repo {
    /// Opens the git repository at `path`.
    ///
    /// `path` can also be a folder inside the repo: parent folders are searched too.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Open`] if no repository is found or it can't be opened.
    pub fn open(path: &Path) -> Result<Repo> {
        let inner = gix::discover(path).map_err(|e| Error::Open(e.to_string()))?;
        Ok(Repo { inner })
    }

    /// Reports where HEAD is pointing: a branch, a branch with no commits yet, or a commit.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`] if HEAD can't be read.
    pub fn head_state(&self) -> Result<HeadState> {
        let head = self.inner.head().map_err(|e| Error::Read(e.to_string()))?;

        match head.referent_name() {
            Some(name) if head.is_unborn() => Ok(HeadState::Unborn {
                name: name.shorten().to_string(),
            }),
            Some(name) => Ok(HeadState::Branch {
                name: name.shorten().to_string(),
            }),
            None => {
                let id = self
                    .inner
                    .head_id()
                    .map_err(|e| Error::Read(e.to_string()))?;
                Ok(HeadState::Detached {
                    commit: id.to_string(),
                })
            }
        }
    }
}

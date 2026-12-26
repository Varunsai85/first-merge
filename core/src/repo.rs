//! Opening a git repository and reading basic facts about it.

use crate::error::{Error, Result};
use crate::model::{BranchInfo, HeadState, RemoteInfo, RepoSummary};
use gix::bstr::BStr;
use gix::remote::Direction;
use std::fmt::Display;
use std::path::{Path, PathBuf};

/// How much memory gix may use to remember objects it has already read.
///
/// Walking history needs most snapshots twice: once as a commit's own, once as its child's parent.
const OBJECT_CACHE_BYTES: usize = 1024 * 1024;

/// An open git repository.
#[derive(Debug)]
pub struct Repo {
    pub(crate) inner: gix::Repository,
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
        let mut inner = gix::discover(path).map_err(|e| Error::Open(e.to_string()))?;
        inner.object_cache_size_if_unset(OBJECT_CACHE_BYTES);
        Ok(Repo { inner })
    }

    /// Reports where HEAD is pointing: a branch, a branch with no commits yet, or a commit.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`] if HEAD can't be read.
    pub fn head_state(&self) -> Result<HeadState> {
        let head = self.inner.head().map_err(read_error)?;

        match head.referent_name() {
            Some(name) if head.is_unborn() => Ok(HeadState::Unborn {
                name: name.shorten().to_string(),
            }),
            Some(name) => Ok(HeadState::Branch {
                name: name.shorten().to_string(),
            }),
            None => {
                let id = self.inner.head_id().map_err(read_error)?;
                Ok(HeadState::Detached {
                    commit: id.to_string(),
                })
            }
        }
    }
    /// The repo's top-level folder. For a bare repo, which has no working files, this is the
    /// git folder itself.
    pub fn path(&self) -> PathBuf {
        match self.inner.workdir() {
            Some(folder) => folder.to_path_buf(),
            None => self.inner.git_dir().to_path_buf(),
        }
    }

    /// Lists the local branches, sorted by name.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`] if the branches can't be read.
    pub fn branches(&self) -> Result<Vec<BranchInfo>> {
        let references = self.inner.references().map_err(read_error)?;
        let mut branches = Vec::new();

        for reference in references.local_branches().map_err(read_error)? {
            let reference = reference.map_err(read_error)?;
            branches.push(BranchInfo {
                name: reference.name().shorten().to_string(),
            });
        }

        branches.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(branches)
    }

    /// Lists the configured remotes, sorted by name.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`] if a remote's configuration is invalid.
    pub fn remotes(&self) -> Result<Vec<RemoteInfo>> {
        let mut remotes = Vec::new();

        for name in self.inner.remote_names() {
            let name: &BStr = name.as_ref();
            let remote = self.inner.find_remote(name).map_err(read_error)?;
            remotes.push(RemoteInfo {
                name: name.to_string(),
                url: remote.url(Direction::Fetch).map(|url| url.to_string()),
            });
        }

        remotes.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(remotes)
    }

    /// Collects everything above into one overview.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`] if any part of it can't be read.
    pub fn summary(&self) -> Result<RepoSummary> {
        Ok(RepoSummary {
            repo_path: self.path(),
            head_state: self.head_state()?,
            branches: self.branches()?,
            remotes: self.remotes()?,
        })
    }
}

/// Turns any gix error into our own [`Error::Read`].
pub(crate) fn read_error(error: impl Display) -> Error {
    Error::Read(error.to_string())
}

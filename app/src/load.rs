//! Reads everything the window shows about a repo.
//!
//! This is slow on big repos, so call it from a background thread.

use first_merge_core::error::Result;
use first_merge_core::model::{GuideFile, RepoSummary, StarterFile};
use first_merge_core::repo::Repo;
use std::path::Path;

/// How many of the latest commits to look at when choosing files to start with.
const STARTER_COMMITS: usize = 1000;

/// What the window shows about a repo.
#[derive(Debug)]
pub struct RepoData {
    /// Where the repo is, and what HEAD points to.
    pub summary: RepoSummary,

    /// The files to read before contributing, in the order to read them.
    pub guides: Vec<GuideFile>,

    /// Files that are good to start working on, the best first.
    pub starters: Vec<StarterFile>,
}

/// Reads one text file of the repo at `repo`. Gives `None` if it isn't there or isn't text.
pub fn load_file(repo: &Path, file: &str) -> Result<Option<String>> {
    Repo::open(repo)?.read_file(file)
}

/// Reads the repo at `path`, which can also be a folder inside it.
pub fn load(path: &Path) -> Result<RepoData> {
    let repo = Repo::open(path)?;
    Ok(RepoData {
        summary: repo.summary()?,
        guides: repo.guides()?,
        starters: repo.starter_files(STARTER_COMMITS)?,
    })
}

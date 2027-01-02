//! Plain data types that describe a git repository.
//!
//! These types hold data only. Reading git and formatting output happen elsewhere.

use std::path::PathBuf;

/// Where HEAD is pointing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeadState {
    /// The normal case: on a branch that has commits.
    Branch { name: String },

    /// A new repo with no commits yet.
    Unborn { name: String },

    /// Looking at a commit directly, not a branch.
    Detached { commit: String },
}

/// A local branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchInfo {
    /// Short name, such as `main` or `feature/login`.
    pub name: String,
}

/// Another copy of the repo that this one can fetch from, usually on a server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteInfo {
    /// The remote's name, such as `origin`.
    pub name: String,

    /// The URL to fetch from, or `None` if no URL is configured.
    pub url: Option<String>,
}

/// An overview of a repo: where it is, what HEAD points to, and its branches and remotes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoSummary {
    /// The repo's top-level folder.
    pub repo_path: PathBuf,

    /// Where HEAD is pointing.
    pub head_state: HeadState,

    /// All local branches.
    pub branches: Vec<BranchInfo>,

    /// All configured remotes. Empty if the repo has none.
    pub remotes: Vec<RemoteInfo>,
}

/// One commit in the history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitInfo {
    /// The full ID.
    pub id: String,

    /// The first few characters of the ID, enough to tell it apart from others in this repo.
    pub short_id: String,

    /// The first paragraph of the commit message, on one line.
    pub title: String,

    /// Name of the person who wrote the change.
    pub author: String,

    /// When the commit was created, in seconds since 1970-01-01 UTC.
    pub timestamp: i64,
}

/// A merge commit and what it brought in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeInfo {
    /// The merge commit itself.
    pub commit: CommitInfo,

    /// The branch that was merged in, or `None` if the commit message doesn't say.
    ///
    /// Git doesn't store this anywhere else, so an edited message can hide it.
    pub source_branch: Option<String>,

    /// How many commits the merge brought in, not counting the merge commit.
    pub commit_count: usize,
}

/// A programming language that a module can be written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Language {
    C,
    Cpp,
    Go,
    Java,
    JavaScript,
    Kotlin,
    Lua,
    Python,
    Rust,
    Shell,
    TypeScript,
}

/// A folder that is a package of its own, because it contains a file like `Cargo.toml`.
///
/// The top-level folder also counts as one, for the files that no package contains.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleInfo {
    /// The folder's path inside the repo, such as `crates/core`. Empty for the top-level folder.
    pub path: String,

    /// The languages its files are written in, the most used first. Empty if none are known.
    pub languages: Vec<Language>,

    /// How many files it has, not counting files that belong to a module inside it.
    pub file_count: usize,
}

/// A file and how often it changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hotspot {
    /// The file's path inside the repo.
    pub path: String,

    /// How many commits changed it.
    pub change_count: usize,
}

/// What a [`GuideFile`] is for. The order is the order to read them in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GuideKind {
    /// How to contribute.
    Contributing,

    /// What the project is.
    Readme,

    /// What others may do with the code.
    License,

    /// How to treat other people in the project.
    CodeOfConduct,

    /// What to write when proposing a change.
    PullRequestTemplate,
}

/// A file to read before contributing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideFile {
    /// What the file is for.
    pub kind: GuideKind,

    /// The file's path inside the repo.
    pub path: String,
}

/// A source file, with the facts that help decide whether it's a good first one to work on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StarterFile {
    /// The file's path inside the repo.
    pub path: String,

    /// How many lines it has.
    pub line_count: usize,

    /// How many of the commits that were looked at changed it.
    pub change_count: usize,

    /// Whether tests for it were found.
    pub has_tests: bool,
}

/// The original message and changed files relative to the first parent.
#[derive(Debug)]
pub struct CommitDetail {
    pub message: String,
    pub parent: Option<String>,
    pub files: Vec<ChangedFile>,
}

/// Missing blob IDs describe additions and deletions respectively.
#[derive(Debug)]
pub struct ChangedFile {
    pub path: String,
    pub before: Option<String>,
    pub after: Option<String>,
    pub submodule: bool,
}

#[derive(Debug)]
pub enum BlobText {
    Text(String),
    Binary,
    TooLarge,
}

/// A small text change and the subset of paths that look like tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmallChange {
    pub commit: CommitInfo,
    pub paths: Vec<String>,
    pub tests: Vec<String>,
    pub added: usize,
    pub removed: usize,
}

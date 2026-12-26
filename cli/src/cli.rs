use crate::format;
use clap::{Parser, Subcommand};
use first_merge_core::model::{CommitInfo, GuideKind};
use first_merge_core::repo::Repo;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Understand any repo well enough to land your first contribution.
#[derive(Parser)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Show what to read first, and which files are good to start with
    Start {
        /// The repo to look at, or any folder inside it
        #[arg(long, default_value = ".")]
        repo: PathBuf,

        /// How many files to show
        #[arg(short = 'n', long, default_value_t = 5)]
        limit: usize,
    },
    /// Show where HEAD is, plus the branches and remotes
    Info {
        /// The repo to look at, or any folder inside it
        #[arg(long, default_value = ".")]
        repo: PathBuf,
    },
    /// List the latest commits, newest first
    Log {
        /// The repo to look at, or any folder inside it
        #[arg(long, default_value = ".")]
        repo: PathBuf,

        /// How many commits to show
        #[arg(short = 'n', long, default_value_t = 10)]
        limit: usize,
    },
    /// Explain the latest merges, newest first
    Merges {
        /// The repo to look at, or any folder inside it
        #[arg(long, default_value = ".")]
        repo: PathBuf,

        /// How many merges to show
        #[arg(short = 'n', long, default_value_t = 10)]
        limit: usize,
    },
    /// List the project's modules, the biggest first
    Modules {
        /// The repo to look at, or any folder inside it
        #[arg(long, default_value = ".")]
        repo: PathBuf,

        /// How many modules to show
        #[arg(short = 'n', long, default_value_t = 20)]
        limit: usize,
    },
    /// List the files that change most often
    Hotspots {
        /// The repo to look at, or any folder inside it
        #[arg(long, default_value = ".")]
        repo: PathBuf,

        /// How many files to show
        #[arg(short = 'n', long, default_value_t = 10)]
        limit: usize,

        /// How many of the latest commits to look at
        #[arg(long, default_value_t = 1000)]
        commits: usize,
    },
    /// List the commits that changed one file, newest first
    History {
        /// The file, as a path from the repo's top-level folder
        file: String,

        /// The repo to look at, or any folder inside it
        #[arg(long, default_value = ".")]
        repo: PathBuf,

        /// How many commits to show
        #[arg(short = 'n', long, default_value_t = 10)]
        limit: usize,
    },
}

/// How many of the latest commits to look at when choosing files to start with.
const STARTER_COMMITS: usize = 1000;

/// Prints what to read before contributing to the repo at `path`, and `limit` files to start with.
pub fn start(path: &Path, limit: usize) -> anyhow::Result<()> {
    let path = std::path::absolute(path)?;
    let repo = Repo::open(&path)?;
    let guides = repo.guides()?;
    let kinds = [
        GuideKind::Contributing,
        GuideKind::Readme,
        GuideKind::License,
        GuideKind::CodeOfConduct,
        GuideKind::PullRequestTemplate,
    ];

    println!("Read these first:");
    for kind in kinds {
        let mut files = Vec::new();
        for guide in &guides {
            if guide.kind == kind {
                files.push(guide.path.clone());
            }
        }
        println!("  {}", format::guides(kind, &files));
    }

    println!();
    println!("Good files to start with:");
    let starters = repo.starter_files(STARTER_COMMITS)?;
    if starters.is_empty() {
        println!("  none found");
    }
    for file in starters.iter().take(limit) {
        println!("  {}", format::starter(file));
    }

    Ok(())
}

/// Prints an overview of the repo at `path`.
pub fn info(path: &Path) -> anyhow::Result<()> {
    let path = std::path::absolute(path)?;
    let summary = Repo::open(&path)?.summary()?;

    let mut branches = Vec::new();
    for branch in summary.branches {
        branches.push(branch.name);
    }

    println!("{:<10} : {}", "Repo", summary.repo_path.display());
    println!("{:<10} : {}", "HEAD", format::head(&summary.head_state));
    println!("{:<10} : {}", "Branches", format::short_list(&branches, 5));

    if summary.remotes.is_empty() {
        println!("{:<10} : none", "Remotes");
        return Ok(());
    }
    for remote in summary.remotes {
        let url = remote.url.unwrap_or(String::from("(no URL)"));
        println!("{:<10} : {} -> {url}", "Remotes", remote.name);
    }

    Ok(())
}

/// Prints the latest `limit` commits of the repo at `path`.
pub fn log(path: &Path, limit: usize) -> anyhow::Result<()> {
    let path = std::path::absolute(path)?;
    let commits = Repo::open(&path)?.commits(limit)?;

    if commits.is_empty() {
        println!("No commits to show.");
        return Ok(());
    }
    print_commits(&commits)
}

/// Prints the latest `limit` commits that changed `file` in the repo at `path`.
pub fn history(path: &Path, file: &str, limit: usize) -> anyhow::Result<()> {
    let path = std::path::absolute(path)?;
    let commits = Repo::open(&path)?.file_history(file, limit)?;

    if commits.is_empty() {
        println!("No commits changed {file}.");
        println!("Write the path from the repo's top-level folder, such as src/main.rs.");
        return Ok(());
    }
    print_commits(&commits)
}

/// Prints one line per commit.
fn print_commits(commits: &[CommitInfo]) -> anyhow::Result<()> {
    let now = now()?;
    for commit in commits {
        let when = format::time_ago(now.saturating_sub(commit.timestamp));
        println!(
            "{}  {when:<14}  {} ({})",
            commit.short_id, commit.title, commit.author
        );
    }

    Ok(())
}

/// Explains the latest `limit` merges of the repo at `path`.
pub fn merges(path: &Path, limit: usize) -> anyhow::Result<()> {
    let path = std::path::absolute(path)?;
    let merges = Repo::open(&path)?.merges(limit)?;
    let now = now()?;

    if merges.is_empty() {
        println!("No merge commits to show.");
        return Ok(());
    }
    for merge in merges {
        let when = format::time_ago(now.saturating_sub(merge.commit.timestamp));
        let explanation = format::merge(&merge);
        println!("{}  {when:<14}  {explanation}", merge.commit.short_id);
    }

    Ok(())
}

/// Prints the biggest `limit` modules of the repo at `path`.
pub fn modules(path: &Path, limit: usize) -> anyhow::Result<()> {
    let path = std::path::absolute(path)?;
    let modules = Repo::open(&path)?.modules()?;

    if modules.is_empty() {
        println!("No modules found.");
        return Ok(());
    }
    for module in modules.iter().take(limit) {
        println!("{}", format::module(module));
    }
    if modules.len() > limit {
        println!("...and {} more", modules.len() - limit);
    }

    Ok(())
}

/// Prints the `limit` files that changed most in the latest `commits` commits.
pub fn hotspots(path: &Path, limit: usize, commits: usize) -> anyhow::Result<()> {
    let path = std::path::absolute(path)?;
    let hotspots = Repo::open(&path)?.hotspots(commits)?;

    if hotspots.is_empty() {
        println!("No changed files found.");
    }
    for hotspot in hotspots.iter().take(limit) {
        println!("{}", format::hotspot(hotspot));
    }

    Ok(())
}

/// The current time, in seconds since 1970-01-01 UTC.
fn now() -> anyhow::Result<i64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64)
}

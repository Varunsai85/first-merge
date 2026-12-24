//! The `first-merge` terminal command.

mod format;

use clap::{Parser, Subcommand};
use first_merge_core::repo::Repo;
use std::path::{Path, PathBuf};

/// Understand any repo well enough to land your first contribution.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show where HEAD is, plus the branches and remotes
    Info {
        /// The repo to look at, or any folder inside it
        #[arg(long, default_value = ".")]
        repo: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Info { repo } => info(&repo),
    }
}

/// Prints an overview of the repo at `path`.
fn info(path: &Path) -> anyhow::Result<()> {
    let path = std::path::absolute(path)?;
    let summary = Repo::open(&path)?.summary()?;

    let mut branches = Vec::new();
    for branch in summary.branches {
        branches.push(branch.name);
    }

    println!("Repo:     {}", summary.repo_path.display());
    println!("HEAD:     {}", format::head(&summary.head_state));
    println!("Branches: {}", format::short_list(&branches, 5));

    if summary.remotes.is_empty() {
        println!("Remotes:  none");
    }
    for remote in summary.remotes {
        let url = remote.url.unwrap_or(String::from("(no URL)"));
        println!("Remote:   {} -> {url}", remote.name);
    }

    Ok(())
}

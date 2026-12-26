//! The `first-merge` terminal command.

mod cli;
mod format;

use clap::Parser;
use cli::{Cli, Command, history, hotspots, info, log, merges, modules, start};

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Start { repo, limit } => start(&repo, limit),
        Command::Info { repo } => info(&repo),
        Command::Log { repo, limit } => log(&repo, limit),
        Command::Merges { repo, limit } => merges(&repo, limit),
        Command::Modules { repo, limit } => modules(&repo, limit),
        Command::Hotspots {
            repo,
            limit,
            commits,
        } => hotspots(&repo, limit, commits),
        Command::History { file, repo, limit } => history(&repo, &file, limit),
    }
}

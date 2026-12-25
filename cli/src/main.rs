//! The `first-merge` terminal command.

mod cli;
mod format;

use clap::Parser;
use cli::{Cli, Command, info, log, merges};

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Info { repo } => info(&repo),
        Command::Log { repo, limit } => log(&repo, limit),
        Command::Merges { repo, limit } => merges(&repo, limit),
    }
}

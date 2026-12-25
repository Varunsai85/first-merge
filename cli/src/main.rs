//! The `first-merge` terminal command.

mod format;
mod cli;

use clap::Parser;
use cli::{Cli, Command, info, log};

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Info { repo } => info(&repo),
        Command::Log { repo, limit } => log(&repo, limit),
    }
}
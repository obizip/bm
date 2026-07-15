use bm::BookmarkManager;
use clap::{Parser, Subcommand};
use std::process;

#[derive(Parser)]
#[command(name = "bm", about = "Bookmark directories")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new bookmark for the current directory
    New {
        /// Unique bookmark name
        name: String,
    },
    /// Delete a bookmark by name
    Delete {
        /// Bookmark name to remove
        name: String,
    },
    /// List all bookmarks
    List,
}

fn run() -> bm::Result<()> {
    let cli = Cli::parse();

    let mut manager = BookmarkManager::load();

    match cli.command {
        Commands::New { name } => {
            manager.add(&name)?;
            manager.save()?;
        }
        Commands::Delete { name } => {
            manager.delete(&name)?;
            manager.save()?;
        }
        Commands::List => {
            for (name, path) in manager.list() {
                println!("{name}\t{path}");
            }
        }
    }
    Ok(())
}

fn main() -> process::ExitCode {
    match run() {
        Ok(()) => process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            process::ExitCode::FAILURE
        }
    }
}

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use anyhow::{Context, Result};

mod commands;
mod metadata;
mod xattr_helper;

#[derive(Parser)]
#[command(name = "file-tagger")]
#[command(version = "0.1.0")]
#[command(about = "Tag and categorize files using custom metadata", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add tags to a file
    Add {
        #[arg(short, long)]
        file: PathBuf,
        #[arg(short, long)]
        tags: String,
    },
    
    /// Remove tags from a file
    Remove {
        #[arg(short, long)]
        file: PathBuf,
        #[arg(short, long)]
        tags: String,
    },
    
    /// Search files by tags
    Search {
        #[arg(short, long)]
        tags: String,
        #[arg(short, long, default_value = ".")]
        dir: PathBuf,
    },
    
    /// List all tags on a file
    List {
        #[arg(short, long)]
        file: PathBuf,
    },
    
    /// Export tag metadata to JSON
    Export {
        #[arg(short, long)]
        file: PathBuf,
    },
    
    /// Import tag metadata from JSON
    Import {
        #[arg(short, long)]
        file: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Add { file, tags } => {
            commands::add_tags(file, tags)?;
        }
        Commands::Remove { file, tags } => {
            commands::remove_tags(file, tags)?;
        }
        Commands::Search { tags, dir } => {
            commands::search_files(tags, dir)?;
        }
        Commands::List { file } => {
            commands::list_tags(file)?;
        }
        Commands::Export { file } => {
            commands::export_metadata(file)?;
        }
        Commands::Import { file } => {
            commands::import_metadata(file)?;
        }
    }

    Ok(())
}
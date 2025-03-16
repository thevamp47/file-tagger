use std::path::PathBuf;
use clap::{Arg, App, SubCommand};

use crate::tag_manager::{TagManager, TagError};

pub fn build_cli() -> App<'static, 'static> {
    App::new("file-tagger")
        .version("0.1.0")
        .about("A CLI tool to tag and categorize files")
        .subcommand(SubCommand::with_name("add")
            .about("Add a tag to a file")
            .arg(Arg::with_name("FILE").required(true))
            .arg(Arg::with_name("TAG").required(true)))
        .subcommand(SubCommand::with_name("remove")
            .about("Remove a tag from a file")
            .arg(Arg::with_name("FILE").required(true))
            .arg(Arg::with_name("TAG").required(true)))
        .subcommand(SubCommand::with_name("list")
            .about("List all tags for a file")
            .arg(Arg::with_name("FILE").required(true)))
}

pub fn handle_add(file_path: PathBuf, tag: String) -> Result<(), TagError> {
    TagManager::add_tag(&file_path, &tag)?;
    println!("Successfully added tag '{}' to file: {}", tag, file_path.display());
    Ok(())
}

pub fn handle_remove(file_path: PathBuf, tag: String) -> Result<(), TagError> {
    TagManager::remove_tag(&file_path, &tag)?;
    println!("Successfully removed tag '{}' from file: {}", tag, file_path.display());
    Ok(())
}

pub fn handle_list(file_path: PathBuf) -> Result<(), TagError> {
    let tags = TagManager::list_tags(&file_path)?;
    
    if tags.is_empty() {
        println!("No tags found for file: {}", file_path.display());
    } else {
        println!("Tags for file {}:", file_path.display());
        for tag in tags {
            println!("- {}", tag);
        }
    }
    
    Ok(())
}
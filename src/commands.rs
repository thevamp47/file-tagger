use std::path::PathBuf;
use crate::tag_manager::{TagManager, TagError};

pub fn handle_add_tag(file_path: PathBuf, tag: String) -> Result<(), TagError> {
    TagManager::add_tag(&file_path, &tag)?;
    Ok(())
}

pub fn handle_remove_tag(file_path: PathBuf, tag: String) -> Result<(), TagError> {
    TagManager::remove_tag(&file_path, &tag)?;
    Ok(())
}

pub fn handle_list_tags(file_path: PathBuf) -> Result<Vec<String>, TagError> {
    let tags = TagManager::list_tags(&file_path)?;
    
    if tags.is_empty() {
        println!("No tags found for file: {:?}", file_path);
    } else {
        println!("Tags for file {:?}:", file_path);
        for tag in &tags {
            println!("- {}", tag);
        }
    }
    
    Ok(tags)
}
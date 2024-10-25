use crate::tag_manager::TagManager;
use std::path::PathBuf;

pub fn add_tag(file_path: PathBuf, tag: String) -> Result<(), String> {
    let mut manager = TagManager::new();
    manager.add_tag(&file_path, &tag)?;
    Ok(())
}

pub fn remove_tag(file_path: PathBuf, tag: String) -> Result<(), String> {
    let mut manager = TagManager::new();
    manager.remove_tag(&file_path, &tag)?;
    Ok(())
}

pub fn search_by_tag(tag: String) -> Result<Vec<PathBuf>, String> {
    let manager = TagManager::new();
    manager.search_files_by_tag(&tag)
}

pub fn list_tags(file_path: PathBuf) -> Result<Vec<String>, String> {
    let manager = TagManager::new();
    manager.get_tags(&file_path)
}
use crate::tag_manager::TagManager;
use std::path::PathBuf;

pub fn add_tag(file_path: PathBuf, tag: String) -> Result<(), String> {
    let mut manager = TagManager::new(file_path);
    manager.add_tag(&tag)?;
    Ok(())
}

pub fn remove_tag(file_path: PathBuf, tag: String) -> Result<(), String> {
    let mut manager = TagManager::new(file_path);
    manager.remove_tag(&tag)?;
    Ok(())
}

pub fn search_files_by_tag(tag: String, search_path: PathBuf) -> Result<Vec<PathBuf>, String> {
    if tag.trim().is_empty() {
        return Err("Tag cannot be empty".to_string());
    }
    
    let manager = TagManager::new(search_path);
    manager.search_files_by_tag(&tag)
}

pub fn export_metadata(file_path: PathBuf, export_path: PathBuf) -> Result<(), String> {
    let manager = TagManager::new(file_path);
    manager.export_metadata(export_path)?;
    Ok(())
}

pub fn import_metadata(file_path: PathBuf, import_path: PathBuf) -> Result<(), String> {
    let mut manager = TagManager::new(file_path);
    manager.import_metadata(import_path)?;
    Ok(())
}
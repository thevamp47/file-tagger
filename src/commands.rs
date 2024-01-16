use crate::tag_manager::TagManager;
use std::path::PathBuf;

pub fn search_files(tags: Vec<String>, path: PathBuf) -> Result<Vec<PathBuf>, String> {
    if tags.is_empty() {
        return Err("No tags provided for search".to_string());
    }

    let manager = TagManager::new(path);
    manager.search_by_tags(&tags)
}

pub fn add_tag(file_path: PathBuf, tag: String) -> Result<(), String> {
    let manager = TagManager::new(file_path.parent().unwrap().to_path_buf());
    manager.add_tag_to_file(&file_path, tag)
}
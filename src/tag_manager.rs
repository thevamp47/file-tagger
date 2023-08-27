use std::collections::HashSet;
use std::path::Path;
use crate::metadata::{FileMetadata, TagMetadata};

pub struct TagManager;

impl TagManager {
    pub fn add_tag(file_path: &Path, tag: &str) -> Result<(), String> {
        let mut metadata = FileMetadata::load(file_path)?;
        metadata.tags.insert(tag.to_string());
        metadata.save(file_path)?;
        Ok(())
    }

    pub fn remove_tag(file_path: &Path, tag: &str) -> Result<(), String> {
        let mut metadata = FileMetadata::load(file_path)?;
        metadata.tags.remove(tag);
        metadata.save(file_path)?;
        Ok(())
    }

    pub fn get_tags(file_path: &Path) -> Result<HashSet<String>, String> {
        let metadata = FileMetadata::load(file_path)?;
        Ok(metadata.tags)
    }

    pub fn file_has_tag(file_path: &Path, tag: &str) -> Result<bool, String> {
        let tags = Self::get_tags(file_path)?;
        Ok(tags.contains(tag))
    }
}
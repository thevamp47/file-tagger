use std::path::Path;
use std::fs;
use std::io;
use serde::{Serialize, Deserialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TagManagerError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Tag already exists")]
    TagExists,
    #[error("Tag not found")]
    TagNotFound,
    #[error("File not found")]
    FileNotFound,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct TagData {
    pub tags: Vec<String>,
}

pub struct TagManager;

impl TagManager {
    pub fn new() -> Self {
        TagManager
    }

    pub fn add_tag(&self, file_path: &Path, tag: &str) -> Result<(), TagManagerError> {
        let mut tag_data = self.load_tags(file_path)?;
        
        if tag_data.tags.contains(&tag.to_string()) {
            return Err(TagManagerError::TagExists);
        }
        
        tag_data.tags.push(tag.to_string());
        self.save_tags(file_path, &tag_data)?;
        
        Ok(())
    }

    pub fn remove_tag(&self, file_path: &Path, tag: &str) -> Result<(), TagManagerError> {
        let mut tag_data = self.load_tags(file_path)?;
        
        if let Some(pos) = tag_data.tags.iter().position(|x| x == tag) {
            tag_data.tags.remove(pos);
            self.save_tags(file_path, &tag_data)?;
            Ok(())
        } else {
            Err(TagManagerError::TagNotFound)
        }
    }

    pub fn get_tags(&self, file_path: &Path) -> Result<Vec<String>, TagManagerError> {
        let tag_data = self.load_tags(file_path)?;
        Ok(tag_data.tags)
    }

    fn load_tags(&self, file_path: &Path) -> Result<TagData, TagManagerError> {
        let metadata_path = self.get_metadata_path(file_path);
        
        if !metadata_path.exists() {
            return Ok(TagData { tags: Vec::new() });
        }
        
        let content = fs::read_to_string(&metadata_path)?;
        let tag_data: TagData = serde_json::from_str(&content)?;
        
        Ok(tag_data)
    }

    fn save_tags(&self, file_path: &Path, tag_data: &TagData) -> Result<(), TagManagerError> {
        let metadata_path = self.get_metadata_path(file_path);
        let content = serde_json::to_string_pretty(tag_data)?;
        fs::write(metadata_path, content)?;
        Ok(())
    }

    fn get_metadata_path(&self, file_path: &Path) -> std::path::PathBuf {
        let mut path = file_path.to_path_buf();
        path.set_extension("tags.json");
        path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    
    #[test]
    fn test_add_and_get_tags() {
        let file = NamedTempFile::new().unwrap();
        let path = file.path();
        let manager = TagManager::new();
        
        manager.add_tag(path, "test").unwrap();
        manager.add_tag(path, "rust").unwrap();
        
        let tags = manager.get_tags(path).unwrap();
        assert_eq!(tags.len(), 2);
        assert!(tags.contains(&"test".to_string()));
        assert!(tags.contains(&"rust".to_string()));
    }
    
    #[test]
    fn test_remove_tag() {
        let file = NamedTempFile::new().unwrap();
        let path = file.path();
        let manager = TagManager::new();
        
        manager.add_tag(path, "test").unwrap();
        manager.add_tag(path, "rust").unwrap();
        manager.remove_tag(path, "test").unwrap();
        
        let tags = manager.get_tags(path).unwrap();
        assert_eq!(tags.len(), 1);
        assert!(!tags.contains(&"test".to_string()));
        assert!(tags.contains(&"rust".to_string()));
    }
    
    #[test]
    fn test_duplicate_tag() {
        let file = NamedTempFile::new().unwrap();
        let path = file.path();
        let manager = TagManager::new();
        
        manager.add_tag(path, "test").unwrap();
        let result = manager.add_tag(path, "test");
        
        assert!(matches!(result, Err(TagManagerError::TagExists)));
    }
}
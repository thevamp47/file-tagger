use std::path::Path;
use std::fs;
use std::io;
use crate::metadata::{FileMetadata, TagError};

pub struct TagManager;

impl TagManager {
    pub fn add_tag(file_path: &Path, tag: &str) -> Result<(), TagError> {
        let mut metadata = FileMetadata::load(file_path)?;
        
        if metadata.tags.contains(&tag.to_string()) {
            return Err(TagError::TagAlreadyExists(tag.to_string()));
        }
        
        metadata.tags.push(tag.to_string());
        metadata.save(file_path)?;
        
        println!("Successfully added tag '{}' to file: {:?}", tag, file_path);
        Ok(())
    }
    
    pub fn remove_tag(file_path: &Path, tag: &str) -> Result<(), TagError> {
        let mut metadata = FileMetadata::load(file_path)?;
        
        if let Some(pos) = metadata.tags.iter().position(|x| x == tag) {
            metadata.tags.remove(pos);
            metadata.save(file_path)?;
            println!("Successfully removed tag '{}' from file: {:?}", tag, file_path);
            Ok(())
        } else {
            Err(TagError::TagNotFound(tag.to_string()))
        }
    }
    
    pub fn list_tags(file_path: &Path) -> Result<Vec<String>, TagError> {
        let metadata = FileMetadata::load(file_path)?;
        Ok(metadata.tags)
    }
}

#[derive(Debug)]
pub enum TagError {
    Io(io::Error),
    Serde(serde_json::Error),
    TagAlreadyExists(String),
    TagNotFound(String),
    MetadataNotFound,
}

impl From<io::Error> for TagError {
    fn from(err: io::Error) -> Self {
        TagError::Io(err)
    }
}

impl From<serde_json::Error> for TagError {
    fn from(err: serde_json::Error) -> Self {
        TagError::Serde(err)
    }
}
use std::path::Path;
use std::fs;
use std::io;
use serde_json;

use crate::metadata::FileMetadata;

pub struct TagManager;

impl TagManager {
    pub fn add_tag(file_path: &Path, tag: &str) -> Result<(), TagError> {
        let mut metadata = FileMetadata::load(file_path)?;
        
        if metadata.tags.contains(&tag.to_string()) {
            return Err(TagError::TagAlreadyExists(tag.to_string()));
        }
        
        metadata.tags.push(tag.to_string());
        metadata.save(file_path)?;
        
        Ok(())
    }
    
    pub fn remove_tag(file_path: &Path, tag: &str) -> Result<(), TagError> {
        let mut metadata = FileMetadata::load(file_path)?;
        
        if let Some(pos) = metadata.tags.iter().position(|x| x == tag) {
            metadata.tags.remove(pos);
            metadata.save(file_path)?;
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
    Json(serde_json::Error),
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
        TagError::Json(err)
    }
}

impl std::fmt::Display for TagError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TagError::Io(err) => write!(f, "IO error: {}", err),
            TagError::Json(err) => write!(f, "JSON error: {}", err),
            TagError::TagAlreadyExists(tag) => write!(f, "Tag '{}' already exists", tag),
            TagError::TagNotFound(tag) => write!(f, "Tag '{}' not found", tag),
            TagError::MetadataNotFound => write!(f, "No metadata found for file"),
        }
    }
}
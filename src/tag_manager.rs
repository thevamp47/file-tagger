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
    #[error("Tag not found: {0}")]
    TagNotFound(String),
    #[error("File not found: {0}")]
    FileNotFound(String),
}

#[derive(Serialize, Deserialize, Debug)]
pub struct TagData {
    pub tags: Vec<String>,
    pub categories: Vec<String>,
}

pub struct TagManager {
    metadata_dir: String,
}

impl TagManager {
    pub fn new(metadata_dir: &str) -> Self {
        TagManager {
            metadata_dir: metadata_dir.to_string(),
        }
    }

    pub fn get_metadata_path(&self, file_path: &Path) -> Result<String, TagManagerError> {
        let file_name = file_path.file_name()
            .ok_or_else(|| TagManagerError::FileNotFound(file_path.display().to_string()))?;
        
        let metadata_path = Path::new(&self.metadata_dir)
            .join(file_name)
            .with_extension("json");
        
        Ok(metadata_path.to_string_lossy().into_owned())
    }

    pub fn load_tags(&self, file_path: &Path) -> Result<TagData, TagManagerError> {
        let metadata_path = self.get_metadata_path(file_path)?;
        
        if !Path::new(&metadata_path).exists() {
            return Ok(TagData {
                tags: Vec::new(),
                categories: Vec::new(),
            });
        }

        let content = fs::read_to_string(&metadata_path)?;
        let tag_data: TagData = serde_json::from_str(&content)?;
        
        Ok(tag_data)
    }

    pub fn save_tags(&self, file_path: &Path, tags: &TagData) -> Result<(), TagManagerError> {
        let metadata_path = self.get_metadata_path(file_path)?;
        
        fs::create_dir_all(&self.metadata_dir)?;
        let content = serde_json::to_string_pretty(tags)?;
        fs::write(metadata_path, content)?;
        
        Ok(())
    }

    pub fn add_tag(&self, file_path: &Path, tag: &str) -> Result<(), TagManagerError> {
        let mut tag_data = self.load_tags(file_path)?;
        
        if !tag_data.tags.contains(&tag.to_string()) {
            tag_data.tags.push(tag.to_string());
            self.save_tags(file_path, &tag_data)?;
        }
        
        Ok(())
    }

    pub fn remove_tag(&self, file_path: &Path, tag: &str) -> Result<(), TagManagerError> {
        let mut tag_data = self.load_tags(file_path)?;
        
        if let Some(pos) = tag_data.tags.iter().position(|x| x == tag) {
            tag_data.tags.remove(pos);
            self.save_tags(file_path, &tag_data)?;
        }
        
        Ok(())
    }
}
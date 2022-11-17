use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use anyhow::{Context, Result};
use walkdir::WalkDir;

#[derive(Debug, Serialize, Deserialize)]
pub struct TagData {
    pub tags: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct FileMetadata {
    pub files: HashMap<String, TagData>,
}

impl FileMetadata {
    pub fn collect_from_directory(dir: &PathBuf) -> Result<Self> {
        let mut metadata = FileMetadata::default();

        for entry in WalkDir::new(dir)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                if let Ok(tags) = super::xattr_helper::get_tags(&entry.path().to_path_buf()) {
                    if !tags.is_empty() {
                        let path = entry.path().to_string_lossy().to_string();
                        metadata.files.insert(path, TagData { tags });
                    }
                }
            }
        }

        Ok(metadata)
    }

    pub fn apply(&self) -> Result<()> {
        for (path, tag_data) in &self.files {
            super::xattr_helper::set_tags(&PathBuf::from(path), tag_data)?;
        }
        Ok(())
    }
}
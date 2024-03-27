use std::path::{Path, PathBuf};
use std::collections::HashMap;
use std::fs;
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct TagData {
    pub tags: HashMap<String, Vec<PathBuf>>,
}

pub struct TagManager {
    data: TagData,
    data_path: PathBuf,
}

impl TagManager {
    pub fn new() -> Self {
        let data_path = PathBuf::from("tags.json");
        let data = if data_path.exists() {
            let content = fs::read_to_string(&data_path).unwrap();
            serde_json::from_str(&content).unwrap_or_else(|_| TagData {
                tags: HashMap::new(),
            })
        } else {
            TagData {
                tags: HashMap::new(),
            }
        };
        TagManager { data, data_path }
    }

    pub fn add_tag(&mut self, file_path: &Path, tag: &str) -> Result<(), String> {
        self.data.tags.entry(tag.to_string())
            .or_insert_with(Vec::new)
            .push(file_path.to_path_buf());
        self.save()?;
        Ok(())
    }

    pub fn remove_tag(&mut self, file_path: &Path, tag: &str) -> Result<(), String> {
        if let Some(files) = self.data.tags.get_mut(tag) {
            if let Some(pos) = files.iter().position(|p| p == file_path) {
                files.remove(pos);
                if files.is_empty() {
                    self.data.tags.remove(tag);
                }
                self.save()?;
            }
        }
        Ok(())
    }

    pub fn search_files_by_tag(&self, tag: &str) -> Result<Vec<PathBuf>, String> {
        Ok(self.data.tags.get(tag).cloned().unwrap_or_default())
    }

    pub fn get_tags(&self, file_path: &Path) -> Result<Vec<String>, String> {
        let mut tags = Vec::new();
        for (tag, files) in &self.data.tags {
            if files.contains(&file_path.to_path_buf()) {
                tags.push(tag.clone());
            }
        }
        Ok(tags)
    }

    fn save(&self) -> Result<(), String> {
        let content = serde_json::to_string_pretty(&self.data)
            .map_err(|e| e.to_string())?;
        fs::write(&self.data_path, content).map_err(|e| e.to_string())?;
        Ok(())
    }
}
use std::path::{Path, PathBuf};
use std::collections::HashMap;
use std::fs;
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct TagData {
    pub files: HashMap<String, Vec<String>>,
}

pub struct TagManager {
    tag_data: TagData,
    data_path: PathBuf,
}

impl TagManager {
    pub fn new() -> Self {
        let data_path = dirs::data_dir().expect("Unable to find data directory")
            .join("file-tagger")
            .join("tags.json");
        
        if !data_path.exists() {
            fs::create_dir_all(data_path.parent().unwrap()).expect("Failed to create data directory");
            let initial_data = TagData { files: HashMap::new() };
            let serialized = serde_json::to_string(&initial_data).unwrap();
            fs::write(&data_path, serialized).expect("Failed to write initial tag data");
        }
        
        let content = fs::read_to_string(&data_path).expect("Failed to read tag data");
        let tag_data: TagData = serde_json::from_str(&content).expect("Failed to parse tag data");
        
        TagManager { tag_data, data_path }
    }
    
    pub fn add_tag(&mut self, file_path: &Path, tag: &str) -> Result<(), String> {
        let file_key = file_path.to_string_lossy().to_string();
        
        let entry = self.tag_data.files.entry(file_key).or_insert_with(Vec::new);
        if !entry.contains(&tag.to_string()) {
            entry.push(tag.to_string());
            self.save()?;
        }
        Ok(())
    }
    
    pub fn remove_tag(&mut self, file_path: &Path, tag: &str) -> Result<(), String> {
        let file_key = file_path.to_string_lossy().to_string();
        
        if let Some(tags) = self.tag_data.files.get_mut(&file_key) {
            if let Some(pos) = tags.iter().position(|x| x == tag) {
                tags.remove(pos);
                if tags.is_empty() {
                    self.tag_data.files.remove(&file_key);
                }
                self.save()?;
            }
        }
        Ok(())
    }
    
    pub fn get_tags(&self, file_path: &Path) -> Result<Vec<String>, String> {
        let file_key = file_path.to_string_lossy().to_string();
        Ok(self.tag_data.files.get(&file_key).cloned().unwrap_or_default())
    }
    
    pub fn search_files_by_tag(&self, tag: &str) -> Result<Vec<PathBuf>, String> {
        let mut results = Vec::new();
        
        for (file_path, tags) in &self.tag_data.files {
            if tags.contains(&tag.to_string()) {
                results.push(PathBuf::from(file_path));
            }
        }
        
        Ok(results)
    }
    
    fn save(&self) -> Result<(), String> {
        let serialized = serde_json::to_string(&self.tag_data)
            .map_err(|e| format!("Failed to serialize tag data: {}", e))?;
        
        fs::write(&self.data_path, serialized)
            .map_err(|e| format!("Failed to write tag data: {}", e))?;
        
        Ok(())
    }
}
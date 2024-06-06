use serde::{Serialize, Deserialize};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use crate::tag_manager::TagManager;

#[derive(Serialize, Deserialize, Debug)]
pub struct Metadata {
    pub file_path: String,
    pub tags: Vec<String>,
}

impl Metadata {
    pub fn new(file_path: String, tags: Vec<String>) -> Self {
        Metadata { file_path, tags }
    }

    pub fn export_to_json(&self, output_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(self)?;
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(output_path)?;
        file.write_all(json.as_bytes())?;
        Ok(())
    }

    pub fn import_from_json(input_path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let mut file = File::open(input_path)?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;
        let metadata: Metadata = serde_json::from_str(&contents)?;
        Ok(metadata)
    }
}

pub fn export_all_metadata(tag_manager: &TagManager, output_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(output_dir)?;
    
    for (file_path, tags) in tag_manager.get_all_tags() {
        let metadata = Metadata::new(file_path.clone(), tags.clone());
        let file_name = Path::new(&file_path)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned() + ".json";
        let output_path = output_dir.join(file_name);
        metadata.export_to_json(&output_path)?;
    }
    
    Ok(())
}

pub fn import_all_metadata(tag_manager: &mut TagManager, input_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    for entry in std::fs::read_dir(input_dir)? {
        let entry = entry?;
        let path = entry.path();
        
        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            let metadata = Metadata::import_from_json(&path)?;
            tag_manager.add_tags(&metadata.file_path, &metadata.tags)?;
        }
    }
    
    Ok(())
}
use std::path::{Path, PathBuf};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use serde::{Serialize, Deserialize};
use std::error::Error;
use std::collections::HashSet;

#[derive(Serialize, Deserialize, Debug)]
pub struct TagMetadata {
    pub tags: HashSet<String>,
}

impl TagMetadata {
    pub fn new() -> Self {
        TagMetadata {
            tags: HashSet::new(),
        }
    }
    
    pub fn add_tag(&mut self, tag: &str) {
        self.tags.insert(tag.to_string());
    }
    
    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.remove(tag);
    }
    
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.contains(tag)
    }
}

pub struct FileTagger {
    file_path: PathBuf,
    metadata: TagMetadata,
}

impl FileTagger {
    pub fn new(file_path: PathBuf) -> Result<Self, Box<dyn Error>> {
        let metadata = if file_path.exists() {
            Self::load_metadata(&file_path)?
        } else {
            TagMetadata::new()
        };
        
        Ok(FileTagger {
            file_path,
            metadata,
        })
    }
    
    fn metadata_path(&self) -> PathBuf {
        let mut path = self.file_path.clone();
        path.set_extension("tags.json");
        path
    }
    
    fn load_metadata(file_path: &Path) -> Result<TagMetadata, Box<dyn Error>> {
        let metadata_path = {
            let mut path = file_path.to_path_buf();
            path.set_extension("tags.json");
            path
        };
        
        if metadata_path.exists() {
            let mut file = File::open(metadata_path)?;
            let mut contents = String::new();
            file.read_to_string(&mut contents)?;
            let metadata: TagMetadata = serde_json::from_str(&contents)?;
            Ok(metadata)
        } else {
            Ok(TagMetadata::new())
        }
    }
    
    pub fn save_metadata(&self) -> Result<(), Box<dyn Error>> {
        let metadata_path = self.metadata_path();
        let json = serde_json::to_string_pretty(&self.metadata)?;
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(metadata_path)?;
        file.write_all(json.as_bytes())?;
        Ok(())
    }
    
    pub fn add_tags(&mut self, tags: &[String]) -> Result<(), Box<dyn Error>> {
        for tag in tags {
            self.metadata.add_tag(tag);
        }
        self.save_metadata()
    }
    
    pub fn remove_tags(&mut self, tags: &[String]) -> Result<(), Box<dyn Error>> {
        for tag in tags {
            self.metadata.remove_tag(tag);
        }
        self.save_metadata()
    }
    
    pub fn has_tag(&self, tag: &str) -> Result<bool, Box<dyn Error>> {
        Ok(self.metadata.has_tag(tag))
    }
}
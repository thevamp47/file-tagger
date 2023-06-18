use std::path::PathBuf;
use crate::metadata::{TagMetadata, FileTagger};
use std::error::Error;

pub fn add_tag(file_path: PathBuf, tags: Vec<String>) -> Result<(), Box<dyn Error>> {
    let mut file_tagger = FileTagger::new(file_path)?;
    file_tagger.add_tags(&tags)?;
    Ok(())
}

pub fn remove_tag(file_path: PathBuf, tags: Vec<String>) -> Result<(), Box<dyn Error>> {
    let mut file_tagger = FileTagger::new(file_path)?;
    file_tagger.remove_tags(&tags)?;
    Ok(())
}

pub fn search_files_by_tag(tag: String, search_path: PathBuf) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut results = Vec::new();
    
    if search_path.is_dir() {
        for entry in std::fs::read_dir(search_path)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() {
                let file_tagger = FileTagger::new(path.clone())?;
                if file_tagger.has_tag(&tag)? {
                    results.push(path);
                }
            }
        }
    } else if search_path.is_file() {
        let file_tagger = FileTagger::new(search_path.clone())?;
        if file_tagger.has_tag(&tag)? {
            results.push(search_path);
        }
    }
    
    Ok(results)
}
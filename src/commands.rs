use crate::tag_manager::TagManager;
use crate::metadata::FileMetadata;
use std::path::PathBuf;
use std::error::Error;

pub fn add_tag(file_path: PathBuf, tag: String) -> Result<(), Box<dyn Error>> {
    let mut metadata = FileMetadata::load_or_create(&file_path)?;
    metadata.add_tag(tag);
    metadata.save()?;
    Ok(())
}

pub fn remove_tag(file_path: PathBuf, tag: String) -> Result<(), Box<dyn Error>> {
    let mut metadata = FileMetadata::load_or_create(&file_path)?;
    metadata.remove_tag(&tag);
    metadata.save()?;
    Ok(())
}

pub fn search_files_by_tag(tag: String, base_path: PathBuf) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    if tag.is_empty() {
        return Ok(Vec::new());
    }
    
    let tag_manager = TagManager::new(base_path);
    tag_manager.search_files_by_tag(&tag)
}

pub fn export_metadata(file_path: PathBuf, output_path: PathBuf) -> Result<(), Box<dyn Error>> {
    let metadata = FileMetadata::load_or_create(&file_path)?;
    metadata.export(&output_path)?;
    Ok(())
}

pub fn import_metadata(file_path: PathBuf, input_path: PathBuf) -> Result<(), Box<dyn Error>> {
    let mut metadata = FileMetadata::load_or_create(&file_path)?;
    metadata.import(&input_path)?;
    metadata.save()?;
    Ok(())
}
use crate::metadata::{FileMetadata, TagData};
use crate::xattr_helper::{get_tags, set_tags};
use anyhow::{Context, Result};
use std::path::PathBuf;
use walkdir::WalkDir;

pub fn add_tags(file: &PathBuf, tags: &str) -> Result<()> {
    let mut current_tags = get_tags(file)?;
    let new_tags: Vec<String> = tags
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    current_tags.extend(new_tags);
    current_tags.sort();
    current_tags.dedup();

    let tag_data = TagData { tags: current_tags };
    set_tags(file, &tag_data)?;

    println!("Added tags to {:?}", file);
    Ok(())
}

pub fn remove_tags(file: &PathBuf, tags: &str) -> Result<()> {
    let mut current_tags = get_tags(file)?;
    let tags_to_remove: Vec<String> = tags
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    current_tags.retain(|tag| !tags_to_remove.contains(tag));

    let tag_data = TagData { tags: current_tags };
    set_tags(file, &tag_data)?;

    println!("Removed tags from {:?}", file);
    Ok(())
}

pub fn search_files(tags: &str, dir: &PathBuf) -> Result<()> {
    let search_tags: Vec<String> = tags
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if search_tags.is_empty() {
        return Ok(());
    }

    println!("Searching for files with tags: {:?}", search_tags);

    for entry in WalkDir::new(dir)
        .follow_links(true)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            if let Ok(file_tags) = get_tags(&entry.path().to_path_buf()) {
                if search_tags.iter().all(|tag| file_tags.contains(tag)) {
                    println!("{}", entry.path().display());
                }
            }
        }
    }

    Ok(())
}

pub fn list_tags(file: &PathBuf) -> Result<()> {
    let tags = get_tags(file)?;
    println!("Tags for {:?}:", file);
    for tag in tags {
        println!("- {}", tag);
    }
    Ok(())
}

pub fn export_metadata(file: &PathBuf) -> Result<()> {
    let metadata = FileMetadata::collect_from_directory(&std::env::current_dir()?)?;
    let json = serde_json::to_string_pretty(&metadata)?;
    std::fs::write(file, json)?;
    println!("Exported metadata to {:?}", file);
    Ok(())
}

pub fn import_metadata(file: &PathBuf) -> Result<()> {
    let json = std::fs::read_to_string(file)?;
    let metadata: FileMetadata = serde_json::from_str(&json)?;
    metadata.apply()?;
    println!("Imported metadata from {:?}", file);
    Ok(())
}
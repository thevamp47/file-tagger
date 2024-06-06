use std::path::PathBuf;
use crate::tag_manager::TagManager;
use crate::metadata::{export_all_metadata, import_all_metadata};

pub fn handle_export_command(tag_manager: &TagManager, output_dir: PathBuf) -> Result<(), String> {
    export_all_metadata(tag_manager, &output_dir)
        .map_err(|e| format!("Failed to export metadata: {}", e))
}

pub fn handle_import_command(tag_manager: &mut TagManager, input_dir: PathBuf) -> Result<(), String> {
    import_all_metadata(tag_manager, &input_dir)
        .map_err(|e| format!("Failed to import metadata: {}", e))
}
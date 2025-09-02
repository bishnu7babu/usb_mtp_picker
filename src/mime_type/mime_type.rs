use std::fs;

use infer;
use walkdir::DirEntry;

use crate::copy_files::copy::copy_file;

pub fn check_file_mime(entry: DirEntry, label: String) -> Result<(), Box<dyn std::error::Error>> {
    let path = entry.path();

    if let Ok(data) = fs::read(path) {
        if infer::is_image(&data) {
            copy_file(&path, label, "image")?;
        } else if infer::is_archive(&data) {
            copy_file(&path, label, "archive")?;
        } else if infer::is_document(&data) {
            copy_file(&path, label, "document")?;
        } else if infer::is_video(&data) {
            copy_file(&path, label, "video")?;
        } else if infer::is_audio(&data) {
            copy_file(&path, label, "audio")?;
        } else if infer::is_book(&data) {
            copy_file(&path, label, "book")?;
        }
    }

    Ok(())
}

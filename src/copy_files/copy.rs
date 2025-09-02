use std::fs;
use std::fs::copy;
use std::path::Path;
use std::path::PathBuf;

pub fn copy_file(
    src_path: &Path,
    label: String,
    folder_name: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let dest = format!("/keeper/{}", label);

    let full_path = full_dest_path(src_path, dest, folder_name)?;

    copy(src_path, full_path)?;

    Ok(())
}

fn full_dest_path(
    src_path: &Path,
    dest: String,
    folder_name: &str,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let full_dest = format!("{}/{}", dest, folder_name);

    let dest_dir = PathBuf::from(full_dest);
    if !dest_dir.exists() {
        fs::create_dir_all(&dest_dir)?;
    }
    let dest_path = dest_dir.join(src_path.file_name().unwrap());

    Ok(dest_path)
}

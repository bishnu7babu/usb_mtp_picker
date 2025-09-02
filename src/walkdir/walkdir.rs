use chrono::Utc;
use rayon::ThreadPoolBuilder;
use rayon::prelude::*;
use std::fs::create_dir_all;
use std::path::Path;
use std::process::exit;
use walkdir::WalkDir;

use crate::mime_type::mime_type::check_file_mime;

pub async fn walk_dir(root: String, mut label: String) -> Result<(), Box<dyn std::error::Error>> {
    if label.is_empty() {
        label = format!("label-{}", Utc::now().date_naive().to_string());
    }

    let dest = format!("/keeper/{}", label);

    let dest_dir = Path::new(&dest);
    if !dest_dir.exists() {
        create_dir_all(dest_dir)?;
    };

    // Initialize rayon thread pool (once per program is enough)
    ThreadPoolBuilder::new().num_threads(4).build_global().ok();

    let entries: Vec<_> = WalkDir::new(root)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .collect();

    entries.par_iter().for_each(|entry| {
        let _ = check_file_mime(entry.clone(), label.clone());
    });

    exit(0);
}

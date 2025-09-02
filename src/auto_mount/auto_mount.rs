use nix::mount::{MsFlags, mount};

pub async fn auto_mount(
    device: &str,
    mountpoint: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    // Create mount point

    std::fs::create_dir_all(mountpoint)?;

    // Try different filesystems
    let filesystems: [&'static str; 4] = ["vfat", "exfat", "ntfs", "ext4"];

    for fs in filesystems {
        match mount(
            Some(device),
            mountpoint,
            Some(fs),
            MsFlags::empty(),
            Some("uid=1000,gid=1000"),
        ) {
            Ok(_) => return Ok(true),
            Err(_) => continue,
        }
    }

    Err("Failed to mount with any supported filesystem".into())
}

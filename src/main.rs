use std::process::exit;
use std::env;

mod auto_mount;
mod copy_files;
mod hot_key;
mod mime_type;
mod mount_loc;
mod walkdir;
mod mtp_handle;

use crate::auto_mount::auto_mount::auto_mount;
use crate::hot_key::communicate_with_keys::handle_event;
use crate::mount_loc::mountpoint::check_mountpoint;
use crate::mtp_handle::mtp_mount::auto_mount_mtp;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    let args:Vec<String> = env::args().collect();
    let device_type = &args[1];

    match device_type.as_str() {
        "usb" => {

            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

            let usb_path = "/run/media".to_string();
            let user_name = "shadow".to_string();

            // check the usb is mounted or not if not then It will collect the data like ysb name and label.
            let (mount, name, label) = check_mountpoint().await?;

            let mountpoint = format!("{}/{}/{}", usb_path, user_name, label);

            let clone_name = name.clone();

            let path_dev = format!("/dev/{}", clone_name.as_str());

            if mount.is_empty() {
                // mount the usb with given info.
                let is_mounted = auto_mount(&path_dev.as_str(), mountpoint.as_str()).await?;

                // check usb is mounted
                if is_mounted == true {
                    // walk_dir(&mountpoint, label).await?;
                    handle_event(mountpoint, label)?;
                }
            } else {
                eprintln!("usb already mounted");
                exit(1);
            }
        }

        "mtp" => {
            auto_mount_mtp().await;
        }

        _ => {
            exit(1);
        }
    }














    

    Ok(())
}
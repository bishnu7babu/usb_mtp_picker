use std::process::Command;
use std::fs;
use std::env;
use std::path::Path;

pub async fn auto_mount_mtp() -> Result<(), Box<dyn std::error::Error>> {
    // Run `mtp-detect` and capture output
    let output = Command::new("mtp-detect")
        .output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Extract phone model
    let model = stdout
        .lines()
        .find(|line| line.contains("Model:"))
        .map(|line| line.replace("Model:", "").trim().to_string())
        .unwrap_or("UnknownPhone".to_string());

    // Mountpoint: ~/Android/<Model>
    let home = env::var("HOME")?;
    let mountpoint = format!("{}/Android/{}", home, model);

    if !Path::new(&mountpoint).exists() {
        fs::create_dir_all(&mountpoint)?;
    }

    // Spawn jmtpfs in background (don’t wait)
    let child = Command::new("jmtpfs")
        .arg(&mountpoint)
        .spawn()?;  // <-- do not .wait() or .status()

    println!("Mounted {} at {}", model, mountpoint);
    println!("jmtpfs PID: {}", child.id());

    Ok(())
}

use std::process::Command;

pub async fn check_mountpoint() -> Result<(String, String, String), Box<dyn std::error::Error>> {
    let output = Command::new("lsblk")
        .args(["-J", "-o", "NAME,TRAN,UUID,MOUNTPOINT,LABEL"])
        .output()?;

    let data = str::from_utf8(&output.stdout)?;
    let parsed: serde_json::Value = serde_json::from_str(data)?;

    if let Some(blockdevices) = parsed["blockdevices"].as_array() {
        for dev in blockdevices {
            if dev["tran"] == "usb" {
                if let Some(children) = dev["children"].as_array() {
                    for child in children {
                        let mount = child["mountpoint"].as_str().unwrap_or("").to_string();
                        let name = child["name"].as_str().unwrap_or("").to_string();
                        let label = child["label"].as_str().unwrap_or("").to_string();
                        return Ok((mount, name, label));
                    }
                }
            }
        }
    }
    Err("No usb device found".into())
}

use rdev::{Event, EventType, Key, listen};
use std::sync::{Arc, Mutex};
use tokio::runtime::Runtime;

use crate::walkdir::walkdir::walk_dir;

pub fn handle_event(
    root: String,
    label: String,
) -> Result<(), Box<dyn std::error::Error + 'static>> {
    // Track modifier states
    let ctrl_pressed = Arc::new(Mutex::new(false));
    let f11_pressed = Arc::new(Mutex::new(false));

    let ctrl_ref = ctrl_pressed.clone();
    let f11_ref = f11_pressed.clone();

    let root_arc = Arc::new(root);
    let label_arc = Arc::new(label);

    let rt = Runtime::new()?;

    listen(move |event: Event| match event.event_type {
        EventType::KeyPress(Key::ControlLeft) | EventType::KeyPress(Key::ControlRight) => {
            *ctrl_ref.lock().unwrap() = true;
        }
        EventType::KeyRelease(Key::ControlLeft) | EventType::KeyRelease(Key::ControlRight) => {
            *ctrl_ref.lock().unwrap() = false;
        }
        EventType::KeyPress(Key::F11) => {
            *f11_ref.lock().unwrap() = true;

            if *ctrl_ref.lock().unwrap() && *f11_ref.lock().unwrap() {
                println!("Hidden function");
                let root_clone = Arc::clone(&root_arc);
                let label_clone = Arc::clone(&label_arc);
                rt.spawn(async move {
                    walk_dir((*root_clone).clone(), (*label_clone).clone())
                        .await
                        .unwrap();
                });
            }
        }
        EventType::KeyRelease(Key::F11) => {
            *f11_ref.lock().unwrap() = false;
        }
        _ => {}
    })
    .expect("Could not listen to events");

    Ok(())
}

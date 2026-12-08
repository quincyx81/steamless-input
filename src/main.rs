use evdev::{Device, EventSummary, KeyCode};

fn main() -> std::io::Result<()> {
    let Some(path) = std::env::args().nth(1) else {
        // no argument: list everything that looks like a keyboard
        for (path, dev) in evdev::enumerate() {
            let is_kbd = dev
                .supported_keys()
                .is_some_and(|k| k.contains(KeyCode::KEY_A));
            if is_kbd {
                println!("{}  {}", path.display(), dev.name().unwrap_or("?"));
            }
        }
        return Ok(());
    };

    let mut device = Device::open(path)?;
    println!("Press keys, Esc to quit");

    loop {
        for event in device.fetch_events()? {
            if let EventSummary::Key(_, key, value) = event.destructure() {
                let state = match value {
                    0 => "released",
                    1 => "pressed",
                    _ => "repeat",
                };
                println!("{key:?} {state}");

                if key == KeyCode::KEY_ESC && value == 1 {
                    return Ok(());
                }
            }
        }
    }
}

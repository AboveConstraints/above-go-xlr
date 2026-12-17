// Above: press a keyboard shortcut (used by the "PressShortcut" button action).
//
// Shortcut format: keys joined with '+', modifiers first, e.g. "ctrl+shift+space",
// "alt+f9", "meta+h". Single characters are typed as-is ("ctrl+k").

use anyhow::{Result, anyhow, bail};
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use log::{debug, warn};
use std::thread;

fn parse_key(name: &str) -> Result<Key> {
    let lower = name.trim().to_lowercase();
    let key = match lower.as_str() {
        "ctrl" | "control" => Key::Control,
        "shift" => Key::Shift,
        "alt" | "option" => Key::Alt,
        "meta" | "win" | "super" | "cmd" | "command" => Key::Meta,
        "space" => Key::Space,
        "enter" | "return" => Key::Return,
        "tab" => Key::Tab,
        "esc" | "escape" => Key::Escape,
        "backspace" => Key::Backspace,
        "delete" | "del" => Key::Delete,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        "up" => Key::UpArrow,
        "down" => Key::DownArrow,
        "left" => Key::LeftArrow,
        "right" => Key::RightArrow,
        "f1" => Key::F1,
        "f2" => Key::F2,
        "f3" => Key::F3,
        "f4" => Key::F4,
        "f5" => Key::F5,
        "f6" => Key::F6,
        "f7" => Key::F7,
        "f8" => Key::F8,
        "f9" => Key::F9,
        "f10" => Key::F10,
        "f11" => Key::F11,
        "f12" => Key::F12,
        other => {
            let mut chars = other.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Key::Unicode(c),
                _ => bail!("Unknown key '{}'", name),
            }
        }
    };
    Ok(key)
}

pub fn parse_shortcut(shortcut: &str) -> Result<Vec<Key>> {
    let keys: Vec<Key> = shortcut
        .split('+')
        .filter(|part| !part.trim().is_empty())
        .map(parse_key)
        .collect::<Result<_>>()?;
    if keys.is_empty() {
        bail!("Empty shortcut");
    }
    Ok(keys)
}

/// Press and release the shortcut. Runs on its own thread so it never blocks the device loop.
pub fn press_shortcut(shortcut: &str) -> Result<()> {
    let keys = parse_shortcut(shortcut)?;
    let label = shortcut.to_owned();

    thread::spawn(move || {
        let result = (|| -> Result<()> {
            let mut enigo = Enigo::new(&Settings::default()).map_err(|e| anyhow!("{:?}", e))?;
            for key in &keys {
                enigo
                    .key(*key, Direction::Press)
                    .map_err(|e| anyhow!("{:?}", e))?;
            }
            for key in keys.iter().rev() {
                enigo
                    .key(*key, Direction::Release)
                    .map_err(|e| anyhow!("{:?}", e))?;
            }
            Ok(())
        })();

        match result {
            Ok(()) => debug!("Pressed shortcut {}", label),
            Err(e) => warn!("Couldn't press shortcut {}: {}", label, e),
        }
    });
    Ok(())
}

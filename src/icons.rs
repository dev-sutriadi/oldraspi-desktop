//! Application icons for the Start menu. No image library is needed: an icon is 16x16 ARGB pixels,
//! little endian (1024 bytes). An application ships its own as `<data dir>/rdesk/icons/<Icon=>.argb`;
//! the Ruztpi applications that predate this are embedded, with the artwork in `assets/icons`.

use std::cell::RefCell;
use std::path::PathBuf;

const BYTES: usize = 16 * 16 * 4;

thread_local! {
    /// Icons read from disk; their indexes follow the embedded ones and stay valid.
    static LOADED: RefCell<Vec<(String, [u8; BYTES])>> = const { RefCell::new(Vec::new()) };
}

macro_rules! icons {
    ($($cmd:literal => $file:literal),* $(,)?) => {
        const ICONS: &[(&str, &[u8])] =
            &[$(($cmd, include_bytes!(concat!("../assets/icons/", $file, "-16.argb")))),*];
    };
}

icons! {
    "rdesk" => "desktop",
    "rfm" => "fileman",
    "rcalc" => "calc",
    "rterm" => "terminal",
    "rcontrol" => "cpanel",
    "rpv" => "picview",
    "rpad" => "editor",
    "rbrowse" => "browser",
    "rsol" => "solitaire",
    "rblocks" => "blocks",
    "rmberry" => "marberry",
}

/// Index of the icon belonging to a command, which may be given with its path.
pub fn find(command: &str) -> Option<usize> {
    let name = command.rsplit('/').next()?;
    ICONS.iter().position(|i| i.0 == name)
}

/// Index of the icon that an application ships under this name, if it does.
pub fn load(name: &str, data_dirs: &[PathBuf]) -> Option<usize> {
    if name.contains('/') {
        return None;
    }
    let file = format!("{name}.argb");
    let bytes: [u8; BYTES] = data_dirs.iter().find_map(|d| {
        let path = d.join("rdesk/icons").join(&file);
        // Only a regular file of the right size is read.
        path.metadata().ok().filter(|m| m.is_file() && m.len() == BYTES as u64)?;
        std::fs::read(path).ok()?.try_into().ok()
    })?;
    LOADED.with_borrow_mut(|all| {
        let at = match all.iter().position(|i| i.0 == name) {
            Some(at) => at,
            None => {
                all.push((name.to_string(), bytes));
                all.len() - 1
            }
        };
        all[at].1 = bytes;
        Some(ICONS.len() + at)
    })
}

/// The 16x16 ARGB pixels of one icon.
pub fn pixels(index: usize) -> [u32; 256] {
    let decode = |bytes: &[u8]| {
        let mut out = [0; 256];
        for (o, b) in out.iter_mut().zip(bytes.as_chunks::<4>().0) {
            *o = u32::from_le_bytes(*b);
        }
        out
    };
    match ICONS.get(index) {
        Some(i) => decode(i.1),
        None => LOADED.with_borrow(|all| decode(&all[index - ICONS.len()].1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_16_by_16_and_found_by_path() {
        assert!(ICONS.iter().all(|i| i.1.len() == 16 * 16 * 4));
        assert_eq!(find("/usr/bin/rfm"), find("rfm"));
        assert!(find("rfm").is_some());
        assert_eq!(find("xterm"), None);
    }

    #[test]
    fn an_application_can_ship_its_own_icon() {
        let dir = std::env::temp_dir().join(format!("rdesk-icons-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("rdesk/icons")).unwrap();
        std::fs::write(dir.join("rdesk/icons/new.argb"), [7; BYTES]).unwrap();
        std::fs::write(dir.join("rdesk/icons/short.argb"), [7; 3]).unwrap();
        let dirs = [dir.clone()];
        let i = load("new", &dirs).unwrap();
        assert_eq!(pixels(i)[255], 0x0707_0707);
        assert_eq!(load("new", &dirs), Some(i));
        assert_eq!(load("short", &dirs), None);
        assert_eq!(load("../new", &dirs), None);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

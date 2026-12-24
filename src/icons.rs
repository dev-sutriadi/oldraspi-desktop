//! Ruztpi application icons for the Start menu, embedded so no image library is needed.
//! The artwork is in `assets/icons`.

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
    "rtris" => "blocks",
    "rmberry" => "marberry",
}

/// Index of the icon belonging to a command, which may be given with its path.
pub fn find(command: &str) -> Option<usize> {
    let name = command.rsplit('/').next()?;
    ICONS.iter().position(|i| i.0 == name)
}

/// The 16x16 ARGB pixels of one icon.
pub fn pixels(index: usize) -> [u32; 256] {
    let mut out = [0; 256];
    for (o, b) in out.iter_mut().zip(ICONS[index].1.chunks_exact(4)) {
        *o = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    }
    out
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
}

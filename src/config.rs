//! Settings and interface language.

use crate::apps;

pub struct Config {
    pub terminal: Vec<String>,
    pub logout: Vec<String>,
    pub reboot: Vec<String>,
    pub poweroff: Vec<String>,
    /// Command for the Print Screen key; empty leaves the key alone.
    pub screenshot: Vec<String>,
    /// Command for Alt+Print Screen (the active window only).
    pub screenshot_window: Vec<String>,
    /// Command for Ctrl+Print Screen (a rectangle chosen with the mouse).
    pub screenshot_area: Vec<String>,
    /// Command for a click on the clock; empty leaves the click alone.
    pub calendar: Vec<String>,
    /// Command for "set date and time" in the clock's menu; empty removes the menu.
    pub datetime: Vec<String>,
    /// Two-letter interface language: "id" (default) or "en".
    pub lang: &'static str,
    /// The clock shows 1 to 12 with AM and PM, as chosen under Regional in the Control Panel.
    pub hours12: bool,
}

impl Config {
    pub fn load() -> Self {
        let lang = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
            .unwrap_or_default();
        let words = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        let mut c = Config {
            terminal: words("xterm"),
            logout: words("icesh logout"),
            // sudo asks for the password in the terminal, so no root rights are handed out.
            reboot: words("xterm -e sudo reboot"),
            poweroff: words("xterm -e sudo poweroff"),
            screenshot: words("rpaint --screenshot"),
            screenshot_window: words("rpaint --screenshot --window"),
            screenshot_area: words("rpaint --screenshot --area"),
            calendar: words("rclock --calendar"),
            datetime: words("rcontrol datetime"),
            lang: if lang.starts_with("en") { "en" } else { "id" },
            hours12: false,
        };
        let user = std::env::var("XDG_CONFIG_HOME")
            .ok()
            .filter(|v| !v.is_empty())
            .or_else(|| std::env::var("HOME").ok().map(|h| h + "/.config"));
        if let Some(d) = &user {
            let region = std::fs::read_to_string(format!("{d}/ruztpi/region.conf")).unwrap_or_default();
            c.hours12 = hours12(&region);
        }
        c.read("/etc/xdg/rdesk/rdesk.conf");
        if let Some(d) = user {
            c.read(&format!("{d}/rdesk/rdesk.conf"));
        }
        c
    }

    fn read(&mut self, path: &str) {
        if let Ok(text) = std::fs::read_to_string(path) {
            self.apply(&text, path);
        }
    }

    fn apply(&mut self, text: &str, path: &str) {
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (k, v) = line.split_once('=').unwrap_or((line, ""));
            let slot = match k.trim() {
                "terminal" => &mut self.terminal,
                "logout" => &mut self.logout,
                "reboot" => &mut self.reboot,
                "poweroff" => &mut self.poweroff,
                "screenshot" => &mut self.screenshot,
                "screenshot_window" => &mut self.screenshot_window,
                "screenshot_area" => &mut self.screenshot_area,
                "calendar" => &mut self.calendar,
                "datetime" => &mut self.datetime,
                _ => {
                    eprintln!("rdesk: {path}: unknown setting: {line}");
                    continue;
                }
            };
            // These can be switched off with an empty value.
            if v.trim().is_empty() && matches!(k.trim(), "screenshot" | "screenshot_window" | "screenshot_area" | "calendar" | "datetime") {
                slot.clear();
                continue;
            }
            match apps::split_exec(v.trim(), "") {
                Some(argv) => *slot = argv,
                None => eprintln!("rdesk: {path}: bad command: {line}"),
            }
        }
    }

    pub fn tr(&self, id: &'static str, en: &'static str) -> &'static str {
        if self.lang == "en" { en } else { id }
    }
}

/// Whether the regional settings file asks for a 12-hour clock.
fn hours12(region: &str) -> bool {
    region.lines().filter_map(|l| l.split_once('=')).any(|(k, v)| k.trim() == "hours" && v.trim() == "12")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_file_chooses_the_clock() {
        assert!(hours12("region = en-US\nhours = 12\n"));
        assert!(!hours12("hours = 24") && !hours12(""));
    }

    #[test]
    fn settings_override_defaults_and_bad_lines_are_ignored() {
        let mut c = Config::load();
        c.apply("# x\nterminal = st -f \"a b\"\nnope=1\nreboot=\n", "test");
        assert_eq!(c.terminal, ["st", "-f", "a b"]);
        assert!(!c.reboot.is_empty());
        c.apply("screenshot = scrot -s", "test");
        assert_eq!(c.screenshot, ["scrot", "-s"]);
        c.apply("screenshot =", "test");
        assert!(c.screenshot.is_empty());
        c.apply("screenshot_window =", "test");
        assert!(c.screenshot_window.is_empty());
        c.apply("screenshot_area = maim -s", "test");
        assert_eq!(c.screenshot_area, ["maim", "-s"]);
        c.apply("calendar =\ndatetime = foo -d", "test");
        assert!(c.calendar.is_empty());
        assert_eq!(c.datetime, ["foo", "-d"]);
    }
}

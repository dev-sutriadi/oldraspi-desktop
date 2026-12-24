//! Application discovery from freedesktop.org desktop entries.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub name: String,
    pub argv: Vec<String>,
    pub terminal: bool,
    pub category: usize,
    /// The `Icon=` name of the desktop entry.
    pub icon: Option<String>,
}

impl App {
    /// Full command line, inside a terminal if the application needs one.
    pub fn command(&self, terminal: &[String]) -> Vec<String> {
        if self.terminal { in_terminal(terminal, &self.argv) } else { self.argv.clone() }
    }
}

pub fn in_terminal(terminal: &[String], argv: &[String]) -> Vec<String> {
    let dash_e = ["-e".to_string()];
    terminal.iter().chain(&dash_e).chain(argv).cloned().collect()
}

/// Menu folders as (Indonesian, English, matching main categories), in menu order.
pub const CATEGORIES: [(&str, &str, &[&str]); 9] = [
    ("Pemrograman", "Development", &["Development"]),
    ("Pengaturan", "Settings", &["Settings"]),
    ("Sistem", "System", &["System"]),
    ("Permainan", "Games", &["Game"]),
    ("Grafis", "Graphics", &["Graphics"]),
    ("Internet", "Internet", &["Network"]),
    ("Multimedia", "Multimedia", &["AudioVideo", "Audio", "Video"]),
    ("Perkantoran", "Office", &["Office"]),
    ("Aksesori", "Accessories", &["Utility"]),
];
/// Index used for applications without a known category.
pub const OTHER: usize = CATEGORIES.len();

/// Application directories, most important first.
pub fn dirs() -> Vec<PathBuf> {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let home = env("XDG_DATA_HOME")
        .or_else(|| env("HOME").map(|h| h + "/.local/share"));
    let system = env("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    home.iter()
        .map(String::as_str)
        .chain(system.split(':').filter(|s| !s.is_empty()))
        .map(|d| Path::new(d).join("applications"))
        .collect()
}

/// Modification times, used to notice newly installed packages without polling.
pub fn stamp(dirs: &[PathBuf]) -> Vec<Option<SystemTime>> {
    dirs.iter().map(|d| d.metadata().and_then(|m| m.modified()).ok()).collect()
}

pub fn scan(dirs: &[PathBuf], lang: &str) -> Vec<App> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for dir in dirs {
        let Ok(rd) = std::fs::read_dir(dir) else { continue };
        for e in rd.flatten() {
            let path = e.path();
            if path.extension().is_none_or(|x| x != "desktop") || !seen.insert(e.file_name()) {
                continue;
            }
            let Ok(raw) = std::fs::read(&path) else { continue };
            if let Some((app, try_exec)) = parse(&String::from_utf8_lossy(&raw), lang) {
                if installed(try_exec.as_deref().unwrap_or(&app.argv[0])) {
                    out.push(app);
                }
            }
        }
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

pub fn installed(cmd: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let ok = |p: &Path| p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    if cmd.contains('/') {
        return ok(Path::new(cmd));
    }
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| ok(&d.join(cmd))))
}

/// Parse one entry. Returns the application and its TryExec, or None if it must not be shown.
fn parse(text: &str, lang: &str) -> Option<(App, Option<String>)> {
    let mut in_entry = false;
    let (mut name, mut local, mut exec, mut try_exec) = (None, None, None, None);
    let (mut terminal, mut is_app, mut cats) = (false, false, String::new());
    let mut icon = None;
    let local_key = format!("Name[{lang}]");
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "Type" => is_app = v == "Application",
            "Name" => name = Some(unescape(v)),
            "Exec" => exec = Some(unescape(v)),
            "TryExec" => try_exec = Some(unescape(v)).filter(|s| !s.is_empty()),
            "Terminal" => terminal = v == "true",
            "Categories" => cats = v.to_string(),
            "Icon" => icon = Some(unescape(v)).filter(|s| !s.is_empty()),
            "NoDisplay" | "Hidden" if v == "true" => return None,
            // Entries meant for one particular desktop are not for us.
            "OnlyShowIn" if !v.is_empty() => return None,
            _ if k == local_key => local = Some(unescape(v)),
            _ => {}
        }
    }
    let name = local.or(name).filter(|n| !n.is_empty())?;
    let argv = split_exec(&exec?, &name)?;
    if !is_app {
        return None;
    }
    let category = CATEGORIES
        .iter()
        .position(|c| cats.split(';').any(|x| c.2.contains(&x)))
        .unwrap_or(OTHER);
    Some((App { name, argv, terminal, category, icon }, try_exec))
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('s') => out.push(' '),
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            Some(o) => out.extend(['\\', o]),
            None => out.push('\\'),
        }
    }
    out
}

/// Split an Exec value into an argument vector, dropping file field codes.
/// No shell is involved. Returns None for an empty or badly quoted command.
pub fn split_exec(s: &str, name: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut started = false;
    let mut quoted = false;
    let mut it = s.chars();
    while let Some(c) = it.next() {
        match c {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            '\\' if quoted => cur.push(it.next()?),
            ' ' | '\t' if !quoted => {
                if started {
                    out.push(std::mem::take(&mut cur));
                    started = false;
                }
            }
            '%' if !quoted => match it.next()? {
                '%' => {
                    cur.push('%');
                    started = true;
                }
                'c' => {
                    cur.push_str(name);
                    started = true;
                }
                _ => {}
            },
            _ => {
                cur.push(c);
                started = true;
            }
        }
    }
    if quoted {
        return None;
    }
    if started {
        out.push(cur);
    }
    out.first().is_some_and(|c| !c.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exec_is_split_without_a_shell() {
        let v = |s| split_exec(s, "My App");
        assert_eq!(v("rfm %U").unwrap(), ["rfm"]);
        assert_eq!(v(r#""/opt/a b/x" --t "say \"hi\"" 100%%"#).unwrap(), ["/opt/a b/x", "--t", "say \"hi\"", "100%"]);
        assert_eq!(v("x --title %c ; rm").unwrap(), ["x", "--title", "My App", ";", "rm"]);
        assert_eq!(v(r#"a "" b"#).unwrap(), ["a", "", "b"]);
        assert!(v("\"open").is_none());
        assert!(v("%U").is_none());
    }

    #[test]
    fn entries_are_parsed() {
        let t = "[Desktop Entry]\nType=Application\nName=Files\nName[id]=Berkas\nExec=rfm %F\nCategories=GTK;Utility;\n[Desktop Action x]\nName=No\nExec=no\n";
        let (a, _) = parse(t, "id").unwrap();
        assert_eq!((a.name.as_str(), a.argv.len(), a.category), ("Berkas", 1, 8));
        assert_eq!(parse(t, "en").unwrap().0.name, "Files");
        assert!(parse(&t.replace("Type=Application", "Type=Link"), "id").is_none());
        assert!(parse(&t.replace("Name=Files", "Name=Files\nNoDisplay=true"), "id").is_none());
        assert!(parse("garbage\n=\n[", "id").is_none());
    }
}

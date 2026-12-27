//! The "Run" dialog.

use crate::apps;
use crate::asroot;
use crate::config::Config;
use crate::draw::*;
use crate::menu::{draw_glyph, Glyph};
use crate::x::{Res, X};
use std::path::Path;
use x11rb::protocol::xproto::*;

const W: i32 = 360;
const H: i32 = 170;
const FIELD: Rect = Rect { x: 58, y: 48, w: W - 70, h: 22 };
const CHECK: Rect = Rect { x: 58, y: 76, w: W - 70, h: 18 };
const ADMIN: Rect = Rect { x: 58, y: 96, w: W - 70, h: 18 };
const HISTORY: usize = 20;
const MAX_LEN: usize = 1024;

#[derive(Clone, Copy, PartialEq)]
enum Focus {
    Field,
    Check,
    Admin,
    Ok,
    Cancel,
}

const ORDER: [Focus; 5] = [Focus::Field, Focus::Check, Focus::Admin, Focus::Ok, Focus::Cancel];

/// What a key does here.
pub enum Input {
    Char(char),
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    Up,
    Down,
    Tab(bool),
    Enter,
    Escape,
}

pub enum Answer {
    Stay,
    Cancel,
    /// Command to start.
    Run(Vec<String>),
}

pub struct RunBox {
    pub win: Window,
    canvas: Canvas,
    text: Vec<char>,
    cursor: usize,
    /// The whole text is selected, so typing replaces it.
    selected: bool,
    terminal: bool,
    /// Start it with root rights, after asking for the password.
    admin: bool,
    focus: Focus,
    error: Option<String>,
    /// Position while browsing the history; its length means the text being typed.
    recall: usize,
}

fn button(f: Focus) -> Rect {
    Rect::new(W - if f == Focus::Ok { 176 } else { 92 }, H - 34, 76, 24)
}

impl RunBox {
    pub fn open(x: &X, f: &mut Fonts, cfg: &Config, history: &[String], bottom: i32) -> Res<Self> {
        // Above the Start button, as on NT. The frame takes the remaining room.
        let r = Rect::new(8, (bottom - H - 40).max(0), W, H);
        let win = x.dialog(r, cfg.tr("Jalankan", "Run"))?;
        let text: Vec<char> = history.last().map(|s| s.chars().collect()).unwrap_or_default();
        let mut b = RunBox {
            win,
            canvas: Canvas::new(W, H),
            cursor: text.len(),
            selected: !text.is_empty(),
            text,
            terminal: false,
            admin: false,
            focus: Focus::Field,
            error: None,
            recall: history.len(),
        };
        b.draw(f, cfg);
        Ok(b)
    }

    fn draw(&mut self, f: &mut Fonts, cfg: &Config) {
        let c = &mut self.canvas;
        c.fill(Rect::new(0, 0, W, H), FACE);
        draw_glyph(c, 18, 13, Glyph::Run);
        let help = [
            cfg.tr("Ketik nama program, folder, dokumen, atau", "Type the name of a program, folder, document,"),
            cfg.tr("alamat web yang ingin dibuka.", "or web address to open."),
        ];
        for (i, l) in help.iter().enumerate() {
            f.text(c, FIELD.x, 10 + 15 * i as i32, l, false, DARK);
        }
        f.text(c, 12, FIELD.y + 4, cfg.tr("Buka:", "Open:"), false, DARK);

        c.pressed(FIELD);
        c.fill(Rect::new(FIELD.x + 1, FIELD.y + 1, FIELD.w - 2, FIELD.h - 2), LIGHT);
        c.sunken(FIELD);
        // Scroll so that the cursor stays visible.
        let room = FIELD.w - 10;
        let widths: Vec<i32> = self.text.iter().map(|&ch| f.width(ch.encode_utf8(&mut [0; 4]), false)).collect();
        let before = |a: usize, b: usize| widths[a..b].iter().sum::<i32>();
        let mut first = 0;
        while before(first, self.cursor) > room {
            first += 1;
        }
        let mut last = self.text.len();
        while before(first, last) > room {
            last -= 1;
        }
        let shown: String = self.text[first..last].iter().collect();
        let (tx, ty) = (FIELD.x + 5, FIELD.y + 4);
        let marked = self.selected && self.focus == Focus::Field;
        if marked {
            c.fill(Rect::new(tx, FIELD.y + 3, before(first, last), FIELD.h - 6), HILITE);
        }
        f.text(c, tx, ty, &shown, false, if marked { LIGHT } else { DARK });
        if self.focus == Focus::Field && !self.selected {
            c.fill(Rect::new(tx + before(first, self.cursor), FIELD.y + 4, 1, FIELD.h - 8), DARK);
        }

        let boxes = [
            (Focus::Check, CHECK, self.terminal, cfg.tr("Jalankan di terminal", "Run in a terminal")),
            (Focus::Admin, ADMIN, self.admin, cfg.tr("Jalankan sebagai root (administrator)", "Run as root (administrator)")),
        ];
        for (focus, at, on, label) in boxes {
            let mark = Rect::new(at.x, at.y + 2, 13, 13);
            c.pressed(mark);
            c.fill(Rect::new(mark.x + 2, mark.y + 2, 9, 9), LIGHT);
            if on {
                let tick = ["      #", "     ##", "#   ###", "## ### ", "#####  ", " ###   ", "  #    "];
                c.art(mark.x + 3, mark.y + 3, &tick, &[(b'#', DARK)]);
            }
            f.text(c, at.x + 19, at.y + 2, label, false, DARK);
            if self.focus == focus {
                let w = f.width(label, false);
                c.dotted(Rect::new(at.x + 17, at.y + 1, w + 4, 16));
            }
        }

        if let Some(e) = &self.error {
            let e = f.fit(e, false, W - 24);
            f.text(c, 12, ADMIN.y + 20, &e, false, 0xa00000);
        }
        for (b, l) in [(Focus::Ok, "OK"), (Focus::Cancel, cfg.tr("Batal", "Cancel"))] {
            let r = button(b);
            // Enter presses the button in the black frame.
            let default = if self.focus == Focus::Cancel { Focus::Cancel } else { Focus::Ok };
            c.button(r, b == default);
            let w = f.width(l, false);
            f.text(c, r.x + (r.w - w) / 2, r.y + 5, l, false, DARK);
            if self.focus == b {
                c.dotted(Rect::new(r.x + 4, r.y + 4, r.w - 8, r.h - 8));
            }
        }
    }

    pub fn expose(&self, x: &X) -> Res<()> {
        x.put(self.win, &self.canvas, Rect::new(0, 0, W, H))
    }

    fn redraw(&mut self, x: &X, f: &mut Fonts, cfg: &Config) -> Res<Answer> {
        self.draw(f, cfg);
        self.expose(x)?;
        Ok(Answer::Stay)
    }

    pub fn show_error(&mut self, x: &X, f: &mut Fonts, cfg: &Config, e: String) -> Res<()> {
        self.error = Some(e);
        self.focus = Focus::Field;
        self.selected = true;
        self.redraw(x, f, cfg).map(|_| ())
    }

    /// Replace the field. The dialog is redrawn by the next `show_error`.
    pub fn set_text(&mut self, text: &str) {
        self.text = text.chars().collect();
        self.cursor = self.text.len();
        self.selected = true;
    }

    pub fn text(&self) -> String {
        self.text.iter().collect()
    }

    pub fn click(&mut self, x: &X, f: &mut Fonts, cfg: &Config, list: &[apps::App], p: (i32, i32)) -> Res<Answer> {
        if button(Focus::Cancel).contains(p.0, p.1) {
            return Ok(Answer::Cancel);
        }
        if button(Focus::Ok).contains(p.0, p.1) {
            return self.accept(x, f, cfg, list);
        }
        if CHECK.contains(p.0, p.1) {
            self.focus = Focus::Check;
            self.terminal = !self.terminal;
        } else if ADMIN.contains(p.0, p.1) {
            self.focus = Focus::Admin;
            self.admin = !self.admin;
        } else if FIELD.contains(p.0, p.1) {
            self.focus = Focus::Field;
            self.selected = false;
            self.cursor = self.text.len();
        }
        self.redraw(x, f, cfg)
    }

    pub fn key(
        &mut self,
        x: &X,
        f: &mut Fonts,
        cfg: &Config,
        list: &[apps::App],
        history: &[String],
        k: Input,
    ) -> Res<Answer> {
        match k {
            Input::Escape => return Ok(Answer::Cancel),
            Input::Enter if self.focus == Focus::Cancel => return Ok(Answer::Cancel),
            Input::Enter => return self.accept(x, f, cfg, list),
            Input::Tab(back) => {
                let i = ORDER.iter().position(|&o| o == self.focus).unwrap_or(0);
                self.focus = ORDER[(i + if back { ORDER.len() - 1 } else { 1 }) % ORDER.len()];
            }
            Input::Char(' ') if self.focus == Focus::Check => self.terminal = !self.terminal,
            Input::Char(' ') if self.focus == Focus::Admin => self.admin = !self.admin,
            Input::Char(' ') if self.focus == Focus::Ok => return self.accept(x, f, cfg, list),
            Input::Char(' ') if self.focus == Focus::Cancel => return Ok(Answer::Cancel),
            k if self.focus == Focus::Field => self.edit(k, history),
            _ => {}
        }
        self.redraw(x, f, cfg)
    }

    fn edit(&mut self, k: Input, history: &[String]) {
        let selected = std::mem::take(&mut self.selected);
        self.error = None;
        match k {
            Input::Char(_) | Input::Backspace | Input::Delete if selected => {
                self.text.clear();
                self.cursor = 0;
                if let Input::Char(c) = k {
                    self.insert(c);
                }
            }
            Input::Char(c) => self.insert(c),
            Input::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                self.text.remove(self.cursor);
            }
            Input::Delete if self.cursor < self.text.len() => {
                self.text.remove(self.cursor);
            }
            Input::Left => self.cursor = self.cursor.saturating_sub(1),
            Input::Right => self.cursor = (self.cursor + 1).min(self.text.len()),
            Input::Home => self.cursor = 0,
            Input::End => self.cursor = self.text.len(),
            Input::Up | Input::Down if !history.is_empty() => {
                self.recall = match k {
                    Input::Up => self.recall.saturating_sub(1),
                    _ => (self.recall + 1).min(history.len()),
                };
                self.text = history.get(self.recall).map(|s| s.chars().collect()).unwrap_or_default();
                self.cursor = self.text.len();
            }
            _ => {}
        }
    }

    fn insert(&mut self, c: char) {
        if self.text.len() < MAX_LEN {
            self.text.insert(self.cursor, c);
            self.cursor += 1;
        }
    }

    fn accept(&mut self, x: &X, f: &mut Fonts, cfg: &Config, list: &[apps::App]) -> Res<Answer> {
        let home = std::env::var("HOME").unwrap_or_default();
        match resolve(&self.text(), &home, self.terminal, &cfg.terminal, list) {
            Ok(argv) if self.admin => Ok(Answer::Run(asroot::wrap(argv))),
            Ok(argv) => Ok(Answer::Run(argv)),
            Err(None) => Ok(Answer::Stay),
            Err(Some(what)) => {
                let e = format!("{} \"{what}\"", cfg.tr("Tidak dapat menemukan", "Cannot find"));
                self.show_error(x, f, cfg, e)?;
                Ok(Answer::Stay)
            }
        }
    }
}

/// Remember a command, most recent last and without repeats.
pub fn remember(history: &mut Vec<String>, cmd: String) {
    history.retain(|h| *h != cmd);
    history.push(cmd);
    if history.len() > HISTORY {
        history.remove(0);
    }
}

/// Turn what was typed into a command. Err holds what could not be found, or None for empty input.
fn resolve(
    text: &str,
    home: &str,
    terminal: bool,
    term: &[String],
    list: &[apps::App],
) -> Result<Vec<String>, Option<String>> {
    let text = text.trim();
    if text.is_empty() {
        return Err(None);
    }
    let expand = |s: &str| match s.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => format!("{home}{rest}"),
        _ => s.to_string(),
    };
    let open = |what: String| Ok(vec!["xdg-open".to_string(), what]);
    let web = ["http://", "https://", "www."].iter().any(|p| text.starts_with(p));
    if web && !text.contains(' ') {
        return open(if text.starts_with("www.") { format!("http://{text}") } else { text.into() });
    }
    // Folders and documents may contain spaces without quotes.
    let whole = expand(text);
    if whole.contains('/') && Path::new(&whole).exists() && !apps::installed(&whole) {
        return open(whole);
    }
    let argv = apps::split_exec(&text.replace('%', "%%"), "").ok_or_else(|| Some(text.to_string()))?;
    let argv: Vec<String> = argv.iter().map(|a| expand(a)).collect();
    if !apps::installed(&argv[0]) {
        // The name shown in the menu works too.
        let app = list.iter().find(|a| a.name.eq_ignore_ascii_case(text));
        return app.map(|a| a.command(term)).ok_or(Some(argv[0].clone()));
    }
    let known = list.iter().any(|a| a.terminal && a.argv[0] == argv[0]);
    Ok(if terminal || known { apps::in_terminal(term, &argv) } else { argv })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn go(text: &str, terminal: bool) -> Result<Vec<String>, Option<String>> {
        let list = [apps::App { name: "Berkas Saya".into(), argv: vec!["sh".into()], terminal: false, category: 0, icon: None }];
        resolve(text, "/usr", terminal, &["xterm".to_string()], &list)
    }

    #[test]
    fn typed_text_becomes_a_command() {
        assert_eq!(go("  ", false), Err(None));
        assert_eq!(go("sh -c \"a b\" 100%", false).unwrap(), ["sh", "-c", "a b", "100%"]);
        assert_eq!(go("sh", true).unwrap(), ["xterm", "-e", "sh"]);
        assert_eq!(go("~", false).unwrap(), ["xdg-open", "/usr"]);
        assert_eq!(go("~/bin", false).unwrap(), ["xdg-open", "/usr/bin"]);
        assert_eq!(go("/etc/passwd", false).unwrap(), ["xdg-open", "/etc/passwd"]);
        assert_eq!(go("www.example.org", false).unwrap(), ["xdg-open", "http://www.example.org"]);
        assert_eq!(go("berkas saya", false).unwrap(), ["sh"]);
        assert_eq!(go("tidak-ada-xyz a", false), Err(Some("tidak-ada-xyz".into())));
        assert_eq!(go("\"sh", false), Err(Some("\"sh".into())));
    }

    #[test]
    fn history_has_no_repeats_and_is_bounded() {
        let mut h = Vec::new();
        for i in 0..50 {
            remember(&mut h, i.to_string());
        }
        remember(&mut h, "40".into());
        assert_eq!((h.len(), h.last().unwrap().as_str()), (HISTORY, "40"));
        assert_eq!(h.iter().filter(|s| *s == "40").count(), 1);
    }
}

//! Cascading popup menus.

use crate::draw::*;
use crate::x::{Res, X};
use std::rc::Rc;
use x11rb::protocol::xproto::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Glyph {
    /// A Ruztpi application icon, see `icons`.
    Icon(usize),
    None,
    Folder,
    App,
    Terminal,
    Power,
    Run,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum WinOp {
    Restore,
    Minimize,
    Maximize,
    Close,
}

#[derive(Clone)]
pub enum Action {
    Separator,
    /// Shown but not selectable.
    Disabled,
    Sub(Rc<Vec<Item>>),
    Run(Vec<String>),
    Exit,
    /// Open the Run dialog.
    Ask,
    /// Open the date and time settings.
    DateTime,
    Window(Window, WinOp),
    /// Type with this keyboard layout from now on.
    Layout(usize),
}

#[derive(Clone)]
pub struct Item {
    pub label: String,
    pub glyph: Glyph,
    pub action: Action,
}

impl Item {
    pub fn new(label: impl Into<String>, glyph: Glyph, action: Action) -> Self {
        Item { label: label.into(), glyph, action }
    }
    pub fn separator() -> Self {
        Item::new("", Glyph::None, Action::Separator)
    }
    fn selectable(&self) -> bool {
        !matches!(self.action, Action::Separator | Action::Disabled)
    }
    fn height(&self) -> i32 {
        if matches!(self.action, Action::Separator) { 8 } else { ROW }
    }
}

const ROW: i32 = 22;
const EDGE: i32 = 3;
const BANNER: i32 = 22;

struct Level {
    win: Window,
    r: Rect,
    items: Rc<Vec<Item>>,
    /// First visible item, for menus taller than the screen.
    top: usize,
    sel: Option<usize>,
    canvas: Canvas,
    banner: bool,
}

impl Level {
    fn x0(&self) -> i32 {
        EDGE + if self.banner { BANNER } else { 0 }
    }

    /// Visible items with their rectangles inside the window.
    fn rows(&self) -> impl Iterator<Item = (usize, Rect)> + '_ {
        let mut y = EDGE;
        let (x, w, bottom) = (self.x0(), self.r.w - self.x0() - EDGE, self.r.h - EDGE);
        self.items.iter().enumerate().skip(self.top).map_while(move |(i, it)| {
            let r = Rect::new(x, y, w, it.height());
            y += r.h;
            (y <= bottom).then_some((i, r))
        })
    }

    fn last_visible(&self) -> usize {
        self.rows().last().map_or(0, |r| r.0)
    }

    fn draw(&mut self, f: &mut Fonts) {
        let full = Rect::new(0, 0, self.r.w, self.r.h);
        let mut c = std::mem::replace(&mut self.canvas, Canvas::new(1, 1));
        c.fill(full, FACE);
        c.popup(full);
        if self.banner {
            c.fill(Rect::new(EDGE, EDGE, BANNER - 1, self.r.h - 2 * EDGE), SHADOW);
            f.text_up(&mut c, EDGE + 4, self.r.h - EDGE - 6, "Ruztpi", LIGHT);
        }
        for (i, r) in self.rows() {
            let it = &self.items[i];
            if matches!(it.action, Action::Separator) {
                c.groove(r.x + 1, r.y + 3, r.w - 2);
                continue;
            }
            let on = self.sel == Some(i);
            if on {
                c.fill(r, HILITE);
            }
            let fg = if on { LIGHT } else { DARK };
            draw_glyph(&mut c, r.x + 4, r.y + 3, it.glyph);
            let (tx, ty) = (r.x + 26, r.y + (ROW - LINE_H) / 2);
            if matches!(it.action, Action::Disabled) {
                f.text(&mut c, tx + 1, ty + 1, &it.label, false, LIGHT);
                f.text(&mut c, tx, ty, &it.label, false, SHADOW);
            } else {
                let label = f.fit(&it.label, false, r.w - 26 - 16);
                f.text(&mut c, tx, ty, &label, false, fg);
            }
            if matches!(it.action, Action::Sub(_)) {
                c.arrow(r.x + r.w - 10, r.y + 7, fg);
            }
        }
        // Marks at the right edge show that there is more above or below.
        let x = self.r.w - 14;
        for i in 0..4 {
            if self.top > 0 {
                c.fill(Rect::new(x + 3 - i, EDGE + i, 2 * i + 1, 1), DARK);
            }
            if self.last_visible() + 1 < self.items.len() {
                c.fill(Rect::new(x + 3 - i, self.r.h - EDGE - 1 - i, 2 * i + 1, 1), DARK);
            }
        }
        self.canvas = c;
    }
}

pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Escape,
}

pub enum Outcome {
    Stay,
    Close,
    Do(Action),
}

/// An open menu and its submenus. The caller holds the pointer and keyboard grabs.
pub struct Menu {
    levels: Vec<Level>,
    /// Area that menus may cover, from the top-left corner.
    screen: (i32, i32),
}

impl Menu {
    /// Open with the bottom-left corner at `(x, bottom)`.
    pub fn open(
        x: &X,
        f: &mut Fonts,
        items: Vec<Item>,
        at: (i32, i32),
        screen: (i32, i32),
        banner: bool,
    ) -> Res<Self> {
        let mut m = Menu { levels: Vec::new(), screen };
        m.push(x, f, Rc::new(items), |_, h| (at.0, at.1 - h), banner)?;
        Ok(m)
    }

    fn push(
        &mut self,
        x: &X,
        f: &mut Fonts,
        items: Rc<Vec<Item>>,
        place: impl Fn(i32, i32) -> (i32, i32),
        banner: bool,
    ) -> Res<()> {
        let widest = items.iter().map(|i| f.width(&i.label, false)).max().unwrap_or(0);
        let extra = 2 * EDGE + if banner { BANNER } else { 0 };
        let w = (widest + 26 + 18).clamp(120, 280) + extra;
        let h = (items.iter().map(Item::height).sum::<i32>() + 2 * EDGE).min(self.screen.1);
        let (px, py) = place(w, h);
        let r = Rect::new(
            px.min(self.screen.0 - w).max(0),
            py.min(self.screen.1 - h).max(0),
            w,
            h,
        );
        let win = x.window(r, true, EventMask::NO_EVENT)?;
        let mut l = Level { win, r, items, top: 0, sel: None, canvas: Canvas::new(w, h), banner };
        l.draw(f);
        x.conn.map_window(win)?;
        self.levels.push(l);
        Ok(())
    }

    pub fn close(self, x: &X) -> Res<()> {
        for l in &self.levels {
            x.conn.destroy_window(l.win)?;
        }
        Ok(())
    }

    pub fn expose(&self, x: &X, win: Window) -> Res<()> {
        match self.levels.iter().find(|l| l.win == win) {
            Some(l) => x.put(win, &l.canvas, Rect::new(0, 0, l.r.w, l.r.h)),
            None => Ok(()),
        }
    }

    fn truncate(&mut self, x: &X, n: usize) -> Res<()> {
        while self.levels.len() > n {
            if let Some(l) = self.levels.pop() {
                x.conn.destroy_window(l.win)?;
            }
        }
        Ok(())
    }

    fn select(&mut self, x: &X, f: &mut Fonts, li: usize, sel: Option<usize>) -> Res<()> {
        let l = &mut self.levels[li];
        if l.sel == sel {
            return Ok(());
        }
        l.sel = sel;
        if let Some(s) = sel {
            l.top = l.top.min(s);
            while l.last_visible() < s {
                l.top += 1;
            }
        }
        l.draw(f);
        x.put(l.win, &l.canvas, Rect::new(0, 0, l.r.w, l.r.h))
    }

    fn hit(&self, px: i32, py: i32) -> Option<(usize, Option<usize>)> {
        let li = self.levels.iter().rposition(|l| l.r.contains(px, py))?;
        let l = &self.levels[li];
        let row = l
            .rows()
            .find(|(i, r)| r.contains(px - l.r.x, py - l.r.y) && l.items[*i].selectable())
            .map(|r| r.0);
        Some((li, row))
    }

    pub fn at_top(&self) -> bool {
        self.levels.len() == 1
    }

    /// The program entry under the pointer: its label, glyph and command.
    pub fn program_at(&self, px: i32, py: i32) -> Option<(String, Glyph, Vec<String>)> {
        let (li, Some(row)) = self.hit(px, py)? else { return None };
        let item = &self.levels[li].items[row];
        let Action::Run(argv) = &item.action else { return None };
        Some((item.label.clone(), item.glyph, argv.clone()))
    }

    pub fn contains(&self, px: i32, py: i32) -> bool {
        self.hit(px, py).is_some()
    }

    /// Highlight the item under the pointer. Returns true if a submenu should follow shortly.
    pub fn hover(&mut self, x: &X, f: &mut Fonts, px: i32, py: i32) -> Res<bool> {
        let Some((li, Some(row))) = self.hit(px, py) else { return Ok(false) };
        if self.levels[li].sel == Some(row) {
            return Ok(false);
        }
        self.select(x, f, li, Some(row))?;
        Ok(true)
    }

    /// Bring submenus in line with the highlighted item once the pointer has rested.
    pub fn settle(&mut self, x: &X, f: &mut Fonts, px: i32, py: i32) -> Res<()> {
        if let Some((li, Some(row))) = self.hit(px, py) {
            self.truncate(x, li + 1)?;
            self.open_sub(x, f, li, row)?;
        }
        Ok(())
    }

    fn open_sub(&mut self, x: &X, f: &mut Fonts, li: usize, row: usize) -> Res<bool> {
        let l = &self.levels[li];
        let Action::Sub(items) = &l.items[row].action else { return Ok(false) };
        let items = items.clone();
        let y = l.r.y + l.rows().find(|r| r.0 == row).map_or(0, |r| r.1.y) - EDGE;
        let (left, right, sw) = (l.r.x, l.r.x + l.r.w - EDGE, self.screen.0);
        self.push(x, f, items, |w, _| (if right + w <= sw { right } else { left - w + EDGE }, y), false)?;
        Ok(true)
    }

    pub fn click(&mut self, x: &X, f: &mut Fonts, px: i32, py: i32) -> Res<Outcome> {
        let Some((li, row)) = self.hit(px, py) else { return Ok(Outcome::Close) };
        let Some(row) = row else { return Ok(Outcome::Stay) };
        self.select(x, f, li, Some(row))?;
        self.activate(x, f, li, row)
    }

    fn activate(&mut self, x: &X, f: &mut Fonts, li: usize, row: usize) -> Res<Outcome> {
        self.truncate(x, li + 1)?;
        if self.open_sub(x, f, li, row)? {
            return Ok(Outcome::Stay);
        }
        Ok(Outcome::Do(self.levels[li].items[row].action.clone()))
    }

    pub fn wheel(&mut self, x: &X, f: &mut Fonts, px: i32, py: i32, down: bool) -> Res<()> {
        let Some((li, _)) = self.hit(px, py) else { return Ok(()) };
        let l = &mut self.levels[li];
        if down && l.last_visible() + 1 < l.items.len() {
            l.top += 1;
        } else if !down && l.top > 0 {
            l.top -= 1;
        } else {
            return Ok(());
        }
        l.sel = None;
        l.draw(f);
        x.put(l.win, &l.canvas, Rect::new(0, 0, l.r.w, l.r.h))?;
        self.truncate(x, li + 1)
    }

    /// Jump to the next item starting with a letter, and open it if it is the only one.
    pub fn letter(&mut self, x: &X, f: &mut Fonts, ch: char) -> Res<Outcome> {
        let li = self.levels.len() - 1;
        let l = &self.levels[li];
        let same = |i: &Item| i.selectable() && i.label.chars().next().is_some_and(|c| c.to_lowercase().eq(ch.to_lowercase()));
        let n = l.items.len();
        let from = l.sel.map_or(0, |s| s + 1);
        let Some(row) = (0..n).map(|d| (from + d) % n).find(|&i| same(&l.items[i])) else {
            return Ok(Outcome::Stay);
        };
        let only = l.items.iter().filter(|i| same(i)).count() == 1;
        self.select(x, f, li, Some(row))?;
        if only { self.key(x, f, Key::Enter) } else { Ok(Outcome::Stay) }
    }

    pub fn key(&mut self, x: &X, f: &mut Fonts, k: Key) -> Res<Outcome> {
        let li = self.levels.len() - 1;
        let sel = self.levels[li].sel;
        match k {
            Key::Up | Key::Down => {
                let next = step(&self.levels[li].items, sel, matches!(k, Key::Down));
                self.select(x, f, li, next)?;
            }
            Key::Right | Key::Enter => {
                let Some(row) = sel else { return Ok(Outcome::Stay) };
                let is_sub = matches!(self.levels[li].items[row].action, Action::Sub(_));
                if is_sub || matches!(k, Key::Enter) {
                    let out = self.activate(x, f, li, row)?;
                    if is_sub {
                        let first = step(&self.levels[li + 1].items, None, true);
                        self.select(x, f, li + 1, first)?;
                    }
                    return Ok(out);
                }
            }
            Key::Left if li > 0 => self.truncate(x, li)?,
            Key::Left => {}
            Key::Escape if li > 0 => self.truncate(x, li)?,
            Key::Escape => return Ok(Outcome::Close),
        }
        Ok(Outcome::Stay)
    }
}

/// Next selectable item, wrapping around.
fn step(items: &[Item], from: Option<usize>, down: bool) -> Option<usize> {
    let n = items.len();
    let start = from.unwrap_or(if down { n.checked_sub(1)? } else { 0 });
    (1..=n)
        .map(|d| if down { (start + d) % n } else { (start + n - d % n) % n })
        .find(|&i| items[i].selectable())
}

pub fn draw_glyph(c: &mut Canvas, x: i32, y: i32, g: Glyph) {
    const PAL: [(u8, u32); 8] = [
        (b'#', DARK),
        (b'y', 0xe04870),
        (b'o', 0x7b0a2c),
        (b'w', LIGHT),
        (b'b', HILITE),
        (b'g', SHADOW),
        (b'c', FACE),
        (b'r', 0x800000),
    ];
    let rows: &[&str] = match g {
        Glyph::None => return,
        Glyph::Icon(i) => return c.icon(x, y - 1, &crate::icons::pixels(i)),
        Glyph::Folder => &[
            "",
            "",
            "  ooooo",
            " owywywo",
            "owywywywooooooo",
            "owwwwwwwwwwwwwo#",
            "owywywywywywyyo#",
            "owwywywywywywyo#",
            "owywywywywywyyo#",
            "owwywywywywywyo#",
            "owywywywywywyyo#",
            "owwywywywywywyo#",
            "ooooooooooooooo#",
            " ###############",
        ],
        Glyph::App => &[
            "",
            "gggggggggggggggg",
            "gwwwwwwwwwwwwwc#",
            "gwbbbbbbbbbcbcc#",
            "gwbbbbbbbbbbbbc#",
            "gwwwwwwwwwwwwwc#",
            "gwwwwwwwwwwwwwc#",
            "gwwwwwwwwwwwwwc#",
            "gwwwwwwwwwwwwwc#",
            "gwwwwwwwwwwwwwc#",
            "gwwwwwwwwwwwwwc#",
            "gwwwwwwwwwwwwwc#",
            "gcccccccccccccc#",
            "################",
        ],
        Glyph::Terminal => &[
            "",
            "gggggggggggggggg",
            "gwwwwwwwwwwwwwc#",
            "gwbbbbbbbbbcbcc#",
            "gw############c#",
            "gw#w##########c#",
            "gw##w#########c#",
            "gw###w########c#",
            "gw##w#########c#",
            "gw#w##wwww####c#",
            "gw############c#",
            "gw############c#",
            "gcccccccccccccc#",
            "################",
        ],
        Glyph::Run => &[
            "",
            "  gggggggggggggg",
            "  gwwwwwwwwwwwc#",
            "  gwbbbbbbbcbcc#",
            "  gwwwwwwwwwwwc#",
            "gg wwwwwwwwwwwc#",
            "   gwww######wc#",
            "ggg wwwwwwwwwwc#",
            "   gwww######wc#",
            "gg wwwwwwwwwwwc#",
            "  gwwwwwwwwwwwc#",
            "  gwwwwwwwwwwwc#",
            "  gccccccccccccc",
            "  ##############",
        ],
        Glyph::Power => &[
            "",
            "       rr",
            "       rr",
            "   rr  rr  rr",
            "  rr   rr   rr",
            " rr    rr    rr",
            " rr    rr    rr",
            " rr          rr",
            " rr          rr",
            " rr          rr",
            "  rr        rr",
            "   rrr    rrr",
            "    rrrrrrrr",
            "      rrrr",
        ],
    };
    c.art(x, y, rows, &PAL);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_skips_separators_and_wraps() {
        let run = || Item::new("a", Glyph::App, Action::Run(vec![]));
        let items = [run(), Item::separator(), run(), Item::new("x", Glyph::None, Action::Disabled)];
        assert_eq!(step(&items, None, true), Some(0));
        assert_eq!(step(&items, Some(0), true), Some(2));
        assert_eq!(step(&items, Some(2), true), Some(0));
        assert_eq!(step(&items, Some(0), false), Some(2));
        assert_eq!(step(&items, None, false), Some(2));
        assert_eq!(step(&[], None, true), None);
        assert_eq!(step(&[Item::separator()], None, true), None);
    }
}

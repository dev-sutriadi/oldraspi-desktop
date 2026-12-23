//! The "Shut Down" dialog.

use crate::config::Config;
use crate::draw::*;
use crate::menu::{draw_glyph, Glyph, Key};
use crate::x::{Res, X};
use x11rb::properties::{WmSizeHints, WmSizeHintsSpecification};
use x11rb::protocol::xproto::*;

const W: i32 = 320;
const H: i32 = 150;

pub struct Dialog {
    pub win: Window,
    canvas: Canvas,
    choice: usize,
}

pub enum Answer {
    Stay,
    Cancel,
    Run(Vec<String>),
}

fn option(i: usize) -> Rect {
    Rect::new(52, 38 + 20 * i as i32, W - 64, 18)
}

fn button(i: i32) -> Rect {
    Rect::new(W - 176 + 84 * i, H - 34, 76, 24)
}

impl Dialog {
    pub fn open(x: &X, f: &mut Fonts, cfg: &Config, screen: (i32, i32)) -> Res<Self> {
        let r = Rect::new((screen.0 - W) / 2, (screen.1 - H) / 3, W, H);
        let win = x.window(r, false, EventMask::BUTTON_PRESS | EventMask::KEY_PRESS)?;
        x.set_title(win, cfg.tr("Keluar", "Shut Down"))?;
        x.set_atoms(win, x.a._NET_WM_WINDOW_TYPE, &[x.a._NET_WM_WINDOW_TYPE_DIALOG])?;
        x.set_atoms(win, x.a.WM_PROTOCOLS, &[x.a.WM_DELETE_WINDOW])?;
        let size = Some((W, H));
        let pos = Some((WmSizeHintsSpecification::ProgramSpecified, r.x, r.y));
        WmSizeHints { min_size: size, max_size: size, position: pos, ..Default::default() }
            .set_normal_hints(&x.conn, win)?;
        x.conn.map_window(win)?;
        let mut d = Dialog { win, canvas: Canvas::new(W, H), choice: 0 };
        d.draw(f, cfg);
        Ok(d)
    }

    fn draw(&mut self, f: &mut Fonts, cfg: &Config) {
        let c = &mut self.canvas;
        c.fill(Rect::new(0, 0, W, H), FACE);
        draw_glyph(c, 18, 14, Glyph::Power);
        let ask = cfg.tr("Apa yang ingin Anda lakukan?", "What do you want to do?");
        f.text(c, 52, 14, ask, false, DARK);
        let labels = [
            cfg.tr("Keluar dari desktop", "Log off the desktop"),
            cfg.tr("Mulai ulang komputer", "Restart the computer"),
            cfg.tr("Matikan komputer", "Shut down the computer"),
        ];
        const RADIO: [&str; 12] = [
            "    gggg    ",
            "  gg####gg  ",
            " g##wwww##w ",
            " g#wwwwwwcw ",
            "g#wwwwwwwwcw",
            "g#wwwwwwwwcw",
            "g#wwwwwwwwcw",
            "g#wwwwwwwwcw",
            " g#wwwwwwcw ",
            " gccwwwwccw ",
            "  wwccccww  ",
            "    wwww    ",
        ];
        for (i, l) in labels.iter().enumerate() {
            let r = option(i);
            c.art(r.x, r.y + 3, &RADIO, &[(b'g', SHADOW), (b'#', DARK), (b'w', LIGHT), (b'c', FACE)]);
            if i == self.choice {
                c.fill(Rect::new(r.x + 5, r.y + 7, 2, 4), DARK);
                c.fill(Rect::new(r.x + 4, r.y + 8, 4, 2), DARK);
            }
            f.text(c, r.x + 18, r.y + 2, l, false, DARK);
        }
        for (i, l) in ["OK", cfg.tr("Batal", "Cancel")].iter().enumerate() {
            let r = button(i as i32);
            if i == 0 {
                // The default button has an extra black frame.
                c.fill(Rect::new(r.x - 1, r.y - 1, r.w + 2, r.h + 2), DARK);
                c.fill(r, FACE);
            }
            c.raised(r);
            let w = f.width(l, false);
            f.text(c, r.x + (r.w - w) / 2, r.y + 5, l, false, DARK);
        }
    }

    pub fn expose(&self, x: &X) -> Res<()> {
        x.put(self.win, &self.canvas, Rect::new(0, 0, W, H))
    }

    fn choose(&mut self, x: &X, f: &mut Fonts, cfg: &Config, i: usize) -> Res<()> {
        self.choice = i;
        self.draw(f, cfg);
        self.expose(x)
    }

    fn accept(&self, cfg: &Config) -> Answer {
        Answer::Run([&cfg.logout, &cfg.reboot, &cfg.poweroff][self.choice].clone())
    }

    pub fn click(&mut self, x: &X, f: &mut Fonts, cfg: &Config, px: i32, py: i32) -> Res<Answer> {
        if let Some(i) = (0..3).find(|&i| option(i).contains(px, py)) {
            self.choose(x, f, cfg, i)?;
        }
        if button(0).contains(px, py) {
            return Ok(self.accept(cfg));
        }
        Ok(if button(1).contains(px, py) { Answer::Cancel } else { Answer::Stay })
    }

    pub fn key(&mut self, x: &X, f: &mut Fonts, cfg: &Config, k: Key) -> Res<Answer> {
        match k {
            Key::Up | Key::Left => self.choose(x, f, cfg, (self.choice + 2) % 3)?,
            Key::Down | Key::Right => self.choose(x, f, cfg, (self.choice + 1) % 3)?,
            Key::Enter => return Ok(self.accept(cfg)),
            Key::Escape => return Ok(Answer::Cancel),
        }
        Ok(Answer::Stay)
    }
}

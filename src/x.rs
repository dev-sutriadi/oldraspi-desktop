//! Thin helpers over the X11 connection.

use crate::draw::{Canvas, Rect, FACE};
use x11rb::connection::Connection;
use x11rb::properties::{WmSizeHints, WmSizeHintsSpecification};
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

x11rb::atom_manager! {
    pub Atoms: AtomsCookie {
        UTF8_STRING,
        WM_CHANGE_STATE,
        WM_DELETE_WINDOW,
        WM_PROTOCOLS,
        WM_STATE,
        WM_TAKE_FOCUS,
        _NET_ACTIVE_WINDOW,
        _MOTIF_WM_HINTS,
        _XKB_RULES_NAMES,
        _NET_CLIENT_LIST,
        _NET_CLIENT_LIST_STACKING,
        _NET_CLOSE_WINDOW,
        _NET_CURRENT_DESKTOP,
        _NET_FRAME_EXTENTS,
        _NET_NUMBER_OF_DESKTOPS,
        _NET_REQUEST_FRAME_EXTENTS,
        _NET_SUPPORTED,
        _NET_SUPPORTING_WM_CHECK,
        _NET_WM_MOVERESIZE,
        _NET_WORKAREA,
        _NET_WM_DESKTOP,
        _NET_WM_ICON,
        _NET_WM_NAME,
        _NET_WM_STATE,
        _NET_WM_STATE_ABOVE,
        _NET_WM_STATE_DEMANDS_ATTENTION,
        _NET_WM_STATE_FULLSCREEN,
        _NET_WM_STATE_HIDDEN,
        _NET_WM_STATE_MAXIMIZED_HORZ,
        _NET_WM_STATE_MAXIMIZED_VERT,
        _NET_WM_STATE_MODAL,
        _NET_WM_STATE_SKIP_TASKBAR,
        _NET_WM_STATE_STICKY,
        _NET_WM_STRUT,
        _NET_WM_STRUT_PARTIAL,
        _NET_WM_WINDOW_TYPE,
        _NET_WM_WINDOW_TYPE_DESKTOP,
        _NET_WM_WINDOW_TYPE_DIALOG,
        _NET_WM_WINDOW_TYPE_DOCK,
        _NET_WM_WINDOW_TYPE_SPLASH,
    }
}

pub struct X {
    pub conn: RustConnection,
    pub root: Window,
    pub a: Atoms,
    gc: Gcontext,
    escape: Vec<Keycode>,
    depth: u8,
    bytes: usize,
    masks: [u32; 3],
}

/// Properties of a client window that the taskbar shows.
#[derive(Clone, PartialEq, Default)]
pub struct Task {
    pub win: Window,
    pub title: String,
    pub icon: Option<Vec<u32>>,
    pub hidden: bool,
    pub maximized: bool,
    pub urgent: bool,
    pub skip: bool,
    pub desktop: Option<u32>,
}

impl X {
    pub fn open() -> Res<Self> {
        let (conn, n) = RustConnection::connect(None)?;
        let s = &conn.setup().roots[n];
        let (root, depth, visual) = (s.root, s.root_depth, s.root_visual);
        let masks = s
            .allowed_depths
            .iter()
            .flat_map(|d| &d.visuals)
            .find(|v| v.visual_id == visual && v.class == VisualClass::TRUE_COLOR)
            .map(|v| [v.red_mask, v.green_mask, v.blue_mask])
            .ok_or("a TrueColor display is required")?;
        let bytes = conn
            .setup()
            .pixmap_formats
            .iter()
            .find(|f| f.depth == depth)
            .map_or(4, |f| f.bits_per_pixel as usize / 8);
        if bytes != 2 && bytes != 4 {
            return Err(format!("unsupported display depth: {depth}").into());
        }
        let a = Atoms::new(&conn)?.reply()?;
        let gc = conn.generate_id()?;
        conn.create_gc(gc, root, &CreateGCAux::new().graphics_exposures(0))?;
        Ok(X { conn, root, a, gc, escape: Vec::new(), depth, bytes, masks })
    }

    pub fn screen_size(&self) -> Res<(i32, i32)> {
        let g = self.conn.get_geometry(self.root)?.reply()?;
        Ok((g.width as i32, g.height as i32))
    }

    pub fn window(&self, r: Rect, unmanaged: bool, mask: EventMask) -> Res<Window> {
        let win = self.conn.generate_id()?;
        self.conn.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT,
            win,
            self.root,
            r.x as i16,
            r.y as i16,
            r.w as u16,
            r.h as u16,
            0,
            WindowClass::INPUT_OUTPUT,
            x11rb::COPY_FROM_PARENT,
            &CreateWindowAux::new()
                .background_pixel(self.pixel(FACE))
                .override_redirect(unmanaged as u32)
                .event_mask(mask | EventMask::EXPOSURE),
        )?;
        self.conn.change_property8(
            PropMode::REPLACE,
            win,
            AtomEnum::WM_CLASS,
            AtomEnum::STRING,
            b"rdesk\0Rdesk\0",
        )?;
        Ok(win)
    }

    /// Create a dialog of fixed size. The caller maps it.
    pub fn dialog(&self, r: Rect, title: &str) -> Res<Window> {
        let win = self.window(r, false, EventMask::BUTTON_PRESS | EventMask::KEY_PRESS)?;
        self.set_title(win, title)?;
        self.set_atoms(win, self.a._NET_WM_WINDOW_TYPE, &[self.a._NET_WM_WINDOW_TYPE_DIALOG])?;
        self.set_atoms(win, self.a.WM_PROTOCOLS, &[self.a.WM_DELETE_WINDOW])?;
        let size = Some((r.w, r.h));
        let pos = Some((WmSizeHintsSpecification::ProgramSpecified, r.x, r.y));
        WmSizeHints { min_size: size, max_size: size, position: pos, ..Default::default() }
            .set_normal_hints(&self.conn, win)?;
        Ok(win)
    }

    pub fn set_atoms(&self, win: Window, prop: Atom, v: &[Atom]) -> Res<()> {
        self.conn.change_property32(PropMode::REPLACE, win, prop, AtomEnum::ATOM, v)?;
        Ok(())
    }

    pub fn set_cards(&self, win: Window, prop: Atom, v: &[u32]) -> Res<()> {
        self.conn.change_property32(PropMode::REPLACE, win, prop, AtomEnum::CARDINAL, v)?;
        Ok(())
    }

    pub fn set_title(&self, win: Window, s: &str) -> Res<()> {
        let c = &self.conn;
        c.change_property8(PropMode::REPLACE, win, self.a._NET_WM_NAME, self.a.UTF8_STRING, s.as_bytes())?;
        c.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, s.as_bytes())?;
        Ok(())
    }

    /// Remember which keys are Escape.
    pub fn set_escape(&mut self, keys: Vec<Keycode>) {
        self.escape = keys;
    }

    pub fn is_escape(&self, key: Keycode) -> bool {
        self.escape.contains(&key)
    }

    /// Fill rectangles given as (x, y, width, height).
    pub fn fill(&self, win: Window, color: u32, rects: &[(i32, i32, i32, i32)]) -> Res<()> {
        self.conn.change_gc(self.gc, &ChangeGCAux::new().foreground(self.pixel(color)))?;
        let rects: Vec<Rectangle> = rects
            .iter()
            .map(|r| Rectangle { x: r.0 as i16, y: r.1 as i16, width: r.2.max(0) as u16, height: r.3.max(0) as u16 })
            .collect();
        self.conn.poly_fill_rectangle(win, self.gc, &rects)?;
        Ok(())
    }

    /// Send part of a canvas to the same place in a window.
    pub fn put(&self, win: Window, c: &Canvas, r: Rect) -> Res<()> {
        self.copy(win, c, r, 0, 0)
    }

    /// Send a whole canvas to position (x, y) of a window.
    pub fn put_at(&self, win: Window, c: &Canvas, x: i32, y: i32) -> Res<()> {
        self.copy(win, c, Rect::new(0, 0, c.w, c.h), x, y)
    }

    fn copy(&self, win: Window, c: &Canvas, r: Rect, dx: i32, dy: i32) -> Res<()> {
        let stride = (r.w as usize * self.bytes).div_ceil(4) * 4;
        // Stay below the 256 KiB core request limit.
        let max_rows = (65536 / stride).max(1) as i32;
        let mut y = r.y;
        while y < r.y + r.h {
            let rows = max_rows.min(r.y + r.h - y);
            let mut buf = Vec::with_capacity(stride * rows as usize);
            for j in y..y + rows {
                let i = (j * c.w + r.x) as usize;
                for &p in &c.px[i..i + r.w as usize] {
                    let v = self.pixel(p).to_le_bytes();
                    buf.extend_from_slice(&v[..self.bytes]);
                }
                buf.resize(buf.len().div_ceil(4) * 4, 0);
            }
            self.conn.put_image(
                ImageFormat::Z_PIXMAP,
                win,
                self.gc,
                r.w as u16,
                rows as u16,
                (r.x + dx) as i16,
                (y + dy) as i16,
                0,
                self.depth,
                &buf,
            )?;
            y += rows;
        }
        Ok(())
    }

    pub fn pixel(&self, p: u32) -> u32 {
        if self.masks == [0xff0000, 0xff00, 0xff] {
            return p;
        }
        let ch = |v: u32, m: u32| (v >> (8 - m.count_ones().min(8))) << m.trailing_zeros();
        ch(p >> 16 & 255, self.masks[0]) | ch(p >> 8 & 255, self.masks[1]) | ch(p & 255, self.masks[2])
    }

    /// Ask the window manager to do something with `win`.
    pub fn ask(&self, win: Window, kind: Atom, data: [u32; 5]) -> Res<()> {
        let ev = ClientMessageEvent::new(32, win, kind, data);
        self.conn.send_event(
            false,
            self.root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            ev,
        )?;
        Ok(())
    }

    fn prop(&self, win: Window, p: impl Into<Atom>, off: u32, len: u32) -> Option<GetPropertyReply> {
        self.conn.get_property(false, win, p, AtomEnum::ANY, off, len).ok()?.reply().ok()
    }

    pub fn cards(&self, win: Window, p: impl Into<Atom>, off: u32, len: u32) -> Vec<u32> {
        self.prop(win, p, off, len)
            .and_then(|r| r.value32().map(|v| v.collect()))
            .unwrap_or_default()
    }

    fn title(&self, win: Window) -> String {
        let get = |p: Atom| {
            let r = self.prop(win, p, 0, 256)?;
            let s = if r.type_ == u32::from(AtomEnum::STRING) {
                // STRING is Latin-1.
                r.value.iter().map(|&b| b as char).collect()
            } else {
                String::from_utf8_lossy(&r.value).into_owned()
            };
            let s: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
            (!s.trim().is_empty()).then_some(s)
        };
        get(self.a._NET_WM_NAME)
            .or_else(|| get(AtomEnum::WM_NAME.into()))
            .unwrap_or_else(|| "?".into())
    }

    /// Smallest icon of at least 16x16, scaled to 16x16. Only that image is transferred.
    fn icon(&self, win: Window) -> Option<Vec<u32>> {
        let p = self.a._NET_WM_ICON;
        let (mut off, mut best): (u32, Option<(u32, u32, u32)>) = (0, None);
        for _ in 0..16 {
            let &[w, h] = &self.cards(win, p, off, 2)[..] else { break };
            if w == 0 || h == 0 || w > 512 || h > 512 {
                break;
            }
            let better = match best {
                None => true,
                Some((_, bw, _)) if bw < 16 => w > bw,
                Some((_, bw, _)) => w >= 16 && w < bw,
            };
            if better {
                best = Some((off + 2, w, h));
            }
            off += 2 + w * h;
        }
        let (off, w, h) = best.filter(|b| b.1 <= 128 && b.2 <= 128)?;
        let src = self.cards(win, p, off, w * h);
        (src.len() == (w * h) as usize).then(|| scale16(&src, w, h))
    }

    pub fn task(&self, win: Window, with_icon: bool) -> Task {
        let a = &self.a;
        let state = self.cards(win, a._NET_WM_STATE, 0, 32);
        let kind = self.cards(win, a._NET_WM_WINDOW_TYPE, 0, 8);
        let has = |x| state.contains(&x);
        Task {
            win,
            title: self.title(win),
            icon: if with_icon { self.icon(win) } else { None },
            hidden: has(a._NET_WM_STATE_HIDDEN),
            maximized: has(a._NET_WM_STATE_MAXIMIZED_VERT) && has(a._NET_WM_STATE_MAXIMIZED_HORZ),
            urgent: has(a._NET_WM_STATE_DEMANDS_ATTENTION),
            skip: has(a._NET_WM_STATE_SKIP_TASKBAR)
                || kind.contains(&a._NET_WM_WINDOW_TYPE_DOCK)
                || kind.contains(&a._NET_WM_WINDOW_TYPE_DESKTOP),
            desktop: self
                .cards(win, a._NET_WM_DESKTOP, 0, 1)
                .first()
                .copied()
                .filter(|&d| d != u32::MAX),
        }
    }
}

/// Modifier states that must not matter for shortcuts: Caps Lock and Num Lock.
pub fn locks() -> [ModMask; 4] {
    [ModMask::from(0u16), ModMask::LOCK, ModMask::M2, ModMask::LOCK | ModMask::M2]
}

/// Box-filter an ARGB image down (or repeat it up) to 16x16.
fn scale16(src: &[u32], w: u32, h: u32) -> Vec<u32> {
    let mut out = Vec::with_capacity(256);
    for y in 0..16 {
        let (y0, y1) = (y * h / 16, ((y + 1) * h / 16).max(y * h / 16 + 1));
        for x in 0..16 {
            let (x0, x1) = (x * w / 16, ((x + 1) * w / 16).max(x * w / 16 + 1));
            let (mut s, mut a, mut n) = ([0u32; 3], 0, 0);
            for j in y0..y1 {
                for i in x0..x1 {
                    let p = src[(j * w + i) as usize];
                    let pa = p >> 24;
                    for (k, v) in s.iter_mut().enumerate() {
                        *v += (p >> (16 - 8 * k) & 255) * pa;
                    }
                    a += pa;
                    n += 1;
                }
            }
            let c = |k: usize| s[k].checked_div(a).unwrap_or(0);
            out.push((a / n) << 24 | c(0) << 16 | c(1) << 8 | c(2));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_scale_to_16() {
        for (w, h) in [(8, 8), (16, 16), (48, 48), (33, 17)] {
            let out = scale16(&vec![0xff112233; w * h], w as u32, h as u32);
            assert_eq!(out, vec![0xff112233; 256]);
        }
    }
}

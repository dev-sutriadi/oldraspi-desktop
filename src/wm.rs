//! Window manager: frames, focus, stacking, move/resize and the EWMH properties
//! that the taskbar and applications rely on.

use crate::draw::*;
use crate::menu::{draw_glyph, Glyph};
use crate::x::{locks, Res, X};
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::properties::{WmHints, WmSizeHints, WmSizeHintsSpecification};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::wrapper::ConnectionExt as _;
use x11rb::{CURRENT_TIME, NONE};

/// Frame border and title bar height, as on NT 4.
const B: i32 = 4;
const TITLE: i32 = 18;
const TOP: i32 = B + TITLE + 1;
const BTN_W: i32 = 16;
const BTN_H: i32 = 14;
/// Pointer distance from a corner that still resizes diagonally.
const CORNER: i32 = 18;
const DOUBLE_CLICK: Duration = Duration::from_millis(400);
/// Thickness of the outline shown while dragging.
const LINE: i32 = 3;

const MIN: u8 = 0;
const MAX: u8 = 1;
const CLOSE: u8 = 2;

/// Resize directions as bits.
const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const UP: u8 = 4;
const DOWN: u8 = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Part {
    Button(u8),
    Title,
    Edge(u8),
    None,
}

#[derive(Default, Clone)]
struct Limits {
    min: (i32, i32),
    max: (i32, i32),
    base: (i32, i32),
    inc: (i32, i32),
}

impl Limits {
    /// Nearest allowed client size. Without `snap`, size increments are ignored.
    fn apply(&self, w: i32, h: i32, snap: bool) -> (i32, i32) {
        let one = |v: i32, min: i32, max: i32, base: i32, inc: i32| {
            let v = v.min(if max > 0 { max } else { 32000 }).max(min).max(1);
            if snap && inc > 1 && v > base { base + (v - base) / inc * inc } else { v }
        };
        (
            one(w, self.min.0, self.max.0, self.base.0, self.inc.0),
            one(h, self.min.1, self.max.1, self.base.1, self.inc.1),
        )
    }

    fn fixed(&self) -> bool {
        self.max.0 > 0 && self.max == self.min
    }
}

struct Client {
    win: Window,
    frame: Window,
    /// Normal client area in root coordinates, kept while maximized or fullscreen.
    r: Rect,
    limits: Limits,
    title: String,
    icon: Option<Vec<u32>>,
    decorated: bool,
    dialog: bool,
    modal: bool,
    maximized: bool,
    fullscreen: bool,
    /// Kept above the other windows and the taskbar ("always on top").
    above: bool,
    hidden: bool,
    skip_taskbar: bool,
    urgent: bool,
    input: bool,
    delete: bool,
    take_focus: bool,
    parent: Window,
}

pub struct Wm {
    clients: Vec<Client>,
    /// Managed windows from bottom to top.
    stack: Vec<Window>,
    focus: Window,
    screen: (i32, i32),
    /// Height reserved for the taskbar at the bottom.
    reserved: i32,
    bar: Window,
    check: Window,
    cursors: [Cursor; 9],
    cascade: i32,
    /// Title bar button held down: window, button, and whether the pointer is on it.
    pressed: Option<(Window, u8, bool)>,
    last_click: Option<(Window, Instant)>,
    /// Events set aside while a drag or Alt+Tab was in progress.
    pub queue: VecDeque<Event>,
    /// Frame under the pointer and the resize direction its cursor shows.
    hover: (Window, u8),
}

impl Wm {
    /// Take over window management. Fails if another window manager is running.
    pub fn start(x: &X, bar: Window, screen: (i32, i32), reserved: i32) -> Res<Self> {
        let c = &x.conn;
        let mask = EventMask::SUBSTRUCTURE_REDIRECT
            | EventMask::SUBSTRUCTURE_NOTIFY
            | EventMask::STRUCTURE_NOTIFY
            | EventMask::PROPERTY_CHANGE;
        c.change_window_attributes(x.root, &ChangeWindowAttributesAux::new().event_mask(mask))?
            .check()
            .map_err(|_| "another window manager is already running")?;

        let font = c.generate_id()?;
        c.open_font(font, b"cursor")?;
        // Indexed by `cursor_index`.
        let mut cursors = [NONE; 9];
        for (cur, glyph) in cursors.iter_mut().zip([68u16, 70, 96, 138, 134, 136, 16, 12, 14]) {
            *cur = c.generate_id()?;
            c.create_glyph_cursor(*cur, font, font, glyph, glyph + 1, 0, 0, 0, 65535, 65535, 65535)?;
        }
        c.close_font(font)?;
        c.change_window_attributes(
            x.root,
            &ChangeWindowAttributesAux::new().background_pixel(x.pixel(DESKTOP)).cursor(cursors[0]),
        )?;
        c.clear_area(false, x.root, 0, 0, 0, 0)?;

        let check = x.window(Rect::new(-10, -10, 1, 1), true, EventMask::NO_EVENT)?;
        let mut wm = Wm {
            clients: Vec::new(),
            stack: Vec::new(),
            focus: NONE,
            screen,
            reserved,
            bar,
            check,
            cursors,
            cascade: 0,
            pressed: None,
            last_click: None,
            queue: VecDeque::new(),
            hover: (NONE, 0),
        };
        wm.announce(x)?;
        // Adopt windows that are already there.
        for win in c.query_tree(x.root)?.reply()?.children {
            let Ok(a) = c.get_window_attributes(win)?.reply() else { continue };
            if !a.override_redirect && a.map_state == MapState::VIEWABLE && win != bar {
                wm.manage(x, win)?;
            }
        }
        wm.focus_top(x)?;
        Ok(wm)
    }

    fn announce(&self, x: &X) -> Res<()> {
        let a = &x.a;
        for w in [x.root, self.check] {
            let v = [self.check];
            x.conn.change_property32(PropMode::REPLACE, w, a._NET_SUPPORTING_WM_CHECK, AtomEnum::WINDOW, &v)?;
        }
        x.set_title(self.check, "rdesk")?;
        x.set_atoms(
            x.root,
            a._NET_SUPPORTED,
            &[
                a._NET_ACTIVE_WINDOW,
                a._NET_CLIENT_LIST,
                a._NET_CLIENT_LIST_STACKING,
                a._NET_CLOSE_WINDOW,
                a._NET_CURRENT_DESKTOP,
                a._NET_FRAME_EXTENTS,
                a._NET_NUMBER_OF_DESKTOPS,
                a._NET_REQUEST_FRAME_EXTENTS,
                a._NET_SUPPORTING_WM_CHECK,
                a._NET_WM_ICON,
                a._NET_WM_MOVERESIZE,
                a._NET_WM_NAME,
                a._NET_WM_STATE,
                a._NET_WM_STATE_ABOVE,
                a._NET_WM_STATE_DEMANDS_ATTENTION,
                a._NET_WM_STATE_FULLSCREEN,
                a._NET_WM_STATE_HIDDEN,
                a._NET_WM_STATE_MAXIMIZED_HORZ,
                a._NET_WM_STATE_MAXIMIZED_VERT,
                a._NET_WM_STATE_SKIP_TASKBAR,
                a._NET_WM_WINDOW_TYPE,
                a._NET_WM_WINDOW_TYPE_DIALOG,
                a._NET_WM_WINDOW_TYPE_DOCK,
                a._NET_WORKAREA,
            ],
        )?;
        x.set_cards(x.root, a._NET_NUMBER_OF_DESKTOPS, &[1])?;
        x.set_cards(x.root, a._NET_CURRENT_DESKTOP, &[0])?;
        self.publish_area(x)?;
        self.publish_lists(x)
    }

    fn publish_area(&self, x: &X) -> Res<()> {
        let w = self.work();
        x.set_cards(x.root, x.a._NET_WORKAREA, &[0, 0, w.w as u32, w.h as u32])
    }

    fn publish_lists(&self, x: &X) -> Res<()> {
        let list: Vec<u32> = self.clients.iter().map(|c| c.win).collect();
        let set = |p, v: &[u32]| x.conn.change_property32(PropMode::REPLACE, x.root, p, AtomEnum::WINDOW, v);
        set(x.a._NET_CLIENT_LIST, &list)?;
        set(x.a._NET_CLIENT_LIST_STACKING, &self.stack)?;
        Ok(())
    }

    fn work(&self) -> Rect {
        Rect::new(0, 0, self.screen.0, self.screen.1 - self.reserved)
    }

    pub fn resize_screen(&mut self, x: &X, screen: (i32, i32)) -> Res<()> {
        self.screen = screen;
        self.publish_area(x)?;
        for i in 0..self.clients.len() {
            self.apply(x, i)?;
        }
        Ok(())
    }

    fn find(&self, win: Window) -> Option<usize> {
        self.clients.iter().position(|c| c.win == win)
    }

    fn find_any(&self, win: Window) -> Option<usize> {
        self.clients.iter().position(|c| c.win == win || c.frame == win)
    }

    // ---- managing windows ----

    pub fn manage(&mut self, x: &X, win: Window) -> Res<()> {
        if let Some(i) = self.find(win) {
            return self.activate(x, i);
        }
        let conn = &x.conn;
        // The window may already be gone; then there is nothing to do.
        let Ok(g) = conn.get_geometry(win)?.reply() else { return Ok(()) };
        let Ok(attrs) = conn.get_window_attributes(win)?.reply() else { return Ok(()) };
        let a = &x.a;
        let kinds = x.cards(win, a._NET_WM_WINDOW_TYPE, 0, 8);
        let bare_kind = [a._NET_WM_WINDOW_TYPE_DOCK, a._NET_WM_WINDOW_TYPE_DESKTOP, a._NET_WM_WINDOW_TYPE_SPLASH];
        let motif = x.cards(win, a._MOTIF_WM_HINTS, 0, 3);
        let undecorated = matches!(motif[..], [flags, _, 0] if flags & 2 != 0);
        let state = x.cards(win, a._NET_WM_STATE, 0, 32);
        let has = |s| state.contains(&s);
        let task = x.task(win, true);
        let mut c = Client {
            win,
            frame: NONE,
            r: Rect::new(g.x as i32, g.y as i32, g.width as i32, g.height as i32),
            limits: Limits::default(),
            title: task.title,
            icon: task.icon,
            decorated: !undecorated && !kinds.iter().any(|k| bare_kind.contains(k)),
            dialog: kinds.contains(&a._NET_WM_WINDOW_TYPE_DIALOG),
            modal: has(a._NET_WM_STATE_MODAL),
            maximized: has(a._NET_WM_STATE_MAXIMIZED_VERT) && has(a._NET_WM_STATE_MAXIMIZED_HORZ),
            fullscreen: has(a._NET_WM_STATE_FULLSCREEN),
            above: has(a._NET_WM_STATE_ABOVE),
            hidden: false,
            skip_taskbar: has(a._NET_WM_STATE_SKIP_TASKBAR),
            urgent: false,
            input: true,
            delete: false,
            take_focus: false,
            parent: x.cards(win, AtomEnum::WM_TRANSIENT_FOR, 0, 1).first().copied().unwrap_or(NONE),
        };
        let placed = read_limits(x, &mut c)?;
        read_hints(x, &mut c)?;
        self.place(&mut c, placed);

        c.frame = conn.generate_id()?;
        let f = frame_rect(&c, self.screen, self.work());
        let mask = EventMask::SUBSTRUCTURE_NOTIFY
            | EventMask::SUBSTRUCTURE_REDIRECT
            | EventMask::BUTTON_PRESS
            | EventMask::BUTTON_RELEASE
            | EventMask::POINTER_MOTION
            | EventMask::LEAVE_WINDOW
            | EventMask::EXPOSURE;
        conn.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT,
            c.frame,
            x.root,
            f.x as i16,
            f.y as i16,
            f.w as u16,
            f.h as u16,
            0,
            WindowClass::INPUT_OUTPUT,
            x11rb::COPY_FROM_PARENT,
            &CreateWindowAux::new().background_pixel(x.pixel(FACE)).override_redirect(1).event_mask(mask),
        )?;
        // If rdesk dies, the server gives the window back to the root.
        conn.change_save_set(SetMode::INSERT, win)?;
        // rdesk's own dialog already listens for its input.
        let events = attrs.your_event_mask | EventMask::PROPERTY_CHANGE;
        conn.change_window_attributes(win, &ChangeWindowAttributesAux::new().event_mask(events))?;
        conn.configure_window(win, &ConfigureWindowAux::new().border_width(0))?;
        conn.reparent_window(win, c.frame, 0, 0)?;
        // Alt+drag moves a window from anywhere inside it.
        for lock in locks() {
            conn.grab_button(
                false,
                c.frame,
                EventMask::BUTTON_PRESS,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
                NONE,
                NONE,
                ButtonIndex::M1,
                ModMask::M1 | lock,
            )?;
        }
        let frame = c.frame;
        self.clients.push(c);
        self.stack.push(win);
        let i = self.clients.len() - 1;
        self.grab_clicks(x, win, true)?;
        self.apply(x, i)?;
        self.publish_state(x, i)?;
        conn.map_window(win)?;
        conn.map_window(frame)?;
        self.publish_lists(x)?;
        self.activate(x, i)
    }

    /// Choose the initial position. `placed` means that the application asked for one.
    fn place(&mut self, c: &mut Client, placed: bool) {
        let work = self.work();
        let (dx, dy, ew, eh) = extents(c);
        if !c.limits.fixed() {
            let (w, h) = (c.r.w.min(work.w - ew), c.r.h.min(work.h - eh));
            (c.r.w, c.r.h) = c.limits.apply(w, h, true);
        }
        let (fw, fh) = (c.r.w + ew, c.r.h + eh);
        let (mut fx, mut fy) = (c.r.x, c.r.y);
        if !placed && c.decorated {
            let parent = self.find(c.parent).map(|i| self.clients[i].r);
            if let Some(p) = parent {
                (fx, fy) = (p.x + (p.w - fw) / 2, p.y + (p.h - fh) / 2);
            } else {
                if self.cascade + fw > work.w || self.cascade + fh > work.h {
                    self.cascade = 0;
                }
                (fx, fy) = (self.cascade, self.cascade);
                self.cascade += TOP;
            }
        }
        if c.decorated {
            // Keep the title bar reachable.
            fx = fx.min(work.w - fw).max(0);
            fy = fy.min(work.h - fh).max(0);
        }
        (c.r.x, c.r.y) = (fx + dx, fy + dy);
    }

    fn unmanage(&mut self, x: &X, i: usize, destroyed: bool) -> Res<()> {
        let c = self.clients.remove(i);
        self.stack.retain(|&w| w != c.win);
        if self.pressed.is_some_and(|p| p.0 == c.win) {
            self.pressed = None;
        }
        if !destroyed {
            let f = frame_rect(&c, self.screen, self.work());
            x.conn.reparent_window(c.win, x.root, f.x as i16, f.y as i16)?;
            x.conn.change_save_set(SetMode::DELETE, c.win)?;
            // 0 is WithdrawnState.
            x.conn.change_property32(PropMode::REPLACE, c.win, x.a.WM_STATE, x.a.WM_STATE, &[0, 0])?;
            x.conn.delete_property(c.win, x.a._NET_WM_STATE)?;
            x.conn.ungrab_button(ButtonIndex::ANY, c.win, ModMask::ANY)?;
        }
        x.conn.destroy_window(c.frame)?;
        self.publish_lists(x)?;
        if self.focus == c.win {
            let parent = self.find(c.parent).filter(|&p| !self.clients[p].hidden);
            match parent {
                Some(p) => self.activate(x, p)?,
                None => self.focus_top(x)?,
            }
        }
        Ok(())
    }

    /// Give every window back before leaving.
    pub fn stop(&mut self, x: &X) -> Res<()> {
        while !self.clients.is_empty() {
            let i = self.clients.len() - 1;
            x.conn.map_window(self.clients[i].win)?;
            self.unmanage(x, i, false)?;
        }
        x.conn.set_input_focus(InputFocus::POINTER_ROOT, InputFocus::POINTER_ROOT, CURRENT_TIME)?;
        x.conn.sync()?;
        Ok(())
    }

    // ---- geometry and state ----

    /// Move and size the frame and its client according to the window state.
    fn apply(&mut self, x: &X, i: usize) -> Res<()> {
        let c = &self.clients[i];
        let f = frame_rect(c, self.screen, self.work());
        let (dx, dy, ew, eh) = extents(c);
        let (w, h) = (f.w - ew, f.h - eh);
        let conf = |x: i32, y: i32, w: i32, h: i32| {
            ConfigureWindowAux::new().x(x).y(y).width(w.max(1) as u32).height(h.max(1) as u32)
        };
        x.conn.configure_window(c.frame, &conf(f.x, f.y, f.w, f.h))?;
        x.conn.configure_window(c.win, &conf(dx, dy, w, h))?;
        x.set_cards(c.win, x.a._NET_FRAME_EXTENTS, &[dx, ew - dx, dy, eh - dy].map(|v| v as u32))?;
        // Clients learn their position on the screen only from this event.
        let ev = ConfigureNotifyEvent {
            response_type: CONFIGURE_NOTIFY_EVENT,
            sequence: 0,
            event: c.win,
            window: c.win,
            above_sibling: NONE,
            x: (f.x + dx) as i16,
            y: (f.y + dy) as i16,
            width: w.max(1) as u16,
            height: h.max(1) as u16,
            border_width: 0,
            override_redirect: false,
        };
        x.conn.send_event(false, c.win, EventMask::STRUCTURE_NOTIFY, ev)?;
        x.conn.clear_area(true, c.frame, 0, 0, 0, 0)?;
        Ok(())
    }

    fn publish_state(&self, x: &X, i: usize) -> Res<()> {
        let (c, a) = (&self.clients[i], &x.a);
        let mut v = Vec::new();
        if c.maximized {
            v.extend([a._NET_WM_STATE_MAXIMIZED_VERT, a._NET_WM_STATE_MAXIMIZED_HORZ]);
        }
        for (on, atom) in [
            (c.fullscreen, a._NET_WM_STATE_FULLSCREEN),
            (c.above, a._NET_WM_STATE_ABOVE),
            (c.hidden, a._NET_WM_STATE_HIDDEN),
            (c.modal, a._NET_WM_STATE_MODAL),
            (c.skip_taskbar, a._NET_WM_STATE_SKIP_TASKBAR),
            (c.urgent, a._NET_WM_STATE_DEMANDS_ATTENTION),
        ] {
            if on {
                v.push(atom);
            }
        }
        x.set_atoms(c.win, a._NET_WM_STATE, &v)?;
        // 1 is NormalState, 3 is IconicState.
        let s = if c.hidden { 3 } else { 1 };
        x.conn.change_property32(PropMode::REPLACE, c.win, a.WM_STATE, a.WM_STATE, &[s, 0])?;
        Ok(())
    }

    fn set_maximized(&mut self, x: &X, i: usize, on: bool) -> Res<()> {
        let c = &mut self.clients[i];
        if c.maximized == on || (on && !can_maximize(c)) {
            return Ok(());
        }
        c.maximized = on;
        self.publish_state(x, i)?;
        self.apply(x, i)
    }

    fn set_fullscreen(&mut self, x: &X, i: usize, on: bool) -> Res<()> {
        if self.clients[i].fullscreen == on {
            return Ok(());
        }
        self.clients[i].fullscreen = on;
        self.publish_state(x, i)?;
        self.apply(x, i)?;
        self.restack(x)
    }

    fn minimize(&mut self, x: &X, i: usize) -> Res<()> {
        if self.clients[i].hidden {
            return Ok(());
        }
        self.clients[i].hidden = true;
        let win = self.clients[i].win;
        x.conn.unmap_window(self.clients[i].frame)?;
        self.publish_state(x, i)?;
        // Dialogs disappear with their window.
        for j in 0..self.clients.len() {
            if self.clients[j].parent == win {
                self.minimize(x, j)?;
            }
        }
        if self.focus == win {
            // The next window to get the focus must not be this one.
            self.stack.retain(|&w| w != win);
            self.stack.insert(0, win);
            self.set_focus(x, None)?;
            self.focus_top(x)?;
        }
        Ok(())
    }

    fn close(&self, x: &X, i: usize) -> Res<()> {
        let c = &self.clients[i];
        if c.delete {
            self.protocol(x, c.win, x.a.WM_DELETE_WINDOW)
        } else {
            x.conn.kill_client(c.win)?;
            Ok(())
        }
    }

    pub fn close_active(&self, x: &X) -> Res<()> {
        self.find(self.focus).map_or(Ok(()), |i| self.close(x, i))
    }

    fn protocol(&self, x: &X, win: Window, p: Atom) -> Res<()> {
        let ev = ClientMessageEvent::new(32, win, x.a.WM_PROTOCOLS, [p, CURRENT_TIME, 0, 0, 0]);
        x.conn.send_event(false, win, EventMask::NO_EVENT, ev)?;
        Ok(())
    }

    // ---- focus and stacking ----

    /// Show, raise and focus a window.
    fn activate(&mut self, x: &X, i: usize) -> Res<()> {
        let win = self.clients[i].win;
        let group: Vec<usize> = (0..self.clients.len())
            .filter(|&j| j == i || self.clients[j].parent == win)
            .collect();
        for &j in &group {
            let c = &mut self.clients[j];
            if c.hidden {
                c.hidden = false;
                x.conn.map_window(c.frame)?;
                self.publish_state(x, j)?;
            }
        }
        // The window goes on top, with its dialogs above it.
        for &j in std::iter::once(&i).chain(group.iter().filter(|&&j| j != i)) {
            let w = self.clients[j].win;
            self.stack.retain(|&s| s != w);
            self.stack.push(w);
        }
        // A window blocked by a modal dialog cannot use the focus.
        let target = group.iter().copied().find(|&j| j != i && self.clients[j].modal).unwrap_or(i);
        // A window that takes no keyboard input, such as an on-screen keyboard, is only
        // raised, so that the window being typed into stays active.
        if self.clients[target].input || self.clients[target].take_focus {
            self.set_focus(x, Some(target))?;
        }
        self.restack(x)
    }

    fn focus_top(&mut self, x: &X) -> Res<()> {
        let usable = |c: &Client| !c.hidden && (c.input || c.take_focus);
        let top = self.stack.iter().rev().find_map(|&w| self.find(w).filter(|&i| usable(&self.clients[i])));
        match top {
            Some(i) => self.activate(x, i),
            None => self.set_focus(x, None),
        }
    }

    fn set_focus(&mut self, x: &X, to: Option<usize>) -> Res<()> {
        let old = self.focus;
        self.focus = to.map_or(NONE, |i| self.clients[i].win);
        if let Some(i) = to {
            let c = &mut self.clients[i];
            if c.input {
                x.conn.set_input_focus(InputFocus::POINTER_ROOT, c.win, CURRENT_TIME)?;
            }
            if std::mem::take(&mut c.urgent) {
                self.publish_state(x, i)?;
            }
            let c = &self.clients[i];
            if c.take_focus {
                self.protocol(x, c.win, x.a.WM_TAKE_FOCUS)?;
            }
        } else {
            x.conn.set_input_focus(InputFocus::POINTER_ROOT, x.root, CURRENT_TIME)?;
        }
        if old == self.focus {
            return Ok(());
        }
        let v = [self.focus];
        x.conn.change_property32(PropMode::REPLACE, x.root, x.a._NET_ACTIVE_WINDOW, AtomEnum::WINDOW, &v)?;
        for (w, grab) in [(old, true), (self.focus, false)] {
            if let Some(i) = self.find(w) {
                self.grab_clicks(x, w, grab)?;
                x.conn.clear_area(true, self.clients[i].frame, 0, 0, 0, TOP as u16)?;
            }
        }
        Ok(())
    }

    /// Catch the first click on an unfocused window, so that it can be raised.
    fn grab_clicks(&self, x: &X, win: Window, on: bool) -> Res<()> {
        if on {
            // Not the wheel: scrolling does not activate a window.
            for b in [ButtonIndex::M1, ButtonIndex::M2, ButtonIndex::M3] {
                let (mask, wait) = (EventMask::BUTTON_PRESS, GrabMode::SYNC);
                x.conn.grab_button(false, win, mask, wait, GrabMode::ASYNC, NONE, NONE, b, ModMask::ANY)?;
            }
        } else {
            x.conn.ungrab_button(ButtonIndex::ANY, win, ModMask::ANY)?;
        }
        Ok(())
    }

    /// Order all frames. From the top: windows that are always on top, a focused
    /// fullscreen window, the taskbar, and then everything else.
    fn restack(&self, x: &X) -> Res<()> {
        let managed: Vec<usize> = self.stack.iter().rev().filter_map(|&w| self.find(w)).collect();
        let layer = |i: usize| {
            let c = &self.clients[i];
            // A dialog of a window that is on top must not end up behind it.
            if c.above || self.find(c.parent).is_some_and(|p| self.clients[p].above) {
                0
            } else if c.fullscreen && self.focus == c.win {
                1
            } else {
                3
            }
        };
        let mut order: Vec<(u8, Window)> = managed.iter().map(|&i| (layer(i), self.clients[i].frame)).collect();
        order.push((2, self.bar));
        // The sort is stable, so the stacking order within a layer is kept.
        order.sort_by_key(|o| o.0);
        let mut sibling = None;
        for (_, frame) in order {
            let mut change = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
            if let Some(s) = sibling {
                change = change.sibling(s).stack_mode(StackMode::BELOW);
            }
            x.conn.configure_window(frame, &change)?;
            sibling = Some(frame);
        }
        self.publish_lists(x)
    }

    // ---- drawing ----

    fn draw_frame(&self, x: &X, fonts: &mut Fonts, i: usize) -> Res<()> {
        let c = &self.clients[i];
        if !c.decorated || c.fullscreen {
            return Ok(());
        }
        let f = frame_rect(c, self.screen, self.work());
        let (w, h) = (f.w, f.h);
        x.fill(c.frame, FACE, &[(0, 0, w, B), (0, h - B, w, B), (0, 0, B, h), (w - B, 0, B, h), (0, B, w, TOP - B)])?;
        x.fill(c.frame, LIGHT, &[(1, 1, w - 3, 1), (1, 1, 1, h - 3)])?;
        x.fill(c.frame, SHADOW, &[(1, h - 2, w - 2, 1), (w - 2, 1, 1, h - 2)])?;
        x.fill(c.frame, DARK, &[(0, h - 1, w, 1), (w - 1, 0, 1, h)])?;
        self.draw_title(x, fonts, i)
    }

    fn draw_title(&self, x: &X, fonts: &mut Fonts, i: usize) -> Res<()> {
        let c = &self.clients[i];
        let w = frame_rect(c, self.screen, self.work()).w - 2 * B;
        if w <= 0 {
            return Ok(());
        }
        let active = c.win == self.focus;
        let mut t = Canvas::new(w, TITLE);
        t.fill(Rect::new(0, 0, w, TITLE), if active { HILITE } else { INACTIVE });
        match &c.icon {
            Some(px) => t.icon(2, 1, px),
            None => draw_glyph(&mut t, 2, 2, Glyph::App),
        }
        let buttons = buttons(c, w);
        let right = buttons.iter().map(|b| b.1.x).min().unwrap_or(w);
        let title = fonts.fit(&c.title, true, right - 25);
        fonts.text(&mut t, 21, 2, &title, true, if active { LIGHT } else { FACE });
        for (b, r) in buttons {
            let down = self.pressed == Some((c.win, b, true));
            t.fill(r, FACE);
            if down { t.pressed(r) } else { t.raised(r) }
            let (gx, gy) = (r.x + 3 + down as i32, r.y + 2 + down as i32);
            draw_button(&mut t, gx, gy, b, c.maximized);
        }
        x.put_at(c.frame, &t, B, B)
    }

    // ---- events ----

    /// Handle an event. Returns true if nobody else needs it.
    pub fn event(&mut self, x: &X, fonts: &mut Fonts, ev: &Event) -> Res<bool> {
        match ev {
            Event::MapRequest(e) => self.manage(x, e.window)?,
            Event::ConfigureRequest(e) => self.configure_request(x, e)?,
            // Only withdrawal by the client itself; hiding unmaps the frame instead.
            Event::UnmapNotify(e) => match self.find(e.window) {
                Some(i) if e.event == self.clients[i].frame => self.unmanage(x, i, false)?,
                _ => return Ok(false),
            },
            Event::DestroyNotify(e) => match self.find(e.window) {
                Some(i) => self.unmanage(x, i, true)?,
                None => return Ok(false),
            },
            Event::ClientMessage(e) => return self.message(x, fonts, e),
            Event::PropertyNotify(e) => {
                self.property(x, fonts, e)?;
                return Ok(false);
            }
            Event::Expose(e) => match self.clients.iter().position(|c| c.frame == e.window) {
                Some(i) if e.count == 0 => self.draw_frame(x, fonts, i)?,
                Some(_) => {}
                None => return Ok(false),
            },
            // A focused window of our own handles its clicks itself.
            Event::ButtonPress(e) if e.event == self.focus => return Ok(false),
            Event::ButtonPress(e) => match self.find_any(e.event) {
                Some(i) => self.press(x, fonts, i, e)?,
                None => return Ok(false),
            },
            Event::ButtonRelease(e) => match self.clients.iter().position(|c| c.frame == e.event) {
                Some(i) => self.release(x, fonts, i, e)?,
                None => return Ok(false),
            },
            Event::MotionNotify(e) => match self.clients.iter().position(|c| c.frame == e.event) {
                Some(i) => self.motion(x, fonts, i, e)?,
                None => return Ok(false),
            },
            // Applications without a cursor of their own would inherit the resize arrow.
            Event::LeaveNotify(e) => self.set_cursor(x, e.event, 0)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn configure_request(&mut self, x: &X, e: &ConfigureRequestEvent) -> Res<()> {
        let Some(i) = self.find(e.window) else {
            let aux = ConfigureWindowAux::from_configure_request(e);
            x.conn.configure_window(e.window, &aux)?;
            return Ok(());
        };
        let c = &mut self.clients[i];
        let has = |m| e.value_mask.contains(m);
        let (dx, dy, ..) = extents(c);
        let normal = !c.maximized && !c.fullscreen;
        if normal {
            // The requested position is that of the frame's corner.
            if has(ConfigWindow::X) {
                c.r.x = e.x as i32 + dx;
            }
            if has(ConfigWindow::Y) {
                c.r.y = e.y as i32 + dy;
            }
            if has(ConfigWindow::WIDTH) {
                c.r.w = (e.width as i32).max(1);
            }
            if has(ConfigWindow::HEIGHT) {
                c.r.h = (e.height as i32).max(1);
            }
        }
        self.apply(x, i)
    }

    fn message(&mut self, x: &X, fonts: &mut Fonts, e: &ClientMessageEvent) -> Res<bool> {
        let a = &x.a;
        if e.type_ == a._NET_REQUEST_FRAME_EXTENTS {
            x.set_cards(e.window, a._NET_FRAME_EXTENTS, &[B, B, TOP, B].map(|v| v as u32))?;
            return Ok(true);
        }
        let Some(i) = self.find(e.window) else { return Ok(false) };
        let d = e.data.as_data32();
        if e.type_ == a._NET_ACTIVE_WINDOW {
            self.activate(x, i)?;
        } else if e.type_ == a._NET_CLOSE_WINDOW {
            self.close(x, i)?;
        } else if e.type_ == a.WM_CHANGE_STATE && d[0] == 3 {
            self.minimize(x, i)?;
        } else if e.type_ == a._NET_WM_STATE {
            let to = |now: bool| match d[0] {
                0 => false,
                1 => true,
                _ => !now,
            };
            let has = |p| d[1] == p || d[2] == p;
            if has(a._NET_WM_STATE_MAXIMIZED_VERT) || has(a._NET_WM_STATE_MAXIMIZED_HORZ) {
                self.set_maximized(x, i, to(self.clients[i].maximized))?;
            }
            if has(a._NET_WM_STATE_FULLSCREEN) {
                self.set_fullscreen(x, i, to(self.clients[i].fullscreen))?;
            }
            if has(a._NET_WM_STATE_ABOVE) {
                self.clients[i].above = to(self.clients[i].above);
                self.publish_state(x, i)?;
                self.restack(x)?;
            }
            if has(a._NET_WM_STATE_SKIP_TASKBAR) {
                self.clients[i].skip_taskbar = to(self.clients[i].skip_taskbar);
                self.publish_state(x, i)?;
            }
            if has(a._NET_WM_STATE_DEMANDS_ATTENTION) {
                let on = to(self.clients[i].urgent) && self.focus != self.clients[i].win;
                self.clients[i].urgent = on;
                self.publish_state(x, i)?;
            }
        } else if e.type_ == a._NET_WM_MOVERESIZE {
            const DIRS: [u8; 9] = [LEFT | UP, UP, RIGHT | UP, RIGHT, RIGHT | DOWN, DOWN, LEFT | DOWN, LEFT, 0];
            if let Some(&dir) = DIRS.get(d[2] as usize) {
                self.drag(x, fonts, i, dir, (d[0] as i32, d[1] as i32))?;
            }
        } else {
            return Ok(false);
        }
        Ok(true)
    }

    fn property(&mut self, x: &X, fonts: &mut Fonts, e: &PropertyNotifyEvent) -> Res<()> {
        let Some(i) = self.find(e.window) else { return Ok(()) };
        let is = |a: AtomEnum| e.atom == u32::from(a);
        let c = &mut self.clients[i];
        if e.atom == x.a._NET_WM_NAME || is(AtomEnum::WM_NAME) || e.atom == x.a._NET_WM_ICON {
            let icon = e.atom == x.a._NET_WM_ICON;
            let t = x.task(c.win, icon);
            if icon {
                c.icon = t.icon;
            }
            c.title = t.title;
            if c.decorated && !c.fullscreen && !c.hidden {
                self.draw_title(x, fonts, i)?;
            }
        } else if is(AtomEnum::WM_NORMAL_HINTS) {
            read_limits(x, c)?;
        } else if is(AtomEnum::WM_HINTS) || e.atom == x.a.WM_PROTOCOLS {
            let was = c.urgent;
            read_hints(x, c)?;
            c.urgent &= c.win != self.focus;
            if c.urgent != was {
                self.publish_state(x, i)?;
            }
        } else if is(AtomEnum::WM_TRANSIENT_FOR) {
            c.parent = x.cards(c.win, AtomEnum::WM_TRANSIENT_FOR, 0, 1).first().copied().unwrap_or(NONE);
        }
        Ok(())
    }

    fn part(&self, i: usize, px: i32, py: i32) -> Part {
        let c = &self.clients[i];
        if !c.decorated || c.fullscreen {
            return Part::None;
        }
        let f = frame_rect(c, self.screen, self.work());
        if let Some(b) = buttons(c, f.w - 2 * B).iter().find(|b| b.1.contains(px - B, py - B)) {
            return Part::Button(b.0);
        }
        let edge = edge_at(f.w, f.h, px, py);
        if edge != 0 && !c.maximized && !c.limits.fixed() {
            Part::Edge(edge)
        } else if py < TOP {
            Part::Title
        } else {
            Part::None
        }
    }

    fn press(&mut self, x: &X, fonts: &mut Fonts, i: usize, e: &ButtonPressEvent) -> Res<()> {
        let c = &self.clients[i];
        let win = c.win;
        if e.event == win {
            // The click that activates a window also reaches the application.
            self.activate(x, i)?;
            x.conn.allow_events(Allow::REPLAY_POINTER, e.time)?;
            return Ok(());
        }
        if self.focus != win {
            self.activate(x, i)?;
            self.draw_frame(x, fonts, i)?;
        }
        if e.detail != 1 {
            return Ok(());
        }
        let root = (e.root_x as i32, e.root_y as i32);
        if e.child == win {
            // Alt+drag; other clicks here are ones the application ignored.
            return if e.state.contains(KeyButMask::MOD1) { self.drag(x, fonts, i, 0, root) } else { Ok(()) };
        }
        match self.part(i, e.event_x as i32, e.event_y as i32) {
            Part::Button(b) => {
                self.pressed = Some((win, b, true));
                self.draw_title(x, fonts, i)?;
            }
            Part::Title => {
                let double = self.last_click.take().is_some_and(|(w, t)| w == win && t.elapsed() < DOUBLE_CLICK);
                if double {
                    let on = !self.clients[i].maximized;
                    self.set_maximized(x, i, on)?;
                } else {
                    self.last_click = Some((win, Instant::now()));
                    if !self.clients[i].maximized {
                        self.drag(x, fonts, i, 0, root)?;
                    }
                }
            }
            Part::Edge(d) => self.drag(x, fonts, i, d, root)?,
            Part::None => {}
        }
        Ok(())
    }

    fn release(&mut self, x: &X, fonts: &mut Fonts, i: usize, e: &ButtonReleaseEvent) -> Res<()> {
        if e.detail != 1 {
            return Ok(());
        }
        let Some((win, b, on)) = self.pressed.take() else { return Ok(()) };
        if self.clients[i].win != win {
            return Ok(());
        }
        self.draw_title(x, fonts, i)?;
        match b {
            _ if !on => Ok(()),
            MIN => self.minimize(x, i),
            MAX => self.set_maximized(x, i, !self.clients[i].maximized),
            _ => self.close(x, i),
        }
    }

    fn motion(&mut self, x: &X, fonts: &mut Fonts, i: usize, e: &MotionNotifyEvent) -> Res<()> {
        let part = self.part(i, e.event_x as i32, e.event_y as i32);
        if let Some((win, b, on)) = self.pressed {
            let now = part == Part::Button(b) && win == self.clients[i].win;
            if now != on {
                self.pressed = Some((win, b, now));
                self.draw_title(x, fonts, i)?;
            }
            return Ok(());
        }
        let dir = if let Part::Edge(d) = part { d } else { 0 };
        self.set_cursor(x, self.clients[i].frame, dir)
    }

    fn set_cursor(&mut self, x: &X, frame: Window, dir: u8) -> Res<()> {
        if self.hover != (frame, dir) {
            self.hover = (frame, dir);
            let cursor = self.cursors[cursor_index(dir)];
            x.conn.change_window_attributes(frame, &ChangeWindowAttributesAux::new().cursor(cursor))?;
        }
        Ok(())
    }

    /// Move (`dir` 0) or resize a window with an outline, until the button is released.
    fn drag(&mut self, x: &X, fonts: &mut Fonts, i: usize, dir: u8, from: (i32, i32)) -> Res<()> {
        let c = &self.clients[i];
        if c.fullscreen || (c.maximized && dir == 0) || (dir != 0 && (c.limits.fixed() || c.maximized)) {
            return Ok(());
        }
        let conn = &x.conn;
        let mask = EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION | EventMask::BUTTON_PRESS;
        let cursor = self.cursors[cursor_index(dir)];
        let g = conn
            .grab_pointer(false, x.root, mask, GrabMode::ASYNC, GrabMode::ASYNC, NONE, cursor, CURRENT_TIME)?
            .reply()?;
        if g.status != GrabStatus::SUCCESS {
            return Ok(());
        }
        // The button may have been released before the grab was in place.
        if !conn.query_pointer(x.root)?.reply()?.mask.contains(KeyButMask::BUTTON1) {
            conn.ungrab_pointer(CURRENT_TIME)?;
            return Ok(());
        }
        let (win, start) = (c.win, c.r);
        let (dx, dy, ew, eh) = extents(c);
        let limits = c.limits.clone();
        let work = self.work();
        // The outline is pixels inverted straight on the screen, as on NT, so no window
        // loses content and none has to repaint, however slow it is. The server is grabbed while
        // it is visible, so that nothing draws over it before it is inverted back.
        let gc = conn.generate_id()?;
        let aux = CreateGCAux::new()
            .function(GX::XOR)
            // Flipping the top bit of each channel shows on any color, mid gray included.
            .foreground(x.pixel(0x808080))
            .subwindow_mode(SubwindowMode::INCLUDE_INFERIORS)
            .graphics_exposures(0);
        conn.create_gc(gc, x.root, &aux)?;
        let invert = |r: Rect| -> Res<()> {
            // The four sides do not overlap: inverting a pixel twice would restore it.
            let (l, t, w, h) = (r.x - dx, r.y - dy, r.w + ew, r.h + eh);
            let side = |x: i32, y: i32, w: i32, h: i32| Rectangle {
                x: x as i16,
                y: y as i16,
                width: w.max(0) as u16,
                height: h.max(0) as u16,
            };
            let sides = [
                side(l, t, w, LINE),
                side(l, t + h - LINE, w, LINE),
                side(l, t + LINE, LINE, h - 2 * LINE),
                side(l + w - LINE, t + LINE, LINE, h - 2 * LINE),
            ];
            conn.poly_fill_rectangle(x.root, gc, &sides)?;
            Ok(())
        };
        let (mut now, mut shown) = (start, false);
        loop {
            let (mut done, mut pos) = (false, None);
            let mut damaged = Vec::new();
            let mut next = Some(conn.wait_for_event()?);
            while let Some(ev) = next {
                match ev {
                    Event::MotionNotify(e) => pos = Some((e.root_x as i32, e.root_y as i32)),
                    Event::ButtonRelease(e) => {
                        pos = Some((e.root_x as i32, e.root_y as i32));
                        done = true;
                    }
                    Event::ButtonPress(_) => {}
                    // Raising the window exposed its frame: paint it now, not after the drag.
                    Event::Expose(e) => match self.clients.iter().position(|c| c.frame == e.window) {
                        Some(j) if !damaged.contains(&j) => damaged.push(j),
                        Some(_) => {}
                        None => self.queue.push_back(ev),
                    },
                    other => self.queue.push_back(other),
                }
                next = if done { None } else { conn.poll_for_event()? };
            }
            if !damaged.is_empty() {
                // Painting over the outline would leave marks, so it is taken off first.
                if shown {
                    invert(now)?;
                }
                for j in damaged {
                    self.draw_frame(x, fonts, j)?;
                }
                if shown {
                    invert(now)?;
                }
            }
            if let Some(p) = pos {
                let r = dragged(start, dir, p.0 - from.0, p.1 - from.1, &limits, work, dy);
                if !shown && (p.0 - from.0).abs() + (p.1 - from.1).abs() > 3 {
                    conn.grab_server()?;
                    invert(r)?;
                    (now, shown) = (r, true);
                } else if shown && r != now {
                    invert(now)?;
                    invert(r)?;
                    now = r;
                }
            }
            conn.flush()?;
            if done {
                break;
            }
        }
        if shown {
            invert(now)?;
            conn.ungrab_server()?;
        }
        conn.free_gc(gc)?;
        conn.ungrab_pointer(CURRENT_TIME)?;
        if now != start {
            self.last_click = None;
            if let Some(i) = self.find(win) {
                self.clients[i].r = now;
                self.apply(x, i)?;
            }
        }
        Ok(())
    }

    /// Alt+Tab: show the windows and activate the chosen one when Alt is released.
    pub fn switch(&mut self, x: &X, fonts: &mut Fonts, tab: Keycode, alt: &[Keycode], back: bool) -> Res<()> {
        // Most recently used first.
        let order: Vec<Window> = self
            .stack
            .iter()
            .rev()
            .copied()
            .filter(|&w| self.find(w).is_some_and(|i| !self.clients[i].skip_taskbar))
            .collect();
        if order.is_empty() {
            return Ok(());
        }
        let conn = &x.conn;
        let k = conn.grab_keyboard(false, x.root, CURRENT_TIME, GrabMode::ASYNC, GrabMode::ASYNC)?.reply()?;
        if k.status != GrabStatus::SUCCESS {
            return Ok(());
        }
        let n = order.len();
        let step = |s: usize, back: bool| if back { (s + n - 1) % n } else { (s + 1) % n };
        let mut sel = step(0, back);
        if order[0] != self.focus && !back {
            sel = 0;
        }
        const CELL: i32 = 30;
        let cols = (n as i32).min((self.screen.0 - 60) / CELL).max(1);
        let rows = (n as i32 + cols - 1) / cols;
        let (w, h) = ((cols * CELL + 24).max(280), rows * CELL + 52);
        let r = Rect::new((self.screen.0 - w) / 2, (self.screen.1 - h) / 2, w, h);
        let pop = x.window(r, true, EventMask::NO_EVENT)?;
        conn.map_window(pop)?;
        let draw = |fonts: &mut Fonts, sel: usize| -> Res<()> {
            let mut c = Canvas::new(w, h);
            c.popup(Rect::new(0, 0, w, h));
            let x0 = (w - cols * CELL) / 2;
            for (j, &win) in order.iter().enumerate() {
                let cell = Rect::new(x0 + j as i32 % cols * CELL, 12 + j as i32 / cols * CELL, CELL, CELL);
                let icon = self.find(win).and_then(|i| self.clients[i].icon.as_ref());
                match icon {
                    Some(px) => c.icon(cell.x + 7, cell.y + 7, px),
                    None => draw_glyph(&mut c, cell.x + 7, cell.y + 8, Glyph::App),
                }
                if j == sel {
                    for d in 1..3 {
                        c.outline(Rect::new(cell.x + d, cell.y + d, CELL - 2 * d, CELL - 2 * d), HILITE);
                    }
                }
            }
            let label = Rect::new(12, h - 32, w - 24, 20);
            c.sunken(label);
            let title = self.find(order[sel]).map_or("", |i| &self.clients[i].title);
            let title = fonts.fit(title, false, label.w - 8);
            let tw = fonts.width(&title, false);
            fonts.text(&mut c, label.x + (label.w - tw) / 2, label.y + 3, &title, false, DARK);
            x.put(pop, &c, Rect::new(0, 0, w, h))
        };
        let mut pick = None;
        let mut later = VecDeque::new();
        // Alt may already be up again when the grab becomes active.
        let held = conn.query_pointer(x.root)?.reply()?.mask.contains(KeyButMask::MOD1);
        if held {
            draw(fonts, sel)?;
            conn.flush()?;
            loop {
                match conn.wait_for_event()? {
                    Event::KeyPress(e) if e.detail == tab => {
                        sel = step(sel, e.state.contains(KeyButMask::SHIFT));
                        draw(fonts, sel)?;
                    }
                    Event::KeyRelease(e) if alt.contains(&e.detail) => {
                        pick = Some(order[sel]);
                        break;
                    }
                    Event::KeyPress(e) if x.is_escape(e.detail) => break,
                    Event::Expose(e) if e.window == pop => draw(fonts, sel)?,
                    Event::KeyPress(_) | Event::KeyRelease(_) => {}
                    other => later.push_back(other),
                }
                conn.flush()?;
            }
        } else {
            pick = Some(order[sel]);
        }
        self.queue.append(&mut later);
        conn.ungrab_keyboard(CURRENT_TIME)?;
        conn.destroy_window(pop)?;
        match pick.and_then(|w| self.find(w)) {
            Some(i) => self.activate(x, i),
            None => Ok(()),
        }
    }
}


fn can_maximize(c: &Client) -> bool {
    c.decorated && !c.limits.fixed()
}

/// Offset of the client inside its frame, and how much larger the frame is.
fn extents(c: &Client) -> (i32, i32, i32, i32) {
    if c.decorated && !c.fullscreen { (B, TOP, 2 * B, TOP + B) } else { (0, 0, 0, 0) }
}

/// Frame position on the screen for the current state.
fn frame_rect(c: &Client, screen: (i32, i32), work: Rect) -> Rect {
    if c.fullscreen {
        return Rect::new(0, 0, screen.0, screen.1);
    }
    if c.maximized {
        // As on NT, the borders of a maximized window lie outside the work area.
        return Rect::new(-B, -B, work.w + 2 * B, work.h + 2 * B);
    }
    let (dx, dy, ew, eh) = extents(c);
    Rect::new(c.r.x - dx, c.r.y - dy, c.r.w + ew, c.r.h + eh)
}

/// Which edges of a `w` x `h` frame are at this point.
fn edge_at(w: i32, h: i32, x: i32, y: i32) -> u8 {
    let on = x < B || y < B || x >= w - B || y >= h - B;
    if !on {
        return 0;
    }
    let mut d = 0;
    if x < CORNER {
        d |= LEFT;
    } else if x >= w - CORNER {
        d |= RIGHT;
    }
    if y < CORNER {
        d |= UP;
    } else if y >= h - CORNER {
        d |= DOWN;
    }
    // In the middle of an edge only that edge counts; near a corner both do.
    d
}

/// New client rectangle after dragging by (mx, my).
fn dragged(s: Rect, dir: u8, mx: i32, my: i32, l: &Limits, work: Rect, dy: i32) -> Rect {
    if dir == 0 {
        // The title bar stays reachable: not above the screen nor behind the taskbar.
        let y = (s.y + my).clamp(dy.min(work.h - 4), (work.h - 4).max(dy));
        let x = (s.x + mx).clamp(40 - s.w, work.w - 40);
        return Rect::new(x, y, s.w, s.h);
    }
    let w = s.w + if dir & RIGHT != 0 { mx } else if dir & LEFT != 0 { -mx } else { 0 };
    let h = s.h + if dir & DOWN != 0 { my } else if dir & UP != 0 { -my } else { 0 };
    let min = (l.min.0.max(60), l.min.1.max(1));
    let (w, h) = l.apply(w.max(min.0), h.max(min.1), true);
    // An axis that is not dragged keeps its size exactly.
    let w = if dir & (LEFT | RIGHT) == 0 { s.w } else { w };
    let h = if dir & (UP | DOWN) == 0 { s.h } else { h };
    Rect::new(
        if dir & LEFT != 0 { s.x + s.w - w } else { s.x },
        if dir & UP != 0 { s.y + s.h - h } else { s.y },
        w,
        h,
    )
}

fn cursor_index(dir: u8) -> usize {
    [0, LEFT, RIGHT, UP, LEFT | UP, RIGHT | UP, DOWN, LEFT | DOWN, RIGHT | DOWN]
        .iter()
        .position(|&d| d == dir)
        .unwrap_or(0)
}

/// Title bar buttons in title coordinates, for a title `w` wide.
fn buttons(c: &Client, w: i32) -> Vec<(u8, Rect)> {
    let at = |x| Rect::new(x, 2, BTN_W, BTN_H);
    let close = w - BTN_W - 2;
    let mut v = vec![(CLOSE, at(close))];
    if can_maximize(c) {
        v.push((MAX, at(close - BTN_W - 2)));
        v.push((MIN, at(close - 2 * BTN_W - 2)));
    } else if c.parent == NONE && !c.dialog {
        v.push((MIN, at(close - BTN_W - 2)));
    }
    v
}

fn draw_button(t: &mut Canvas, x: i32, y: i32, b: u8, maximized: bool) {
    let rows: &[&str] = match b {
        MIN => &["", "", "", "", "", "", "", " ######", " ######"],
        MAX if maximized => &[
            "  ######",
            "  ######",
            "  #    #",
            "###### #",
            "###### #",
            "#    ###",
            "#    #",
            "#    #",
            "######",
        ],
        MAX => &[
            "#########",
            "#########",
            "#       #",
            "#       #",
            "#       #",
            "#       #",
            "#       #",
            "#       #",
            "#########",
        ],
        _ => &["", " ##    ##", "  ##  ##", "   ####", "    ##", "   ####", "  ##  ##", " ##    ##"],
    };
    t.art(x, y, rows, &[(b'#', DARK)]);
}

/// Read size limits. Returns true if the application chose its position.
fn read_limits(x: &X, c: &mut Client) -> Res<bool> {
    let h = WmSizeHints::get_normal_hints(&x.conn, c.win)?.reply().ok().flatten().unwrap_or_default();
    let min = h.min_size.or(h.base_size).unwrap_or((1, 1));
    c.limits = Limits {
        min,
        max: h.max_size.unwrap_or((0, 0)),
        base: h.base_size.or(h.min_size).unwrap_or((0, 0)),
        inc: h.size_increment.unwrap_or((0, 0)),
    };
    let by_user = matches!(h.position, Some((WmSizeHintsSpecification::UserSpecified, ..)));
    // Toolkits often claim a program position of (0, 0) without meaning it.
    Ok(by_user || (h.position.is_some() && (c.r.x, c.r.y) != (0, 0)))
}

fn read_hints(x: &X, c: &mut Client) -> Res<()> {
    let h = WmHints::get(&x.conn, c.win)?.reply().ok().flatten();
    c.input = h.as_ref().and_then(|h| h.input).unwrap_or(true);
    c.urgent = h.is_some_and(|h| h.urgent);
    let p = x.cards(c.win, x.a.WM_PROTOCOLS, 0, 32);
    c.delete = p.contains(&x.a.WM_DELETE_WINDOW);
    c.take_focus = p.contains(&x.a.WM_TAKE_FOCUS);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: Rect = Rect { x: 0, y: 0, w: 800, h: 572 };

    #[test]
    fn sizes_respect_the_application_limits() {
        let l = Limits { min: (20, 20), max: (200, 100), base: (4, 4), inc: (6, 13) };
        assert_eq!(l.apply(1, 1, false), (20, 20));
        assert_eq!(l.apply(999, 999, false), (200, 100));
        let (w, h) = l.apply(100, 60, true);
        assert_eq!(((w - 4) % 6, (h - 4) % 13), (0, 0));
        assert!(Limits { min: (5, 5), max: (5, 5), ..Default::default() }.fixed());
        assert!(!Limits::default().fixed());
    }

    #[test]
    fn resizing_keeps_the_opposite_edge() {
        let s = Rect::new(100, 100, 300, 200);
        let l = Limits::default();
        let r = dragged(s, LEFT | UP, 30, -20, &l, WORK, TOP);
        assert_eq!((r.x + r.w, r.y + r.h), (400, 300));
        assert_eq!((r.w, r.h), (270, 220));
        let r = dragged(s, RIGHT, 50, 999, &l, WORK, TOP);
        assert_eq!(r, Rect::new(100, 100, 350, 200));
        // Dragging past the other side stops at the minimum size.
        assert!(dragged(s, LEFT, 5000, 0, &l, WORK, TOP).w >= 60);
    }

    #[test]
    fn moving_keeps_the_title_bar_reachable() {
        let s = Rect::new(100, 100, 300, 200);
        for (mx, my) in [(-5000, -5000), (5000, 5000)] {
            let r = dragged(s, 0, mx, my, &Limits::default(), WORK, TOP);
            assert!(r.y >= TOP && r.y < WORK.h && r.x + r.w >= 40 && r.x <= WORK.w - 40);
            assert_eq!((r.w, r.h), (300, 200));
        }
    }

    #[test]
    fn frame_edges_are_found() {
        assert_eq!(edge_at(200, 100, 100, 50), 0);
        assert_eq!(edge_at(200, 100, 0, 50), LEFT);
        assert_eq!(edge_at(200, 100, 100, 99), DOWN);
        assert_eq!(edge_at(200, 100, 199, 99), RIGHT | DOWN);
        assert_eq!(edge_at(200, 100, 10, 0), LEFT | UP);
        for d in 0..11 {
            assert!(cursor_index(d) < 9);
        }
    }
}

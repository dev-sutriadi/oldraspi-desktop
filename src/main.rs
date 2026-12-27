//! rdesk: a small desktop taskbar in the style of classic Windows NT, for Raspberry Pi 1.

mod apps;
mod asroot;
mod config;
mod dialog;
mod draw;
mod icons;
mod lang;
mod menu;
mod run;
mod wm;
mod x;

use config::Config;
use dialog::{Answer, Dialog};
use draw::*;
use menu::{Action, Glyph, Item, Key, Menu, Outcome, WinOp};
use run::{Input, RunBox};
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::time::{Duration, Instant};
use wm::Wm;
use x::{locks, Res, Task, X};
use x11rb::connection::Connection;
use x11rb::errors::ReplyError;
use x11rb::properties::{WmHints, WmSizeHints, WmSizeHintsSpecification};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::CURRENT_TIME;

const BAR_H: i32 = 28;
const START_W: i32 = 64;
const TIP_DELAY: Duration = Duration::from_millis(500);
/// How long a program started from the clock is watched for rejecting its options.
const PROBE: Duration = Duration::from_secs(3);
const TASK_MAX: i32 = 160;
/// How long the pointer rests on a menu item before its submenu opens.
const SUBMENU_DELAY: Duration = Duration::from_millis(200);

const HELP: &str = "\
rdesk - taskbar bergaya Windows NT klasik / classic Windows NT style taskbar

Usage: rdesk [--wm | --setup | --setup-wm | --undo | --help | --version]

  --wm        atur jendela juga, tanpa IceWM / manage windows too, without IceWM
  --setup     pakai rdesk sebagai taskbar IceWM / replace the IceWM taskbar
  --setup-wm  pakai rdesk sebagai pengganti IceWM / replace IceWM altogether
  --undo      kembalikan pengaturan lama / restore the old settings

Settings: /etc/xdg/rdesk/rdesk.conf, then ~/.config/rdesk/rdesk.conf
  terminal = xterm
  logout   = icesh logout
  reboot   = xterm -e sudo reboot
  poweroff = xterm -e sudo poweroff
  screenshot = rpaint --screenshot

Right click a program in the Start menu to run it as root; rdesk --as-root PROGRAM does the same.
Keys: Ctrl+Esc or Super opens the Start menu, then R opens Run. Print Screen takes a screenshot, Alt+Print Screen one of the active window,
Ctrl+Print Screen one of an area chosen with the mouse.
The clock: click for the calendar, right click to set date and time, hover for the date.
With --wm: Alt+Tab, Alt+F4, and Alt+drag to move a window.";

/// Keysym of a key press in a keyboard map of (first keycode, keysyms per keycode, keysyms).
fn keysym((min, per, map): &(Keycode, usize, Vec<Keysym>), e: &KeyPressEvent) -> Keysym {
    let at = (e.detail.saturating_sub(*min)) as usize * per;
    let sym = |i: usize| if i < *per { map.get(at + i).copied().unwrap_or(0) } else { 0 };
    let (base, upper) = (sym(0), if sym(1) != 0 { sym(1) } else { sym(0) });
    let on = |m| e.state.contains(m);
    let keypad = (0xff80..=0xffbd).contains(&upper);
    let letter = key_char(base).is_some_and(char::is_alphabetic);
    let shift = on(KeyButMask::SHIFT) ^ (letter && on(KeyButMask::LOCK)) ^ (keypad && on(KeyButMask::MOD2));
    if shift { upper } else { base }
}

struct Desk {
    x: X,
    f: Fonts,
    cfg: Config,
    screen: (i32, i32),
    bar: Window,
    canvas: Canvas,
    /// What the X server currently shows, so that only changes are sent.
    shown: Canvas,
    tasks: Vec<Task>,
    active: Window,
    desktop: Option<u32>,
    clock: String,
    keyboard: lang::Keyboard,
    menu: Option<Menu>,
    /// The open menu is the Start menu.
    start: bool,
    /// Last pointer position while a menu is open.
    pointer: (i32, i32),
    settle_at: Option<Instant>,
    dialog: Option<Dialog>,
    runbox: Option<RunBox>,
    history: Vec<String>,
    /// Keyboard map: first keycode, keysyms per keycode, keysyms.
    keymap: (Keycode, usize, Vec<Keysym>),
    apps: Vec<apps::App>,
    stamp: Option<Vec<Option<std::time::SystemTime>>>,
    children: Vec<Child>,
    /// Just started programs that are expected to understand a given option.
    probes: Vec<(Child, Vec<String>, Instant)>,
    /// When to show the date above the clock.
    tip_at: Option<Instant>,
    tip: Option<Tip>,
    keys: Vec<(Keycode, Keysym)>,
    /// Present when rdesk manages the windows itself.
    wm: Option<Wm>,
    quit: bool,
}

const K_ESC: Keysym = 0xff1b;
const K_SUPER_L: Keysym = 0xffeb;
const K_SUPER_R: Keysym = 0xffec;
const K_TAB: Keysym = 0xff09;
const K_F4: Keysym = 0xffc1;
const K_PRINT: Keysym = 0xff61;
const K_ALT_L: Keysym = 0xffe9;
const K_ALT_R: Keysym = 0xffea;
const KEYSYMS: [Keysym; 14] = [
    K_ESC, 0xff0d, 0xff8d, 0xff51, 0xff52, 0xff53, 0xff54, K_SUPER_L, K_SUPER_R, K_TAB, K_F4, K_ALT_L, K_ALT_R,
    K_PRINT,
];

fn main() {
    let mut manage = false;
    match std::env::args().nth(1).as_deref() {
        None => {}
        Some("--wm") => manage = true,
        Some("--as-root") => std::process::exit(asroot::main(std::env::args().skip(2).collect())),
        Some("--help" | "-h") => return println!("{HELP}"),
        Some("--version" | "-V") => return println!("rdesk {}", env!("CARGO_PKG_VERSION")),
        Some(o @ ("--setup" | "--setup-wm" | "--undo")) => std::process::exit(setup(o)),
        Some(o) => {
            eprintln!("rdesk: unknown option: {o}\n\n{HELP}");
            std::process::exit(2);
        }
    }
    if let Err(e) = Desk::new(manage).and_then(|mut d| d.run()) {
        eprintln!("rdesk: {e}");
        std::process::exit(1);
    }
}

/// Run the embedded setup script and return its exit status.
fn setup(option: &str) -> i32 {
    let run = || {
        let exe = std::env::current_exe()?;
        Command::new("/bin/sh").args(["-c", include_str!("setup.sh"), "rdesk", option]).arg(exe).status()
    };
    match run() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("rdesk: {e}");
            1
        }
    }
}

impl Desk {
    fn new(manage: bool) -> Res<Self> {
        let f = Fonts::load()?;
        let x = X::open()?;
        let screen = x.screen_size()?;
        let bar = x.window(
            Rect::new(0, screen.1 - BAR_H, screen.0, BAR_H),
            false,
            EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION | EventMask::LEAVE_WINDOW,
        )?;
        let mut d = Desk {
            f,
            cfg: Config::load(),
            screen,
            bar,
            canvas: Canvas::new(screen.0, BAR_H),
            shown: Canvas::new(1, 1),
            tasks: Vec::new(),
            active: 0,
            desktop: None,
            clock: String::new(),
            keyboard: lang::Keyboard::default(),
            menu: None,
            start: false,
            pointer: (0, 0),
            settle_at: None,
            dialog: None,
            runbox: None,
            history: Vec::new(),
            keymap: (8, 1, Vec::new()),
            apps: Vec::new(),
            stamp: None,
            children: Vec::new(),
            probes: Vec::new(),
            tip_at: None,
            tip: None,
            keys: Vec::new(),
            wm: None,
            quit: false,
            x,
        };
        d.setup(manage)?;
        Ok(d)
    }

    fn setup(&mut self, manage: bool) -> Res<()> {
        let (x, a) = (&self.x, &self.x.a);
        x.set_title(self.bar, "rdesk")?;
        x.set_atoms(self.bar, a._NET_WM_WINDOW_TYPE, &[a._NET_WM_WINDOW_TYPE_DOCK])?;
        x.set_atoms(self.bar, a._NET_WM_STATE, &[a._NET_WM_STATE_STICKY, a._NET_WM_STATE_SKIP_TASKBAR])?;
        x.set_cards(self.bar, a._NET_WM_DESKTOP, &[u32::MAX])?;
        // Clicking the taskbar must not take the keyboard focus away from the active window.
        WmHints { input: Some(false), ..Default::default() }.set(&x.conn, self.bar)?;
        // Without a user position some window managers place docks at the top.
        let pos = (WmSizeHintsSpecification::UserSpecified, 0, self.screen.1 - BAR_H);
        WmSizeHints { position: Some(pos), ..Default::default() }.set_normal_hints(&x.conn, self.bar)?;
        self.struts()?;
        x.conn.map_window(self.bar)?;
        if manage {
            self.wm = Some(Wm::start(x, self.bar, self.screen, BAR_H)?);
        } else {
            let mask = EventMask::PROPERTY_CHANGE | EventMask::STRUCTURE_NOTIFY;
            x.conn.change_window_attributes(x.root, &ChangeWindowAttributesAux::new().event_mask(mask))?;
        }
        self.load_keys()?;
        self.grab_keys()?;
        match lang::Keyboard::watch(&self.x) {
            Ok(k) => self.keyboard = k,
            Err(e) => eprintln!("rdesk: no keyboard indicator: {e}"),
        }
        // As the whole desktop we also put back what the user chose in the Control Panel.
        if manage && apps::installed("rcontrol") {
            self.x.conn.flush()?;
            drop(self.spawn(&["rcontrol".to_string(), "--restore".to_string()]));
        }
        self.refresh_tasks()
    }

    fn struts(&self) -> Res<()> {
        let (h, w) = (BAR_H as u32, self.screen.0 as u32);
        self.x.set_cards(self.bar, self.x.a._NET_WM_STRUT, &[0, 0, 0, h])?;
        let partial = [0, 0, 0, h, 0, 0, 0, 0, 0, 0, 0, w - 1];
        self.x.set_cards(self.bar, self.x.a._NET_WM_STRUT_PARTIAL, &partial)
    }

    fn load_keys(&mut self) -> Res<()> {
        let s = self.x.conn.setup();
        let (min, max) = (s.min_keycode, s.max_keycode);
        let m = self.x.conn.get_keyboard_mapping(min, max - min + 1)?.reply()?;
        let per = m.keysyms_per_keycode.max(1) as usize;
        self.keys = m
            .keysyms
            .chunks(per)
            .zip(min..=max)
            .filter(|(c, _)| KEYSYMS.contains(&c[0]))
            .map(|(c, k)| (k, c[0]))
            .collect();
        self.keymap = (min, per, m.keysyms);
        let escape = self.keys.iter().filter(|k| k.1 == K_ESC).map(|k| k.0).collect();
        self.x.set_escape(escape);
        Ok(())
    }

    fn grab_keys(&self) -> Res<()> {
        let c = &self.x.conn;
        c.ungrab_key(0u8, self.x.root, ModMask::ANY)?;
        for &(code, sym) in &self.keys {
            let base = match sym {
                K_ESC => ModMask::CONTROL,
                K_SUPER_L | K_SUPER_R => ModMask::from(0u16),
                K_TAB | K_F4 if self.wm.is_some() => ModMask::M1,
                // Plain, with Alt and with Ctrl, each only while it has a command.
                K_PRINT => ModMask::from(0u16),
                _ => continue,
            };
            let mut bases = vec![base];
            if sym == K_PRINT {
                bases.clear();
                if !self.cfg.screenshot.is_empty() {
                    bases.push(ModMask::from(0u16));
                }
                if !self.cfg.screenshot_window.is_empty() {
                    bases.push(ModMask::M1);
                }
                if !self.cfg.screenshot_area.is_empty() {
                    bases.push(ModMask::CONTROL);
                }
            }
            let mut taken = false;
            // Alt+Shift+Tab goes backwards.
            let shift = if sym == K_TAB { ModMask::SHIFT } else { ModMask::from(0u16) };
            let mods = bases.iter().flat_map(|&b| locks().into_iter().flat_map(move |l| [b | l, b | l | shift]));
            for m in mods {
                let r = c.grab_key(false, self.x.root, m, code, GrabMode::ASYNC, GrabMode::ASYNC)?;
                match r.check() {
                    Ok(()) => {}
                    Err(ReplyError::X11Error(_)) => taken = true,
                    Err(e) => return Err(e.into()),
                }
            }
            if taken {
                let name = match sym {
                    K_ESC => "Ctrl+Esc",
                    K_TAB => "Alt+Tab",
                    K_F4 => "Alt+F4",
                    K_PRINT => "Print Screen",
                    _ => "Super",
                };
                eprintln!("rdesk: {name} is already used by another program");
            }
        }
        Ok(())
    }

    fn run(&mut self) -> Res<()> {
        let mut next = None;
        loop {
            // Drain everything first so that bursts of changes cost one redraw.
            let (mut list, mut state) = (false, false);
            while let Some(ev) = match next.take().or_else(|| self.wm.as_mut()?.queue.pop_front()) {
                Some(ev) => Some(ev),
                None => self.x.conn.poll_for_event()?,
            } {
                if let Some(wm) = &mut self.wm {
                    if wm.event(&self.x, &mut self.f, &ev)? {
                        continue;
                    }
                }
                self.event(ev, &mut list, &mut state)?;
            }
            if self.quit {
                return self.wm.as_mut().map_or(Ok(()), |wm| wm.stop(&self.x));
            }
            if list {
                self.refresh_tasks()?;
            } else if state {
                self.refresh_state();
            }
            if self.settle_at.is_some_and(|t| t <= Instant::now()) {
                self.settle_at = None;
                if let Some(m) = &mut self.menu {
                    m.settle(&self.x, &mut self.f, self.pointer.0, self.pointer.1)?;
                }
            }
            self.check_probes()?;
            self.children.retain_mut(|c| matches!(c.try_wait(), Ok(None)));
            if self.tip_at.is_some_and(|t| t <= Instant::now()) {
                self.tip_at = None;
                self.show_tip()?;
            }
            let wake = self.tick();
            self.draw();
            self.present()?;
            self.x.conn.flush()?;
            // Waiting for replies above may have queued events that poll() cannot see.
            next = self.x.conn.poll_for_event()?;
            let queued = self.wm.as_ref().is_some_and(|w| !w.queue.is_empty());
            if next.is_none() && !queued {
                self.wait(wake)?;
            }
        }
    }

    /// Update the clock and return the milliseconds until it changes.
    fn tick(&mut self) -> i32 {
        let tm = local_time();
        self.clock = clock_text(tm.tm_hour, tm.tm_min, self.cfg.hours12);
        (60 - tm.tm_sec.min(59)) * 1000
    }

    fn wait(&self, mut ms: i32) -> Res<()> {
        for t in [self.settle_at, self.tip_at].into_iter().flatten() {
            ms = ms.min(t.saturating_duration_since(Instant::now()).as_millis() as i32 + 1);
        }
        // Nothing wakes us when a child exits.
        if !self.probes.is_empty() {
            ms = ms.min(100);
        }
        let mut p = libc::pollfd { fd: self.x.conn.stream().as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one valid pollfd is passed.
        if unsafe { libc::poll(&mut p, 1, ms) } < 0 {
            let e = std::io::Error::last_os_error();
            if e.kind() != std::io::ErrorKind::Interrupted {
                return Err(e.into());
            }
        }
        Ok(())
    }

    fn event(&mut self, ev: Event, list: &mut bool, state: &mut bool) -> Res<()> {
        match ev {
            Event::Expose(e) if e.count == 0 => {
                if e.window == self.bar {
                    self.shown = Canvas::new(1, 1);
                } else if let Some(d) = self.dialog.as_ref().filter(|d| d.win == e.window) {
                    d.expose(&self.x)?;
                } else if let Some(b) = self.runbox.as_ref().filter(|b| b.win == e.window) {
                    b.expose(&self.x)?;
                } else if let Some(t) = self.tip.as_ref().filter(|t| t.win == e.window) {
                    self.x.put_at(t.win, &t.canvas, 0, 0)?;
                } else if let Some(m) = &self.menu {
                    m.expose(&self.x, e.window)?;
                }
            }
            Event::PropertyNotify(e) => self.property(e, list, state),
            Event::ConfigureNotify(e) if e.window == self.x.root => {
                self.screen = (e.width as i32, e.height as i32);
                self.canvas = Canvas::new(self.screen.0, BAR_H);
                self.shown = Canvas::new(1, 1);
                self.x.conn.configure_window(
                    self.bar,
                    &ConfigureWindowAux::new()
                        .x(0)
                        .y(self.screen.1 - BAR_H)
                        .width(self.screen.0 as u32)
                        .height(BAR_H as u32),
                )?;
                self.struts()?;
                if let Some(wm) = &mut self.wm {
                    wm.resize_screen(&self.x, self.screen)?;
                }
            }
            Event::MappingNotify(e) if e.request != Mapping::POINTER => {
                self.load_keys()?;
                self.grab_keys()?;
            }
            Event::ButtonPress(e) => self.press(e)?,
            Event::XkbStateNotify(e) => self.keyboard.group = usize::from(u8::from(e.group)),
            Event::ButtonRelease(e) => {
                // Press, drag to an item and release also works, as on NT.
                let (px, py) = (e.root_x as i32, e.root_y as i32);
                if e.detail == 1 && self.menu.as_ref().is_some_and(|m| m.contains(px, py)) {
                    self.menu_click(px, py)?;
                }
            }
            Event::MotionNotify(e) => {
                self.pointer = (e.root_x as i32, e.root_y as i32);
                if self.menu.is_none() && e.event == self.bar {
                    if !self.clock_rect().contains(e.event_x as i32, e.event_y as i32) {
                        self.hide_tip()?;
                    } else if self.tip.is_none() && self.tip_at.is_none() {
                        self.tip_at = Some(Instant::now() + TIP_DELAY);
                    }
                }
                if let Some(m) = &mut self.menu {
                    if m.hover(&self.x, &mut self.f, self.pointer.0, self.pointer.1)? {
                        self.settle_at = Some(Instant::now() + SUBMENU_DELAY);
                    }
                }
            }
            Event::LeaveNotify(e) if e.event == self.bar => self.hide_tip()?,
            Event::KeyPress(e) => self.key(e)?,
            Event::ClientMessage(e) if e.data.as_data32()[0] == self.x.a.WM_DELETE_WINDOW => {
                if self.runbox.as_ref().is_some_and(|b| b.win == e.window) {
                    self.close_run()?;
                } else {
                    self.close_dialog()?;
                }
            }
            // Windows can vanish between an event and our request about them.
            Event::Error(_) => {}
            _ => {}
        }
        Ok(())
    }

    fn property(&mut self, e: PropertyNotifyEvent, list: &mut bool, state: &mut bool) {
        let a = &self.x.a;
        if e.window == self.x.root {
            if e.atom == a._XKB_RULES_NAMES {
                if let Err(e) = self.keyboard.reload(&self.x) {
                    eprintln!("rdesk: {e}");
                }
            }
            *list |= e.atom == a._NET_CLIENT_LIST;
            *state |= e.atom == a._NET_ACTIVE_WINDOW || e.atom == a._NET_CURRENT_DESKTOP;
            return;
        }
        let name = u32::from(AtomEnum::WM_NAME);
        let shown = [a._NET_WM_NAME, name, a._NET_WM_STATE, a._NET_WM_DESKTOP, a._NET_WM_WINDOW_TYPE];
        let icon = e.atom == a._NET_WM_ICON;
        if icon || shown.contains(&e.atom) {
            if let Some(t) = self.tasks.iter_mut().find(|t| t.win == e.window) {
                let old = t.icon.take();
                *t = self.x.task(e.window, icon);
                if !icon {
                    t.icon = old;
                }
            }
        }
    }

    fn refresh_state(&mut self) {
        let one = |p| self.x.cards(self.x.root, p, 0, 1).first().copied();
        self.active = one(self.x.a._NET_ACTIVE_WINDOW).unwrap_or(0);
        self.desktop = one(self.x.a._NET_CURRENT_DESKTOP);
    }

    fn refresh_tasks(&mut self) -> Res<()> {
        let list = self.x.cards(self.x.root, self.x.a._NET_CLIENT_LIST, 0, 1024);
        self.tasks.retain(|t| list.contains(&t.win));
        for win in list {
            let own = win == self.bar
                || self.dialog.as_ref().is_some_and(|d| d.win == win)
                || self.runbox.as_ref().is_some_and(|b| b.win == win);
            if own || self.tasks.iter().any(|t| t.win == win) {
                continue;
            }
            self.x.conn.change_window_attributes(
                win,
                &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE),
            )?;
            self.tasks.push(self.x.task(win, true));
        }
        self.refresh_state();
        Ok(())
    }

    /// Task buttons with their positions.
    fn layout(&self) -> Vec<(usize, Rect)> {
        let vis: Vec<usize> = self
            .tasks
            .iter()
            .enumerate()
            .filter(|(_, t)| !t.skip && (t.desktop.is_none() || self.desktop.is_none() || t.desktop == self.desktop))
            .map(|(i, _)| i)
            .collect();
        let x0 = 2 + START_W + 4;
        let slots = task_slots(self.language_rect().unwrap_or(self.clock_rect()).x - 4 - x0, vis.len() as i32);
        vis.into_iter()
            .zip(slots)
            .map(|(i, (x, w))| (i, Rect::new(x0 + x, 4, w, 22)))
            .collect()
    }

    fn clock_rect(&self) -> Rect {
        // "12:00 PM" needs a little more room than "12:00".
        let w = if self.cfg.hours12 { 68 } else { 60 };
        Rect::new(self.screen.0 - w - 2, 4, w, 22)
    }

    /// The keyboard language button, when there are two or more to switch between.
    fn language_rect(&self) -> Option<Rect> {
        self.keyboard.several().then(|| Rect::new(self.clock_rect().x - 30, 4, 28, 22))
    }

    fn start_rect() -> Rect {
        Rect::new(2, 4, START_W, 22)
    }

    fn draw(&mut self) {
        let slots = self.layout();
        let clock = self.clock_rect();
        let language = self.language_rect().map(|r| (r, self.keyboard.label()));
        let (c, f) = (&mut self.canvas, &mut self.f);
        c.fill(Rect::new(0, 0, c.w, c.h), FACE);
        c.fill(Rect::new(0, 1, c.w, 1), LIGHT);

        let r = Self::start_rect();
        let down = (self.menu.is_some() && self.start) as i32;
        if down == 1 { c.pressed(r) } else { c.raised(r) }
        if let Some(logo) = icons::find("rdesk") {
            c.icon(r.x + 4 + down, r.y + 3 + down, &icons::pixels(logo));
        }
        f.text(c, r.x + 23 + down, r.y + 4 + down, "Start", true, DARK);

        for (i, r) in slots {
            let t = &self.tasks[i];
            let on = t.win == self.active && !t.hidden;
            let inner = Rect::new(r.x + 2, r.y + 2, r.w - 4, r.h - 4);
            if on {
                c.pressed(r);
                c.dither(inner);
            } else {
                c.raised(r);
                if t.urgent {
                    c.fill(inner, HILITE);
                }
            }
            let d = on as i32;
            if r.w >= 24 {
                match &t.icon {
                    Some(px) => c.icon(r.x + 4 + d, r.y + 3 + d, px),
                    None => menu::draw_glyph(c, r.x + 4 + d, r.y + 4 + d, Glyph::App),
                }
            }
            let title = f.fit(&t.title, on, r.w - 29);
            let fg = if t.urgent && !on { LIGHT } else { DARK };
            f.text(c, r.x + 23 + d, r.y + 4 + d, &title, on, fg);
        }

        if let Some((r, label)) = language {
            c.raised(r);
            let w = f.width(&label, true);
            f.text(c, r.x + (r.w - w) / 2, r.y + 4, &label, true, DARK);
        }

        c.sunken(clock);
        let w = f.width(&self.clock, false);
        f.text(c, clock.x + (clock.w - w) / 2, clock.y + 4, &self.clock, false, DARK);
    }

    /// Send the rectangle that differs from what is on screen.
    fn present(&mut self) -> Res<()> {
        let c = &self.canvas;
        let full = Rect::new(0, 0, c.w, c.h);
        let r = if self.shown.w != c.w { Some(full) } else { changed(&self.shown, c) };
        if let Some(r) = r {
            self.x.put(self.bar, c, r)?;
            self.shown.clone_from(c);
        }
        Ok(())
    }

    fn press(&mut self, e: ButtonPressEvent) -> Res<()> {
        let (px, py) = (e.root_x as i32, e.root_y as i32);
        self.pointer = (px, py);
        self.hide_tip()?;
        if self.menu.is_some() {
            if let 4 | 5 = e.detail {
                if let Some(m) = &mut self.menu {
                    m.wheel(&self.x, &mut self.f, px, py, e.detail == 5)?;
                }
                return Ok(());
            }
            if e.detail == 3 && self.start {
                if let Some(program) = self.menu.as_ref().and_then(|m| m.program_at(px, py)) {
                    return self.program_menu(program, (px, py));
                }
            }
            if self.menu.as_ref().is_some_and(|m| m.contains(px, py)) {
                // Items act on release.
                return Ok(());
            }
            let was_start = self.start;
            self.close_menu()?;
            let bar_y = py - (self.screen.1 - BAR_H);
            if bar_y < 0 || (was_start && Self::start_rect().contains(px, bar_y)) {
                return Ok(());
            }
            // Fall through: a click elsewhere on the bar takes effect at once.
            return self.bar_press(e.detail, px, bar_y);
        }
        if let Some(d) = self.dialog.as_mut().filter(|d| d.win == e.event) {
            if e.detail == 1 {
                let ans = d.click(&self.x, &mut self.f, &self.cfg, e.event_x as i32, e.event_y as i32)?;
                self.answer(ans)?;
            }
            return Ok(());
        }
        if let Some(b) = self.runbox.as_mut().filter(|b| b.win == e.event) {
            if e.detail == 1 {
                let at = (e.event_x as i32, e.event_y as i32);
                let ans = b.click(&self.x, &mut self.f, &self.cfg, &self.apps, at)?;
                self.run_answer(ans)?;
            }
            return Ok(());
        }
        if e.event == self.bar {
            self.bar_press(e.detail, e.event_x as i32, e.event_y as i32)?;
        }
        Ok(())
    }

    fn bar_press(&mut self, button: u8, px: i32, py: i32) -> Res<()> {
        // The left and bottom screen edges belong to the button, so it is easy to hit.
        if button == 1 && px < 2 + START_W {
            return self.open_start();
        }
        // The right screen edge belongs to the clock in the same way.
        if px >= self.clock_rect().x && py >= 2 {
            return self.clock_press(button, px);
        }
        if self.language_rect().is_some_and(|r| px >= r.x && px < r.x + r.w && py >= 2) {
            return self.language_press(button, px);
        }
        let hit = self.layout().into_iter().find(|(_, r)| px >= r.x && px < r.x + r.w && py >= 2);
        let Some((i, r)) = hit else { return Ok(()) };
        let (win, on) = {
            let t = &self.tasks[i];
            (t.win, t.win == self.active && !t.hidden)
        };
        match button {
            1 => self.window_op(win, if on { WinOp::Minimize } else { WinOp::Restore }),
            3 => {
                let items = self.window_menu(i);
                self.open_menu(items, (r.x, self.screen.1 - BAR_H + 4), false)
            }
            _ => Ok(()),
        }
    }

    /// A click types in the next language; a right click lists them all.
    fn language_press(&mut self, button: u8, px: i32) -> Res<()> {
        match button {
            1 => self.keyboard.switch_to_next(&self.x),
            3 => {
                let mut items: Vec<Item> = self
                    .keyboard
                    .layouts
                    .iter()
                    .enumerate()
                    .map(|(i, layout)| {
                        let name = lang::name(layout, self.cfg.lang);
                        let mark = if i == self.keyboard.group { "\u{2022} " } else { "   " };
                        Item::new(format!("{mark}{name}"), Glyph::None, Action::Layout(i))
                    })
                    .collect();
                if apps::installed("rcontrol") {
                    items.push(Item::separator());
                    let label = self.cfg.tr("Pengaturan keyboard", "Keyboard settings");
                    items.push(Item::new(label, Glyph::None, Action::Run(vec!["rcontrol".into(), "input".into()])));
                }
                self.open_menu(items, (px, self.screen.1 - BAR_H + 4), false)
            }
            _ => Ok(()),
        }
    }

    fn clock_press(&mut self, button: u8, px: i32) -> Res<()> {
        match button {
            // A second click closes the calendar: the program does that itself.
            1 if !self.cfg.calendar.is_empty() => {
                let argv = self.cfg.calendar.clone();
                self.launch(argv)
            }
            3 if !self.cfg.datetime.is_empty() => {
                let label = self.cfg.tr("Atur tanggal dan waktu", "Set date and time");
                let items = vec![Item::new(label, Glyph::None, Action::DateTime)];
                self.open_menu(items, (px, self.screen.1 - BAR_H + 4), false)
            }
            _ => Ok(()),
        }
    }

    fn show_tip(&mut self) -> Res<()> {
        let tm = local_time();
        let text = long_date(self.cfg.lang, tm.tm_wday, tm.tm_mday, tm.tm_mon, tm.tm_year + 1900);
        let (w, h) = (self.f.width(&text, false) + 10, 20);
        let r = Rect::new((self.screen.0 - w - 2).max(0), self.screen.1 - BAR_H - h, w, h);
        let mut canvas = Canvas::new(w, h);
        canvas.fill(Rect::new(0, 0, w, h), DARK);
        canvas.fill(Rect::new(1, 1, w - 2, h - 2), TIP);
        self.f.text(&mut canvas, 5, 3, &text, false, DARK);
        let win = self.x.window(r, true, EventMask::NO_EVENT)?;
        self.x.conn.map_window(win)?;
        self.tip = Some(Tip { win, canvas });
        Ok(())
    }

    fn hide_tip(&mut self) -> Res<()> {
        self.tip_at = None;
        if let Some(t) = self.tip.take() {
            self.x.conn.destroy_window(t.win)?;
        }
        Ok(())
    }

    /// A right click on a program in the Start menu: open it as usual or as root.
    fn program_menu(&mut self, program: (String, Glyph, Vec<String>), at: (i32, i32)) -> Res<()> {
        let (_, glyph, argv) = program;
        let items = vec![
            Item::new(self.cfg.tr("Buka", "Open"), glyph, Action::Run(argv.clone())),
            Item::new(self.cfg.tr("Jalankan sebagai root", "Run as root"), Glyph::Run, Action::Run(asroot::wrap(argv))),
        ];
        let bottom = (at.1 + 50).min(self.screen.1 - BAR_H + 4);
        self.open_menu(items, (at.0, bottom), false)
    }

    fn window_menu(&self, i: usize) -> Vec<Item> {
        let t = &self.tasks[i];
        let item = |label, op, on: bool| {
            Item::new(label, Glyph::None, if on { Action::Window(t.win, op) } else { Action::Disabled })
        };
        let tr = |a, b| self.cfg.tr(a, b);
        vec![
            item(tr("Pulihkan", "Restore"), WinOp::Restore, t.hidden || t.maximized),
            item(tr("Kecilkan", "Minimize"), WinOp::Minimize, !t.hidden),
            item(tr("Besarkan", "Maximize"), WinOp::Maximize, !t.maximized),
            Item::separator(),
            item(tr("Tutup", "Close"), WinOp::Close, true),
        ]
    }

    fn window_op(&self, win: Window, op: WinOp) -> Res<()> {
        let (x, a) = (&self.x, &self.x.a);
        let activate = || x.ask(win, a._NET_ACTIVE_WINDOW, [2, CURRENT_TIME, 0, 0, 0]);
        let maximize = |on: bool| {
            let v = [on as u32, a._NET_WM_STATE_MAXIMIZED_VERT, a._NET_WM_STATE_MAXIMIZED_HORZ, 2, 0];
            x.ask(win, a._NET_WM_STATE, v)
        };
        match op {
            // 3 is IconicState.
            WinOp::Minimize => x.ask(win, a.WM_CHANGE_STATE, [3, 0, 0, 0, 0]),
            WinOp::Close => x.ask(win, a._NET_CLOSE_WINDOW, [CURRENT_TIME, 2, 0, 0, 0]),
            WinOp::Maximize => {
                activate()?;
                maximize(true)
            }
            WinOp::Restore => {
                activate()?;
                let t = self.tasks.iter().find(|t| t.win == win);
                // Restoring a visible maximized window from its menu returns it to normal size.
                if self.menu_restore(t) { maximize(false) } else { Ok(()) }
            }
        }
    }

    /// No submenu of the open menu is showing.
    fn at_top(&self) -> bool {
        self.menu.as_ref().is_some_and(Menu::at_top)
    }

    fn menu_restore(&self, t: Option<&Task>) -> bool {
        self.menu.is_some() && t.is_some_and(|t| t.maximized && !t.hidden)
    }

    /// Map one of our own top-level windows.
    fn show(&mut self, win: Window) -> Res<()> {
        match &mut self.wm {
            Some(wm) => wm.manage(&self.x, win),
            None => {
                self.x.conn.map_window(win)?;
                Ok(())
            }
        }
    }

    fn open_run(&mut self) -> Res<()> {
        let win = match &self.runbox {
            Some(b) => b.win,
            None => {
                let bottom = self.screen.1 - BAR_H;
                let b = RunBox::open(&self.x, &mut self.f, &self.cfg, &self.history, bottom)?;
                self.runbox.insert(b).win
            }
        };
        self.show(win)
    }

    /// Start a helper program. If it cannot start, say why in the Run dialog.
    fn launch(&mut self, argv: Vec<String>) -> Res<()> {
        let Some((program, args)) = argv.split_first() else { return Ok(()) };
        match Command::new(program).args(args).stdin(Stdio::null()).process_group(0).spawn() {
            Ok(c) => {
                self.probes.push((c, argv, Instant::now()));
                Ok(())
            }
            Err(e) => {
                eprintln!("rdesk: cannot start {program}: {e}");
                let message = match package(program) {
                    Some(p) if !apps::installed(program) => {
                        format!("{} sudo apk add {p}", self.cfg.tr("Pasang dulu:", "Install it first:"))
                    }
                    _ => format!("{program}: {e}"),
                };
                self.complain(&argv, message)
            }
        }
    }

    /// An older version of a helper exits with status 2 when it does not know the option.
    fn check_probes(&mut self) -> Res<()> {
        let mut i = 0;
        while i < self.probes.len() {
            let (child, argv, started) = &mut self.probes[i];
            match child.try_wait() {
                Ok(None) if started.elapsed() < PROBE => i += 1,
                Ok(None) => {
                    let (child, ..) = self.probes.remove(i);
                    self.children.push(child);
                }
                status => {
                    let too_old = status.ok().flatten().and_then(|s| s.code()) == Some(2);
                    let argv = std::mem::take(argv);
                    self.probes.remove(i);
                    if let Some(p) = argv.first().and_then(|a| package(a)).filter(|_| too_old) {
                        let update = self.cfg.tr("Perbarui dulu:", "Update it first:");
                        self.complain(&argv, format!("{update} sudo apk add -u {p}"))?;
                    }
                }
            }
        }
        Ok(())
    }

    fn complain(&mut self, argv: &[String], message: String) -> Res<()> {
        self.close_menu()?;
        self.open_run()?;
        let Some(b) = &mut self.runbox else { return Ok(()) };
        b.set_text(&argv.join(" "));
        b.show_error(&self.x, &mut self.f, &self.cfg, message)
    }

    fn close_run(&mut self) -> Res<()> {
        if let Some(b) = self.runbox.take() {
            self.x.conn.destroy_window(b.win)?;
        }
        Ok(())
    }

    fn run_answer(&mut self, a: run::Answer) -> Res<()> {
        match a {
            run::Answer::Stay => Ok(()),
            run::Answer::Cancel => self.close_run(),
            run::Answer::Run(argv) => {
                let started = self.spawn(&argv);
                let Some(b) = &mut self.runbox else { return Ok(()) };
                match started {
                    Ok(()) => {
                        run::remember(&mut self.history, b.text().trim().to_string());
                        self.close_run()
                    }
                    Err(e) => b.show_error(&self.x, &mut self.f, &self.cfg, e),
                }
            }
        }
    }

    fn scan_apps(&mut self) {
        let dirs = apps::dirs();
        let stamp = apps::stamp(&dirs);
        if self.stamp.as_ref() != Some(&stamp) {
            self.apps = apps::scan(&dirs, self.cfg.lang);
            self.stamp = Some(stamp);
        }
    }

    fn open_start(&mut self) -> Res<()> {
        self.scan_apps();
        let items = self.start_items();
        self.open_menu(items, (2, self.screen.1 - BAR_H + 4), true)
    }

    fn start_items(&self) -> Vec<Item> {
        let tr = |a, b| self.cfg.tr(a, b);
        let mut folders = Vec::new();
        let data: Vec<_> = apps::dirs().iter().filter_map(|d| d.parent().map(Into::into)).collect();
        for cat in 0..=apps::OTHER {
            let items: Vec<Item> = self
                .apps
                .iter()
                .filter(|a| a.category == cat)
                .map(|a| {
                    let own = a.icon.as_deref().and_then(|n| icons::load(n, &data));
                    let glyph = match own.or_else(|| icons::find(&a.argv[0])) {
                        Some(i) => Glyph::Icon(i),
                        None if a.terminal => Glyph::Terminal,
                        None => Glyph::App,
                    };
                    Item::new(a.name.clone(), glyph, Action::Run(a.command(&self.cfg.terminal)))
                })
                .collect();
            if !items.is_empty() {
                let name = apps::CATEGORIES.get(cat).map_or(tr("Lainnya", "Other"), |c| tr(c.0, c.1));
                folders.push(Item::new(name, Glyph::Folder, Action::Sub(Rc::new(items))));
            }
        }
        folders.sort_by(|a, b| a.label.cmp(&b.label));
        if folders.is_empty() {
            folders.push(Item::new(tr("(Kosong)", "(Empty)"), Glyph::None, Action::Disabled));
        }
        vec![
            Item::new(tr("Program", "Programs"), Glyph::Folder, Action::Sub(Rc::new(folders))),
            Item::new("Terminal", self.cfg.terminal.first().and_then(|c| icons::find(c)).map_or(Glyph::Terminal, Glyph::Icon), Action::Run(self.cfg.terminal.clone())),
            Item::new(tr("Jalankan...", "Run..."), Glyph::Run, Action::Ask),
            Item::separator(),
            Item::new(tr("Keluar...", "Shut Down..."), Glyph::Power, Action::Exit),
        ]
    }

    fn open_menu(&mut self, items: Vec<Item>, at: (i32, i32), start: bool) -> Res<()> {
        self.close_menu()?;
        let c = &self.x.conn;
        let mask = EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION;
        let p = c
            .grab_pointer(false, self.bar, mask, GrabMode::ASYNC, GrabMode::ASYNC, x11rb::NONE, x11rb::NONE, CURRENT_TIME)?
            .reply()?;
        if p.status != GrabStatus::SUCCESS {
            return Ok(());
        }
        // Without the keyboard the menu still works with the mouse.
        c.grab_keyboard(false, self.bar, CURRENT_TIME, GrabMode::ASYNC, GrabMode::ASYNC)?.reply()?;
        self.menu = Some(Menu::open(&self.x, &mut self.f, items, at, (self.screen.0, at.1), start)?);
        self.start = start;
        Ok(())
    }

    fn close_menu(&mut self) -> Res<()> {
        self.settle_at = None;
        if let Some(m) = self.menu.take() {
            m.close(&self.x)?;
            self.x.conn.ungrab_pointer(CURRENT_TIME)?;
            self.x.conn.ungrab_keyboard(CURRENT_TIME)?;
        }
        Ok(())
    }

    fn menu_click(&mut self, px: i32, py: i32) -> Res<()> {
        let Some(m) = &mut self.menu else { return Ok(()) };
        let out = m.click(&self.x, &mut self.f, px, py)?;
        self.settle_at = None;
        self.outcome(out)
    }

    fn outcome(&mut self, out: Outcome) -> Res<()> {
        match out {
            Outcome::Stay => {}
            Outcome::Close => self.close_menu()?,
            Outcome::Do(Action::Window(w, op)) => {
                // Decided while the menu is open: Restore depends on it.
                self.window_op(w, op)?;
                self.close_menu()?;
            }
            Outcome::Do(a) => {
                self.close_menu()?;
                match a {
                    Action::Run(argv) => self.launch(argv)?,
                    Action::Ask => self.open_run()?,
                    Action::Layout(i) => self.keyboard.switch_to(&self.x, i)?,
                    Action::DateTime => {
                        let argv = self.cfg.datetime.clone();
                        self.launch(argv)?;
                    }
                    Action::Exit if self.dialog.is_none() => {
                        let d = Dialog::open(&self.x, &mut self.f, &self.cfg, self.screen)?;
                        let win = d.win;
                        self.dialog = Some(d);
                        self.show(win)?;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// Keysym of a key press, taking Shift, Caps Lock and Num Lock into account.
    fn keysym(&self, e: &KeyPressEvent) -> Keysym {
        keysym(&self.keymap, e)
    }

    fn run_key(&mut self, e: &KeyPressEvent) -> Res<()> {
        let sym = self.keysym(e);
        let input = match sym {
            K_ESC => Input::Escape,
            0xff0d | 0xff8d => Input::Enter,
            0xff08 => Input::Backspace,
            0xffff | 0xff9f => Input::Delete,
            0xff50 | 0xff95 => Input::Home,
            0xff51 | 0xff96 => Input::Left,
            0xff52 | 0xff97 => Input::Up,
            0xff53 | 0xff98 => Input::Right,
            0xff54 | 0xff99 => Input::Down,
            0xff57 | 0xff9c => Input::End,
            // Shift+Tab usually arrives as ISO_Left_Tab.
            K_TAB | 0xfe20 => Input::Tab(e.state.contains(KeyButMask::SHIFT)),
            _ => match key_char(sym) {
                Some(c) if !e.state.intersects(KeyButMask::CONTROL | KeyButMask::MOD1) => Input::Char(c),
                _ => return Ok(()),
            },
        };
        let Some(b) = &mut self.runbox else { return Ok(()) };
        let ans = b.key(&self.x, &mut self.f, &self.cfg, &self.apps, &self.history, input)?;
        self.run_answer(ans)
    }

    fn key(&mut self, e: KeyPressEvent) -> Res<()> {
        let Some(sym) = self.keys.iter().find(|k| k.0 == e.detail).map(|k| k.1) else {
            let letter = key_char(self.keysym(&e));
            let ask = self.start && self.at_top();
            return match (letter, &mut self.menu) {
                // Super+R, or R in the Start menu, opens Run in every language.
                (Some('r' | 'R'), Some(_)) if ask => {
                    self.close_menu()?;
                    self.open_run()
                }
                (Some(c), Some(m)) => {
                    let out = m.letter(&self.x, &mut self.f, c)?;
                    self.settle_at = None;
                    self.outcome(out)
                }
                _ if self.runbox.as_ref().is_some_and(|b| b.win == e.event) => self.run_key(&e),
                _ => Ok(()),
            };
        };
        // Some keymaps report Alt+Print as Sys_Req, so decide by the key, not the symbol.
        if self.keys.iter().any(|&(code, s)| code == e.detail && s == K_PRINT) {
            let argv = if e.state.contains(KeyButMask::CONTROL) {
                &self.cfg.screenshot_area
            } else if e.state.contains(KeyButMask::MOD1) {
                &self.cfg.screenshot_window
            } else {
                &self.cfg.screenshot
            };
            return self.launch(argv.clone());
        }
        let ctrl = e.state.contains(KeyButMask::CONTROL);
        if matches!(sym, K_SUPER_L | K_SUPER_R) || (sym == K_ESC && ctrl) {
            return if self.menu.is_some() { self.close_menu() } else { self.open_start() };
        }
        if let Some(wm) = self.wm.as_mut().filter(|_| self.menu.is_none() && e.state.contains(KeyButMask::MOD1)) {
            if sym == K_F4 {
                return wm.close_active(&self.x);
            }
            if sym == K_TAB {
                let alt: Vec<Keycode> =
                    self.keys.iter().filter(|k| matches!(k.1, K_ALT_L | K_ALT_R)).map(|k| k.0).collect();
                let back = e.state.contains(KeyButMask::SHIFT);
                return wm.switch(&self.x, &mut self.f, e.detail, &alt, back);
            }
        }
        if self.menu.is_none() && self.runbox.as_ref().is_some_and(|b| b.win == e.event) {
            return self.run_key(&e);
        }
        let k = match sym {
            K_ESC => Key::Escape,
            0xff51 => Key::Left,
            0xff52 => Key::Up,
            0xff53 => Key::Right,
            0xff54 => Key::Down,
            0xff0d | 0xff8d => Key::Enter,
            _ => return Ok(()),
        };
        if let Some(m) = &mut self.menu {
            let out = m.key(&self.x, &mut self.f, k)?;
            self.settle_at = None;
            self.outcome(out)
        } else if let Some(d) = &mut self.dialog {
            let ans = d.key(&self.x, &mut self.f, &self.cfg, k)?;
            self.answer(ans)
        } else {
            Ok(())
        }
    }

    fn answer(&mut self, a: Answer) -> Res<()> {
        match a {
            Answer::Stay => Ok(()),
            Answer::Cancel => self.close_dialog(),
            Answer::Logout => {
                self.close_dialog()?;
                if self.wm.is_some() {
                    self.quit = true;
                } else {
                    let argv = self.cfg.logout.clone();
                    return self.launch(argv);
                }
                Ok(())
            }
            Answer::Run(argv) => {
                self.close_dialog()?;
                self.launch(argv)
            }
        }
    }

    fn close_dialog(&mut self) -> Res<()> {
        if let Some(d) = self.dialog.take() {
            self.x.conn.destroy_window(d.win)?;
        }
        Ok(())
    }

    /// Start a program. The error is a message for the user.
    fn spawn(&mut self, argv: &[String]) -> Result<(), String> {
        let Some((cmd, args)) = argv.split_first() else { return Ok(()) };
        // Its own process group, so signals sent to the taskbar do not reach applications.
        match Command::new(cmd).args(args).stdin(Stdio::null()).process_group(0).spawn() {
            Ok(c) => {
                self.children.push(c);
                Ok(())
            }
            Err(e) => {
                eprintln!("rdesk: cannot start {cmd}: {e}");
                Err(format!("{cmd}: {e}"))
            }
        }
    }
}

/// The window that shows the date while the pointer rests on the clock.
struct Tip {
    win: Window,
    canvas: Canvas,
}

fn local_time() -> libc::tm {
    // SAFETY: plain libc calls with valid pointers; `tm` is fully written by localtime_r.
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm = std::mem::zeroed();
        libc::localtime_r(&now, &mut tm);
        tm
    }
}

/// The time on the clock.
fn clock_text(hour: i32, minute: i32, hours12: bool) -> String {
    if !hours12 {
        return format!("{hour:02}:{minute:02}");
    }
    let half = if hour < 12 { "AM" } else { "PM" };
    format!("{}:{minute:02} {half}", (hour + 11) % 12 + 1)
}

/// The date in words, with `wday` counted from Sunday and `month` from 0.
fn long_date(lang: &str, wday: i32, day: i32, month: i32, year: i32) -> String {
    const ID: ([&str; 7], [&str; 12]) = (
        ["Minggu", "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu"],
        ["Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September", "Oktober",
         "November", "Desember"],
    );
    const EN: ([&str; 7], [&str; 12]) = (
        ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
        ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October",
         "November", "December"],
    );
    let (days, months) = if lang == "en" { EN } else { ID };
    let (w, m) = (days[wday.rem_euclid(7) as usize], months[month.rem_euclid(12) as usize]);
    if lang == "en" { format!("{w}, {m} {day}, {year}") } else { format!("{w}, {day} {m} {year}") }
}

/// The apk package that provides a helper program.
fn package(program: &str) -> Option<&'static str> {
    ["rpaint", "rclock", "rcontrol"].into_iter().find(|p| *p == program)
}

/// Character produced by a keysym, if any.
fn key_char(sym: Keysym) -> Option<char> {
    match sym {
        0x20..=0x7e | 0xa0..=0xff => char::from_u32(sym),
        // Keypad digits and operators.
        0xffaa..=0xffb9 => char::from_u32(sym - 0xff80),
        0x0100_0100..=0x0110_ffff => char::from_u32(sym - 0x0100_0000),
        _ => None,
    }
}

/// Positions and widths of `n` equal task buttons in `avail` pixels.
fn task_slots(avail: i32, n: i32) -> Vec<(i32, i32)> {
    if n == 0 || avail <= 0 {
        return Vec::new();
    }
    const GAP: i32 = 3;
    let w = ((avail + GAP) / n - GAP).clamp(8, TASK_MAX);
    (0..n).map(|i| (i * (w + GAP), w)).take_while(|(x, w)| x + w <= avail).collect()
}

/// Bounding box of the pixels that differ between two canvases of equal size.
fn changed(a: &Canvas, b: &Canvas) -> Option<Rect> {
    let w = b.w as usize;
    let (mut x0, mut x1, mut y0, mut y1) = (w, 0, usize::MAX, 0);
    for (y, (p, q)) in a.px.chunks(w).zip(b.px.chunks(w)).enumerate() {
        if p == q {
            continue;
        }
        let first = p.iter().zip(q).position(|(m, n)| m != n).unwrap_or(0);
        let last = p.iter().zip(q).rposition(|(m, n)| m != n).unwrap_or(0);
        x0 = x0.min(first);
        x1 = x1.max(last + 1);
        y0 = y0.min(y);
        y1 = y + 1;
    }
    (x0 < x1).then(|| Rect::new(x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_buttons_never_overflow() {
        for avail in [0, 5, 100, 517, 1800] {
            for n in 0..200 {
                let s = task_slots(avail, n);
                assert!(s.iter().all(|(x, w)| x + w <= avail && *w <= TASK_MAX));
            }
        }
        assert_eq!(task_slots(900, 2), [(0, 160), (163, 160)]);
    }

    #[test]
    fn dates_are_written_in_words() {
        assert_eq!(long_date("id", 4, 24, 11, 2026), "Kamis, 24 Desember 2026");
        assert_eq!(long_date("en", 4, 24, 11, 2026), "Thursday, December 24, 2026");
    }

    #[test]
    fn keysyms_become_characters() {
        assert_eq!(key_char(0x61), Some('a'));
        assert_eq!(key_char(0xffb7), Some('7'));
        assert_eq!(key_char(0xffaf), Some('/'));
        assert_eq!(key_char(0x0100_20ac), Some('€'));
        assert_eq!(key_char(0xff0d), None);
    }

    #[test]
    fn only_changed_pixels_are_sent() {
        let a = Canvas::new(10, 5);
        let mut b = Canvas::new(10, 5);
        assert_eq!(changed(&a, &b), None);
        b.set(3, 1, 0);
        b.set(7, 2, 0);
        assert_eq!(changed(&a, &b), Some(Rect::new(3, 1, 5, 2)));
    }
}

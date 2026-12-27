//! "Run as root": ask for the administrator password, then start a program through sudo.
//! It runs as its own process (`rdesk --as-root PROGRAM`), so that other applications can use it
//! and the desktop keeps working while the question is on screen. The password only ever goes to
//! sudo's standard input.

use crate::apps;
use crate::draw::{Canvas, Rect};
use crate::x::{Res, X};
use ruztpi_dialog::{sudo, PasswordDialog, PasswordOutcome, Secret};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;

/// The command that runs `argv` as root. A folder or document goes through `xdg-open`; folders are
/// given to the file manager directly, because root has no preference of its own for them.
pub fn wrap(mut argv: Vec<String>) -> Vec<String> {
    if let [open, target] = &argv[..] {
        if open == "xdg-open" && Path::new(target).is_dir() && apps::installed("rfm") {
            argv[0] = "rfm".into();
        }
    }
    let own = std::env::current_exe().ok().filter(|p| p.exists());
    let own = own.map_or_else(|| "rdesk".into(), |p| p.to_string_lossy().into_owned());
    [own, "--as-root".into()].into_iter().chain(argv).collect()
}

/// `program` as the user's PATH finds it.
fn full_path(program: &str) -> String {
    let found = std::env::var_os("PATH")
        .filter(|_| !program.contains('/'))
        .and_then(|p| std::env::split_paths(&p).map(|d| d.join(program)).find(|p| apps::installed(&p.to_string_lossy())));
    found.map_or_else(|| program.into(), |p| p.to_string_lossy().into_owned())
}

/// What sudo does not carry over and the program needs to reach the screen in the user's language.
fn environment(var: impl Fn(&str) -> Option<String>, exists: impl Fn(&str) -> bool) -> Vec<String> {
    let mut out: Vec<String> = ["DISPLAY", "LANG", "LC_ALL", "LC_MESSAGES"]
        .iter()
        .filter_map(|k| var(k).map(|v| format!("{k}={v}")))
        .collect();
    let authority = var("XAUTHORITY").or_else(|| var("HOME").map(|h| h + "/.Xauthority").filter(|p| exists(p)));
    out.extend(authority.map(|a| format!("XAUTHORITY={a}")));
    // Settings the program writes belong to root, not in the user's folder.
    out.push("HOME=/root".into());
    out
}

/// `sudo` running `argv`, with the password written to it.
fn start(argv: &[String], password: &Secret, detach: bool) -> std::io::Result<std::process::Child> {
    let mut c = sudo(Path::new("env"));
    c.args(environment(
        |k| std::env::var(k).ok().filter(|v| !v.is_empty()),
        |p| Path::new(p).exists(),
    ));
    c.args(argv).stdin(Stdio::piped());
    if detach {
        c.process_group(0);
    } else {
        c.stdout(Stdio::null()).stderr(Stdio::null());
    }
    let mut child = c.spawn()?;
    if let Some(mut pipe) = child.stdin.take() {
        // A rule without a password makes sudo exit before reading; its status tells.
        let _ = password.send(&mut pipe);
    }
    Ok(child)
}

/// Exit status of `rdesk --as-root`.
pub fn main(argv: Vec<String>) -> i32 {
    let Some(program) = argv.first() else {
        eprintln!("rdesk: --as-root needs a program");
        return 2;
    };
    if !apps::installed(program) {
        eprintln!("rdesk: cannot find {program}");
        return 127;
    }
    // SAFETY: getuid has no preconditions.
    if unsafe { libc::geteuid() } == 0 {
        let e = Command::new(program).args(&argv[1..]).exec();
        eprintln!("rdesk: {program}: {e}");
        return 126;
    }
    match ask(&argv) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("rdesk: {e}");
            1
        }
    }
}

/// The open password window.
struct Prompt {
    win: Window,
    dialog: PasswordDialog,
}

impl Prompt {
    fn open(x: &X, mut dialog: PasswordDialog, program: &str) -> Res<Prompt> {
        let (w, h) = dialog.size();
        let screen = x.screen_size()?;
        let name = Path::new(program).file_name().map_or(program.into(), |n| n.to_string_lossy());
        let title = format!("{}: {name}", dialog.title());
        let win = x.dialog(Rect::new((screen.0 - w) / 2, (screen.1 - h) / 3, w, h), &title)?;
        let mask = EventMask::EXPOSURE | EventMask::KEY_PRESS | EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE;
        x.conn.change_window_attributes(win, &ChangeWindowAttributesAux::new().event_mask(mask))?;
        x.conn.map_window(win)?;
        dialog.render();
        Ok(Prompt { win, dialog })
    }

    fn draw(&mut self, x: &X) -> Res<()> {
        let (w, h) = self.dialog.size();
        let mut canvas = Canvas::new(w, h);
        canvas.px.copy_from_slice(self.dialog.render());
        x.put(self.win, &canvas, Rect::new(0, 0, w, h))?;
        Ok(())
    }
}

/// Ask until the password is right or the user gives up.
fn ask(argv: &[String]) -> Res<()> {
    let x = X::open()?;
    let s = x.conn.setup();
    let (min, max) = (s.min_keycode, s.max_keycode);
    let map = x.conn.get_keyboard_mapping(min, max - min + 1)?.reply()?;
    let keys = (min, map.keysyms_per_keycode.max(1) as usize, map.keysyms);
    let mut prompt = Prompt::open(&x, PasswordDialog::new().once(), &argv[0])?;
    loop {
        x.conn.flush()?;
        let outcome = match x.conn.wait_for_event()? {
            Event::Expose(_) => PasswordOutcome::Stay,
            Event::KeyPress(e) => {
                let ctrl = e.state.contains(KeyButMask::CONTROL);
                prompt.dialog.key(crate::keysym(&keys, &e), ctrl)
            }
            Event::ButtonPress(e) if e.detail == 1 => {
                prompt.dialog.press(e.event_x.into(), e.event_y.into());
                PasswordOutcome::Stay
            }
            Event::ButtonRelease(e) if e.detail == 1 => prompt.dialog.release(e.event_x.into(), e.event_y.into()),
            Event::ClientMessage(e) if e.data.as_data32()[0] == x.a.WM_DELETE_WINDOW => PasswordOutcome::Cancel,
            _ => continue,
        };
        match outcome {
            PasswordOutcome::Stay => prompt.draw(&x)?,
            PasswordOutcome::Cancel => return Ok(()),
            PasswordOutcome::Accept(password) => {
                x.conn.destroy_window(prompt.win)?;
                x.conn.flush()?;
                // Checked on its own first: the program's exit status says nothing about the password.
                if start(&["true".to_string()], &password, false)?.wait()?.success() {
                    // root's PATH differs, so say which file the user's PATH means.
                    let mut argv = argv.to_vec();
                    argv[0] = full_path(&argv[0]);
                    start(&argv, &password, true)?;
                    return Ok(());
                }
                prompt = Prompt::open(&x, PasswordDialog::wrong().once(), &argv[0])?;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_wrapped_and_the_screen_is_passed_on() {
        let argv = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let w = wrap(argv(&["xterm", "-e", "vi"]));
        assert_eq!(w[1..], argv(&["--as-root", "xterm", "-e", "vi"]));
        let var = |k: &str| match k {
            "DISPLAY" => Some(":0".to_string()),
            "HOME" => Some("/home/pi".to_string()),
            _ => None,
        };
        assert_eq!(environment(var, |_| true), argv(&["DISPLAY=:0", "XAUTHORITY=/home/pi/.Xauthority", "HOME=/root"]));
        assert!(full_path("sh").ends_with("/sh") && full_path("sh").starts_with('/'));
        assert_eq!(full_path("/x/y"), "/x/y");
        assert_eq!(environment(var, |_| false), argv(&["DISPLAY=:0", "HOME=/root"]));
    }
}

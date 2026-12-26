//! The keyboard language: which layouts are set up, which one types now, and switching it.
//! `setxkbmap` leaves its layouts in a property of the root window; the XKB extension says
//! which of them is active.

use crate::x::{Res, X};
use x11rb::protocol::{
    xkb::{self, ConnectionExt as _},
    xproto::{AtomEnum, ConnectionExt as _, ModMask},
};

/// "The keyboard in use", to the XKB extension.
const CORE: xkb::DeviceSpec = 0x100;

#[derive(Default)]
pub struct Keyboard {
    /// XKB layout names such as "us" and "ara", in the order set up.
    pub layouts: Vec<String>,
    /// Which of them types now.
    pub group: usize,
}

impl Keyboard {
    /// Ask to be told when the active layout changes. Without XKB there is nothing to show.
    pub fn watch(x: &X) -> Res<Keyboard> {
        x.conn.xkb_use_extension(1, 0)?.reply()?;
        let state = xkb::EventType::STATE_NOTIFY;
        let none = xkb::MapPart::default();
        x.conn.xkb_select_events(CORE, xkb::EventType::default(), state, none, none, &xkb::SelectEventsAux::new())?;
        let group = usize::from(u8::from(x.conn.xkb_get_state(CORE)?.reply()?.group));
        let mut keyboard = Keyboard { layouts: Vec::new(), group };
        keyboard.reload(x)?;
        Ok(keyboard)
    }

    /// Read the layouts again, after `setxkbmap` changed them.
    pub fn reload(&mut self, x: &X) -> Res<()> {
        let reply = x.conn.get_property(false, x.root, x.a._XKB_RULES_NAMES, AtomEnum::STRING, 0, 256)?.reply()?;
        self.layouts = layouts(&reply.value);
        Ok(())
    }

    /// Whether there is anything to switch between.
    pub fn several(&self) -> bool {
        self.layouts.len() > 1
    }

    pub fn label(&self) -> String {
        self.layouts.get(self.group).map_or_else(String::new, |l| short(l))
    }

    pub fn switch_to(&self, x: &X, group: usize) -> Res<()> {
        let group = xkb::Group::from((group % 4) as u8);
        let no = ModMask::default();
        x.conn.xkb_latch_lock_state(CORE, no, no, true, group, no, false, 0)?;
        Ok(())
    }

    pub fn switch_to_next(&self, x: &X) -> Res<()> {
        self.switch_to(x, (self.group + 1) % self.layouts.len().max(1))
    }
}

/// The layouts in the property: rules, model, layouts, variants and options, each ended by a zero.
fn layouts(property: &[u8]) -> Vec<String> {
    let list = property.split(|&b| b == 0).nth(2).unwrap_or_default();
    String::from_utf8_lossy(list).split(',').filter(|l| !l.is_empty()).map(String::from).collect()
}

/// Two letters for the taskbar.
fn short(layout: &str) -> String {
    match layout {
        "ara" => "AR".into(),
        "gr" => "EL".into(),
        l => l.chars().take(2).collect::<String>().to_uppercase(),
    }
}

/// A name for the menu.
pub fn name(layout: &str, lang: &str) -> String {
    let (id, en) = match layout {
        "us" => ("US (Amerika)", "US (American)"),
        "gb" => ("UK (Inggris)", "UK (British)"),
        "ara" => ("Arab", "Arabic"),
        "ru" => ("Rusia", "Russian"),
        "gr" => ("Yunani", "Greek"),
        other => return other.to_uppercase(),
    };
    if lang == "en" { en.into() } else { id.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts_come_from_the_rules_property() {
        assert_eq!(layouts(b"evdev\0pc105\0us,ara\0,\0grp:alt_shift_toggle\0"), ["us", "ara"]);
        assert!(layouts(b"").is_empty());
        assert_eq!((short("us"), short("ara")), ("US".into(), "AR".into()));
    }
}

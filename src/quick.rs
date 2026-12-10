//! Quick Inventory: the on-screen picker for Inventory Anywhere, driven by the controller or the
//! keyboard without the VIper menu. Pure state (no game calls) so it is unit tested on the host.
//!
//! Controller: hold the hold button (LB by default: the game's weapon wheel opens, as usual) and
//! press LT / RT. The picker opens and steps through every weapon you carry and every weapon in
//! Inventory Anywhere; D-pad Up / Down switches to the outfit row (#1-#3). Letting go of the hold
//! button uses what is shown; B cancels; X stores the weapon in hand. A hold without LT / RT is the
//! game's own weapon wheel, untouched, and a tap of LB stays the game's holster / draw.
//!
//! Keyboard (and controller once open): the `inventory_anywhere` key (Num 9) opens it in toggle mode:
//! Left / Right (or LT / RT) browse, Up / Down switch rows, Enter (or A) uses, X stores the weapon
//! in hand, Backspace (or B, or the key again) closes.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// How many saved outfit slots the picker offers.
pub const OUTFIT_SLOTS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Opened by holding the hold button and pressing a trigger: closes (and uses the pick) when
    /// the hold button is let go.
    Hold,
    /// Opened by the keyboard key: stays open until used or closed.
    Toggle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Weapons,
    Outfits,
}

/// One weapon the picker offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub hash: u32,
    pub name: String,
    pub ammo: u32,
    /// Index into Inventory Anywhere for a stored weapon; `None` for one the player carries.
    pub stored: Option<usize>,
    pub in_hand: bool,
}

/// What the player chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// Draw a carried weapon.
    Draw(u32),
    /// Take a stored weapon back (index into Inventory Anywhere), then draw it.
    Take { index: usize, hash: u32 },
    /// Wear saved outfit slot `0..OUTFIT_SLOTS`.
    Outfit(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Prev,
    Next,
    Up,
    Down,
    Confirm,
    Cancel,
    Store,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Nothing,
    Redraw,
    /// Close the picker and use this.
    Use(Pick),
    /// Close without using anything.
    Close,
    /// Store the weapon in hand, then rebuild the list (the picker stays open).
    Store,
}

#[derive(Clone, Debug)]
pub struct Quick {
    pub mode: Mode,
    pub line: Line,
    pub weapons: Vec<Entry>,
    pub w: usize,
    pub o: usize,
    /// The player browsed (a trigger or row press) since it opened: a hold release uses the pick.
    pub browsed: bool,
}

impl Quick {
    /// Opens on the weapon in hand (or the first one).
    pub fn new(mode: Mode, weapons: Vec<Entry>) -> Self {
        let w = weapons.iter().position(|e| e.in_hand).unwrap_or(0);
        Self { mode, line: Line::Weapons, weapons, w, o: 0, browsed: false }
    }

    /// Replaces the weapon list (after a store), keeping the cursor on the same weapon if it's
    /// still there.
    pub fn set_weapons(&mut self, weapons: Vec<Entry>) {
        let keep = self.weapons.get(self.w).map(|e| (e.hash, e.stored.is_some()));
        self.weapons = weapons;
        self.w = keep
            .and_then(|(h, s)| self.weapons.iter().position(|e| e.hash == h && e.stored.is_some() == s))
            .or_else(|| self.weapons.iter().position(|e| e.in_hand))
            .unwrap_or(0)
            .min(self.weapons.len().saturating_sub(1));
    }

    pub fn pick(&self) -> Option<Pick> {
        match self.line {
            Line::Weapons => self.weapons.get(self.w).map(|e| match e.stored {
                Some(index) => Pick::Take { index, hash: e.hash },
                None => Pick::Draw(e.hash),
            }),
            Line::Outfits => Some(Pick::Outfit(self.o)),
        }
    }

    pub fn input(&mut self, i: Input) -> Outcome {
        match i {
            Input::Prev | Input::Next => {
                let fwd = i == Input::Next;
                match self.line {
                    Line::Weapons => {
                        let n = self.weapons.len();
                        if n == 0 {
                            return Outcome::Nothing;
                        }
                        self.w = if fwd { (self.w + 1) % n } else { (self.w + n - 1) % n };
                    }
                    Line::Outfits => {
                        self.o = if fwd { (self.o + 1) % OUTFIT_SLOTS } else { (self.o + OUTFIT_SLOTS - 1) % OUTFIT_SLOTS };
                    }
                }
                self.browsed = true;
                Outcome::Redraw
            }
            Input::Up | Input::Down => {
                self.line = match self.line {
                    Line::Weapons => Line::Outfits,
                    Line::Outfits => Line::Weapons,
                };
                self.browsed = true;
                Outcome::Redraw
            }
            Input::Confirm => match self.pick() {
                Some(p) => Outcome::Use(p),
                None => Outcome::Close,
            },
            Input::Cancel => Outcome::Close,
            Input::Store => Outcome::Store,
        }
    }

    /// The hold button was let go: use the pick if the player browsed, else just close.
    pub fn release(&self) -> Outcome {
        if self.mode != Mode::Hold {
            return Outcome::Nothing;
        }
        match (self.browsed, self.pick()) {
            (true, Some(p)) => Outcome::Use(p),
            _ => Outcome::Close,
        }
    }

    /// The help-box text. `outfits[i]` = pieces in saved slot `i` (`None` = empty). `hold` names
    /// the hold button ("LB").
    pub fn text(&self, outfits: &[Option<usize>], hold: &str) -> String {
        let weapon = match self.weapons.get(self.w) {
            Some(e) => format!(
                "{} ({}/{}){}{}",
                e.name,
                self.w + 1,
                self.weapons.len(),
                if e.stored.is_some() { " - stored" } else { "" },
                if e.in_hand { " - in hand" } else { "" },
            ),
            None => String::from("no weapons"),
        };
        let outfit = match outfits.get(self.o).copied().flatten() {
            Some(n) => format!("Outfit #{} ({n} pieces)", self.o + 1),
            None => format!("Outfit #{} (empty)", self.o + 1),
        };
        let (wm, om) = match self.line {
            Line::Weapons => (">", " "),
            Line::Outfits => (" ", ">"),
        };
        let help = match self.mode {
            Mode::Hold => format!("LT/RT browse, D-pad row. Let go of {hold} to use, B cancel, X store in hand"),
            Mode::Toggle => String::from("Left/Right or LT/RT browse, Up/Down row, Enter/A use, X store, Backspace/B close"),
        };
        format!("INVENTORY\n{wm} {weapon}\n{om} {outfit}\n{help}")
    }
}

/// One sample of the controller, as the picker reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PadSample {
    pub hold: bool,
    pub lt: bool,
    pub rt: bool,
    pub up: bool,
    pub down: bool,
    pub a: bool,
    pub b: bool,
    pub x: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadEvent {
    HoldEnd,
    In(Input),
}

/// Edge detection over [`PadSample`]s.
#[derive(Clone, Copy, Debug, Default)]
pub struct PadEdges {
    last: PadSample,
}

impl PadEdges {
    /// Marks everything held now as already seen (on open), so it doesn't fire.
    pub fn sync(&mut self, s: PadSample) {
        self.last = s;
    }

    pub fn step(&mut self, s: PadSample) -> Vec<PadEvent> {
        let l = self.last;
        self.last = s;
        let mut out = Vec::new();
        let edge = |now: bool, was: bool| now && !was;
        if edge(s.lt, l.lt) {
            out.push(PadEvent::In(Input::Prev));
        }
        if edge(s.rt, l.rt) {
            out.push(PadEvent::In(Input::Next));
        }
        if edge(s.up, l.up) {
            out.push(PadEvent::In(Input::Up));
        }
        if edge(s.down, l.down) {
            out.push(PadEvent::In(Input::Down));
        }
        if edge(s.a, l.a) {
            out.push(PadEvent::In(Input::Confirm));
        }
        if edge(s.b, l.b) {
            out.push(PadEvent::In(Input::Cancel));
        }
        if edge(s.x, l.x) {
            out.push(PadEvent::In(Input::Store));
        }
        if l.hold && !s.hold {
            out.push(PadEvent::HoldEnd);
        }
        out
    }
}

/// Whether a closed picker should open in hold mode on this sample: the hold button is down and a
/// trigger just went down.
pub fn hold_opens(prev: PadSample, now: PadSample) -> bool {
    now.hold && ((now.lt && !prev.lt) || (now.rt && !prev.rt))
}

/// Parses the `quick_hold_button` setting: `LB` (default), `RB`, `Back`/`View`, `LS`/`L3`,
/// `RS`/`R3`, `Y`, `X`, `B`, `A`, `DpadLeft`, `DpadRight`, `DpadUp`, `DpadDown`, `Start`/`Menu`.
/// Returns the `XINPUT_GAMEPAD_*` bit, or `None` for an unknown name.
pub fn parse_hold_button(s: &str) -> Option<u16> {
    let t = s.trim().to_ascii_lowercase().replace(['_', '-', ' '], "");
    Some(match t.as_str() {
        "lb" | "l1" | "leftbumper" => 0x0100,
        "rb" | "r1" | "rightbumper" => 0x0200,
        "back" | "view" | "select" | "share" | "create" => 0x0020,
        "start" | "menu" | "options" => 0x0010,
        "ls" | "l3" | "leftthumb" | "leftstick" => 0x0040,
        "rs" | "r3" | "rightthumb" | "rightstick" => 0x0080,
        "a" | "cross" => 0x1000,
        "b" | "circle" => 0x2000,
        "x" | "square" => 0x4000,
        "y" | "triangle" => 0x8000,
        "dpadup" | "up" => 0x0001,
        "dpaddown" | "down" => 0x0002,
        "dpadleft" | "left" => 0x0004,
        "dpadright" | "right" => 0x0008,
        _ => return None,
    })
}

/// A short label for the hold button bit (for the help text).
pub fn hold_label(bit: u16) -> &'static str {
    match bit {
        0x0100 => "LB",
        0x0200 => "RB",
        0x0020 => "View",
        0x0010 => "Menu",
        0x0040 => "L3",
        0x0080 => "R3",
        0x1000 => "A",
        0x2000 => "B",
        0x4000 => "X",
        0x8000 => "Y",
        0x0001 => "D-pad Up",
        0x0002 => "D-pad Down",
        0x0004 => "D-pad Left",
        0x0008 => "D-pad Right",
        _ => "the button",
    }
}

/// One test-input token (the off-by-default `quick_test_input` file): `open`, `close`, `hold`,
/// `release`, `lt`, `rt`, `up`, `down`, `a`, `b`, `x`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestToken {
    Open,
    Close,
    Hold,
    Release,
    In(Input),
}

pub fn parse_test_tokens(s: &str) -> Vec<TestToken> {
    s.split(|c: char| c.is_whitespace() || c == ',')
        .filter_map(|t| {
            Some(match t.trim().to_ascii_lowercase().as_str() {
                "open" => TestToken::Open,
                "close" => TestToken::Close,
                "hold" => TestToken::Hold,
                "release" => TestToken::Release,
                "lt" | "prev" => TestToken::In(Input::Prev),
                "rt" | "next" => TestToken::In(Input::Next),
                "up" => TestToken::In(Input::Up),
                "down" => TestToken::In(Input::Down),
                "a" | "confirm" => TestToken::In(Input::Confirm),
                "b" | "cancel" => TestToken::In(Input::Cancel),
                "x" | "store" => TestToken::In(Input::Store),
                _ => return None,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(hash: u32, stored: Option<usize>, in_hand: bool) -> Entry {
        Entry { hash, name: format!("W{hash}"), ammo: 10, stored, in_hand }
    }

    fn list() -> Vec<Entry> {
        alloc::vec![e(1, None, false), e(2, None, true), e(3, Some(0), false), e(4, Some(1), false)]
    }

    #[test]
    fn opens_on_weapon_in_hand_and_triggers_cycle_carried_and_stored() {
        let mut q = Quick::new(Mode::Hold, list());
        assert_eq!(q.w, 1);
        assert_eq!(q.input(Input::Next), Outcome::Redraw);
        assert_eq!(q.pick(), Some(Pick::Take { index: 0, hash: 3 }));
        q.input(Input::Next);
        q.input(Input::Next);
        assert_eq!(q.pick(), Some(Pick::Draw(1)), "RT wraps around to the first weapon");
        q.input(Input::Prev);
        assert_eq!(q.pick(), Some(Pick::Take { index: 1, hash: 4 }), "LT wraps backwards");
    }

    #[test]
    fn hold_release_uses_pick_only_after_browsing() {
        let q = Quick::new(Mode::Hold, list());
        assert_eq!(q.release(), Outcome::Close, "a plain wheel hold changes nothing");
        let mut q = Quick::new(Mode::Hold, list());
        q.input(Input::Prev);
        assert_eq!(q.release(), Outcome::Use(Pick::Draw(1)));
        let t = Quick::new(Mode::Toggle, list());
        assert_eq!(t.release(), Outcome::Nothing, "toggle mode ignores the hold button");
    }

    #[test]
    fn outfit_row_switches_slots_one_to_three() {
        let mut q = Quick::new(Mode::Toggle, list());
        q.input(Input::Down);
        assert_eq!(q.line, Line::Outfits);
        assert_eq!(q.pick(), Some(Pick::Outfit(0)));
        q.input(Input::Prev);
        assert_eq!(q.pick(), Some(Pick::Outfit(2)));
        q.input(Input::Next);
        q.input(Input::Next);
        assert_eq!(q.input(Input::Confirm), Outcome::Use(Pick::Outfit(1)));
        q.input(Input::Up);
        assert_eq!(q.line, Line::Weapons);
        assert_eq!(q.input(Input::Cancel), Outcome::Close);
    }

    #[test]
    fn empty_weapon_list_still_offers_outfits() {
        let mut q = Quick::new(Mode::Hold, Vec::new());
        assert_eq!(q.input(Input::Next), Outcome::Nothing);
        assert_eq!(q.pick(), None);
        assert_eq!(q.input(Input::Confirm), Outcome::Close);
        q.input(Input::Down);
        assert_eq!(q.pick(), Some(Pick::Outfit(0)));
        assert!(q.text(&[Some(12), None, None], "LB").contains("Outfit #1 (12 pieces)"));
    }

    #[test]
    fn store_keeps_cursor_on_same_weapon() {
        let mut q = Quick::new(Mode::Toggle, list());
        q.input(Input::Next); // stored #3
        let mut after = list();
        after.remove(1); // weapon 2 moved into the stash
        after.push(e(2, Some(2), false));
        q.set_weapons(after);
        assert_eq!(q.pick(), Some(Pick::Take { index: 0, hash: 3 }));
    }

    #[test]
    fn pad_gesture_opens_only_on_trigger_while_holding() {
        let held = PadSample { hold: true, ..Default::default() };
        let rt = PadSample { hold: true, rt: true, ..Default::default() };
        let rt_alone = PadSample { rt: true, ..Default::default() };
        assert!(!hold_opens(PadSample::default(), held), "LB alone is the game's wheel");
        assert!(hold_opens(held, rt));
        assert!(!hold_opens(rt, rt), "only the trigger's press, not a held trigger");
        assert!(!hold_opens(PadSample::default(), rt_alone), "RT alone is fire");
        let mut ed = PadEdges::default();
        ed.sync(rt);
        assert!(ed.step(rt).is_empty());
        let lt = PadSample { hold: true, lt: true, ..Default::default() };
        assert_eq!(ed.step(lt), alloc::vec![PadEvent::In(Input::Prev)]);
        assert_eq!(ed.step(PadSample::default()), alloc::vec![PadEvent::HoldEnd]);
    }

    #[test]
    fn hold_button_setting_parses_names() {
        assert_eq!(parse_hold_button("LB"), Some(0x0100));
        assert_eq!(parse_hold_button(" l1 "), Some(0x0100));
        assert_eq!(parse_hold_button("View"), Some(0x0020));
        assert_eq!(parse_hold_button("dpad_left"), Some(0x0004));
        assert_eq!(parse_hold_button("Ctrl"), None);
        assert_eq!(hold_label(0x0100), "LB");
    }

    #[test]
    fn test_tokens_parse() {
        assert_eq!(
            parse_test_tokens("hold rt, rt\nrelease x junk"),
            alloc::vec![
                TestToken::Hold,
                TestToken::In(Input::Next),
                TestToken::In(Input::Next),
                TestToken::Release,
                TestToken::In(Input::Store)
            ]
        );
    }
}

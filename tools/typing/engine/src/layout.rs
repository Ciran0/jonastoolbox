//! Keyboard layouts: physical keys, the characters they produce, and the finger that
//! presses them.
//!
//! Only Belgian AZERTY exists for now (the school's keyboards). Another layout is another
//! `static` [`Layout`]; nothing else depends on the key positions.

use serde::{Deserialize, Serialize};

/// Left or right hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Hand {
    /// Left hand.
    Left,
    /// Right hand.
    Right,
}

/// The finger that presses a key in standard touch typing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Finger {
    /// Left little finger.
    LeftPinky,
    /// Left ring finger.
    LeftRing,
    /// Left middle finger.
    LeftMiddle,
    /// Left index finger.
    LeftIndex,
    /// Either thumb (space bar).
    Thumb,
    /// Right index finger.
    RightIndex,
    /// Right middle finger.
    RightMiddle,
    /// Right ring finger.
    RightRing,
    /// Right little finger.
    RightPinky,
}

impl Finger {
    /// The hand of this finger (the thumb counts as right: it only matters for Shift,
    /// and the space bar never needs Shift).
    pub fn hand(self) -> Hand {
        match self {
            Finger::LeftPinky | Finger::LeftRing | Finger::LeftMiddle | Finger::LeftIndex => {
                Hand::Left
            }
            _ => Hand::Right,
        }
    }
}

/// What a key is, beyond the characters it types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    /// A key that types characters.
    Char,
    /// Left Shift.
    ShiftLeft,
    /// Right Shift.
    ShiftRight,
    /// The space bar.
    Space,
    /// AltGr (right Alt), needed for `@`, `€`, `|`…
    AltGr,
    /// A key never used in lessons (Tab, Enter…), drawn for realism. The text is its label.
    Other(&'static str),
}

/// One physical key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyDef {
    /// Row from the top: 0 = digits, 1 = `azerty…`, 2 = home row, 3 = `wxcv…`, 4 = space.
    pub row: u8,
    /// Width in key units (a letter key is 1.0).
    pub width: f32,
    /// What the key is.
    pub kind: KeyKind,
    /// Character without modifier (`'\0'` for non-character keys).
    pub base: char,
    /// Character with Shift (`'\0'` if none).
    pub shift: char,
    /// Character with AltGr, if any.
    pub altgr: Option<char>,
    /// `base` is a dead key (it modifies the next letter instead of typing).
    pub dead_base: bool,
    /// `shift` is a dead key.
    pub dead_shift: bool,
    /// Finger that presses it.
    pub finger: Finger,
}

/// A key press needed to type a character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stroke {
    /// Index of the key in [`Layout::keys`].
    pub key: usize,
    /// Shift must be held (with the other hand).
    pub shift: bool,
    /// AltGr must be held.
    pub altgr: bool,
}

/// A keyboard layout.
#[derive(Debug)]
pub struct Layout {
    /// Stable identifier, e.g. `"be-azerty"`.
    pub id: &'static str,
    /// All keys, row by row, left to right.
    pub keys: &'static [KeyDef],
}

/// Shortcut for a character key.
const fn k(row: u8, base: char, shift: char, altgr: Option<char>, finger: Finger) -> KeyDef {
    KeyDef {
        row,
        width: 1.0,
        kind: KeyKind::Char,
        base,
        shift,
        altgr,
        dead_base: false,
        dead_shift: false,
        finger,
    }
}

/// Shortcut for a key that types nothing.
const fn other(row: u8, width: f32, kind: KeyKind, finger: Finger) -> KeyDef {
    KeyDef {
        row,
        width,
        kind,
        base: '\0',
        shift: '\0',
        altgr: None,
        dead_base: false,
        dead_shift: false,
        finger,
    }
}

use Finger::*;

/// Belgian AZERTY (ISO, 105 keys), the layout of the school's computers.
pub static BELGIAN_AZERTY: Layout = Layout {
    id: "be-azerty",
    keys: &[
        // Row 0: digits are typed with Shift on Belgian AZERTY.
        k(0, '²', '³', None, LeftPinky),
        k(0, '&', '1', Some('|'), LeftPinky),
        k(0, 'é', '2', Some('@'), LeftRing),
        k(0, '"', '3', Some('#'), LeftMiddle),
        k(0, '\'', '4', None, LeftIndex),
        k(0, '(', '5', None, LeftIndex),
        k(0, '§', '6', None, RightIndex),
        k(0, 'è', '7', None, RightIndex),
        k(0, '!', '8', None, RightMiddle),
        k(0, 'ç', '9', Some('{'), RightRing),
        k(0, 'à', '0', Some('}'), RightPinky),
        k(0, ')', '°', None, RightPinky),
        k(0, '-', '_', None, RightPinky),
        other(0, 2.0, KeyKind::Other("⟵"), RightPinky),
        // Row 1
        other(1, 1.5, KeyKind::Other("⇥"), LeftPinky),
        k(1, 'a', 'A', None, LeftPinky),
        k(1, 'z', 'Z', None, LeftRing),
        k(1, 'e', 'E', Some('€'), LeftMiddle),
        k(1, 'r', 'R', None, LeftIndex),
        k(1, 't', 'T', None, LeftIndex),
        k(1, 'y', 'Y', None, RightIndex),
        k(1, 'u', 'U', None, RightIndex),
        k(1, 'i', 'I', None, RightMiddle),
        k(1, 'o', 'O', None, RightRing),
        k(1, 'p', 'P', None, RightPinky),
        KeyDef {
            dead_base: true,
            dead_shift: true,
            ..k(1, '^', '¨', Some('['), RightPinky)
        },
        k(1, '$', '*', Some(']'), RightPinky),
        other(1, 1.5, KeyKind::Other("↵"), RightPinky),
        // Row 2: the home row (fingers rest on q s d f — j k l m).
        other(2, 1.75, KeyKind::Other("⇪"), LeftPinky),
        k(2, 'q', 'Q', None, LeftPinky),
        k(2, 's', 'S', None, LeftRing),
        k(2, 'd', 'D', None, LeftMiddle),
        k(2, 'f', 'F', None, LeftIndex),
        k(2, 'g', 'G', None, LeftIndex),
        k(2, 'h', 'H', None, RightIndex),
        k(2, 'j', 'J', None, RightIndex),
        k(2, 'k', 'K', None, RightMiddle),
        k(2, 'l', 'L', None, RightRing),
        k(2, 'm', 'M', None, RightPinky),
        k(2, 'ù', '%', None, RightPinky),
        k(2, 'µ', '£', None, RightPinky),
        other(2, 1.25, KeyKind::Other(""), RightPinky),
        // Row 3
        other(3, 1.25, KeyKind::ShiftLeft, LeftPinky),
        k(3, '<', '>', Some('\\'), LeftPinky),
        k(3, 'w', 'W', None, LeftPinky),
        k(3, 'x', 'X', None, LeftRing),
        k(3, 'c', 'C', None, LeftMiddle),
        k(3, 'v', 'V', None, LeftIndex),
        k(3, 'b', 'B', None, LeftIndex),
        k(3, 'n', 'N', None, RightIndex),
        k(3, ',', '?', None, RightIndex),
        k(3, ';', '.', None, RightMiddle),
        k(3, ':', '/', None, RightRing),
        k(3, '=', '+', None, RightPinky),
        other(3, 2.75, KeyKind::ShiftRight, RightPinky),
        // Row 4
        other(4, 1.25, KeyKind::Other("Ctrl"), LeftPinky),
        other(4, 1.25, KeyKind::Other("⊞"), LeftPinky),
        other(4, 1.25, KeyKind::Other("Alt"), Thumb),
        KeyDef {
            base: ' ',
            ..other(4, 6.25, KeyKind::Space, Thumb)
        },
        other(4, 1.25, KeyKind::AltGr, Thumb),
        other(4, 1.25, KeyKind::Other("⊞"), RightPinky),
        other(4, 1.25, KeyKind::Other("☰"), RightPinky),
        other(4, 1.25, KeyKind::Other("Ctrl"), RightPinky),
    ],
};

/// The letter produced by a dead key followed by a letter, e.g. `('^', 'e')` → `ê`.
pub fn compose(dead: char, letter: char) -> Option<char> {
    let table: &[(char, &str, &str)] = &[
        ('^', "aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
        ('¨', "aeiouyAEIOU", "äëïöüÿÄËÏÖÜ"),
    ];
    let (_, from, to) = table.iter().find(|(d, _, _)| *d == dead)?;
    let i = from.chars().position(|c| c == letter)?;
    to.chars().nth(i)
}

impl Layout {
    /// The key presses that type `ch`, in order (two for a dead-key letter such as `ê`),
    /// or `None` if the layout cannot type it.
    pub fn strokes(&self, ch: char) -> Option<Vec<Stroke>> {
        if let Some(s) = self.direct(ch) {
            return Some(vec![s]);
        }
        // Composed letters: a dead key, then the base letter.
        for (i, key) in self.keys.iter().enumerate() {
            for (dead, is_dead, shift) in [
                (key.base, key.dead_base, false),
                (key.shift, key.dead_shift, true),
            ] {
                if !is_dead {
                    continue;
                }
                let letter = "aeiouyAEIOU"
                    .chars()
                    .find(|&l| compose(dead, l) == Some(ch));
                if let Some(l) = letter {
                    let second = self.direct(l)?;
                    return Some(vec![
                        Stroke {
                            key: i,
                            shift,
                            altgr: false,
                        },
                        second,
                    ]);
                }
            }
        }
        None
    }

    /// A single key press that types `ch` directly (dead keys excluded).
    fn direct(&self, ch: char) -> Option<Stroke> {
        self.keys.iter().enumerate().find_map(|(i, key)| {
            if key.base == ch && !key.dead_base && ch != '\0' {
                Some(Stroke {
                    key: i,
                    shift: false,
                    altgr: false,
                })
            } else if key.shift == ch && !key.dead_shift && ch != '\0' {
                Some(Stroke {
                    key: i,
                    shift: true,
                    altgr: false,
                })
            } else if key.altgr == Some(ch) {
                Some(Stroke {
                    key: i,
                    shift: false,
                    altgr: true,
                })
            } else {
                None
            }
        })
    }

    /// The Shift key to hold for a stroke: the one on the *other* hand, as touch typing
    /// teaches.
    pub fn shift_key_for(&self, stroke: &Stroke) -> Option<usize> {
        let wanted = match self.keys.get(stroke.key)?.finger.hand() {
            Hand::Left => KeyKind::ShiftRight,
            Hand::Right => KeyKind::ShiftLeft,
        };
        self.keys.iter().position(|k| k.kind == wanted)
    }

    /// The AltGr key.
    pub fn altgr_key(&self) -> Option<usize> {
        self.keys.iter().position(|k| k.kind == KeyKind::AltGr)
    }

    /// The finger of the last key press of `ch` (the one that actually types it).
    pub fn finger_for(&self, ch: char) -> Option<Finger> {
        let strokes = self.strokes(ch)?;
        let last = strokes.last()?;
        Some(self.keys[last.key].finger)
    }

    /// Index of the key whose main character is `ch` (used for per-key statistics).
    pub fn key_of(&self, ch: char) -> Option<usize> {
        self.strokes(ch)?.last().map(|s| s.key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key_char(s: &Stroke) -> char {
        BELGIAN_AZERTY.keys[s.key].base
    }

    #[test]
    fn letters_digits_and_symbols() {
        let l = &BELGIAN_AZERTY;
        let a = l.strokes('a').expect("a");
        assert_eq!((key_char(&a[0]), a[0].shift), ('a', false));
        let one = l.strokes('1').expect("1");
        assert_eq!(
            (key_char(&one[0]), one[0].shift),
            ('&', true),
            "digits need Shift"
        );
        let at = l.strokes('@').expect("@");
        assert!(at[0].altgr && key_char(&at[0]) == 'é');
        let dot = l.strokes('.').expect(".");
        assert_eq!((key_char(&dot[0]), dot[0].shift), (';', true));
        assert_eq!(l.strokes(' ').expect("space").len(), 1);
        assert!(l.strokes('ñ').is_none());
    }

    #[test]
    fn dead_keys_compose() {
        let l = &BELGIAN_AZERTY;
        let e_circ = l.strokes('ê').expect("ê");
        assert_eq!(e_circ.len(), 2);
        assert_eq!(key_char(&e_circ[0]), '^');
        assert_eq!(key_char(&e_circ[1]), 'e');
        let e_uml = l.strokes('ë').expect("ë");
        assert!(e_uml[0].shift, "¨ is Shift + ^");
        assert_eq!(compose('^', 'x'), None);
    }

    #[test]
    fn fingers_and_shift_side() {
        let l = &BELGIAN_AZERTY;
        assert_eq!(l.finger_for('f'), Some(Finger::LeftIndex));
        assert_eq!(l.finger_for('j'), Some(Finger::RightIndex));
        assert_eq!(l.finger_for('m'), Some(Finger::RightPinky));
        assert_eq!(l.finger_for(' '), Some(Finger::Thumb));
        // A (left hand) is typed with the RIGHT Shift.
        let a = l.strokes('A').expect("A")[0];
        let shift = l.shift_key_for(&a).expect("shift");
        assert_eq!(l.keys[shift].kind, KeyKind::ShiftRight);
    }

    #[test]
    fn rows_are_fifteen_units_wide() {
        for row in 0..=4 {
            let width: f32 = BELGIAN_AZERTY
                .keys
                .iter()
                .filter(|k| k.row == row)
                .map(|k| k.width)
                .sum();
            assert!((width - 15.0).abs() < 0.01, "row {row} is {width} wide");
        }
    }
}

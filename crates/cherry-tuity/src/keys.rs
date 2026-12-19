//! Conversions between tuity's keys and Cherry's. The two notations agree
//! on every Emacs spelling, `DEL` (Backspace) and a capital letter's Shift
//! included, and both normalize a chord the same way, so a key converts both
//! ways without loss; the tests hold the two to that.
//!
//! One difference is left on purpose: tuity also reads the Vim spellings
//! (`<c-x>`, `<M-CR>`), which Cherry does not, so a keymap file meant for
//! Cherry's parser keeps to the Emacs ones.

use cherry_engine::keys::{Key as CherryKey, KeyCode as CherryCode, Mods as CherryMods};
use tuity::core::key::{Key, KeyCode, Mods};

// ========================================================================
// Constants
// ========================================================================

/// Each tuity modifier beside the Cherry modifier it is.
const MODS: [(Mods, CherryMods); 4] = [
    (Mods::ALT, CherryMods::ALT),
    (Mods::CTRL, CherryMods::CTRL),
    (Mods::SHIFT, CherryMods::SHIFT),
    (Mods::SUPER, CherryMods::SUPER),
];

// ========================================================================
// Functions
// ========================================================================

/// `key`, a tuity key, as the Cherry key it is; `None` for a key Cherry has
/// no code for, which an editor ignores.
pub fn to_cherry(key: Key) -> Option<CherryKey> {
    let code = match key.code {
        KeyCode::Backspace => CherryCode::Backspace,
        KeyCode::Char(c) => CherryCode::Char(c),
        KeyCode::Delete => CherryCode::Delete,
        KeyCode::Down => CherryCode::Down,
        KeyCode::End => CherryCode::End,
        KeyCode::Enter => CherryCode::Enter,
        KeyCode::Escape => CherryCode::Esc,
        KeyCode::F(n) => CherryCode::F(n),
        KeyCode::Home => CherryCode::Home,
        KeyCode::Insert => CherryCode::Insert,
        KeyCode::Left => CherryCode::Left,
        KeyCode::PageDown => CherryCode::PageDown,
        KeyCode::PageUp => CherryCode::PageUp,
        KeyCode::Right => CherryCode::Right,
        KeyCode::Tab => CherryCode::Tab,
        KeyCode::Up => CherryCode::Up,
        // A key code tuity adds later has no Cherry code yet.
        _ => return None,
    };
    Some(CherryKey::new(code, mods_to_cherry(key.mods)))
}

/// `key`, a Cherry key, as the tuity key it is; `None` for a key code
/// Cherry adds later that tuity has no code for.
pub fn from_cherry(key: CherryKey) -> Option<Key> {
    let code = match key.code {
        CherryCode::Backspace => KeyCode::Backspace,
        CherryCode::Char(c) => KeyCode::Char(c),
        CherryCode::Delete => KeyCode::Delete,
        CherryCode::Down => KeyCode::Down,
        CherryCode::End => KeyCode::End,
        CherryCode::Enter => KeyCode::Enter,
        CherryCode::Esc => KeyCode::Escape,
        CherryCode::F(n) => KeyCode::F(n),
        CherryCode::Home => KeyCode::Home,
        CherryCode::Insert => KeyCode::Insert,
        CherryCode::Left => KeyCode::Left,
        CherryCode::PageDown => KeyCode::PageDown,
        CherryCode::PageUp => KeyCode::PageUp,
        CherryCode::Right => KeyCode::Right,
        CherryCode::Tab => KeyCode::Tab,
        CherryCode::Up => KeyCode::Up,
        #[allow(unreachable_patterns, reason = "Cherry's key codes may grow")]
        _ => return None,
    };
    Some(Key::new(code, mods_from_cherry(key.mods)))
}

/// `mods`, tuity modifiers, as the Cherry modifiers they are.
pub fn mods_to_cherry(mods: Mods) -> CherryMods {
    MODS.iter()
        .filter(|(ours, _)| mods.contains(*ours))
        .fold(CherryMods::NONE, |held, (_, theirs)| held | *theirs)
}

/// `mods`, Cherry modifiers, as the tuity modifiers they are.
fn mods_from_cherry(mods: CherryMods) -> Mods {
    MODS.iter()
        .filter(|(_, theirs)| mods.contains(*theirs))
        .fold(Mods::NONE, |held, (ours, _)| held | *ours)
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use cherry_engine::keys::parse_key as cherry_parse;
    use tuity::core::key::parse_key as tuity_parse;

    use super::*;

    /// Spellings both notations read, the ones the two once disagreed on
    /// among them.
    const SPELLINGS: &str = "a G S-g ? C-S-f C-F M-? S-<tab> C-M-S-s-<f24> <esc> <space> \
        DEL <del> <delete> <bs> RET TAB SPC ESC C-RET <cr> <home> <pageup> <next> <prior>";

    #[test]
    fn test_keys_convert_both_ways_without_loss() {
        for token in SPELLINGS.split_whitespace() {
            let key = tuity_parse(token).expect("tuity reads it");
            let theirs = to_cherry(key).expect("a Cherry key");
            assert_eq!(from_cherry(theirs), Some(key), "{token}");
        }
    }

    #[test]
    fn test_both_notations_read_and_write_every_spelling_alike() {
        for token in SPELLINGS.split_whitespace() {
            let ours = tuity_parse(token).expect("tuity reads it");
            let theirs = cherry_parse(token).expect("Cherry reads it");
            assert_eq!(to_cherry(ours), Some(theirs), "{token} reads alike");
            assert_eq!(ours.to_string(), theirs.to_string(), "{token} writes alike");
        }
    }
}

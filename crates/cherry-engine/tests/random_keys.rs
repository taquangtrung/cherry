//! Random keys through the public API: whatever a user presses, in every
//! editing style, the editor never panics and its cursor stays inside the
//! text, and in the Vim styles undo takes every change back.
//!
//! The keys come from a fixed seed, so a failure is the same on every run;
//! the seed and the keys that broke it are in the message.

use cherry_engine::keys::{Key, Timestamp, parse_key};
use cherry_engine::{EditingStyle, Editor, EditorOptions, ViewId};
use std::time::Duration;

// ========================================================================
// Constants
// ========================================================================

/// The text every run starts from: lines of words, a blank line, an
/// indented block, brackets, and wide and combined characters.
const TEXT: &str =
    "fn main() {\n    let x = [1, (2), {3}];\n\n\tprintln!(\"héllo 中文\");\n}\nlast line";

/// How many runs each style gets, each from its own seed.
const RUNS: u64 = 40;

/// How many keys one run presses.
const KEYS_PER_RUN: usize = 300;

/// How many times undo is pressed to take a run's changes back: more than
/// one run can make.
const UNDO_PRESSES: usize = KEYS_PER_RUN + 50;

/// The time between two keys.
const KEY_INTERVAL: Duration = Duration::from_millis(5);

/// Keys of the Vim styles: motions, operators, edits, modes, search, and
/// text to type. Counts, macros (`q`, `@`), the command line (`:`), and
/// closing the view (`Z`) are left out, so a run never runs away or ends.
const VIM_KEYS: &[&str] = &[
    "h", "j", "k", "l", "w", "b", "e", "W", "B", "E", "0", "$", "^", "g", "G", "x", "X", "d", "c",
    "y", "p", "P", "u", "C-r", "o", "O", "i", "a", "A", "I", "r", "R", ".", "~", "J", ">", "<",
    "v", "V", "C-v", "s", "S", "D", "C", "Y", "f", "t", "F", "T", ";", ",", "%", "*", "#", "n",
    "N", "/", "?", "<esc>", "<esc>", "<cr>", "<bs>", "<tab>", "<del>", "m", "'", "`", "[", "]",
    "{", "}", "(", ")", "\"", "C-w", "C-u", "C-d", "C-o", "C-a", "C-x", "<space>", "é", "中", "z",
    "<left>", "<right>", "<up>", "<down>", "<home>", "<end>",
];

/// Keys of the Emacs style.
const EMACS_KEYS: &[&str] = &[
    "a", "b", "<space>", "é", "中", "<cr>", "<bs>", "<del>", "<tab>", "C-f", "C-b", "C-n", "C-p",
    "C-a", "C-e", "M-f", "M-b", "C-d", "M-d", "C-k", "C-y", "M-y", "C-w", "M-w", "C-SPC", "C-g",
    "C-/", "C-_", "C-t", "M-t", "M-u", "M-l", "M-c", "C-o", "C-s", "C-r", "M-<", "M->", "C-v",
    "M-v", "<left>", "<right>", "<up>", "<down>", "<esc>",
];

/// Keys of the desktop style.
const STANDARD_KEYS: &[&str] = &[
    "a",
    "b",
    "<space>",
    "é",
    "中",
    "<cr>",
    "<bs>",
    "<del>",
    "<tab>",
    "S-<tab>",
    "<left>",
    "<right>",
    "<up>",
    "<down>",
    "S-<left>",
    "S-<right>",
    "S-<up>",
    "S-<down>",
    "C-<left>",
    "C-<right>",
    "<home>",
    "<end>",
    "S-<home>",
    "S-<end>",
    "C-a",
    "C-c",
    "C-x",
    "C-v",
    "C-z",
    "C-y",
    "C-d",
    "M-<up>",
    "M-<down>",
    "C-/",
    "<esc>",
];

// ========================================================================
// Data Structures
// ========================================================================

/// A small seeded generator (xorshift64*), enough to pick keys.
struct Rng(u64);

impl Rng {
    /// The generator for `seed`.
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    /// An index below `len`.
    fn below(&mut self, len: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % len
    }
}

// ========================================================================
// Functions
// ========================================================================

/// An editor in `style` with [`TEXT`] open in one view.
fn open(style: EditingStyle) -> (Editor, ViewId) {
    let options = EditorOptions {
        editing_style: style,
        ..EditorOptions::default()
    };
    let mut editor = Editor::new(options);
    let document = editor.open_document(TEXT);
    let view = editor.new_view(document).expect("the document is open");
    (editor, view)
}

/// The view's text, if it is still open.
fn text(editor: &Editor, view: ViewId) -> Option<String> {
    let document = editor.view(view)?.document();
    editor.document(document).map(ToString::to_string)
}

/// Presses `key` at `*now`, then moves `*now` on, checking the cursor is
/// inside the text after it; `trail` is what was pressed, for the message.
fn press(editor: &mut Editor, view: ViewId, key: Key, now: &mut Timestamp, trail: &str) {
    editor.handle_key(view, key, *now);
    *now = *now + KEY_INTERVAL;
    if let Some(open) = editor.view(view) {
        let len = editor
            .document(open.document())
            .map_or(0, |doc| doc.len_chars());
        assert!(
            open.cursor() <= len,
            "cursor {} past {len} after: {trail}",
            open.cursor()
        );
    }
}

/// Presses `KEYS_PER_RUN` keys of `keys` picked from `seed` in `editor`,
/// and returns what was pressed.
fn run(editor: &mut Editor, view: ViewId, keys: &[&str], seed: u64, now: &mut Timestamp) -> String {
    let mut rng = Rng::new(seed);
    let mut trail = format!("seed {seed}:");
    for _ in 0..KEYS_PER_RUN {
        let token = keys[rng.below(keys.len())];
        trail.push(' ');
        trail.push_str(token);
        let key = parse_key(token).expect("a key of the alphabet");
        press(editor, view, key, now, &trail);
    }
    // A pending key sequence times out.
    *now = *now + editor.options().key_timeout;
    editor.tick(*now);
    trail
}

/// Random runs in `style` over `keys` never panic or lose the cursor.
fn assert_survives(style: EditingStyle, keys: &[&str]) {
    for seed in 0..RUNS {
        let (mut editor, view) = open(style);
        let mut now = Timestamp::default();
        run(&mut editor, view, keys, seed, &mut now);
    }
}

// ========================================================================
// Tests
// ========================================================================

#[test]
fn test_random_keys_in_the_cherry_style_keep_the_cursor_in_the_text() {
    assert_survives(EditingStyle::Cherry, VIM_KEYS);
}

#[test]
fn test_random_keys_in_the_vim_style_keep_the_cursor_in_the_text() {
    assert_survives(EditingStyle::Vim, VIM_KEYS);
}

#[test]
fn test_random_keys_in_the_emacs_style_keep_the_cursor_in_the_text() {
    assert_survives(EditingStyle::Emacs, EMACS_KEYS);
}

#[test]
fn test_random_keys_in_the_standard_style_keep_the_cursor_in_the_text() {
    assert_survives(EditingStyle::Standard, STANDARD_KEYS);
}

#[test]
fn test_undo_takes_back_every_change_random_keys_made() {
    let escape = parse_key("<esc>").expect("a key");
    let undo = parse_key("u").expect("a key");
    for style in [EditingStyle::Cherry, EditingStyle::Vim] {
        for seed in 0..RUNS {
            let (mut editor, view) = open(style);
            let mut now = Timestamp::default();
            let trail = run(&mut editor, view, VIM_KEYS, seed, &mut now);
            // Out of Insert mode, a prompt, or Visual mode, back to Normal.
            for _ in 0..3 {
                press(&mut editor, view, escape, &mut now, &trail);
            }
            for _ in 0..UNDO_PRESSES {
                press(&mut editor, view, undo, &mut now, &trail);
            }
            assert_eq!(
                text(&editor, view).as_deref(),
                Some(TEXT),
                "{style:?} after {trail} and undo"
            );
        }
    }
}

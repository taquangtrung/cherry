//! The default keys of the Cherry style alone, over those of the Vim and
//! Emacs styles.

use crate::keys::Binding;

// ========================================================================
// Constants
// ========================================================================

/// The keys of Insert mode in the Cherry style alone, over the Emacs keys.
pub(crate) const CHERRY_INSERT_BINDINGS: &[Binding] = &[
    Binding {
        id: "delete_lines",
        keys: &["C-K"],
    },
    Binding {
        id: "insert_register",
        keys: &["C-r"],
    },
    Binding {
        id: "kill_to_line_start",
        keys: &["C-u"],
    },
    Binding {
        id: "quoted_insert",
        keys: &["C-v", "C-q"],
    },
    Binding {
        id: "kill_back_to_blank",
        keys: &["C-w"],
    },
    Binding {
        id: "delete_left",
        keys: &["C-h"],
    },
    // The word keys of every desktop editor, as the Emacs style has them.
    Binding {
        id: "back_to_word_start",
        keys: &["C-<left>"],
    },
    Binding {
        id: "forward_to_word_end",
        keys: &["C-<right>"],
    },
    Binding {
        id: "kill_word",
        keys: &["C-<del>"],
    },
    Binding {
        id: "next_paragraph",
        keys: &["C-<down>"],
    },
    Binding {
        id: "prev_paragraph",
        keys: &["C-<up>"],
    },
    Binding {
        id: "enter_replace_mode",
        keys: &["<insert>"],
    },
    Binding {
        id: "undo",
        keys: &["C-/", "C-_"],
    },
    Binding {
        id: "redo",
        keys: &["C-M-_"],
    },
    // Shift selects as it does in every desktop editor, and what is typed
    // replaces the selection.
    Binding {
        id: "select_left",
        keys: &["S-<left>"],
    },
    Binding {
        id: "select_right",
        keys: &["S-<right>"],
    },
    Binding {
        id: "select_up",
        keys: &["S-<up>"],
    },
    Binding {
        id: "select_down",
        keys: &["S-<down>"],
    },
    Binding {
        id: "select_to_line_start",
        keys: &["S-<home>"],
    },
    Binding {
        id: "select_to_line_end",
        keys: &["S-<end>"],
    },
    Binding {
        id: "select_to_word_start",
        keys: &["C-S-<left>"],
    },
    Binding {
        id: "select_to_word_end",
        keys: &["C-S-<right>"],
    },
    Binding {
        id: "select_to_document_start",
        keys: &["C-S-<home>"],
    },
    Binding {
        id: "select_to_document_end",
        keys: &["C-S-<end>"],
    },
];

/// The motions of every style but Vim's: the Emacs moves over balanced
/// expressions.
pub(crate) const CHERRY_MOTION_BINDINGS: &[Binding] = &[
    Binding {
        id: "prev_sexp",
        keys: &["C-M-b"],
    },
    Binding {
        id: "up_sexp_backward",
        keys: &["C-M-u"],
    },
    Binding {
        id: "down_sexp",
        keys: &["C-M-d"],
    },
    Binding {
        id: "next_sexp",
        keys: &["C-M-f"],
    },
    Binding {
        id: "up_sexp_forward",
        keys: &["C-M-e"],
    },
];

/// The keys of a prompt in the Cherry and standard styles alone, over the
/// Emacs keys.
pub(crate) const CHERRY_PROMPT_BINDINGS: &[Binding] = &[Binding {
    id: "prompt_insert_register",
    keys: &["C-r"],
}];

/// The keys of the visual modes in every style but Vim's: Cherry's own,
/// on keys Vim leaves unbound.
pub(crate) const CHERRY_VISUAL_BINDINGS: &[Binding] = &[
    Binding {
        id: "delete_lines",
        keys: &["C-K"],
    },
    Binding {
        id: "toggle_highlight",
        keys: &["M-s h ."],
    },
    Binding {
        id: "clear_highlights",
        keys: &["M-s h u"],
    },
    Binding {
        id: "expand_selection",
        keys: &["S-M-<right>"],
    },
    Binding {
        id: "shrink_selection",
        keys: &["S-M-<left>"],
    },
];

/// The keys of Normal mode in every style but Vim's: Cherry's own, on
/// keys Vim leaves unbound.
pub(crate) const CHERRY_NORMAL_BINDINGS: &[Binding] = &[
    Binding {
        id: "delete_lines",
        keys: &["C-K"],
    },
    Binding {
        id: "toggle_highlight",
        keys: &["M-s h ."],
    },
    Binding {
        id: "clear_highlights",
        keys: &["M-s h u"],
    },
    Binding {
        id: "change_occurrences",
        keys: &["C-;"],
    },
    Binding {
        id: "replace_from_line",
        keys: &["M-%"],
    },
    Binding {
        id: "expand_selection",
        keys: &["S-M-<right>"],
    },
    Binding {
        id: "shrink_selection",
        keys: &["S-M-<left>"],
    },
];

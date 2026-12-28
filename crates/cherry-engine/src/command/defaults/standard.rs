//! The default keys of the standard style, those of desktop editors.

use crate::keys::Binding;

// ========================================================================
// Constants
// ========================================================================

/// The keys of Insert mode in the standard style: selecting with Shift,
/// and the clipboard, undo, and file keys of desktop text editors.
pub(crate) const STANDARD_INSERT_BINDINGS: &[Binding] = &[
    Binding {
        id: "delete_lines",
        keys: &["C-K"],
    },
    Binding {
        id: "close_view",
        keys: &["C-q"],
    },
    Binding {
        id: "save",
        keys: &["C-s"],
    },
    Binding {
        id: "copy",
        keys: &["C-c"],
    },
    Binding {
        id: "cut",
        keys: &["C-x"],
    },
    Binding {
        id: "paste",
        keys: &["C-v"],
    },
    Binding {
        id: "redo",
        keys: &["C-y", "C-Z"],
    },
    Binding {
        id: "undo",
        keys: &["C-z"],
    },
    Binding {
        id: "kill_prev_word",
        keys: &["C-<bs>"],
    },
    Binding {
        id: "kill_word",
        keys: &["C-<del>"],
    },
    Binding {
        id: "left_or_selection_start",
        keys: &["<left>"],
    },
    Binding {
        id: "right_or_selection_end",
        keys: &["<right>"],
    },
    Binding {
        id: "back_to_word_start",
        keys: &["C-<left>"],
    },
    Binding {
        id: "forward_to_word_end",
        keys: &["C-<right>"],
    },
    Binding {
        id: "document_start",
        keys: &["C-<home>"],
    },
    Binding {
        id: "document_end",
        keys: &["C-<end>"],
    },
    Binding {
        id: "select_all",
        keys: &["C-a"],
    },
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
    Binding {
        id: "add_cursor_at_next_match",
        keys: &["C-d"],
    },
    Binding {
        id: "move_lines_up",
        keys: &["M-<up>"],
    },
    Binding {
        id: "move_lines_down",
        keys: &["M-<down>"],
    },
    Binding {
        id: "toggle_comment",
        keys: &["C-/", "C-_"],
    },
    Binding {
        id: "indent_or_tab",
        keys: &["<tab>"],
    },
    Binding {
        id: "outdent_or_prev_stop",
        keys: &["S-<tab>"],
    },
    Binding {
        id: "search_forward",
        keys: &["C-f"],
    },
    Binding {
        id: "query_replace",
        keys: &["C-h"],
    },
    Binding {
        id: "close_fold",
        keys: &["C-{"],
    },
    Binding {
        id: "open_fold",
        keys: &["C-}"],
    },
];

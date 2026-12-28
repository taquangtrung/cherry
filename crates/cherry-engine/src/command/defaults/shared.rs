//! The default keys every editing style starts from.

use crate::keys::Binding;

// ========================================================================
// Constants
// ========================================================================

/// The bindings of Insert mode in every editing style, which each style
/// adds its own keys to.
pub(crate) const INSERT_BINDINGS: &[Binding] = &[
    Binding {
        id: "select_paragraph",
        keys: &["M-i"],
    },
    Binding {
        id: "exit_insert",
        keys: &["<esc>"],
    },
    Binding {
        id: "delete_left",
        keys: &["<bs>"],
    },
    Binding {
        id: "delete_right",
        keys: &["<del>"],
    },
    Binding {
        id: "insert_newline",
        keys: &["<cr>", "C-j", "C-m"],
    },
    Binding {
        id: "next_completion_or_down",
        keys: &["<down>"],
    },
    Binding {
        id: "prev_completion_or_up",
        keys: &["<up>"],
    },
    Binding {
        id: "line_start",
        keys: &["<home>"],
    },
    Binding {
        id: "line_end",
        keys: &["<end>"],
    },
    Binding {
        id: "page_down",
        keys: &["<pagedown>"],
    },
    Binding {
        id: "page_up",
        keys: &["<pageup>"],
    },
];

/// The bindings of a prompt in every style, in command-line mode: editing
/// the prompt's line, history, submit, and cancel.
pub(crate) const PROMPT_BINDINGS: &[Binding] = &[
    Binding {
        id: "prompt_delete_left",
        keys: &["<bs>", "C-h"],
    },
    Binding {
        id: "prompt_delete_right",
        keys: &["<del>"],
    },
    Binding {
        id: "prompt_kill_to_line_start",
        keys: &["C-u"],
    },
    Binding {
        id: "prompt_kill_back_to_blank",
        keys: &["C-w"],
    },
    Binding {
        id: "next_history_entry",
        keys: &["<down>", "C-n"],
    },
    Binding {
        id: "prev_history_entry",
        keys: &["<up>", "C-p"],
    },
    Binding {
        id: "cancel_prompt",
        keys: &["<esc>", "C-c"],
    },
    Binding {
        id: "submit_prompt",
        keys: &["<cr>", "C-j", "C-m"],
    },
    Binding {
        id: "prompt_back_char",
        keys: &["<left>"],
    },
    Binding {
        id: "prompt_forward_char",
        keys: &["<right>"],
    },
    Binding {
        id: "prompt_line_end",
        keys: &["C-e", "<end>"],
    },
    Binding {
        id: "prompt_line_start",
        keys: &["<home>"],
    },
];

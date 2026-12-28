//! The default Emacs keys: those the Cherry style shares where text is
//! typed, and those of the Emacs style alone.

use crate::keys::Binding;

// ========================================================================
// Constants
// ========================================================================

/// The Emacs keys of Insert mode in the Cherry and Emacs styles.
pub(crate) const EMACS_INSERT_BINDINGS: &[Binding] = &[
    Binding {
        id: "function_start",
        keys: &["C-M-a"],
    },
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
    Binding {
        id: "barf_backward",
        keys: &["C-{"],
    },
    Binding {
        id: "barf_forward",
        keys: &["C-}"],
    },
    Binding {
        id: "raise_sexp",
        keys: &["M-r"],
    },
    Binding {
        id: "slurp_backward",
        keys: &["C-("],
    },
    Binding {
        id: "slurp_forward",
        keys: &["C-)"],
    },
    Binding {
        id: "splice_sexp",
        keys: &["M-s"],
    },
    Binding {
        id: "cancel_completion",
        keys: &["C-g"],
    },
    Binding {
        id: "complete_from_providers",
        keys: &["C-x C-o"],
    },
    Binding {
        id: "complete_line",
        keys: &["C-x C-l"],
    },
    Binding {
        id: "complete_word_after",
        keys: &["C-x C-n"],
    },
    Binding {
        id: "complete_word_before",
        keys: &["C-x C-p"],
    },
    Binding {
        id: "next_completion_or_down",
        keys: &["C-n"],
    },
    Binding {
        id: "prev_completion_or_up",
        keys: &["C-p"],
    },
    Binding {
        id: "kill_prev_word",
        keys: &["C-<bs>", "M-<bs>"],
    },
    Binding {
        id: "capitalize_word",
        keys: &["M-c"],
    },
    Binding {
        id: "recenter_line",
        keys: &["C-l"],
    },
    Binding {
        id: "one_space_or_none",
        keys: &["M-SPC"],
    },
    Binding {
        id: "delete_right",
        keys: &["C-d"],
    },
    Binding {
        id: "lowercase_word",
        keys: &["M-l"],
    },
    Binding {
        id: "kill_line",
        keys: &["C-k"],
    },
    Binding {
        id: "kill_word",
        keys: &["M-d"],
    },
    Binding {
        id: "split_line",
        keys: &["C-o"],
    },
    Binding {
        id: "swap_chars",
        keys: &["C-t"],
    },
    Binding {
        id: "swap_lines",
        keys: &["C-x C-t"],
    },
    Binding {
        id: "swap_words",
        keys: &["M-t"],
    },
    Binding {
        id: "uppercase_word",
        keys: &["M-u"],
    },
    Binding {
        id: "yank_last_kill",
        keys: &["C-y"],
    },
    Binding {
        id: "yank_older_kill",
        keys: &["M-y"],
    },
    Binding {
        id: "back_to_indentation",
        keys: &["M-m"],
    },
    Binding {
        id: "back_char",
        keys: &["C-b"],
    },
    Binding {
        id: "back_to_word_start",
        keys: &["M-b"],
    },
    Binding {
        id: "document_end",
        keys: &["M->"],
    },
    Binding {
        id: "document_start",
        keys: &["M-<"],
    },
    Binding {
        id: "forward_char",
        keys: &["C-f"],
    },
    Binding {
        id: "forward_to_word_end",
        keys: &["M-f"],
    },
    Binding {
        id: "line_end",
        keys: &["C-e"],
    },
    Binding {
        id: "line_start",
        keys: &["C-a"],
    },
    // A selection made with Shift ends at its near end, as in every
    // desktop editor; with none, a character.
    Binding {
        id: "left_or_selection_start",
        keys: &["<left>"],
    },
    Binding {
        id: "right_or_selection_end",
        keys: &["<right>"],
    },
    Binding {
        id: "insert_tab",
        keys: &["<tab>"],
    },
    Binding {
        id: "prev_snippet_stop",
        keys: &["S-<tab>"],
    },
];

/// The keys of Insert mode in the Emacs style alone, over the Emacs keys:
/// the region, the `C-x` file keys, search, and selecting with Shift.
pub(crate) const EMACS_STYLE_BINDINGS: &[Binding] = &[
    Binding {
        id: "close_view",
        keys: &["C-x k", "C-x C-c"],
    },
    Binding {
        id: "save",
        keys: &["C-x C-s"],
    },
    Binding {
        id: "run_command",
        keys: &["M-x"],
    },
    Binding {
        id: "universal_argument",
        keys: &["C-u"],
    },
    Binding {
        id: "swap_cursor_and_mark",
        keys: &["C-x C-x"],
    },
    Binding {
        id: "copy_region",
        keys: &["M-w"],
    },
    Binding {
        id: "kill_region",
        keys: &["C-w"],
    },
    Binding {
        id: "quoted_insert",
        keys: &["C-q"],
    },
    Binding {
        id: "redo",
        keys: &["C-M-_"],
    },
    Binding {
        id: "undo",
        keys: &["C-/", "C-_", "C-x u"],
    },
    Binding {
        id: "kill_word",
        keys: &["C-<del>"],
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
        id: "page_down",
        keys: &["C-v"],
    },
    Binding {
        id: "page_up",
        keys: &["M-v"],
    },
    Binding {
        id: "search_backward",
        keys: &["C-r"],
    },
    Binding {
        id: "search_forward",
        keys: &["C-s"],
    },
    Binding {
        id: "start_region",
        keys: &["C-SPC", "C-@"],
    },
    Binding {
        id: "select_all",
        keys: &["C-x h"],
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
        id: "query_replace",
        keys: &["M-%"],
    },
];

/// The Emacs keys of a prompt, in every style but Vim's.
pub(crate) const EMACS_PROMPT_BINDINGS: &[Binding] = &[
    Binding {
        id: "prompt_kill_prev_word",
        keys: &["C-<bs>", "M-<bs>"],
    },
    Binding {
        id: "prompt_capitalize_word",
        keys: &["M-c"],
    },
    Binding {
        id: "prompt_delete_right",
        keys: &["C-d"],
    },
    Binding {
        id: "prompt_lowercase_word",
        keys: &["M-l"],
    },
    Binding {
        id: "prompt_kill_line",
        keys: &["C-k"],
    },
    Binding {
        id: "prompt_kill_word",
        keys: &["M-d"],
    },
    Binding {
        id: "prompt_swap_chars",
        keys: &["C-t"],
    },
    Binding {
        id: "prompt_swap_words",
        keys: &["M-t"],
    },
    Binding {
        id: "prompt_uppercase_word",
        keys: &["M-u"],
    },
    Binding {
        id: "prompt_yank_last_kill",
        keys: &["C-y"],
    },
    Binding {
        id: "prompt_yank_older_kill",
        keys: &["M-y"],
    },
    Binding {
        id: "cancel_prompt",
        keys: &["C-g"],
    },
    Binding {
        id: "prompt_back_char",
        keys: &["C-b"],
    },
    Binding {
        id: "prompt_back_to_word_start",
        keys: &["M-b"],
    },
    Binding {
        id: "prompt_forward_char",
        keys: &["C-f"],
    },
    Binding {
        id: "prompt_forward_to_word_end",
        keys: &["M-f"],
    },
    Binding {
        id: "prompt_line_start",
        keys: &["C-a"],
    },
];

/// The keys of a prompt in the Emacs style alone, over the Emacs keys:
/// isearch's `C-s` and `C-r`, and Tab completing a command name at `M-x`.
pub(crate) const EMACS_STYLE_PROMPT_BINDINGS: &[Binding] = &[
    Binding {
        id: "incremental_search_forward",
        keys: &["C-s"],
    },
    Binding {
        id: "incremental_search_backward",
        keys: &["C-r"],
    },
    Binding {
        id: "complete_command_name",
        keys: &["<tab>"],
    },
];

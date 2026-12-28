//! The default Vim keys: the grammar the Cherry style shares, and the keys
//! of the Vim style alone where text is typed.

use crate::keys::Binding;

// ========================================================================
// Constants
// ========================================================================

/// The keys of Insert mode in the Vim style: Vim's own, with no Emacs
/// keys.
pub(crate) const VIM_INSERT_BINDINGS: &[Binding] = &[
    Binding {
        id: "complete_from_providers",
        keys: &["C-x C-o"],
    },
    Binding {
        id: "complete_line",
        keys: &["C-x C-l"],
    },
    Binding {
        id: "complete_or_next",
        keys: &["C-n", "C-x C-n"],
    },
    Binding {
        id: "complete_or_prev",
        keys: &["C-p", "C-x C-p"],
    },
    Binding {
        id: "copy_char_above",
        keys: &["C-y"],
    },
    Binding {
        id: "copy_char_below",
        keys: &["C-e"],
    },
    Binding {
        id: "indent_line",
        keys: &["C-t"],
    },
    Binding {
        id: "insert_digraph",
        keys: &["C-k"],
    },
    Binding {
        id: "insert_last_inserted",
        keys: &["C-a"],
    },
    Binding {
        id: "insert_last_inserted_and_exit",
        keys: &["C-@"],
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
        id: "outdent_line",
        keys: &["C-d"],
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
        id: "one_normal_command",
        keys: &["C-o"],
    },
    Binding {
        id: "document_end",
        keys: &["C-<end>"],
    },
    Binding {
        id: "document_start",
        keys: &["C-<home>"],
    },
    Binding {
        id: "move_left",
        keys: &["<left>"],
    },
    Binding {
        id: "move_right",
        keys: &["<right>"],
    },
    Binding {
        id: "word_start_left",
        keys: &["S-<left>", "C-<left>"],
    },
    Binding {
        id: "word_start_right",
        keys: &["S-<right>", "C-<right>"],
    },
    Binding {
        id: "insert_tab",
        keys: &["<tab>"],
    },
    Binding {
        id: "prev_snippet_stop",
        keys: &["S-<tab>"],
    },
    Binding {
        id: "delete_left",
        keys: &["C-h"],
    },
];

/// The motions, shared by Normal and operator-pending mode.
pub(crate) const MOTION_BINDINGS: &[Binding] = &[
    Binding {
        id: "function_end",
        keys: &["] M"],
    },
    Binding {
        id: "function_start",
        keys: &["[ m"],
    },
    Binding {
        id: "next_block",
        keys: &["z j"],
    },
    Binding {
        id: "prev_block",
        keys: &["z k"],
    },
    Binding {
        id: "prev_big_word_start",
        keys: &["B"],
    },
    Binding {
        id: "next_big_word_end",
        keys: &["E"],
    },
    Binding {
        id: "prev_big_word_end",
        keys: &["g E"],
    },
    Binding {
        id: "next_big_word_start",
        keys: &["W"],
    },
    Binding {
        id: "go_to_column",
        keys: &["|"],
    },
    Binding {
        id: "find_char_backward",
        keys: &["F"],
    },
    Binding {
        id: "find_char",
        keys: &["f"],
    },
    Binding {
        id: "first_non_blank",
        keys: &["^"],
    },
    Binding {
        id: "first_non_blank_down",
        keys: &["_"],
    },
    Binding {
        id: "go_to_first_line",
        keys: &["g g", "C-<home>", "M-<"],
    },
    Binding {
        id: "go_to_last_line",
        keys: &["G", "C-<end>", "M->"],
    },
    Binding {
        id: "go_to_mark",
        keys: &["`"],
    },
    Binding {
        id: "go_to_mark_line",
        keys: &["'"],
    },
    Binding {
        id: "line_end",
        keys: &["$", "<end>"],
    },
    Binding {
        id: "line_start",
        keys: &["0", "<home>"],
    },
    Binding {
        id: "newer_change",
        keys: &["g ,"],
    },
    Binding {
        id: "older_change",
        keys: &["g ;"],
    },
    Binding {
        id: "last_non_blank",
        keys: &["g _"],
    },
    Binding {
        id: "matching_bracket",
        keys: &["%"],
    },
    Binding {
        id: "move_down",
        keys: &["j", "<down>"],
    },
    Binding {
        id: "move_left",
        keys: &["h", "<left>"],
    },
    Binding {
        id: "move_right",
        keys: &["l", "<right>"],
    },
    Binding {
        id: "move_up",
        keys: &["k", "<up>"],
    },
    Binding {
        id: "next_line_start",
        keys: &["+"],
    },
    Binding {
        id: "prev_paragraph",
        keys: &["{"],
    },
    Binding {
        id: "next_paragraph",
        keys: &["}"],
    },
    Binding {
        id: "prev_line_start",
        keys: &["-"],
    },
    Binding {
        id: "repeat_find",
        keys: &[";"],
    },
    Binding {
        id: "repeat_find_reversed",
        keys: &[","],
    },
    Binding {
        id: "screen_bottom",
        keys: &["L"],
    },
    Binding {
        id: "screen_middle",
        keys: &["M"],
    },
    Binding {
        id: "screen_row_end",
        keys: &["g $", "g <end>"],
    },
    Binding {
        id: "screen_row_first_non_blank",
        keys: &["g ^"],
    },
    Binding {
        id: "screen_row_middle",
        keys: &["g m"],
    },
    Binding {
        id: "screen_row_start",
        keys: &["g 0", "g <home>"],
    },
    Binding {
        id: "screen_row_down",
        keys: &["g j"],
    },
    Binding {
        id: "screen_row_up",
        keys: &["g k"],
    },
    Binding {
        id: "screen_top",
        keys: &["H"],
    },
    Binding {
        id: "search_backward",
        keys: &["?"],
    },
    Binding {
        id: "search_forward",
        keys: &["/"],
    },
    Binding {
        id: "select_next_match",
        keys: &["g n"],
    },
    Binding {
        id: "select_prev_match",
        keys: &["g N"],
    },
    Binding {
        id: "next_match",
        keys: &["n"],
    },
    Binding {
        id: "prev_match",
        keys: &["N"],
    },
    Binding {
        id: "prev_occurrence",
        keys: &["#"],
    },
    Binding {
        id: "next_occurrence",
        keys: &["*"],
    },
    Binding {
        id: "prev_sentence",
        keys: &["("],
    },
    Binding {
        id: "next_sentence",
        keys: &[")"],
    },
    Binding {
        id: "submit_or_next_line_start",
        keys: &["<cr>"],
    },
    Binding {
        id: "till_char_backward",
        keys: &["T"],
    },
    Binding {
        id: "till_char",
        keys: &["t"],
    },
    Binding {
        id: "prev_word_start",
        keys: &["b"],
    },
    Binding {
        id: "word_start_left",
        keys: &["C-<left>"],
    },
    Binding {
        id: "next_word_end",
        keys: &["e"],
    },
    Binding {
        id: "prev_word_end",
        keys: &["g e"],
    },
    Binding {
        id: "next_word_start",
        keys: &["w"],
    },
    Binding {
        id: "word_start_right",
        keys: &["C-<right>"],
    },
];

/// The bindings of Replace mode, over those of Insert mode.
pub(crate) const REPLACE_BINDINGS: &[Binding] = &[
    Binding {
        id: "restore_replaced_char",
        keys: &["<bs>", "C-h"],
    },
    // Insert switches between typing in and typing over, as in Vim.
    Binding {
        id: "insert_before_cursor",
        keys: &["<insert>"],
    },
];

/// The bindings of visual block mode, besides those of the visual modes.
pub(crate) const BLOCK_BINDINGS: &[Binding] = &[
    Binding {
        id: "insert_after_block",
        keys: &["A"],
    },
    Binding {
        id: "insert_before_block",
        keys: &["I"],
    },
];

/// The scrolling commands, shared by Normal and the visual modes.
pub(crate) const SCROLL_BINDINGS: &[Binding] = &[
    Binding {
        id: "half_page_down",
        keys: &["C-d"],
    },
    Binding {
        id: "half_page_up",
        keys: &["C-u"],
    },
    Binding {
        id: "page_down",
        keys: &["C-f", "<pagedown>"],
    },
    Binding {
        id: "page_up",
        keys: &["C-b", "<pageup>"],
    },
    Binding {
        id: "scroll_line_to_bottom",
        keys: &["z b"],
    },
    Binding {
        id: "scroll_line_to_bottom_first_non_blank",
        keys: &["z -"],
    },
    Binding {
        id: "scroll_line_to_middle",
        keys: &["z z"],
    },
    Binding {
        id: "scroll_line_to_middle_first_non_blank",
        keys: &["z ."],
    },
    Binding {
        id: "scroll_line_to_top",
        keys: &["z t"],
    },
    Binding {
        id: "scroll_line_to_top_first_non_blank",
        keys: &["z <cr>"],
    },
    Binding {
        id: "scroll_down",
        keys: &["C-e"],
    },
    Binding {
        id: "scroll_up",
        keys: &["C-y"],
    },
];

/// The keys of a prompt in the Vim style alone: Vim's command line keys.
pub(crate) const VIM_PROMPT_BINDINGS: &[Binding] = &[
    Binding {
        id: "prompt_back_to_word_start",
        keys: &["S-<left>", "C-<left>"],
    },
    Binding {
        id: "prompt_forward_to_word_end",
        keys: &["S-<right>", "C-<right>"],
    },
    Binding {
        id: "prompt_line_start",
        keys: &["C-b"],
    },
    Binding {
        id: "prompt_insert_digraph",
        keys: &["C-k"],
    },
    Binding {
        id: "prompt_insert_register",
        keys: &["C-r"],
    },
];

/// The text objects, shared by operator-pending and the visual modes.
pub(crate) const TEXT_OBJECT_BINDINGS: &[Binding] = &[
    Binding {
        id: "around_angle_brackets",
        keys: &["a <", "a >"],
    },
    Binding {
        id: "around_backticks",
        keys: &["a `"],
    },
    Binding {
        id: "around_big_word",
        keys: &["a W"],
    },
    Binding {
        id: "around_braces",
        keys: &["a {", "a }", "a B"],
    },
    Binding {
        id: "around_brackets",
        keys: &["a [", "a ]"],
    },
    Binding {
        id: "around_double_quotes",
        keys: &["a \""],
    },
    Binding {
        id: "around_paragraph",
        keys: &["a p"],
    },
    Binding {
        id: "around_sentence",
        keys: &["a s"],
    },
    Binding {
        id: "around_parens",
        keys: &["a (", "a )", "a b"],
    },
    Binding {
        id: "around_single_quotes",
        keys: &["a '"],
    },
    Binding {
        id: "around_tag",
        keys: &["a t"],
    },
    Binding {
        id: "around_word",
        keys: &["a w"],
    },
    Binding {
        id: "inside_angle_brackets",
        keys: &["i <", "i >"],
    },
    Binding {
        id: "inside_backticks",
        keys: &["i `"],
    },
    Binding {
        id: "inside_big_word",
        keys: &["i W"],
    },
    Binding {
        id: "inside_braces",
        keys: &["i {", "i }", "i B"],
    },
    Binding {
        id: "inside_brackets",
        keys: &["i [", "i ]"],
    },
    Binding {
        id: "inside_double_quotes",
        keys: &["i \""],
    },
    Binding {
        id: "inside_paragraph",
        keys: &["i p"],
    },
    Binding {
        id: "inside_sentence",
        keys: &["i s"],
    },
    Binding {
        id: "inside_parens",
        keys: &["i (", "i )", "i b"],
    },
    Binding {
        id: "inside_single_quotes",
        keys: &["i '"],
    },
    Binding {
        id: "inside_tag",
        keys: &["i t"],
    },
    Binding {
        id: "inside_word",
        keys: &["i w"],
    },
];

/// The bindings of the visual modes, besides the motions.
pub(crate) const VISUAL_BINDINGS: &[Binding] = &[
    Binding {
        id: "select_paragraph",
        keys: &["M-i"],
    },
    Binding {
        id: "change_operator",
        keys: &["c", "s"],
    },
    Binding {
        id: "comment_operator",
        keys: &["g c", "C-/"],
    },
    Binding {
        id: "format_operator",
        keys: &["g q"],
    },
    Binding {
        id: "delete_operator",
        keys: &["d", "x"],
    },
    Binding {
        id: "enter_command_line",
        keys: &[":"],
    },
    Binding {
        id: "indent_selection",
        keys: &[">"],
    },
    Binding {
        id: "join_lines",
        keys: &["J"],
    },
    Binding {
        id: "join_lines_keeping_spaces",
        keys: &["g J"],
    },
    Binding {
        id: "lowercase_operator",
        keys: &["u", "g u"],
    },
    Binding {
        id: "outdent_selection",
        keys: &["<"],
    },
    Binding {
        id: "put_after",
        keys: &["p"],
    },
    Binding {
        id: "put_before",
        keys: &["P"],
    },
    Binding {
        id: "replace_selected_chars",
        keys: &["r"],
    },
    Binding {
        id: "substitute_lines",
        keys: &["S"],
    },
    Binding {
        id: "toggle_case_operator",
        keys: &["~", "g ~"],
    },
    Binding {
        id: "uppercase_operator",
        keys: &["U", "g U"],
    },
    Binding {
        id: "yank_operator",
        keys: &["y"],
    },
    Binding {
        id: "exit_visual",
        keys: &["<esc>"],
    },
    Binding {
        id: "select_block",
        keys: &["C-v"],
    },
    Binding {
        id: "select_chars",
        keys: &["v"],
    },
    Binding {
        id: "select_lines",
        keys: &["V"],
    },
    Binding {
        id: "swap_selection_ends",
        keys: &["o"],
    },
    Binding {
        id: "swap_selection_corner",
        keys: &["O"],
    },
    Binding {
        id: "fold_selection",
        keys: &["z f"],
    },
];

/// The bindings of operator-pending mode, besides the motions.
pub(crate) const OPERATOR_PENDING_BINDINGS: &[Binding] = &[
    Binding {
        id: "change_operator",
        keys: &["c"],
    },
    Binding {
        id: "comment_operator",
        keys: &["g c"],
    },
    Binding {
        id: "format_operator",
        keys: &["q", "g q"],
    },
    Binding {
        id: "delete_operator",
        keys: &["d"],
    },
    Binding {
        id: "indent_operator",
        keys: &[">"],
    },
    Binding {
        id: "lowercase_operator",
        keys: &["u", "g u"],
    },
    Binding {
        id: "outdent_operator",
        keys: &["<"],
    },
    Binding {
        id: "toggle_case_operator",
        keys: &["~", "g ~"],
    },
    Binding {
        id: "uppercase_operator",
        keys: &["U", "g U"],
    },
    Binding {
        id: "yank_operator",
        keys: &["y"],
    },
    Binding {
        id: "cancel_operator",
        keys: &["<esc>"],
    },
    Binding {
        id: "surround",
        keys: &["s"],
    },
];

/// The bindings of Normal mode, besides the motions.
pub(crate) const NORMAL_BINDINGS: &[Binding] = &[
    Binding {
        id: "toggle_comment",
        keys: &["C-/"],
    },
    Binding {
        id: "select_paragraph",
        keys: &["M-i"],
    },
    Binding {
        id: "step_back_in_time",
        keys: &["g -"],
    },
    Binding {
        id: "step_forward_in_time",
        keys: &["g +"],
    },
    Binding {
        id: "change_operator",
        keys: &["c"],
    },
    Binding {
        id: "change_to_line_end",
        keys: &["C"],
    },
    Binding {
        id: "comment_operator",
        keys: &["g c"],
    },
    Binding {
        id: "format_operator",
        keys: &["g q"],
    },
    Binding {
        id: "decrement_number",
        keys: &["C-x"],
    },
    Binding {
        id: "delete_char",
        keys: &["x"],
    },
    Binding {
        id: "delete_char_before",
        keys: &["X"],
    },
    Binding {
        id: "delete_operator",
        keys: &["d"],
    },
    Binding {
        id: "delete_to_line_end",
        keys: &["D"],
    },
    Binding {
        id: "increment_number",
        keys: &["C-a"],
    },
    Binding {
        id: "indent_operator",
        keys: &[">"],
    },
    Binding {
        id: "join_lines",
        keys: &["J"],
    },
    Binding {
        id: "join_lines_keeping_spaces",
        keys: &["g J"],
    },
    Binding {
        id: "lowercase_operator",
        keys: &["g u"],
    },
    Binding {
        id: "outdent_operator",
        keys: &["<"],
    },
    Binding {
        id: "put_after",
        keys: &["p"],
    },
    Binding {
        id: "put_before",
        keys: &["P"],
    },
    Binding {
        id: "redo",
        keys: &["C-r"],
    },
    Binding {
        id: "repeat_change",
        keys: &["."],
    },
    Binding {
        id: "repeat_substitute",
        keys: &["&"],
    },
    Binding {
        id: "replace_char",
        keys: &["r"],
    },
    Binding {
        id: "substitute_char",
        keys: &["s"],
    },
    Binding {
        id: "substitute_lines",
        keys: &["S"],
    },
    Binding {
        id: "toggle_char_case",
        keys: &["~"],
    },
    Binding {
        id: "toggle_case_operator",
        keys: &["g ~"],
    },
    Binding {
        id: "undo",
        keys: &["u"],
    },
    Binding {
        id: "uppercase_operator",
        keys: &["g U"],
    },
    Binding {
        id: "yank_to_line_end",
        keys: &["Y"],
    },
    Binding {
        id: "yank_operator",
        keys: &["y"],
    },
    Binding {
        id: "quit",
        keys: &["Z Q"],
    },
    Binding {
        id: "save_and_quit",
        keys: &["Z Z"],
    },
    Binding {
        id: "jump_back",
        keys: &["C-o"],
    },
    Binding {
        id: "jump_forward",
        keys: &["C-i", "<tab>"],
    },
    Binding {
        id: "set_mark",
        keys: &["m"],
    },
    Binding {
        id: "record_macro",
        keys: &["q"],
    },
    Binding {
        id: "replay_macro",
        keys: &["@"],
    },
    Binding {
        id: "insert_after_cursor",
        keys: &["a"],
    },
    Binding {
        id: "insert_at_line_end",
        keys: &["A"],
    },
    Binding {
        id: "enter_command_line",
        keys: &[":"],
    },
    Binding {
        id: "insert_before_cursor",
        keys: &["i"],
    },
    Binding {
        id: "enter_replace_mode",
        keys: &["R"],
    },
    Binding {
        id: "insert_at_last_insert",
        keys: &["g i"],
    },
    Binding {
        id: "insert_at_line_start",
        keys: &["I"],
    },
    Binding {
        id: "open_line_above",
        keys: &["O"],
    },
    Binding {
        id: "open_line_below",
        keys: &["o"],
    },
    Binding {
        id: "reselect_last_selection",
        keys: &["g v"],
    },
    Binding {
        id: "select_block",
        keys: &["C-v"],
    },
    Binding {
        id: "select_chars",
        keys: &["v"],
    },
    Binding {
        id: "select_lines",
        keys: &["V"],
    },
    Binding {
        id: "close_fold",
        keys: &["z c"],
    },
    Binding {
        id: "open_fold",
        keys: &["z o"],
    },
    Binding {
        id: "toggle_fold",
        keys: &["z a"],
    },
    Binding {
        id: "close_all_folds",
        keys: &["z M"],
    },
    Binding {
        id: "open_all_folds",
        keys: &["z R"],
    },
    Binding {
        id: "delete_fold",
        keys: &["z d"],
    },
    Binding {
        id: "delete_all_folds",
        keys: &["z E"],
    },
];

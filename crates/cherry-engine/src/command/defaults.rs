//! The commands the editor registers, by id, and the keys each mode binds
//! to them by default, one table per mode.

use crate::block;
use crate::char_find;
use crate::completion;
use crate::cursors;
use crate::edit;
use crate::emacs;
use crate::ex;
use crate::expand;
use crate::fold;
use crate::insert;
use crate::keys::Binding;
use crate::kill;
use crate::line_edit;
use crate::lines;
use crate::mark;
use crate::motion;
use crate::operator;
use crate::phrase;
use crate::prompt;
use crate::region;
use crate::repeat;
use crate::replace;
use crate::request;
use crate::screen;
use crate::search;
use crate::sexp;
use crate::snippet;
use crate::standard;
use crate::structure;
use crate::substitute;
use crate::surround;
use crate::tag_object;
use crate::text_motion;
use crate::text_object;
use crate::undo;
use crate::vim_insert;
use crate::visual;

use super::{BuiltinFn, CommandInfo};

// ========================================================================
// Constants
// ========================================================================

/// The commands the editor registers, each with its description.
pub(super) const COMMANDS: &[(CommandInfo, BuiltinFn)] = &[
    (
        CommandInfo::new("accept_completion", "Completion: Accept").keys_only(),
        completion::accept_completion,
    ),
    (
        CommandInfo::new("add_cursor_above", "Cursors: Add Cursor Above"),
        cursors::add_above,
    ),
    (
        CommandInfo::new(
            "add_cursor_at_every_match",
            "Cursors: Add Cursor at Every Match",
        ),
        cursors::add_every_match,
    ),
    (
        CommandInfo::new(
            "add_cursor_at_next_match",
            "Cursors: Add Cursor at Next Match",
        ),
        cursors::add_next_match,
    ),
    (
        CommandInfo::new("add_cursor_below", "Cursors: Add Cursor Below"),
        cursors::add_below,
    ),
    (
        CommandInfo::new(
            "around_angle_brackets",
            "Text Object: Around Angle Brackets",
        )
        .keys_only(),
        text_object::around_angle,
    ),
    (
        CommandInfo::new("around_backticks", "Text Object: Around Backticks").keys_only(),
        text_object::around_backtick,
    ),
    (
        CommandInfo::new("around_big_word", "Text Object: Around Big Word").keys_only(),
        text_object::around_big_word,
    ),
    (
        CommandInfo::new("around_braces", "Text Object: Around Braces").keys_only(),
        text_object::around_brace,
    ),
    (
        CommandInfo::new("around_brackets", "Text Object: Around Brackets").keys_only(),
        text_object::around_bracket,
    ),
    (
        CommandInfo::new("around_double_quotes", "Text Object: Around Double Quotes").keys_only(),
        text_object::around_double_quote,
    ),
    (
        CommandInfo::new("around_paragraph", "Text Object: Around Paragraph").keys_only(),
        text_object::around_paragraph,
    ),
    (
        CommandInfo::new("around_parens", "Text Object: Around Parentheses").keys_only(),
        text_object::around_paren,
    ),
    (
        CommandInfo::new("around_sentence", "Text Object: Around Sentence").keys_only(),
        text_object::around_sentence,
    ),
    (
        CommandInfo::new("around_single_quotes", "Text Object: Around Single Quotes").keys_only(),
        text_object::around_single_quote,
    ),
    (
        CommandInfo::new("around_tag", "Text Object: Around Tag").keys_only(),
        tag_object::around_tag,
    ),
    (
        CommandInfo::new("around_word", "Text Object: Around Word").keys_only(),
        text_object::around_word,
    ),
    (
        CommandInfo::new("back_char", "Navigate: Back One Character").keys_only(),
        motion::backward_char,
    ),
    (
        CommandInfo::new("back_to_indentation", "Navigate: Back to Indentation").keys_only(),
        line_edit::back_to_indentation,
    ),
    (
        CommandInfo::new("back_to_word_start", "Navigate: Back to Word Start").keys_only(),
        line_edit::backward_word,
    ),
    (
        CommandInfo::new("barf_backward", "S-Expression: Barf Backward"),
        sexp::barf_backward,
    ),
    (
        CommandInfo::new("barf_forward", "S-Expression: Barf Forward"),
        sexp::barf_forward,
    ),
    (
        CommandInfo::new("cancel_completion", "Completion: Cancel").keys_only(),
        completion::cancel_completion,
    ),
    (
        CommandInfo::new("cancel_operator", "Mode: Cancel Operator").keys_only(),
        operator::cancel_operator,
    ),
    (
        CommandInfo::new("cancel_prompt", "Prompt: Cancel Prompt").keys_only(),
        prompt::cancel,
    ),
    (
        CommandInfo::new("capitalize_word", "Edit: Capitalize Word"),
        line_edit::capitalize_word,
    ),
    (
        CommandInfo::new("change_occurrences", "Edit: Change All Occurrences"),
        cursors::change_occurrences,
    ),
    (
        CommandInfo::new("change_operator", "Edit: Change Operator").keys_only(),
        operator::change_operator,
    ),
    (
        CommandInfo::new("change_to_line_end", "Edit: Change to Line End").keys_only(),
        operator::change_to_line_end,
    ),
    (
        CommandInfo::new("clear_highlights", "Highlight: Clear Highlights")
            .keywords(&["unhighlight"]),
        phrase::unhighlight_phrases,
    ),
    (
        CommandInfo::new("close_all_folds", "Fold: Close All Folds"),
        fold::close_all_folds,
    ),
    (
        CommandInfo::new("close_fold", "Fold: Close Fold"),
        fold::close_fold,
    ),
    (
        CommandInfo::new("close_view", "File: Close View"),
        request::close,
    ),
    (
        CommandInfo::new("comment_operator", "Edit: Comment Operator").keys_only(),
        operator::comment_operator,
    ),
    (
        CommandInfo::new("complete_command_name", "Completion: Complete Command Name").keys_only(),
        emacs::complete_command_name,
    ),
    (
        CommandInfo::new(
            "complete_from_providers",
            "Completion: Complete from Providers",
        ),
        completion::complete_from_host,
    ),
    (
        CommandInfo::new("complete_line", "Completion: Complete Line"),
        completion::complete_line,
    ),
    (
        CommandInfo::new("complete_or_next", "Completion: Complete or Next").keys_only(),
        completion::complete_or_next,
    ),
    (
        CommandInfo::new("complete_or_prev", "Completion: Complete or Previous").keys_only(),
        completion::complete_or_previous,
    ),
    (
        CommandInfo::new(
            "complete_word_after",
            "Completion: Complete Word from After",
        )
        .keys_only(),
        completion::complete_word_next,
    ),
    (
        CommandInfo::new(
            "complete_word_before",
            "Completion: Complete Word from Before",
        )
        .keys_only(),
        completion::complete_word_previous,
    ),
    (CommandInfo::new("copy", "Edit: Copy"), standard::copy),
    (
        CommandInfo::new("copy_char_above", "Edit: Copy Character Above").keys_only(),
        vim_insert::copy_char_above,
    ),
    (
        CommandInfo::new("copy_char_below", "Edit: Copy Character Below").keys_only(),
        vim_insert::copy_char_below,
    ),
    (
        CommandInfo::new("copy_region", "Edit: Copy Region").keywords(&["save"]),
        region::copy_region,
    ),
    (CommandInfo::new("cut", "Edit: Cut"), standard::cut),
    (
        CommandInfo::new("decrement_number", "Edit: Decrement Number"),
        edit::decrement,
    ),
    (
        CommandInfo::new("deduplicate_lines", "Edit: Deduplicate Lines").keywords(&["unique"]),
        lines::deduplicate_lines,
    ),
    (
        CommandInfo::new("delete_all_folds", "Fold: Delete All Folds"),
        fold::delete_all_folds,
    ),
    (
        CommandInfo::new("delete_char", "Edit: Delete Character").keys_only(),
        operator::delete_char,
    ),
    (
        CommandInfo::new("delete_char_before", "Edit: Delete Character Before").keys_only(),
        operator::delete_char_before,
    ),
    (
        CommandInfo::new("delete_fold", "Fold: Delete Fold"),
        fold::delete_fold,
    ),
    (
        CommandInfo::new("delete_left", "Edit: Delete Left").keys_only(),
        insert::delete_backward,
    ),
    (
        CommandInfo::new("delete_lines", "Edit: Delete Lines"),
        edit::delete_lines,
    ),
    (
        CommandInfo::new("delete_operator", "Edit: Delete Operator").keys_only(),
        operator::delete_operator,
    ),
    (
        CommandInfo::new("delete_right", "Edit: Delete Right").keys_only(),
        insert::delete_forward,
    ),
    (
        CommandInfo::new("delete_to_line_end", "Edit: Delete to Line End").keys_only(),
        operator::delete_to_line_end,
    ),
    (
        CommandInfo::new("document_end", "Navigate: Document End"),
        line_edit::document_end,
    ),
    (
        CommandInfo::new("document_start", "Navigate: Document Start"),
        line_edit::document_start,
    ),
    (
        CommandInfo::new("down_sexp", "S-Expression: Down"),
        sexp::down_list,
    ),
    (
        CommandInfo::new("enter_command_line", "Mode: Enter Command Line"),
        ex::enter_command_line,
    ),
    (
        CommandInfo::new("enter_replace_mode", "Mode: Enter Replace Mode"),
        replace::enter_replace,
    ),
    (
        CommandInfo::new("exit_insert", "Mode: Exit Insert Mode").keys_only(),
        insert::exit_insert,
    ),
    (
        CommandInfo::new("exit_visual", "Mode: Exit Visual Mode").keys_only(),
        visual::exit_visual,
    ),
    (
        CommandInfo::new("expand_selection", "Select: Expand Selection"),
        expand::expand_selection,
    ),
    (
        CommandInfo::new("find_char", "Navigate: Find Character").keys_only(),
        char_find::find_forward,
    ),
    (
        CommandInfo::new("find_char_backward", "Navigate: Find Character Backward").keys_only(),
        char_find::find_backward,
    ),
    (
        CommandInfo::new("first_non_blank", "Navigate: First Non-Blank").keys_only(),
        motion::first_non_blank,
    ),
    (
        CommandInfo::new("first_non_blank_down", "Navigate: First Non-Blank Down").keys_only(),
        motion::first_non_blank_down,
    ),
    (
        CommandInfo::new("fold_selection", "Fold: Fold Selection"),
        fold::fold_selection,
    ),
    (
        CommandInfo::new("format_operator", "Edit: Format Operator").keys_only(),
        operator::format_operator,
    ),
    (
        CommandInfo::new("forward_char", "Navigate: Forward One Character").keys_only(),
        motion::forward_char,
    ),
    (
        CommandInfo::new("forward_to_word_end", "Navigate: Forward to Word End").keys_only(),
        line_edit::forward_word,
    ),
    (
        CommandInfo::new("function_end", "Navigate: Function End").keywords(&["definition"]),
        structure::definition_end,
    ),
    (
        CommandInfo::new("function_start", "Navigate: Function Start").keywords(&["definition"]),
        structure::definition_start,
    ),
    (
        CommandInfo::new("go_to_column", "Navigate: Go to Column").keys_only(),
        motion::column,
    ),
    (
        CommandInfo::new("go_to_first_line", "Navigate: Go to First Line"),
        motion::goto_first_line,
    ),
    (
        CommandInfo::new("go_to_last_line", "Navigate: Go to Last Line"),
        motion::goto_last_line,
    ),
    (
        CommandInfo::new("go_to_mark", "Navigate: Go to Mark"),
        mark::goto_mark,
    ),
    (
        CommandInfo::new("go_to_mark_line", "Navigate: Go to Mark Line"),
        mark::goto_mark_line,
    ),
    (
        CommandInfo::new("half_page_down", "Scroll: Half Page Down"),
        screen::half_page_down,
    ),
    (
        CommandInfo::new("half_page_up", "Scroll: Half Page Up"),
        screen::half_page_up,
    ),
    (
        CommandInfo::new("increment_number", "Edit: Increment Number"),
        edit::increment,
    ),
    (
        CommandInfo::new(
            "incremental_search_backward",
            "Search: Incremental Search Backward",
        )
        .keys_only()
        .keywords(&["isearch"]),
        search::isearch_backward,
    ),
    (
        CommandInfo::new(
            "incremental_search_forward",
            "Search: Incremental Search Forward",
        )
        .keys_only()
        .keywords(&["isearch"]),
        search::isearch_forward,
    ),
    (
        CommandInfo::new("indent_line", "Edit: Indent Line"),
        vim_insert::indent_line,
    ),
    (
        CommandInfo::new("indent_operator", "Edit: Indent Operator").keys_only(),
        operator::indent_operator,
    ),
    (
        CommandInfo::new("indent_or_tab", "Edit: Indent or Insert Tab").keys_only(),
        standard::indent_selection_or_tab,
    ),
    (
        CommandInfo::new("indent_selection", "Edit: Indent Selection").keys_only(),
        visual::indent,
    ),
    (
        CommandInfo::new("insert_after_block", "Mode: Insert After Block")
            .keys_only()
            .keywords(&["append"]),
        block::append_to_block,
    ),
    (
        CommandInfo::new("insert_after_cursor", "Mode: Insert After Cursor").keywords(&["append"]),
        insert::append,
    ),
    (
        CommandInfo::new("insert_at_last_insert", "Mode: Insert at Last Insert"),
        insert::insert_at_last_insert,
    ),
    (
        CommandInfo::new("insert_at_line_end", "Mode: Insert at Line End").keywords(&["append"]),
        insert::append_at_line_end,
    ),
    (
        CommandInfo::new("insert_at_line_start", "Mode: Insert at Line Start"),
        insert::insert_at_line_start,
    ),
    (
        CommandInfo::new("insert_before_block", "Mode: Insert Before Block").keys_only(),
        block::insert_in_block,
    ),
    (
        CommandInfo::new("insert_before_cursor", "Mode: Insert Before Cursor"),
        insert::enter_insert,
    ),
    (
        CommandInfo::new("insert_last_inserted", "Edit: Insert Last Inserted Text").keys_only(),
        vim_insert::insert_last_inserted,
    ),
    (
        CommandInfo::new(
            "insert_last_inserted_and_exit",
            "Edit: Insert Last Inserted Text and Exit",
        )
        .keys_only(),
        vim_insert::insert_last_inserted_and_exit,
    ),
    (
        CommandInfo::new("insert_newline", "Edit: Insert Newline").keys_only(),
        insert::insert_newline,
    ),
    (
        CommandInfo::new("insert_register", "Edit: Insert Register").keys_only(),
        insert::insert_register,
    ),
    (
        CommandInfo::new("insert_tab", "Edit: Insert Tab or Next Snippet Stop").keys_only(),
        snippet::next_stop_or_tab,
    ),
    (
        CommandInfo::new(
            "inside_angle_brackets",
            "Text Object: Inside Angle Brackets",
        )
        .keys_only(),
        text_object::inner_angle,
    ),
    (
        CommandInfo::new("inside_backticks", "Text Object: Inside Backticks").keys_only(),
        text_object::inner_backtick,
    ),
    (
        CommandInfo::new("inside_big_word", "Text Object: Inside Big Word").keys_only(),
        text_object::inner_big_word,
    ),
    (
        CommandInfo::new("inside_braces", "Text Object: Inside Braces").keys_only(),
        text_object::inner_brace,
    ),
    (
        CommandInfo::new("inside_brackets", "Text Object: Inside Brackets").keys_only(),
        text_object::inner_bracket,
    ),
    (
        CommandInfo::new("inside_double_quotes", "Text Object: Inside Double Quotes").keys_only(),
        text_object::inner_double_quote,
    ),
    (
        CommandInfo::new("inside_paragraph", "Text Object: Inside Paragraph").keys_only(),
        text_object::inner_paragraph,
    ),
    (
        CommandInfo::new("inside_parens", "Text Object: Inside Parentheses").keys_only(),
        text_object::inner_paren,
    ),
    (
        CommandInfo::new("inside_sentence", "Text Object: Inside Sentence").keys_only(),
        text_object::inner_sentence,
    ),
    (
        CommandInfo::new("inside_single_quotes", "Text Object: Inside Single Quotes").keys_only(),
        text_object::inner_single_quote,
    ),
    (
        CommandInfo::new("inside_tag", "Text Object: Inside Tag").keys_only(),
        tag_object::inner_tag,
    ),
    (
        CommandInfo::new("inside_word", "Text Object: Inside Word").keys_only(),
        text_object::inner_word,
    ),
    (
        CommandInfo::new("join_lines", "Edit: Join Lines"),
        edit::join_lines,
    ),
    (
        CommandInfo::new(
            "join_lines_keeping_spaces",
            "Edit: Join Lines Keeping Spaces",
        ),
        edit::join_lines_raw,
    ),
    (
        CommandInfo::new("jump_back", "Navigate: Jump Back"),
        mark::jump_back,
    ),
    (
        CommandInfo::new("jump_forward", "Navigate: Jump Forward"),
        mark::jump_forward,
    ),
    (
        CommandInfo::new("keep_main_cursor", "Cursors: Keep Main Cursor"),
        cursors::keep_main,
    ),
    (
        CommandInfo::new("kill_back_to_blank", "Edit: Kill Back to Blank")
            .keys_only()
            .keywords(&["rubout"]),
        line_edit::unix_word_rubout,
    ),
    (
        CommandInfo::new("kill_line", "Edit: Kill Line"),
        line_edit::kill_line,
    ),
    (
        CommandInfo::new("kill_prev_word", "Edit: Kill Previous Word").keys_only(),
        line_edit::backward_kill_word,
    ),
    (
        CommandInfo::new("kill_region", "Edit: Kill Region").keywords(&["cut"]),
        region::kill_region,
    ),
    (
        CommandInfo::new("kill_to_line_start", "Edit: Kill to Line Start"),
        line_edit::kill_to_line_start,
    ),
    (
        CommandInfo::new("kill_word", "Edit: Kill Word"),
        line_edit::kill_word,
    ),
    (
        CommandInfo::new("last_non_blank", "Navigate: Last Non-Blank").keys_only(),
        motion::last_non_blank,
    ),
    (
        CommandInfo::new(
            "left_or_selection_start",
            "Navigate: Left or Selection Start",
        )
        .keys_only(),
        standard::left_or_selection_start,
    ),
    (
        CommandInfo::new("line_end", "Navigate: Line End").keys_only(),
        motion::line_end_motion,
    ),
    (
        CommandInfo::new("line_start", "Navigate: Line Start").keys_only(),
        motion::line_start_motion,
    ),
    (
        CommandInfo::new("lowercase_operator", "Edit: Lowercase Operator").keys_only(),
        operator::lowercase_operator,
    ),
    (
        CommandInfo::new("lowercase_word", "Edit: Lowercase Word").keywords(&["downcase"]),
        line_edit::downcase_word,
    ),
    (
        CommandInfo::new("matching_bracket", "Navigate: Matching Bracket").keywords(&["match"]),
        text_motion::match_bracket,
    ),
    (
        CommandInfo::new("move_down", "Navigate: Move Down").keys_only(),
        motion::move_down,
    ),
    (
        CommandInfo::new("move_left", "Navigate: Move Left").keys_only(),
        motion::move_left,
    ),
    (
        CommandInfo::new("move_lines_down", "Edit: Move Lines Down"),
        standard::move_lines_down,
    ),
    (
        CommandInfo::new("move_lines_up", "Edit: Move Lines Up"),
        standard::move_lines_up,
    ),
    (
        CommandInfo::new("move_right", "Navigate: Move Right").keys_only(),
        motion::move_right,
    ),
    (
        CommandInfo::new("move_up", "Navigate: Move Up").keys_only(),
        motion::move_up,
    ),
    (
        CommandInfo::new("newer_change", "Navigate: Newer Change"),
        mark::change_newer,
    ),
    (
        CommandInfo::new("next_big_word_end", "Navigate: Next Big Word End").keys_only(),
        motion::big_word_end,
    ),
    (
        CommandInfo::new("next_big_word_start", "Navigate: Next Big Word Start").keys_only(),
        motion::big_word_forward,
    ),
    (
        CommandInfo::new("next_block", "Navigate: Next Block"),
        structure::next_block,
    ),
    (
        CommandInfo::new(
            "next_completion_or_down",
            "Completion: Next Completion or Down",
        )
        .keys_only(),
        completion::next_completion_or_down,
    ),
    (
        CommandInfo::new("next_fold", "Fold: Next Fold"),
        fold::next_fold,
    ),
    (
        CommandInfo::new("next_history_entry", "Prompt: Next History Entry").keys_only(),
        prompt::history_next,
    ),
    (
        CommandInfo::new("next_line_start", "Navigate: Next Line Start").keys_only(),
        motion::next_line_start,
    ),
    (
        CommandInfo::new("next_match", "Search: Next Match"),
        search::search_next,
    ),
    (
        CommandInfo::new("next_occurrence", "Search: Next Occurrence"),
        search::search_word_forward,
    ),
    (
        CommandInfo::new("next_paragraph", "Navigate: Next Paragraph"),
        text_motion::paragraph_forward,
    ),
    (
        CommandInfo::new("next_sentence", "Navigate: Next Sentence"),
        text_motion::sentence_forward,
    ),
    (
        CommandInfo::new("next_sexp", "S-Expression: Next"),
        sexp::forward_sexp,
    ),
    (
        CommandInfo::new("next_word_end", "Navigate: Next Word End").keys_only(),
        motion::word_end,
    ),
    (
        CommandInfo::new("next_word_start", "Navigate: Next Word Start").keys_only(),
        motion::word_forward,
    ),
    (
        CommandInfo::new("older_change", "Navigate: Older Change"),
        mark::change_older,
    ),
    (
        CommandInfo::new("one_normal_command", "Mode: One Normal Command").keys_only(),
        vim_insert::normal_one_command,
    ),
    (
        CommandInfo::new("one_space_or_none", "Edit: One Space or None")
            .keywords(&["cycle", "spacing"]),
        line_edit::cycle_spacing,
    ),
    (
        CommandInfo::new("open_all_folds", "Fold: Open All Folds"),
        fold::open_all_folds,
    ),
    (
        CommandInfo::new("open_fold", "Fold: Open Fold"),
        fold::open_fold,
    ),
    (
        CommandInfo::new("open_line_above", "Mode: Open Line Above"),
        insert::open_above,
    ),
    (
        CommandInfo::new("open_line_below", "Mode: Open Line Below"),
        insert::open_below,
    ),
    (
        CommandInfo::new("outdent_line", "Edit: Outdent Line"),
        vim_insert::outdent_line,
    ),
    (
        CommandInfo::new("outdent_operator", "Edit: Outdent Operator").keys_only(),
        operator::outdent_operator,
    ),
    (
        CommandInfo::new(
            "outdent_or_prev_stop",
            "Edit: Outdent or Previous Snippet Stop",
        )
        .keys_only(),
        standard::outdent_selection_or_previous_stop,
    ),
    (
        CommandInfo::new("outdent_selection", "Edit: Outdent Selection").keys_only(),
        visual::outdent,
    ),
    (
        CommandInfo::new("page_down", "Scroll: Page Down"),
        screen::page_down,
    ),
    (
        CommandInfo::new("page_up", "Scroll: Page Up"),
        screen::page_up,
    ),
    (CommandInfo::new("paste", "Edit: Paste"), standard::paste),
    (
        CommandInfo::new("prev_big_word_end", "Navigate: Previous Big Word End").keys_only(),
        motion::big_word_end_backward,
    ),
    (
        CommandInfo::new("prev_big_word_start", "Navigate: Previous Big Word Start").keys_only(),
        motion::big_word_backward,
    ),
    (
        CommandInfo::new("prev_block", "Navigate: Previous Block"),
        structure::previous_block,
    ),
    (
        CommandInfo::new(
            "prev_completion_or_up",
            "Completion: Previous Completion or Up",
        )
        .keys_only(),
        completion::previous_completion_or_up,
    ),
    (
        CommandInfo::new("prev_fold", "Fold: Previous Fold"),
        fold::previous_fold,
    ),
    (
        CommandInfo::new("prev_history_entry", "Prompt: Previous History Entry").keys_only(),
        prompt::history_previous,
    ),
    (
        CommandInfo::new("prev_line_start", "Navigate: Previous Line Start").keys_only(),
        motion::previous_line_start,
    ),
    (
        CommandInfo::new("prev_match", "Search: Previous Match"),
        search::search_previous,
    ),
    (
        CommandInfo::new("prev_occurrence", "Search: Previous Occurrence"),
        search::search_word_backward,
    ),
    (
        CommandInfo::new("prev_paragraph", "Navigate: Previous Paragraph"),
        text_motion::paragraph_backward,
    ),
    (
        CommandInfo::new("prev_sentence", "Navigate: Previous Sentence"),
        text_motion::sentence_backward,
    ),
    (
        CommandInfo::new("prev_sexp", "S-Expression: Previous"),
        sexp::backward_sexp,
    ),
    (
        CommandInfo::new("prev_snippet_stop", "Edit: Previous Snippet Stop").keys_only(),
        snippet::previous_stop,
    ),
    (
        CommandInfo::new("prev_word_end", "Navigate: Previous Word End").keys_only(),
        motion::word_end_backward,
    ),
    (
        CommandInfo::new("prev_word_start", "Navigate: Previous Word Start").keys_only(),
        motion::word_backward,
    ),
    (
        CommandInfo::new("prompt_delete_left", "Prompt: Delete Left or Cancel").keys_only(),
        prompt::delete_backward,
    ),
    (
        CommandInfo::new("prompt_insert_register", "Prompt: Insert Register").keys_only(),
        prompt::insert_register,
    ),
    (
        CommandInfo::new("prompt_yank_last_kill", "Prompt: Yank Last Kill").keys_only(),
        prompt::yank,
    ),
    (
        CommandInfo::new("prompt_yank_older_kill", "Prompt: Yank Older Kill")
            .keys_only()
            .keywords(&["pop"]),
        prompt::yank_pop,
    ),
    (
        CommandInfo::new("put_after", "Edit: Put After"),
        operator::put_after,
    ),
    (
        CommandInfo::new("put_before", "Edit: Put Before"),
        operator::put_before,
    ),
    (
        CommandInfo::new("query_replace", "Search: Query Replace"),
        substitute::query_replace_text,
    ),
    (
        CommandInfo::new("quit", "File: Quit Without Saving"),
        request::quit,
    ),
    (
        CommandInfo::new("quoted_insert", "Edit: Quoted Insert").keys_only(),
        insert::quoted_insert,
    ),
    (
        CommandInfo::new("raise_sexp", "S-Expression: Raise"),
        sexp::raise,
    ),
    (
        CommandInfo::new("recenter_line", "Scroll: Recenter Line"),
        screen::recenter_top_bottom,
    ),
    (
        CommandInfo::new("record_macro", "Macro: Record Macro"),
        repeat::record_macro,
    ),
    (CommandInfo::new("redo", "Edit: Redo"), undo::redo),
    (
        CommandInfo::new("remove_last_cursor", "Cursors: Remove Last Cursor"),
        cursors::remove_last,
    ),
    (
        CommandInfo::new("repeat_change", "Edit: Repeat Change"),
        repeat::repeat_change,
    ),
    (
        CommandInfo::new("repeat_find", "Navigate: Repeat Find").keys_only(),
        char_find::repeat_find_same,
    ),
    (
        CommandInfo::new("repeat_find_reversed", "Navigate: Repeat Find Reversed").keys_only(),
        char_find::repeat_find_reversed,
    ),
    (
        CommandInfo::new("repeat_substitute", "Search: Repeat Substitute"),
        substitute::repeat_substitute,
    ),
    (
        CommandInfo::new("replace_char", "Edit: Replace Character").keys_only(),
        edit::replace_char,
    ),
    (
        CommandInfo::new("replace_from_line", "Search: Replace from Line")
            .keywords(&["substitute"]),
        substitute::query_replace,
    ),
    (
        CommandInfo::new(
            "replace_selected_chars",
            "Edit: Replace Selected Characters",
        )
        .keys_only(),
        visual::replace_selected_chars,
    ),
    (
        CommandInfo::new("replay_macro", "Macro: Replay Macro"),
        repeat::replay_macro,
    ),
    (
        CommandInfo::new("reselect_last_selection", "Select: Reselect Last Selection")
            .keywords(&["visual"]),
        visual::reselect_visual,
    ),
    (
        CommandInfo::new("restore_replaced_char", "Edit: Restore Replaced Character").keys_only(),
        replace::backspace,
    ),
    (
        CommandInfo::new("reverse_lines", "Edit: Reverse Lines"),
        lines::reverse_lines,
    ),
    (
        CommandInfo::new("right_or_selection_end", "Navigate: Right or Selection End").keys_only(),
        standard::right_or_selection_end,
    ),
    (
        CommandInfo::new("run_command", "Mode: Run Command").keywords(&["execute", "extended"]),
        emacs::execute_extended_command,
    ),
    (CommandInfo::new("save", "File: Save"), request::save),
    (
        CommandInfo::new("save_and_quit", "File: Save and Quit"),
        request::save_and_quit,
    ),
    (
        CommandInfo::new("screen_bottom", "Navigate: Screen Bottom"),
        screen::screen_bottom,
    ),
    (
        CommandInfo::new("screen_middle", "Navigate: Screen Middle"),
        screen::screen_middle,
    ),
    (
        CommandInfo::new("screen_row_down", "Navigate: Screen Row Down").keys_only(),
        screen::screen_row_down,
    ),
    (
        CommandInfo::new("screen_row_end", "Navigate: Screen Row End").keys_only(),
        screen::row_end,
    ),
    (
        CommandInfo::new(
            "screen_row_first_non_blank",
            "Navigate: Screen Row First Non-Blank",
        )
        .keys_only(),
        screen::row_first_non_blank,
    ),
    (
        CommandInfo::new("screen_row_middle", "Navigate: Screen Row Middle").keys_only(),
        screen::row_middle,
    ),
    (
        CommandInfo::new("screen_row_start", "Navigate: Screen Row Start").keys_only(),
        screen::row_start,
    ),
    (
        CommandInfo::new("screen_row_up", "Navigate: Screen Row Up").keys_only(),
        screen::screen_row_up,
    ),
    (
        CommandInfo::new("screen_top", "Navigate: Screen Top"),
        screen::screen_top,
    ),
    (
        CommandInfo::new("scroll_down", "Scroll: Scroll Down"),
        screen::scroll_down,
    ),
    (
        CommandInfo::new("scroll_line_to_bottom", "Scroll: Scroll Line to Bottom"),
        screen::scroll_cursor_bottom,
    ),
    (
        CommandInfo::new(
            "scroll_line_to_bottom_first_non_blank",
            "Scroll: Scroll Line to Bottom, First Non-Blank",
        )
        .keys_only(),
        screen::scroll_cursor_bottom_line_start,
    ),
    (
        CommandInfo::new("scroll_line_to_middle", "Scroll: Scroll Line to Middle")
            .keywords(&["center"]),
        screen::scroll_cursor_center,
    ),
    (
        CommandInfo::new(
            "scroll_line_to_middle_first_non_blank",
            "Scroll: Scroll Line to Middle, First Non-Blank",
        )
        .keys_only()
        .keywords(&["center"]),
        screen::scroll_cursor_center_line_start,
    ),
    (
        CommandInfo::new("scroll_line_to_top", "Scroll: Scroll Line to Top"),
        screen::scroll_cursor_top,
    ),
    (
        CommandInfo::new(
            "scroll_line_to_top_first_non_blank",
            "Scroll: Scroll Line to Top, First Non-Blank",
        )
        .keys_only(),
        screen::scroll_cursor_top_line_start,
    ),
    (
        CommandInfo::new("scroll_up", "Scroll: Scroll Up"),
        screen::scroll_up,
    ),
    (
        CommandInfo::new("search_backward", "Search: Search Backward"),
        search::search_backward,
    ),
    (
        CommandInfo::new("search_forward", "Search: Search Forward"),
        search::search_forward,
    ),
    (
        CommandInfo::new("select_all", "Select: Select All"),
        standard::select_all,
    ),
    (
        CommandInfo::new("select_block", "Mode: Select Block").keywords(&["visual"]),
        visual::visual_blockwise,
    ),
    (
        CommandInfo::new("select_chars", "Mode: Select Characters").keywords(&["visual"]),
        visual::visual_charwise,
    ),
    (
        CommandInfo::new("select_down", "Select: Select Down").keys_only(),
        standard::select_down,
    ),
    (
        CommandInfo::new("select_left", "Select: Select Left").keys_only(),
        standard::select_left,
    ),
    (
        CommandInfo::new("select_lines", "Mode: Select Lines").keywords(&["visual"]),
        visual::visual_linewise,
    ),
    (
        CommandInfo::new("select_next_match", "Select: Select Next Match"),
        search::select_next_match,
    ),
    (
        CommandInfo::new("select_paragraph", "Select: Select Paragraph"),
        lines::select_paragraph,
    ),
    (
        CommandInfo::new("select_prev_match", "Select: Select Previous Match"),
        search::select_previous_match,
    ),
    (
        CommandInfo::new("select_right", "Select: Select Right").keys_only(),
        standard::select_right,
    ),
    (
        CommandInfo::new("select_to_document_end", "Select: Select to Document End").keys_only(),
        standard::select_document_end,
    ),
    (
        CommandInfo::new(
            "select_to_document_start",
            "Select: Select to Document Start",
        )
        .keys_only(),
        standard::select_document_start,
    ),
    (
        CommandInfo::new("select_to_line_end", "Select: Select to Line End").keys_only(),
        standard::select_line_end,
    ),
    (
        CommandInfo::new("select_to_line_start", "Select: Select to Line Start").keys_only(),
        standard::select_line_start,
    ),
    (
        CommandInfo::new("select_to_word_end", "Select: Select to Word End").keys_only(),
        standard::select_word_forward,
    ),
    (
        CommandInfo::new("select_to_word_start", "Select: Select to Word Start").keys_only(),
        standard::select_word_backward,
    ),
    (
        CommandInfo::new("select_up", "Select: Select Up").keys_only(),
        standard::select_up,
    ),
    (
        CommandInfo::new("set_mark", "Navigate: Set Mark"),
        mark::set_mark,
    ),
    (
        CommandInfo::new("shrink_selection", "Select: Shrink Selection"),
        expand::shrink_selection,
    ),
    (
        CommandInfo::new("skip_to_next_match", "Cursors: Skip to Next Match"),
        cursors::skip_next_match,
    ),
    (
        CommandInfo::new("slurp_backward", "S-Expression: Slurp Backward"),
        sexp::slurp_backward,
    ),
    (
        CommandInfo::new("slurp_forward", "S-Expression: Slurp Forward"),
        sexp::slurp_forward,
    ),
    (
        CommandInfo::new("sort_lines_asc", "Edit: Sort Lines Ascending"),
        lines::sort_lines_ascending,
    ),
    (
        CommandInfo::new("sort_lines_desc", "Edit: Sort Lines Descending"),
        lines::sort_lines_descending,
    ),
    (
        CommandInfo::new("splice_sexp", "S-Expression: Splice"),
        sexp::splice,
    ),
    (
        CommandInfo::new("split_line", "Edit: Split Line").keywords(&["open"]),
        insert::open_line,
    ),
    (
        CommandInfo::new("start_region", "Select: Start Region").keywords(&["set", "mark"]),
        region::set_region_mark,
    ),
    (
        CommandInfo::new("step_back_in_time", "Edit: Step Back in Time")
            .keywords(&["earlier", "undo"]),
        undo::earlier,
    ),
    (
        CommandInfo::new("step_forward_in_time", "Edit: Step Forward in Time")
            .keywords(&["later", "redo"]),
        undo::later,
    ),
    (
        CommandInfo::new(
            "submit_or_next_line_start",
            "Prompt: Submit or Next Line Start",
        )
        .keys_only(),
        motion::submit_or_next_line_start,
    ),
    (
        CommandInfo::new("submit_prompt", "Prompt: Submit Prompt").keys_only(),
        prompt::submit,
    ),
    (
        CommandInfo::new("substitute_char", "Edit: Substitute Character").keys_only(),
        operator::substitute_chars,
    ),
    (
        CommandInfo::new("substitute_lines", "Edit: Substitute Lines").keys_only(),
        operator::substitute_lines,
    ),
    (
        CommandInfo::new("surround", "Edit: Surround").keys_only(),
        surround::surround,
    ),
    (
        CommandInfo::new("swap_chars", "Edit: Swap Characters").keywords(&["transpose"]),
        line_edit::transpose_chars,
    ),
    (
        CommandInfo::new("swap_cursor_and_mark", "Select: Swap Cursor and Mark")
            .keywords(&["exchange", "point"]),
        region::exchange_point_and_mark,
    ),
    (
        CommandInfo::new("swap_lines", "Edit: Swap Lines").keywords(&["transpose"]),
        line_edit::transpose_lines,
    ),
    (
        CommandInfo::new("swap_selection_corner", "Select: Swap Selection Corner").keys_only(),
        visual::swap_visual_corner,
    ),
    (
        CommandInfo::new("swap_selection_ends", "Select: Swap Selection Ends"),
        visual::swap_anchor,
    ),
    (
        CommandInfo::new("swap_words", "Edit: Swap Words").keywords(&["transpose"]),
        line_edit::transpose_words,
    ),
    (
        CommandInfo::new("till_char", "Navigate: Till Character").keys_only(),
        char_find::till_forward,
    ),
    (
        CommandInfo::new("till_char_backward", "Navigate: Till Character Backward").keys_only(),
        char_find::till_backward,
    ),
    (
        CommandInfo::new("toggle_case_operator", "Edit: Toggle Case Operator").keys_only(),
        operator::toggle_case_operator,
    ),
    (
        CommandInfo::new("toggle_char_case", "Edit: Toggle Character Case").keys_only(),
        operator::toggle_case_chars,
    ),
    (
        CommandInfo::new("toggle_comment", "Edit: Toggle Comment"),
        standard::toggle_comment_lines,
    ),
    (
        CommandInfo::new("toggle_fold", "Fold: Toggle Fold"),
        fold::toggle_fold,
    ),
    (
        CommandInfo::new("toggle_highlight", "Highlight: Toggle Highlight").keywords(&["phrase"]),
        phrase::highlight_phrase,
    ),
    (
        CommandInfo::new("toggle_wrap", "Editor: Toggle Wrap"),
        screen::toggle_wrap,
    ),
    (CommandInfo::new("undo", "Edit: Undo"), undo::undo),
    (
        CommandInfo::new("universal_argument", "Edit: Universal Argument").keys_only(),
        emacs::universal_argument,
    ),
    (
        CommandInfo::new("up_sexp_backward", "S-Expression: Up Backward"),
        sexp::backward_up_list,
    ),
    (
        CommandInfo::new("up_sexp_forward", "S-Expression: Up Forward"),
        sexp::forward_up_list,
    ),
    (
        CommandInfo::new("uppercase_operator", "Edit: Uppercase Operator").keys_only(),
        operator::uppercase_operator,
    ),
    (
        CommandInfo::new("uppercase_word", "Edit: Uppercase Word").keywords(&["upcase"]),
        line_edit::upcase_word,
    ),
    (
        CommandInfo::new("wrap_or_join_paragraph", "Edit: Wrap or Join Paragraph")
            .keywords(&["fill", "unfill"]),
        lines::wrap_or_join_paragraph,
    ),
    (
        CommandInfo::new("yank_last_kill", "Edit: Yank Last Kill").keywords(&["paste"]),
        kill::yank,
    ),
    (
        CommandInfo::new("yank_line", "Edit: Yank Line"),
        operator::yank_line,
    ),
    (
        CommandInfo::new("yank_to_line_end", "Edit: Yank to Line End").keys_only(),
        operator::yank_to_line_end,
    ),
    (
        CommandInfo::new("yank_older_kill", "Edit: Yank Older Kill").keywords(&["pop"]),
        kill::yank_pop,
    ),
    (
        CommandInfo::new("yank_operator", "Edit: Yank Operator").keys_only(),
        operator::yank_operator,
    ),
];

/// The bindings of Insert mode in every editing style, which each style
/// adds its own keys to.
pub(super) const INSERT_BINDINGS: &[Binding] = &[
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

/// The Emacs keys of Insert mode in the Cherry and Emacs styles.
pub(super) const EMACS_INSERT_BINDINGS: &[Binding] = &[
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

/// The keys of Insert mode in the Cherry style alone, over the Emacs keys.
pub(super) const CHERRY_INSERT_BINDINGS: &[Binding] = &[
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

/// The keys of Insert mode in the Emacs style alone, over the Emacs keys:
/// the region, the `C-x` file keys, search, and selecting with Shift.
pub(super) const EMACS_STYLE_BINDINGS: &[Binding] = &[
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

/// The keys of Insert mode in the standard style: selecting with Shift,
/// and the clipboard, undo, and file keys of desktop text editors.
pub(super) const STANDARD_INSERT_BINDINGS: &[Binding] = &[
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

/// The keys of Insert mode in the Vim style: Vim's own, with no Emacs
/// keys.
pub(super) const VIM_INSERT_BINDINGS: &[Binding] = &[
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
        id: "prev_word_start",
        keys: &["S-<left>", "C-<left>"],
    },
    Binding {
        id: "next_word_start",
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
pub(super) const MOTION_BINDINGS: &[Binding] = &[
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
        keys: &["b", "C-<left>"],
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
        keys: &["w", "C-<right>"],
    },
];

/// The motions of every style but Vim's: the Emacs moves over balanced
/// expressions.
pub(super) const CHERRY_MOTION_BINDINGS: &[Binding] = &[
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

/// The bindings of Replace mode, over those of Insert mode.
pub(super) const REPLACE_BINDINGS: &[Binding] = &[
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
pub(super) const BLOCK_BINDINGS: &[Binding] = &[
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
pub(super) const SCROLL_BINDINGS: &[Binding] = &[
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

/// The bindings of a prompt in every style, in command-line mode: editing
/// the prompt's line, history, submit, and cancel.
pub(super) const PROMPT_BINDINGS: &[Binding] = &[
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

/// The Emacs keys of a prompt, in every style but Vim's.
pub(super) const EMACS_PROMPT_BINDINGS: &[Binding] = &[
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

/// The keys of a prompt in the Cherry and standard styles alone, over the
/// Emacs keys.
pub(super) const CHERRY_PROMPT_BINDINGS: &[Binding] = &[Binding {
    id: "prompt_insert_register",
    keys: &["C-r"],
}];

/// The keys of a prompt in the Emacs style alone, over the Emacs keys:
/// isearch's `C-s` and `C-r`, and Tab completing a command name at `M-x`.
pub(super) const EMACS_STYLE_PROMPT_BINDINGS: &[Binding] = &[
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

/// The keys of a prompt in the Vim style alone: Vim's command line keys.
pub(super) const VIM_PROMPT_BINDINGS: &[Binding] = &[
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
        id: "prompt_insert_register",
        keys: &["C-r"],
    },
];

/// The text objects, shared by operator-pending and the visual modes.
pub(super) const TEXT_OBJECT_BINDINGS: &[Binding] = &[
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
pub(super) const VISUAL_BINDINGS: &[Binding] = &[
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

/// The keys of the visual modes in every style but Vim's: Cherry's own,
/// on keys Vim leaves unbound.
pub(super) const CHERRY_VISUAL_BINDINGS: &[Binding] = &[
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

/// The bindings of operator-pending mode, besides the motions.
pub(super) const OPERATOR_PENDING_BINDINGS: &[Binding] = &[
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
pub(super) const NORMAL_BINDINGS: &[Binding] = &[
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

/// The keys of Normal mode in every style but Vim's: Cherry's own, on
/// keys Vim leaves unbound.
pub(super) const CHERRY_NORMAL_BINDINGS: &[Binding] = &[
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

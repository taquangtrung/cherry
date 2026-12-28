//! Pasted text: what a host hands over whole, as a terminal's bracketed
//! paste or a toolkit's paste event does, rather than key by key.
//!
//! - An open prompt takes it at its cursor, line breaks made blanks.
//! - In Insert and Replace mode it goes in at every cursor, in place of
//!   what is selected in a modeless style (Emacs's region stays, as when
//!   typing), with no indenting or pairing of its own.
//! - In a visual mode it takes the place of each selection, back in Normal
//!   mode; whole lines keep their last line break unless the text ends
//!   with one.
//! - In Normal mode it goes in before the character at each cursor, which
//!   stays on that character. A waiting operator is cancelled first.
//!
//! Each paste is one edit. Keys half typed before it are dropped, and since
//! it is no key, neither `.` nor a macro makes it again.

use std::ops::Range;

use super::document::normalize_line_breaks;
use super::editor::{Editor, Handled, ViewId};
use super::fold;
use super::motion::last_cursor_offset;
use super::prompt;
use super::region::drop_region_for_typing;
use super::search;
use super::snippet::take_placeholder;
use super::substitute::stop_query;
use super::transaction::Edit;
use super::view::{Mode, is_visual};
use super::visual::selected_ranges;

// ========================================================================
// Constants
// ========================================================================

/// The line break between lines.
const LINE_BREAK: char = '\n';

/// What a line break becomes in a single-line document.
const LINE_BREAK_STAND_IN: &str = " ";

// ========================================================================
// Functions
// ========================================================================

/// Pastes `text` into `view`, as the module documentation describes.
pub(crate) fn paste_text(editor: &mut Editor, view: ViewId, text: &str) -> Handled {
    let mut text = normalize_line_breaks(text);
    let is_prompt = editor.view_ref(view).prompt().is_some();
    if is_prompt || editor.shows_single_line(view) {
        // The break ending a copied line is not part of what goes on one.
        text = text
            .trim_end_matches(LINE_BREAK)
            .replace(LINE_BREAK, LINE_BREAK_STAND_IN);
    }
    if text.is_empty() {
        return Handled::Ignored;
    }
    drop_half_typed(editor, view);
    if is_prompt {
        prompt::type_text(editor, view, &text);
        search::follow_prompt(editor, view);
        return Handled::Consumed;
    }
    if editor.refuse_if_read_only(view) {
        return Handled::Consumed;
    }
    paste_in_document(editor, view, &text);
    fold::reveal_cursor(editor, view);
    Handled::Consumed
}

/// Drops what the keys typed in `view` left waiting: a sequence, a count,
/// a register, a character, a confirmation, or a completion menu.
fn drop_half_typed(editor: &mut Editor, view: ViewId) {
    stop_query(editor, view);
    let state = editor.view_mut(view);
    state.set_preedit("");
    state.resolver_mut().reset();
    state.set_awaiting_register(false);
    state.set_universal_argument(None);
    state.take_pending_char();
    state.take_completion();
    *state.count_mut() = None;
    *state.register_mut() = None;
}

/// Puts `text` at every cursor of `view`, or in place of what each has
/// selected, as one edit, each cursor after its own copy.
fn paste_in_document(editor: &mut Editor, view: ViewId, text: &str) {
    if matches!(editor.view_ref(view).mode(), Mode::Insert | Mode::Replace) {
        drop_region_for_typing(editor, view);
        take_placeholder(editor, view);
    }
    let main = editor.view_ref(view).cursor();
    let targets = paste_targets(editor, view, text);
    let mode = editor.view_ref(view).mode();
    if is_visual(mode) || mode == Mode::OperatorPending {
        editor.set_mode(view, Mode::Normal);
        // The keys that made the selection are no change to repeat.
        editor.view_mut(view).take_change();
    }
    let len = text.chars().count();
    let (mut added, mut removed) = (0, 0);
    let mut landed = Vec::with_capacity(targets.len());
    for target in &targets {
        added += len;
        removed += target.len();
        landed.push(target.end + added - removed);
    }
    // Where two touch, the cursor is in the one that holds its character,
    // not the one that ends there.
    let main_index = targets
        .iter()
        .position(|target| target.contains(&main))
        .or_else(|| targets.iter().position(|target| target.end == main))
        .unwrap_or(0);
    let edits = targets
        .into_iter()
        .map(|target| Edit::new(target, text))
        .collect();
    editor.apply_edits(view, edits);
    let cursors: Vec<usize> = landed
        .into_iter()
        .map(|offset| offset.min(last_cursor_offset(editor, view, offset)))
        .collect();
    let Some(&cursor) = cursors.get(main_index) else {
        return;
    };
    editor.set_cursor(view, cursor);
    editor
        .view_mut(view)
        .extra_cursors_mut()
        .set(cursors, cursor);
}

/// The ranges `text` takes the place of in `view`, in order and apart: the
/// visual selections, or the selection and the extra cursors.
fn paste_targets(editor: &Editor, view: ViewId, text: &str) -> Vec<Range<usize>> {
    let state = editor.view_ref(view);
    let document = editor.document_of(view);
    let mut targets: Vec<Range<usize>> = if is_visual(state.mode()) {
        let lines = 0..document.len_lines();
        let keeps_break = state.mode() == Mode::VisualLine && !text.ends_with(LINE_BREAK);
        selected_ranges(document, &editor.layout_options(view), state, lines)
            .into_iter()
            .map(|range| match range.end.checked_sub(1) {
                Some(last)
                    if keeps_break
                        && last >= range.start
                        && document.char_at(last) == Some(LINE_BREAK) =>
                {
                    range.start..last
                }
                Some(_) | None => range,
            })
            .collect()
    } else {
        let selected = state.selection().ranges().iter();
        selected
            .map(|range| range.start()..range.end())
            .chain(state.cursors().iter().map(|offset| *offset..*offset))
            .collect()
    };
    targets.sort_by_key(|range| (range.start, range.end));
    let mut apart: Vec<Range<usize>> = Vec::with_capacity(targets.len());
    for target in targets {
        match apart.last_mut() {
            Some(last) if target.start < last.end || target == *last => {
                last.end = last.end.max(target.end);
            }
            Some(_) | None => apart.push(target),
        }
    }
    apart
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::{EditingStyle, EditorOptions};
    use crate::testing::Harness;

    /// Feeds `keys` to a harness editing `marked` in `style`, then pastes.
    fn pasted(style: EditingStyle, marked: &str, keys: &str, text: &str) -> Harness {
        let options = EditorOptions {
            editing_style: style,
            ..EditorOptions::default()
        };
        let mut harness = Harness::with_options(marked, options);
        harness.keys(keys);
        harness.editor.paste_text(harness.view, text);
        harness
    }

    #[test]
    fn test_an_open_prompt_takes_the_paste_and_the_document_does_not() {
        let mut harness = pasted(EditingStyle::Vim, "|one two", "/", "two\n");
        let view = harness.editor.view(harness.view).expect("open");
        assert_eq!(view.prompt().expect("open").text(), "two");
        harness.keys("<cr>");
        assert_eq!(harness.marked(), "one |two", "searched, and unchanged");
    }

    #[test]
    fn test_a_visual_selection_is_replaced_back_in_normal_mode() {
        let harness = pasted(EditingStyle::Vim, "|one two", "v e", "1");
        assert_eq!(harness.marked(), "1| two");
        assert_eq!(harness.mode(), Mode::Normal);
        let lines = pasted(EditingStyle::Vim, "|one\ntwo\nsix", "V j", "1");
        assert_eq!(lines.marked(), "|1\nsix", "the last line break stays");
        let lines = pasted(EditingStyle::Vim, "|one\ntwo", "V", "1\n2\n");
        assert_eq!(lines.marked(), "1\n2\n|two");
    }

    #[test]
    fn test_the_selection_of_a_modeless_style_is_replaced_but_not_the_emacs_region() {
        let standard = pasted(EditingStyle::Standard, "|one two", "C-S-<right>", "1");
        assert_eq!(standard.marked(), "1| two");
        let emacs = pasted(EditingStyle::Emacs, "|one two", "C-SPC M-f", "1");
        assert_eq!(emacs.marked(), "one1| two");
    }

    #[test]
    fn test_every_cursor_takes_the_paste_as_one_undo_step() {
        let mut harness = Harness::new("|a\nb\nc");
        harness.editor.set_cursors(harness.view, vec![2, 4]);
        harness.keys("i");
        harness.editor.paste_text(harness.view, "x\r\ny");
        assert_eq!(harness.marked(), "x\ny|a\nx\nyb\nx\nyc");
        harness.keys("!");
        assert_eq!(harness.marked(), "x\ny!|a\nx\ny!b\nx\ny!c");
        harness.keys("<esc> u");
        assert_eq!(harness.marked().replace('|', ""), "a\nb\nc");
    }

    #[test]
    fn test_half_typed_keys_are_dropped_and_a_paste_is_never_run_as_keys() {
        let mut harness = pasted(EditingStyle::Vim, "|one", "d", "dd");
        assert_eq!(harness.marked(), "dd|one");
        assert_eq!(harness.mode(), Mode::Normal);
        harness.keys("x");
        assert_eq!(harness.marked(), "dd|ne", "no operator or count is left");
    }

    #[test]
    fn test_a_paste_in_normal_mode_keeps_the_cursor_on_a_character() {
        let harness = pasted(EditingStyle::Vim, "|", "", "abc");
        assert_eq!(harness.marked(), "ab|c");
    }

    #[test]
    fn test_a_read_only_document_refuses_the_paste() {
        let mut harness = Harness::new("|one");
        let document = harness.editor.view(harness.view).expect("open").document();
        harness.editor.set_read_only(document, true);
        harness.editor.paste_text(harness.view, "x");
        assert_eq!(harness.marked(), "|one");
        assert_eq!(harness.requests().len(), 1, "one notice");
    }

    #[test]
    fn test_a_modeless_paste_undoes_apart_from_the_typing_before_it() {
        let mut harness = pasted(EditingStyle::Standard, "|", "ab", "cd");
        harness.keys("C-z");
        assert_eq!(harness.marked(), "ab|");
    }

    #[test]
    fn test_the_main_cursor_stays_with_its_own_of_two_touching_selections() {
        let mut harness = Harness::new("abc|d ef");
        harness.editor.set_cursors(harness.view, vec![1]);
        harness.keys("v h");
        harness.editor.paste_text(harness.view, "X");
        assert_eq!(harness.marked(), "XX| ef");
    }
}

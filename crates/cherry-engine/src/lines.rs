//! Commands over whole lines, run from a palette with no keys of their own:
//! sorting the selected lines (every line of the document when none is
//! selected), dropping repeated lines, reversing them, wrapping or joining
//! the paragraph at the cursor, and selecting it.

use std::cmp::Ordering;
use std::collections::HashSet;

use super::command::CommandContext;
use super::document::{Document, last_line, line_end, line_of, start_of_line};
use super::format::reflow_lines;
use super::text_object::is_blank_line;
use super::transaction::Edit;
use super::view::Mode;
use super::visual::selection;

// ========================================================================
// Constants
// ========================================================================

/// What lines are joined with when written back.
const LINE_BREAK: &str = "\n";

/// What the lines of a paragraph are joined with.
const JOIN: &str = " ";

// ========================================================================
// Functions
// ========================================================================

/// `sort_lines_asc`: sorts the lines A to Z, ignoring case before it.
pub(crate) fn sort_lines_ascending(cx: &mut CommandContext<'_>) {
    rewrite_lines(cx, |lines| lines.sort_by(|a, b| compare(a, b)));
}

/// `sort_lines_desc`: sorts the lines Z to A.
pub(crate) fn sort_lines_descending(cx: &mut CommandContext<'_>) {
    rewrite_lines(cx, |lines| lines.sort_by(|a, b| compare(b, a)));
}

/// `deduplicate_lines`: keeps the first of each run of equal lines,
/// wherever its repeats are.
pub(crate) fn deduplicate_lines(cx: &mut CommandContext<'_>) {
    rewrite_lines(cx, |lines| {
        let mut seen = HashSet::new();
        lines.retain(|line| seen.insert(line.clone()));
    });
}

/// `reverse_lines`: puts the lines in the opposite order.
pub(crate) fn reverse_lines(cx: &mut CommandContext<'_>) {
    rewrite_lines(cx, |lines| lines.reverse());
}

/// `wrap_or_join_paragraph`: refills the paragraph at the cursor to the
/// text width when it is one line, else joins its lines into one; nothing
/// on a blank line.
pub(crate) fn wrap_or_join_paragraph(cx: &mut CommandContext<'_>) {
    let document = cx.editor.document_of(cx.view);
    let line = line_of(document, cx.editor.view_ref(cx.view).cursor());
    let Some((first, last)) = paragraph(document, line) else {
        return;
    };
    if first == last {
        reflow_lines(cx.editor, cx.view, first, last);
        return;
    }
    let lines: Vec<String> = (first..=last)
        .map(|line| document.line_text(line).unwrap_or_default())
        .collect();
    let joined = lines
        .iter()
        .enumerate()
        .map(|(at, text)| match at {
            0 => text.trim_end(),
            _ => text.trim(),
        })
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(JOIN);
    let span = start_of_line(document, first)..line_end(document, start_of_line(document, last));
    let start = span.start;
    cx.editor
        .apply_edits(cx.view, vec![Edit::new(span, joined)]);
    cx.editor.set_cursor(cx.view, start);
}

/// `select_paragraph`: selects the lines of the paragraph at the cursor,
/// as `Vip` does; nothing on a blank line.
pub(crate) fn select_paragraph(cx: &mut CommandContext<'_>) {
    let document = cx.editor.document_of(cx.view);
    let view = cx.editor.view_ref(cx.view);
    let line = line_of(document, view.cursor());
    // Again while its lines are selected, the next paragraph joins them.
    if view.mode() == Mode::VisualLine {
        if let Some((_, last)) = paragraph_from(document, line + 1) {
            let head = start_of_line(document, last);
            cx.editor.set_cursor(cx.view, head);
        }
        return;
    }
    let Some((first, last)) = paragraph_from(document, line) else {
        return;
    };
    let (anchor, head) = (
        start_of_line(document, first),
        start_of_line(document, last),
    );
    cx.editor.set_mode(cx.view, Mode::VisualLine);
    cx.editor.set_visual_anchor(cx.view, anchor);
    cx.editor.set_cursor(cx.view, head);
}

/// Rewrites the selected lines, or every line of the document when none
/// is selected, as `change` reorders or drops them, as one edit, leaving
/// a visual mode for Normal with the cursor on the first line.
fn rewrite_lines(cx: &mut CommandContext<'_>, change: impl FnOnce(&mut Vec<String>)) {
    let (first, last) = target_lines(cx);
    let document = cx.editor.document_of(cx.view);
    let mut lines: Vec<String> = (first..=last)
        .map(|line| document.line_text(line).unwrap_or_default())
        .collect();
    let before = lines.clone();
    change(&mut lines);
    let span = start_of_line(document, first)..line_end(document, start_of_line(document, last));
    let start = span.start;
    if lines != before {
        cx.editor
            .apply_edits(cx.view, vec![Edit::new(span, lines.join(LINE_BREAK))]);
    }
    if selection(cx.editor, cx.view).is_some() {
        cx.editor.set_mode(cx.view, Mode::Normal);
    }
    cx.editor.set_cursor(cx.view, start);
}

/// The first and last lines a command over lines acts on: those a visual
/// mode selects, else every line, the empty line after a final line break
/// left out.
fn target_lines(cx: &CommandContext<'_>) -> (usize, usize) {
    let document = cx.editor.document_of(cx.view);
    if let Some((anchor, _)) = selection(cx.editor, cx.view) {
        let cursor = cx.editor.view_ref(cx.view).cursor();
        let (a, b) = (line_of(document, anchor), line_of(document, cursor));
        return (a.min(b), a.max(b));
    }
    let last = last_line(document);
    let empty_last = last > 0 && document.line_text(last).is_some_and(|text| text.is_empty());
    (0, last - usize::from(empty_last))
}

/// The first and last lines of the paragraph holding `line`, or on a blank
/// line the next one; `None` when only blank lines follow.
fn paragraph_from(document: &Document, line: usize) -> Option<(usize, usize)> {
    let next = (line..=last_line(document)).find(|line| !is_blank_line(document, *line))?;
    paragraph(document, next)
}

/// The first and last lines of the paragraph holding `line`: the run of
/// lines that are not blank around it; `None` when `line` is blank.
fn paragraph(document: &Document, line: usize) -> Option<(usize, usize)> {
    if is_blank_line(document, line) {
        return None;
    }
    let last_line = last_line(document);
    let mut first = line;
    while first > 0 && !is_blank_line(document, first - 1) {
        first -= 1;
    }
    let mut last = line;
    while last < last_line && !is_blank_line(document, last + 1) {
        last += 1;
    }
    Some((first, last))
}

/// How two lines compare when sorted: by their letters ignoring case,
/// then as written, so `apple` comes before `Banana` and `Apple` before
/// `apple`.
fn compare(a: &str, b: &str) -> Ordering {
    a.to_lowercase()
        .cmp(&b.to_lowercase())
        .then_with(|| a.cmp(b))
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use crate::EditorOptions;
    use crate::testing::Harness;
    use crate::view::Mode;

    /// Runs the command `id` in `harness`.
    fn run(harness: &mut Harness, id: &str) {
        let view = harness.view;
        harness
            .editor
            .run_command(view, id, None)
            .expect("a command");
    }

    /// The text of `marked` after typing `keys` and running `id`, with the
    /// cursor marked.
    fn ran(marked: &str, keys: &str, id: &str) -> String {
        let mut harness = Harness::new(marked);
        harness.keys(keys);
        run(&mut harness, id);
        harness.marked()
    }

    #[test]
    fn test_sorting_with_nothing_selected_sorts_every_line_but_the_last_empty_one() {
        assert_eq!(
            ran("pear\n|Banana\napple\n", "", "sort_lines_asc"),
            "|apple\nBanana\npear\n"
        );
        assert_eq!(
            ran("pear\n|Banana\napple\n", "", "sort_lines_desc"),
            "|pear\nBanana\napple\n"
        );
    }

    #[test]
    fn test_sorting_in_a_visual_mode_sorts_the_selected_lines_alone() {
        assert_eq!(
            ran("z\n|c\nb\na\n", "V j", "sort_lines_asc"),
            "z\n|b\nc\na\n"
        );
    }

    #[test]
    fn test_deduplicating_keeps_the_first_of_each_line_and_reversing_flips_them() {
        assert_eq!(
            ran("|a\nb\na\nc\nb\n", "", "deduplicate_lines"),
            "|a\nb\nc\n"
        );
        assert_eq!(ran("|a\nb\nc\n", "", "reverse_lines"), "|c\nb\na\n");
    }

    #[test]
    fn test_a_paragraph_of_lines_is_joined_and_one_long_line_is_wrapped() {
        assert_eq!(
            ran("one\n  |two\nthree\n\nfour\n", "", "wrap_or_join_paragraph"),
            "|one two three\n\nfour\n"
        );
        let options = EditorOptions {
            text_width: 8,
            ..EditorOptions::default()
        };
        let mut harness = Harness::with_options("|aaa bbb ccc ddd\n", options);
        run(&mut harness, "wrap_or_join_paragraph");
        assert_eq!(harness.marked().replace('|', ""), "aaa bbb\nccc ddd\n");
    }

    #[test]
    fn test_selecting_a_paragraph_selects_its_lines() {
        let mut harness = Harness::new("one\n\ntwo\nthr|ee\nfour\n\nfive\n");
        run(&mut harness, "select_paragraph");
        harness.keys("d");
        assert_eq!(harness.marked().replace('|', ""), "one\n\n\nfive\n");
    }

    #[test]
    fn test_m_i_selects_a_paragraph_and_again_adds_the_next() {
        let text = "one\n\ntwo\nthr|ee\n\nfour\nfive\n\nsix\n";
        let mut harness = Harness::new(text);
        harness.keys("M-i d");
        assert_eq!(
            harness.marked().replace('|', ""),
            "one\n\n\nfour\nfive\n\nsix\n"
        );
        let mut harness = Harness::new(text);
        harness.keys("M-i M-i d");
        assert_eq!(
            harness.marked().replace('|', ""),
            "one\n\n\nsix\n",
            "the blank line between them goes with them"
        );
        let mut harness = Harness::new("one\n|\ntwo\nthree\n");
        harness.keys("i M-i");
        assert_eq!(harness.mode(), Mode::VisualLine, "from Insert mode too");
        harness.keys("d");
        assert_eq!(
            harness.marked().replace('|', ""),
            "one\n\n",
            "from a blank line, the paragraph after it"
        );
    }
}

//! Writing LaTeX, as AUCTeX helps with it, as commands
//! [`register_latex_commands`] adds to an editor (with no keys; bind the
//! ones wanted with [`Editor::bind`]):
//!
//! - `start_environment` types `\begin{name}` and `\end{name}` around the
//!   selection, or around an empty line, the name typed once for both.
//! - `rename_environment` renames the environment the cursor is in, its
//!   `\begin` and `\end` together.
//! - `toggle_display_math` makes the math the cursor is in display math
//!   (`\[…\]`) when it is inline (`$…$`, `\(…\)`), else inline (`\(…\)`).
//! - `extract_to_new_command` puts the selection in a `\newcommand` above
//!   `\begin{document}` and uses the command in its place, its name typed
//!   once for both.
//!
//! A `%` comment is skipped, `\%` is not one.

use std::ops::Range;

use crate::{CommandContext, CommandError, CommandInfo, Edit, Editor, NoticeLevel};

use super::style::{escape_snippet, insert_snippet, notice, selection, state};

// ========================================================================
// Constants
// ========================================================================

/// The languages the commands work in, by the names hosts give them.
const LATEX: &[&str] = &["latex"];

/// The command that enters Insert mode at the cursor.
const ENTER_INSERT: &str = "insert_before_cursor";

/// The command that leaves a visual mode.
const EXIT_VISUAL: &str = "exit_visual";

/// What opens and closes an environment, before its braced name.
const BEGIN: &str = "\\begin{";
const END: &str = "\\end{";

/// The environment that holds the body, whose `\begin` a new command is
/// defined above.
const DOCUMENT_BEGIN: &str = "\\begin{document}";

/// The name a new command starts with, for the first char typed to
/// replace.
const NEW_COMMAND_NAME: &str = "cmd";

/// The delimiters of display and inline math the toggle writes.
const DISPLAY: (&str, &str) = ("\\[", "\\]");
const INLINE: (&str, &str) = ("\\(", "\\)");

/// What a command runs.
type Run = fn(&mut CommandContext<'_>);

/// Each command: its description and what it runs.
const COMMANDS: &[(CommandInfo, Run)] = &[
    (
        CommandInfo::new("extract_to_new_command", "LaTeX: Extract to New Command")
            .keywords(&["newcommand", "macro"])
            .languages(LATEX),
        extract_to_new_command,
    ),
    (
        CommandInfo::new("rename_environment", "LaTeX: Rename Environment").languages(LATEX),
        rename_environment,
    ),
    (
        CommandInfo::new("start_environment", "LaTeX: Start Environment")
            .keywords(&["begin"])
            .languages(LATEX),
        start_environment,
    ),
    (
        CommandInfo::new("toggle_display_math", "LaTeX: Toggle Display Math").languages(LATEX),
        toggle_display_math,
    ),
];

// ========================================================================
// Data Structures
// ========================================================================

/// A span of math: where its opening and closing delimiters are, and
/// whether it is display math.
struct MathSpan {
    /// The closing delimiter.
    close: Range<usize>,
    /// Whether it is set apart (`\[…\]`, `$$…$$`).
    display: bool,
    /// The opening delimiter.
    open: Range<usize>,
}

// ========================================================================
// Functions
// ========================================================================

/// Registers the LaTeX commands the module docs list in `editor`, with no
/// keys. Fails when one of their ids is taken, as when called twice.
pub fn register_latex_commands(editor: &mut Editor) -> Result<(), CommandError> {
    for (info, run) in COMMANDS {
        editor.register_described_command(info, *run)?;
    }
    Ok(())
}

/// `start_environment`.
fn start_environment(cx: &mut CommandContext<'_>) {
    let Some((document, cursor)) = state(cx) else {
        return;
    };
    let range = selection(cx, document).unwrap_or(cursor..cursor);
    let body = escape_snippet(&document.slice(range.clone()));
    let snippet = match body.is_empty() {
        true => "\\\\begin{${1:name}}\n$0\n\\\\end{$1}".to_string(),
        false => format!("\\\\begin{{${{1:name}}}}\n{body}\n\\\\end{{$1}}$0"),
    };
    leave_visual(cx);
    cx.editor
        .apply_edits(cx.view, vec![Edit::new(range.clone(), "")]);
    cx.editor.set_cursor(cx.view, range.start);
    insert_snippet(cx, &snippet);
}

/// `rename_environment`.
fn rename_environment(cx: &mut CommandContext<'_>) {
    let Some((document, cursor)) = state(cx) else {
        return;
    };
    let text: Vec<char> = document.slice(0..document.len_chars()).chars().collect();
    let Some((begin, end)) = environment_at(&text, cursor) else {
        return notice(cx, NoticeLevel::Info, "Not in an environment".into());
    };
    if cx.editor.run_command(cx.view, ENTER_INSERT, None).is_ok() {
        cx.editor.edit_linked(cx.view, vec![begin, end]);
    }
}

/// `toggle_display_math`.
fn toggle_display_math(cx: &mut CommandContext<'_>) {
    let Some((document, cursor)) = state(cx) else {
        return;
    };
    let text: Vec<char> = document.slice(0..document.len_chars()).chars().collect();
    let Some(span) = math_spans(&text)
        .into_iter()
        .find(|span| span.open.start <= cursor && cursor < span.close.end)
    else {
        return notice(cx, NoticeLevel::Info, "Not in math".into());
    };
    let (open, close) = match span.display {
        true => INLINE,
        false => DISPLAY,
    };
    let edits = vec![Edit::new(span.open, open), Edit::new(span.close, close)];
    cx.editor.apply_edits(cx.view, edits);
}

/// `extract_to_new_command`.
fn extract_to_new_command(cx: &mut CommandContext<'_>) {
    let Some((document, _)) = state(cx) else {
        return;
    };
    let Some(range) = selection(cx, document).filter(|range| !range.is_empty()) else {
        return notice(cx, NoticeLevel::Info, "Select the text to extract".into());
    };
    let text = document.slice(0..document.len_chars());
    let at = text
        .find(DOCUMENT_BEGIN)
        .map_or(0, |byte| text[..byte].chars().count());
    let at = text
        .chars()
        .take(at)
        .collect::<String>()
        .rfind('\n')
        .map_or(0, |byte| text[..=byte].chars().count());
    let head = "\\newcommand{\\";
    let definition = format!(
        "{head}{NEW_COMMAND_NAME}}}{{{}}}\n",
        document.slice(range.clone())
    );
    let name_len = NEW_COMMAND_NAME.chars().count();
    let shift = match at <= range.start {
        true => definition.chars().count(),
        false => 0,
    };
    let defined = at + head.chars().count();
    let used = range.start + shift + 1;
    let mut edits = vec![
        Edit::new(at..at, definition),
        Edit::new(range, format!("\\{NEW_COMMAND_NAME}")),
    ];
    edits.sort_by_key(|edit| edit.range.start);
    leave_visual(cx);
    cx.editor.apply_edits(cx.view, edits);
    cx.editor.set_cursor(cx.view, used);
    if cx.editor.run_command(cx.view, ENTER_INSERT, None).is_ok() {
        cx.editor.edit_linked(
            cx.view,
            vec![used..used + name_len, defined..defined + name_len],
        );
    }
}

/// Leaves a visual mode for Normal, when the view is in one.
fn leave_visual(cx: &mut CommandContext<'_>) {
    let visual = state(cx).is_some_and(|(document, _)| selection(cx, document).is_some());
    if visual {
        // The command exists in every editing style, so it runs.
        let _ = cx.editor.run_command(cx.view, EXIT_VISUAL, None);
    }
}

/// The names of the innermost environment holding `at`, in its `\begin`
/// and its `\end`, as char ranges of `text`.
fn environment_at(text: &[char], at: usize) -> Option<(Range<usize>, Range<usize>)> {
    let mut open: Vec<Range<usize>> = Vec::new();
    let mut found = None;
    let mut index = 0;
    while index < text.len() {
        match text[index] {
            '%' => index = line_end(text, index),
            '\\' if starts_with(text, index, BEGIN) => {
                let name = braced(text, index + BEGIN.len());
                index = name.end;
                open.push(name);
            }
            '\\' if starts_with(text, index, END) => {
                let name = braced(text, index + END.len());
                index = name.end;
                let Some(begin) = open.pop() else {
                    continue;
                };
                let holds = begin.start <= at && at <= name.end;
                let inner = found
                    .as_ref()
                    .is_none_or(|(outer, _): &(Range<usize>, _)| outer.start < begin.start);
                if holds && inner {
                    found = Some((begin, name));
                }
            }
            '\\' => index += 2,
            _ => index += 1,
        }
    }
    found
}

/// The spans of math in `text`, in order.
fn math_spans(text: &[char]) -> Vec<MathSpan> {
    let mut spans = Vec::new();
    let mut open: Option<(Range<usize>, &str, bool)> = None;
    let mut index = 0;
    while index < text.len() {
        let token = match (text[index], text.get(index + 1)) {
            ('%', _) => {
                index = line_end(text, index);
                continue;
            }
            ('\\', Some('[')) => Some(("\\[", "\\]", true)),
            ('\\', Some('(')) => Some(("\\(", "\\)", false)),
            ('\\', Some(']' | ')')) => Some(("", "", false)),
            ('\\', _) => {
                index += 2;
                continue;
            }
            ('$', Some('$')) => Some(("$$", "$$", true)),
            ('$', _) => Some(("$", "$", false)),
            _ => None,
        };
        let Some((opener, closer, display)) = token else {
            index += 1;
            continue;
        };
        let len = match opener.is_empty() {
            true => 2,
            false => opener.chars().count(),
        };
        let here = index..index + len;
        match open.take() {
            Some((start, close, display)) if starts_with(text, index, close) => {
                spans.push(MathSpan {
                    close: index..index + close.chars().count(),
                    display,
                    open: start,
                });
                index += close.chars().count();
                continue;
            }
            Some(still) => open = Some(still),
            None if !opener.is_empty() => open = Some((here.clone(), closer, display)),
            None => {}
        }
        index = here.end;
    }
    spans
}

/// The braced name starting at `start` in `text`, up to its `}` or the
/// line's end.
fn braced(text: &[char], start: usize) -> Range<usize> {
    let end = (start..text.len())
        .find(|at| matches!(text[*at], '}' | '\n'))
        .unwrap_or(text.len());
    start..end
}

/// Whether `text` has `pattern` at `at`.
fn starts_with(text: &[char], at: usize, pattern: &str) -> bool {
    pattern
        .chars()
        .enumerate()
        .all(|(offset, c)| text.get(at + offset) == Some(&c))
}

/// Where the line holding `at` in `text` ends, at its break.
fn line_end(text: &[char], at: usize) -> usize {
    (at..text.len())
        .find(|at| text[*at] == '\n')
        .unwrap_or(text.len())
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use crate::testing::Harness;

    use super::*;

    /// A harness on `marked`, with the LaTeX commands.
    fn harness(marked: &str) -> Harness {
        let mut harness = Harness::new(marked);
        register_latex_commands(&mut harness.editor).unwrap();
        harness
    }

    /// Runs `id` in `harness`.
    fn run(harness: &mut Harness, id: &str) {
        let view = harness.view;
        harness.editor.run_command(view, id, None).unwrap();
    }

    #[test]
    fn test_starting_an_environment_types_its_name_in_both_places() {
        let mut empty = harness("a\n|\nb");
        run(&mut empty, "start_environment");
        empty.keys("i t e m i z e");
        assert_eq!(empty.marked(), "a\n\\begin{itemize|}\n\n\\end{itemize}\nb");
        let mut selected = harness("|x $y$\n");
        selected.keys("V");
        run(&mut selected, "start_environment");
        selected.keys("q");
        assert_eq!(selected.marked(), "\\begin{q|}\nx $y$\n\\end{q}\n");
    }

    #[test]
    fn test_renaming_an_environment_renames_the_innermost_begin_and_end() {
        let text = "\\begin{a}\n\\begin{b}\nx|\n\\end{b}\n% \\end{a}\n\\end{a}";
        let mut harness = harness(text);
        run(&mut harness, "rename_environment");
        harness.keys("c");
        assert_eq!(
            harness.marked(),
            "\\begin{a}\n\\begin{c|}\nx\n\\end{c}\n% \\end{a}\n\\end{a}"
        );
    }

    #[test]
    fn test_display_math_toggles_with_inline() {
        let mut harness = harness("a $x|+1$ \\$ b");
        run(&mut harness, "toggle_display_math");
        assert_eq!(harness.marked(), "a \\[x|+1\\] \\$ b");
        run(&mut harness, "toggle_display_math");
        assert_eq!(harness.marked(), "a \\(x|+1\\) \\$ b");
    }

    #[test]
    fn test_extracting_defines_a_command_above_the_body_and_uses_it() {
        let mut harness = harness("\\usepackage{x}\n\\begin{document}\nsee |\\alpha_1 here\n");
        harness.keys("v t <space>");
        run(&mut harness, "extract_to_new_command");
        harness.keys("a");
        assert_eq!(
            harness.marked(),
            "\\usepackage{x}\n\\newcommand{\\a}{\\alpha_1}\n\\begin{document}\nsee \\a| here\n"
        );
    }
}

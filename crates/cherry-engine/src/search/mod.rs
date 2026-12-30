//! Search: `/` and `?` search forward and backward for a pattern typed in
//! a prompt, `n` and `N` search again the same way and the other way, and
//! `*` and `#` search for the word under the cursor. All of them are
//! motions: they move the cursor, extend a visual selection, or after an
//! operator end the text it acts on, exclusively (`d/foo<cr>` deletes up
//! to the match). A count finds the count-th match.
//!
//! # Patterns
//!
//! Patterns are regular expressions, as in Vim, but written in the syntax
//! of the `regex` crate, not Vim's: `(a|b)` rather than `\(a\|b\)`. Vim's
//! word edges work as in Vim, since the `regex` crate reads them too: `\<`
//! matches at the start of a word and `\>` at its end, so `\<cat\>` finds
//! `cat` alone and `\bcat\b` does the same. A pattern matches within the
//! whole document, so `\n` matches a line break. Case follows smart case: a
//! pattern with no uppercase letter (escapes like `\W` aside) matches any
//! case, one with an uppercase letter matches exactly; `:set nosmartcase`
//! matches any case always, `:set noignorecase` exactly. `*` and `#` match
//! the word whole and exactly. An empty pattern searches for the last one
//! again. With
//! [`EditorOptions::literal_search`](crate::EditorOptions::literal_search),
//! a typed pattern is looked for as the text it is, escaped into the
//! regular expression the last search keeps (as `*` keeps its word), so
//! `:s//` with an empty pattern replaces that text.
//!
//! # Selecting a match
//!
//! `gn` selects the match of the last pattern under the cursor, or else
//! the next one, in Visual mode; after an operator it acts on that match
//! (`dgn`, and `cgn` repeated with `.` for each next match), and in a
//! visual mode it stretches the selection to the match's end. `gN` does
//! the same going back. Both wrap around the document.
//!
//! # Wrapping
//!
//! Searching past the end of the document continues at the start (and
//! back past the start, at the end), with a notice saying so. A pattern
//! that does not parse or matches nothing leaves the cursor where it is
//! and cancels a waiting operator, with a notice.
//!
//! # Highlighting
//!
//! The last pattern stays the editor's, shared by every view, and its
//! matches on the lines in sight paint as
//! [`Style::SearchMatch`](crate::Style::SearchMatch), until `:noh` hides
//! them; the next search shows them again.

mod pattern;
mod scan;

use std::ops::Range;

use regex::Regex;

use super::command::CommandContext;
use super::document::{Document, line_end};
use super::editor::{Editor, ViewId};
use super::mark::jump_to;
use super::motion::{CharClass, class_at};
use super::operator::{MotionKind, Operand, operate_on};
use super::prompt::{self, PromptKind, SearchFollow};
use super::view::{Mode, is_visual};

pub(crate) use pattern::{CaseRule, CompiledPattern, compile, compile_cached};
pub(crate) use scan::{MatchCounter, line_matches};

use scan::{TextVersion, nearest_match, nth_match};

// ========================================================================
// Constants
// ========================================================================

/// The notice for searching again before any search.
pub(crate) const NO_PREVIOUS_PATTERN: &str = "No previous search pattern";

/// The notice for `*` or `#` with no word on the rest of the line.
const NO_WORD: &str = "No string under cursor";

/// The notice for a forward search that wrapped.
const WRAPPED_TO_TOP: &str = "search hit BOTTOM, continuing at TOP";

/// The notice for a backward search that wrapped.
const WRAPPED_TO_BOTTOM: &str = "search hit TOP, continuing at BOTTOM";

// ========================================================================
// Data Structures
// ========================================================================

/// Which way a search goes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Direction {
    /// Toward the start of the document.
    Backward,
    /// Toward the end of the document.
    Forward,
}

/// The search a view shows, for a host's status bar (`/pattern`); see
/// [`Editor::shown_search`].
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ShownSearch {
    /// Whether it goes toward the start of the document, as `?` does.
    pub is_backward: bool,
    /// The pattern as typed.
    pub pattern: String,
}

/// How many matches of a search pattern a document has, and which the
/// cursor is at, for a host's status bar (`3/17`); see
/// [`Editor::search_count`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct SearchCount {
    /// The match the cursor is on or last passed, counted from 1 at the
    /// start of the document; 0 before the first.
    pub current: usize,
    /// Whether counting stopped at the most it counts, 9999, so the
    /// document has more matches than [`total`](Self::total).
    pub is_capped: bool,
    /// The matches counted.
    pub total: usize,
}

/// The last search: its pattern, compiled, and the way it went.
#[derive(Clone, Debug)]
pub(crate) struct LastSearch {
    /// Counts its matches.
    counter: MatchCounter,
    /// The way `/` or `?` went; `n` goes the same way.
    direction: Direction,
    /// The pattern as typed.
    pattern: String,
    /// The pattern compiled.
    regex: Regex,
}

// ========================================================================
// Direction Implementations
// ========================================================================

impl Direction {
    /// The other way.
    fn reversed(self) -> Self {
        match self {
            Self::Backward => Self::Forward,
            Self::Forward => Self::Backward,
        }
    }
}

// ========================================================================
// LastSearch Implementations
// ========================================================================

impl LastSearch {
    /// The search for `pattern`, compiled as `regex`, going `direction`.
    pub(crate) fn new(direction: Direction, pattern: String, regex: Regex) -> Self {
        Self {
            counter: MatchCounter::default(),
            direction,
            pattern,
            regex,
        }
    }

    /// The pattern as typed.
    pub(crate) fn pattern(&self) -> &str {
        &self.pattern
    }

    /// The pattern compiled, for painting its matches.
    pub(crate) fn regex(&self) -> &Regex {
        &self.regex
    }
}

// ========================================================================
// Functions
// ========================================================================

/// `?`: opens a prompt for a pattern to search backward for.
pub(crate) fn search_backward(cx: &mut CommandContext<'_>) {
    prompt::open(cx, PromptKind::SearchBackward);
}

/// `C-r` in a search prompt in the Emacs style: the next match backward,
/// as Emacs's isearch does; see [`step_search_prompt`].
pub(crate) fn isearch_backward(cx: &mut CommandContext<'_>) {
    step_search_prompt(cx, Direction::Backward);
}

/// `C-s` in a search prompt in the Emacs style: the next match forward,
/// as Emacs's isearch does; see [`step_search_prompt`].
pub(crate) fn isearch_forward(cx: &mut CommandContext<'_>) {
    step_search_prompt(cx, Direction::Forward);
}

/// Moves the match a search prompt is at one further `toward`: one match
/// more the way the prompt searches, or one fewer the other way, turning
/// the search around when it is at its first match. With nothing typed
/// yet, types the last search's pattern instead, as `C-s C-s` does.
fn step_search_prompt(cx: &mut CommandContext<'_>, toward: Direction) {
    let last = cx.editor.last_search().map(|last| last.pattern.clone());
    let Some(prompt) = cx.editor.view_mut(cx.view).prompt_mut() else {
        return;
    };
    let along = match prompt.kind() {
        PromptKind::SearchBackward => toward == Direction::Backward,
        PromptKind::SearchForward => toward == Direction::Forward,
        PromptKind::Command
        | PromptKind::ExtendedCommand
        | PromptKind::ReplaceFrom
        | PromptKind::ReplaceTo => return,
    };
    if prompt.text().is_empty() {
        if let Some(last) = last {
            prompt.replace_line(&last);
        }
    } else {
        let count = prompt.count().unwrap_or(1);
        match (along, count > 1) {
            (true, _) => prompt.set_search(prompt.kind(), Some(count + 1)),
            (false, true) => prompt.set_search(prompt.kind(), Some(count - 1)),
            (false, false) => {
                let kind = match toward {
                    Direction::Backward => PromptKind::SearchBackward,
                    Direction::Forward => PromptKind::SearchForward,
                };
                prompt.set_search(kind, Some(1));
            }
        }
    }
    follow_prompt(cx.editor, cx.view);
}

/// `/`: opens a prompt for a pattern to search forward for.
pub(crate) fn search_forward(cx: &mut CommandContext<'_>) {
    prompt::open(cx, PromptKind::SearchForward);
}

/// `n`: searches for the last pattern again, the way it went.
pub(crate) fn search_next(cx: &mut CommandContext<'_>) {
    search_again(cx, false);
}

/// `N`: searches for the last pattern again, the other way.
pub(crate) fn search_previous(cx: &mut CommandContext<'_>) {
    search_again(cx, true);
}

/// Searches `direction` for `pattern`, typed in a prompt opened with
/// `count`; an empty pattern searches for the last one again.
pub(crate) fn search_typed(
    cx: &mut CommandContext<'_>,
    pattern: &str,
    direction: Direction,
    count: Option<usize>,
) {
    let pattern = match (pattern.is_empty(), cx.editor.last_search()) {
        (true, Some(last)) => last.pattern.clone(),
        (true, None) => return abort(cx, NO_PREVIOUS_PATTERN.to_string()),
        (false, _) => typed_pattern(cx.editor, pattern),
    };
    let cursor = cx.editor.view_ref(cx.view).cursor();
    let case = CaseRule::from_options(cx.editor.options());
    start_search(cx, pattern, case, direction, count, cursor);
}

/// `#`: searches backward for the word under the cursor, whole.
pub(crate) fn search_word_backward(cx: &mut CommandContext<'_>) {
    search_word(cx, Direction::Backward);
}

/// `*`: searches forward for the word under the cursor, whole.
pub(crate) fn search_word_forward(cx: &mut CommandContext<'_>) {
    search_word(cx, Direction::Forward);
}

/// Says `message` and cancels a waiting operator.
fn abort(cx: &mut CommandContext<'_>, message: String) {
    cx.editor.error(message);
    if cx.editor.view_ref(cx.view).mode() == Mode::OperatorPending {
        cx.editor.set_mode(cx.view, Mode::Normal);
    }
}

/// Moves to the count-th match of the last pattern going `direction` from
/// `from`, wrapping around with a notice, as a jump and a motion.
fn jump(cx: &mut CommandContext<'_>, direction: Direction, count: Option<usize>, from: usize) {
    let Some(last) = cx.editor.last_search() else {
        return abort(cx, NO_PREVIOUS_PATTERN.to_string());
    };
    let document = cx.editor.document_of(cx.view);
    let Some((at, wrapped)) = nth_match(document, &last.regex, direction, count, from) else {
        let message = format!("Pattern not found: {}", last.pattern);
        return abort(cx, message);
    };
    cx.editor.set_highlight_view(Some(cx.view));
    if wrapped {
        let message = match direction {
            Direction::Backward => WRAPPED_TO_BOTTOM,
            Direction::Forward => WRAPPED_TO_TOP,
        };
        cx.editor.warn(message.to_string());
    }
    jump_to(cx, MotionKind::Exclusive, at);
}

/// Follows the pattern typed in the search prompt of `view`, if one is
/// open and incremental search is on: moves the cursor to the match the
/// search would find from where the prompt opened, or back there when the
/// pattern finds none, and keeps the pattern for painting its matches.
pub(crate) fn follow_prompt(editor: &mut Editor, view: ViewId) {
    let state = editor.view_ref(view);
    let Some(prompt) = state.prompt() else {
        return;
    };
    let direction = match prompt.kind() {
        PromptKind::Command
        | PromptKind::ExtendedCommand
        | PromptKind::ReplaceFrom
        | PromptKind::ReplaceTo => return,
        PromptKind::SearchBackward => Direction::Backward,
        PromptKind::SearchForward => Direction::Forward,
    };
    let text = prompt.text();
    if !editor.options().incremental_search || prompt.follow().pattern.as_ref() == Some(&text) {
        return;
    }
    let origin = prompt
        .follow()
        .origin
        .unwrap_or((state.cursor(), state.scroll()));
    let count = prompt.count();
    let regex = if text.is_empty() {
        None
    } else {
        let pattern = typed_pattern(editor, &text);
        let case = CaseRule::from_options(editor.options());
        editor.compile_pattern(&pattern, case).ok()
    };
    let target = regex.as_ref().and_then(|regex| {
        let document = editor.document_of(view);
        nth_match(document, regex, direction, count, origin.0).map(|(at, _)| at)
    });
    let state = editor.view_mut(view);
    if let Some(prompt) = state.prompt_mut() {
        *prompt.follow_mut() = SearchFollow {
            counter: MatchCounter::default(),
            origin: Some(origin),
            pattern: Some(text),
            regex,
        };
    }
    match target {
        Some(at) => editor.set_cursor(view, at),
        None => {
            editor.set_cursor(view, origin.0);
            editor.view_mut(view).set_scroll(origin.1);
        }
    }
}

/// The pattern being typed in a search prompt of `view`, else the last
/// search while its matches are painted; see [`Editor::shown_search`].
pub(crate) fn shown_search(editor: &Editor, view: ViewId) -> Option<ShownSearch> {
    let typed = editor
        .view_ref(view)
        .prompt()
        .and_then(|prompt| match prompt.kind() {
            PromptKind::Command
            | PromptKind::ExtendedCommand
            | PromptKind::ReplaceFrom
            | PromptKind::ReplaceTo => None,
            PromptKind::SearchBackward => Some((prompt.text(), true)),
            PromptKind::SearchForward => Some((prompt.text(), false)),
        });
    let (pattern, is_backward) = match typed {
        Some(typed) => typed,
        None => {
            let last = editor.highlighted_search(view)?;
            (last.pattern.clone(), last.direction == Direction::Backward)
        }
    };
    Some(ShownSearch {
        is_backward,
        pattern,
    })
}

/// How many matches of the pattern being typed in a search prompt of
/// `view`, else of the last search while its matches are painted, are in
/// its document, and which the cursor is at; see [`Editor::search_count`].
pub(crate) fn count_matches(editor: &Editor, view: ViewId) -> Option<SearchCount> {
    let state = editor.view_ref(view);
    let typed = state.prompt().and_then(|prompt| match prompt.kind() {
        PromptKind::Command
        | PromptKind::ExtendedCommand
        | PromptKind::ReplaceFrom
        | PromptKind::ReplaceTo => None,
        PromptKind::SearchBackward | PromptKind::SearchForward => Some(prompt.follow()),
    });
    let (regex, counter) = match typed {
        Some(follow) if follow.pattern.is_some() => match &follow.regex {
            Some(regex) => (regex, &follow.counter),
            None => return Some(SearchCount::default()),
        },
        Some(_) | None => {
            let last = editor.highlighted_search(view)?;
            (&last.regex, &last.counter)
        }
    };
    let source = TextVersion {
        document: state.document(),
        version: editor.document_version(state.document())?,
    };
    Some(counter.count(regex, editor.document_of(view), source, state.cursor()))
}

/// `gn`: selects, or acts on, the match under the cursor or the next.
pub(crate) fn select_next_match(cx: &mut CommandContext<'_>) {
    select_match(cx, Direction::Forward);
}

/// `gN`: selects, or acts on, the match under the cursor or the one
/// before.
pub(crate) fn select_previous_match(cx: &mut CommandContext<'_>) {
    select_match(cx, Direction::Backward);
}

/// Selects, or acts on after an operator, the match of the last pattern
/// at the cursor or the nearest going `direction`, wrapping around, as
/// the module docs say.
fn select_match(cx: &mut CommandContext<'_>, direction: Direction) {
    let Some(last) = cx.editor.last_search() else {
        return abort(cx, NO_PREVIOUS_PATTERN.to_string());
    };
    let (pattern, regex) = (last.pattern.clone(), last.regex.clone());
    let document = cx.editor.document_of(cx.view);
    let cursor = cx.editor.view_ref(cx.view).cursor();
    let mode = cx.editor.view_ref(cx.view).mode();
    // A selection already reaching a match's end goes on to the next one.
    let past = usize::from(is_visual(mode));
    let Some(found) = nearest_match(document, &regex, direction, cursor, past) else {
        return abort(cx, format!("Pattern not found: {pattern}"));
    };
    let last_char = document.prev_grapheme_boundary(found.end);
    if is_visual(mode) {
        let target = match direction {
            Direction::Backward => found.start,
            Direction::Forward => last_char,
        };
        return cx.editor.set_cursor(cx.view, target);
    }
    if operate_on(cx, Operand::Charwise(found.clone())) {
        return;
    }
    cx.editor.set_mode(cx.view, Mode::Visual);
    cx.editor.set_visual_anchor(cx.view, found.start);
    cx.editor.set_cursor(cx.view, last_char);
}

/// Searches for the last pattern again, the other way when `reverse`.
fn search_again(cx: &mut CommandContext<'_>, reverse: bool) {
    let Some(last) = cx.editor.last_search() else {
        return abort(cx, NO_PREVIOUS_PATTERN.to_string());
    };
    let direction = if reverse {
        last.direction.reversed()
    } else {
        last.direction
    };
    let cursor = cx.editor.view_ref(cx.view).cursor();
    jump(cx, direction, cx.count, cursor);
}

/// Searches `direction` for the word at or after the cursor on its line,
/// whole and exactly, from the word's start (an operator still acts from
/// the cursor).
fn search_word(cx: &mut CommandContext<'_>, direction: Direction) {
    let document = cx.editor.document_of(cx.view);
    let Some(word) = word_at(document, cx.editor.view_ref(cx.view).cursor()) else {
        return abort(cx, NO_WORD.to_string());
    };
    let pattern = format!(r"\b{}\b", regex::escape(&document.slice(word.clone())));
    cx.editor.search_history_mut().push(&pattern);
    start_search(
        cx,
        pattern,
        CaseRule::Exact,
        direction,
        cx.count,
        word.start,
    );
}

/// Compiles `pattern` under `case`, makes it the last search, and jumps to
/// its count-th match going `direction`.
fn start_search(
    cx: &mut CommandContext<'_>,
    pattern: String,
    case: CaseRule,
    direction: Direction,
    count: Option<usize>,
    from: usize,
) {
    let regex = match cx.editor.compile_pattern(&pattern, case) {
        Ok(regex) => regex,
        Err(message) => return abort(cx, message),
    };
    cx.editor
        .set_last_search(LastSearch::new(direction, pattern, regex), cx.view);
    jump(cx, direction, count, from);
}

/// The regular expression a search typed as `text` looks for: `text`
/// itself, or with literal search, `text` matched as it is.
fn typed_pattern(editor: &Editor, text: &str) -> String {
    match editor.options().literal_search {
        true => regex::escape(text),
        false => text.to_string(),
    }
}

/// The word at `cursor`, or the first one after it on its line.
pub(crate) fn word_at(document: &Document, cursor: usize) -> Option<Range<usize>> {
    let end_of_line = line_end(document, cursor);
    let is_word = |at: usize| class_at(document, at) == Some(CharClass::Word);
    let mut start = (cursor..end_of_line).find(|at| is_word(*at))?;
    while start > 0 && is_word(start - 1) {
        start -= 1;
    }
    let mut end = start;
    while is_word(end) {
        end += 1;
    }
    Some(start..end)
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::line_of;
    use crate::options::EditorOptions;
    use crate::paint::{Style, Surface};
    use crate::render::{render_prompt, render_view};
    use crate::request::{HostRequest, NoticeLevel, NoticeRequest};
    use crate::testing::{Harness, assert_keys};

    #[test]
    fn test_a_wrapped_search_warns_a_set_value_reports_and_a_missing_match_errs() {
        let mut harness = Harness::new("a |b a");
        let levels = |harness: &mut Harness| -> Vec<NoticeLevel> {
            harness
                .requests()
                .into_iter()
                .filter_map(|request| match request {
                    HostRequest::Notice(NoticeRequest { level, .. }) => Some(level),
                    _ => None,
                })
                .collect()
        };
        harness.keys("/ a <cr> n");
        assert_eq!(
            levels(&mut harness),
            [NoticeLevel::Warning],
            "wrapped to the top"
        );
        harness.keys(": s e t SPC t s ? <cr>");
        assert_eq!(levels(&mut harness), [NoticeLevel::Info]);
        harness.keys("/ z z <cr>");
        assert_eq!(levels(&mut harness), [NoticeLevel::Error]);
    }

    /// The notices `harness` queued, oldest first.
    fn notices(harness: &mut Harness) -> Vec<String> {
        harness
            .requests()
            .into_iter()
            .filter_map(|request| match request {
                HostRequest::Notice(NoticeRequest { message, .. }) => Some(message),
                HostRequest::Cancel(_)
                | HostRequest::Command(_)
                | HostRequest::Open(_)
                | HostRequest::Quit(_)
                | HostRequest::ReadInto(_)
                | HostRequest::Save(_)
                | HostRequest::Submit(_) => None,
            })
            .collect()
    }

    #[test]
    fn test_slash_and_n_search_forward_and_wrap_with_a_notice() {
        let mut harness = Harness::new("|foo x foo\nfoo");
        harness.keys("/ foo <cr>");
        assert_eq!(harness.mode(), Mode::Normal);
        assert_eq!(harness.marked(), "foo x |foo\nfoo");
        harness.keys("n");
        assert_eq!(harness.marked(), "foo x foo\n|foo");
        assert!(notices(&mut harness).is_empty());
        harness.keys("n");
        assert_eq!(harness.marked(), "|foo x foo\nfoo");
        assert_eq!(notices(&mut harness), [WRAPPED_TO_TOP]);
        harness.keys("N");
        assert_eq!(harness.marked(), "foo x foo\n|foo");
        assert_eq!(notices(&mut harness), [WRAPPED_TO_BOTTOM]);
        harness.keys("2n");
        assert_eq!(harness.marked(), "foo x |foo\nfoo", "a count wraps too");
    }

    #[test]
    fn test_question_mark_searches_backward_and_n_keeps_going_backward() {
        let mut harness = Harness::new("ab ab ab|");
        harness.keys("? ab <cr>");
        assert_eq!(harness.marked(), "ab ab |ab");
        harness.keys("n");
        assert_eq!(harness.marked(), "ab |ab ab");
        harness.keys("N");
        assert_eq!(harness.marked(), "ab ab |ab");
    }

    #[test]
    fn test_a_count_past_the_last_match_goes_around_as_many_times_as_it_takes() {
        // `/` lands on the second of the three; é keeps char and byte
        // offsets apart.
        assert_keys("|x é x x", "/ x <cr> 4 n", "x é x |x");
        assert_keys("|x é x x", "/ x <cr> 5 n", "|x é x x");
        assert_keys("|x é x x", "/ x <cr> 4 N", "|x é x x");
        assert_keys("x é |x x", "? x <cr> n", "x é x |x");
        assert_keys("x é x |x", "2 ? x <cr>", "|x é x x");
        assert_keys("é |x é", "/ x <cr>", "é |x é");
    }

    #[test]
    fn test_a_search_from_far_down_finds_what_one_from_the_top_would() {
        let text: String = (0..3000).map(|line| format!("é{line}\n")).collect();
        let line_after = |keys: &str| {
            let mut harness = Harness::new(&format!("|{text}"));
            harness.keys(keys);
            let cursor = harness.editor.view(harness.view).unwrap().cursor();
            line_of(harness.editor.document_of(harness.view), cursor)
        };
        // Within the lines first looked in, past them, and around the end.
        assert_eq!(line_after("2 5 0 1 G ? é 2 4 9 0 <cr>"), 2490);
        assert_eq!(line_after("2 5 0 1 G ? é 7 <cr>"), 799);
        assert_eq!(line_after("2 5 0 1 G ? é 7 $ <cr>"), 7);
        assert_eq!(line_after("2 5 0 1 G / é 7 $ <cr>"), 7);
        assert_eq!(line_after("2 5 0 1 G 2 / é 2 9 9 <cr>"), 2991);
    }

    #[test]
    fn test_a_pattern_across_lines_matches_as_it_does_from_the_top() {
        // From the top the matches are lines 1-2 and 3-4, never 2-3.
        assert_keys("a\n|a\na\na\nb", "/ a \\ n a <cr>", "a\na\n|a\na\nb");
        assert_keys("a\na\na\n|a\nb", "? a \\ s a <cr>", "a\na\n|a\na\nb");
        assert_keys("|b\nab", "/ \\ A a <cr>", "|b\nab");
        assert_keys("|b\nab", "d / [ ^ b ] a <cr>", "|\nab");
    }

    #[test]
    fn test_gn_and_g_n_reach_the_match_at_the_cursor_and_wrap() {
        assert_keys("é ab |ab ab", "/ zz <cr> / ab <cr> g g d g n", "é | ab ab");
        assert_keys("|é ab é ab é", "/ ab <cr> $ d g n", "é | é ab é");
        assert_keys("|é ab é ab é", "/ ab <cr> $ d g N", "é ab é | é");
        assert_keys("|é ab é ab é", "/ ab <cr> g g d g N", "é ab é | é");
    }

    #[test]
    fn test_case_options_change_how_a_typed_pattern_matches() {
        let find = |set: &str, pattern: &str| {
            let mut harness = Harness::new("|- AB ab Ab");
            harness.keys(&format!(": set SPC {set} <cr> / {pattern} <cr>"));
            harness.editor.view(harness.view).unwrap().cursor()
        };
        assert_eq!(find("scs", "ab"), 2, "any case");
        assert_eq!(find("scs", "Ab"), 8, "an uppercase letter is exact");
        assert_eq!(find("noscs", "Ab"), 2, "smart case off: any case");
        assert_eq!(find("noic", "ab"), 5, "exactly");
    }

    #[test]
    fn test_a_lowercase_pattern_ignores_case_and_an_uppercase_one_does_not() {
        assert_keys("|x Foo foo", "/ foo <cr>", "x |Foo foo");
        assert_keys("|x foo Foo", "/ Foo <cr>", "x foo |Foo");
        assert_keys("|x Foo 9", r"/ \d <cr>", "x Foo |9");
        assert_keys("|a-b", r"/ \W <cr>", "a|-b");
    }

    #[test]
    fn test_patterns_are_regular_expressions_and_an_empty_one_repeats_the_last() {
        assert_keys("|cat cot cut", "/ c[ou]t <cr>", "cat |cot cut");
        assert_keys("|cat cot cut", "/ c[ou]t <cr> / <cr>", "cat cot |cut");
        assert_keys("|a\nb", r"/ ^b <cr>", "a\n|b");
    }

    #[test]
    fn test_vim_word_boundaries_match_only_at_word_edges() {
        assert_keys("|cat concat cat", r"/ \<cat\> <cr>", "cat concat |cat");
        assert_keys("|cats concat", r"/ cat\> <cr>", "cats con|cat");
        assert_keys("|concat cats", r"/ \<cat <cr>", "concat |cats");
    }

    #[test]
    fn test_a_bad_or_unmatched_pattern_stays_put_and_cancels_the_operator() {
        let mut harness = Harness::new("a|bc");
        harness.keys("d / ( <cr>");
        assert_eq!(harness.mode(), Mode::Normal);
        assert_eq!(harness.marked(), "a|bc");
        let messages = notices(&mut harness);
        assert!(messages[0].starts_with("Invalid pattern ("), "{messages:?}");
        harness.keys("/ zz <cr>");
        assert_eq!(notices(&mut harness), ["Pattern not found: zz"]);
        harness.keys("x");
        assert_eq!(harness.marked(), "a|c");
    }

    #[test]
    fn test_star_and_hash_search_the_whole_word_under_the_cursor_exactly() {
        assert_keys("f|oo food Foo foo", "*", "foo food Foo |foo");
        assert_keys("foo food Foo f|oo", "#", "|foo food Foo foo");
        assert_keys("|  bar x bar", "*", "  bar x |bar");
        assert_keys("|foo bar foo", "* n", "|foo bar foo");
        let mut harness = Harness::new("ab |..");
        harness.keys("*");
        assert_eq!(notices(&mut harness), [NO_WORD]);
    }

    #[test]
    fn test_search_is_a_motion_after_an_operator_and_in_visual_mode() {
        assert_keys("|one two three", "d / th <cr>", "|three");
        assert_keys("|one two three", "c / two <cr> X <esc>", "|Xtwo three");
        assert_keys("|a x a x a", "2d / x <cr>", "|x a");
        assert_keys("|one two two", "d * ", "|one two two");
        let mut harness = Harness::new("|one two three");
        harness.keys("v / th <cr> d");
        assert_eq!(harness.marked(), "|hree");
    }

    #[test]
    fn test_matches_paint_in_the_search_style_and_the_prompt_paints_its_line() {
        let mut harness = Harness::new("|ab xab\nab");
        harness.editor.resize_view(harness.view, 8, 2);
        harness.keys("/ ab");
        let mut prompt = Surface::new(0, 0);
        let cursor = render_prompt(&harness.editor, harness.view, &mut prompt).unwrap();
        assert_eq!(prompt.row_text(0), "/ab     ");
        assert_eq!((cursor.column, cursor.row), (3, 0));
        harness.keys("<cr>");
        let mut surface = Surface::new(0, 0);
        render_view(&harness.editor, harness.view, &mut surface);
        let styles: Vec<_> = (0..7)
            .map(|column| surface.cell(column, 0).unwrap().style)
            .collect();
        let (hit, line) = (Style::SearchMatch, Style::CursorLine);
        // The match the search moved the cursor to stands apart.
        let here = Style::SearchCurrent;
        assert_eq!(styles, [hit, hit, line, line, here, here, line]);
        assert_eq!(surface.cell(0, 1).unwrap().style, Style::SearchMatch);
        render_prompt(&harness.editor, harness.view, &mut prompt);
        assert_eq!(prompt.row_text(0), "        ", "closed prompts paint blank");
    }

    #[test]
    fn test_a_search_paints_only_in_the_view_that_made_it_until_another_repeats_it() {
        let mut harness = Harness::new("|ab xab");
        let document = harness.editor.view(harness.view).unwrap().document();
        let second = harness.editor.new_view(document).unwrap();
        for view in [harness.view, second] {
            harness.editor.resize_view(view, 8, 1);
        }
        let first_cell = |editor: &Editor, view| {
            let mut surface = Surface::new(0, 0);
            render_view(editor, view, &mut surface);
            surface.cell(0, 0).unwrap().style
        };
        harness.keys("/ ab <cr>");
        assert_eq!(
            first_cell(&harness.editor, harness.view),
            Style::SearchMatch
        );
        assert_ne!(first_cell(&harness.editor, second), Style::SearchMatch);
        assert!(
            harness.editor.search_count(second).is_none(),
            "no count there"
        );

        harness
            .editor
            .run_command(second, "next_match", None)
            .unwrap();
        assert_eq!(first_cell(&harness.editor, second), Style::SearchMatch);
        assert_ne!(
            first_cell(&harness.editor, harness.view),
            Style::SearchMatch,
            "moved to the view that repeated it"
        );
    }

    #[test]
    fn test_typing_a_search_moves_to_its_match_and_escape_goes_back() {
        let mut harness = Harness::new("|one two\nthree two");
        harness.keys("/ t w");
        assert_eq!(harness.marked(), "one |two\nthree two", "while typing");
        harness.keys("o x");
        assert_eq!(harness.marked(), "|one two\nthree two", "no match, back");
        harness.keys("<bs> <esc>");
        assert_eq!(harness.marked(), "|one two\nthree two", "Escape goes back");
        harness.keys("? t w o <cr>");
        assert_eq!(harness.marked(), "one two\nthree |two", "one jump, not two");
        harness.keys("g g d / t w <cr>");
        assert_eq!(
            harness.marked(),
            "|two\nthree two",
            "the operator starts at the cursor"
        );
    }

    #[test]
    fn test_incremental_search_can_be_turned_off() {
        let options = EditorOptions {
            incremental_search: false,
            ..EditorOptions::default()
        };
        let mut harness = Harness::with_options("|one two", options);
        harness.keys("/ t w");
        assert_eq!(harness.marked(), "|one two");
    }

    #[test]
    fn test_literal_search_finds_the_text_as_typed_and_colon_s_reuses_it() {
        let options = EditorOptions {
            literal_search: true,
            ..EditorOptions::default()
        };
        let mut harness = Harness::with_options("|abc a.c (A.C)", options);
        harness.keys("/ a . c");
        assert_eq!(harness.marked(), "abc |a.c (A.C)", "followed as typed");
        harness.keys("<cr> n");
        assert_eq!(harness.marked(), "abc a.c (|A.C)", "smart case");
        harness.keys(": s//x/g <cr>");
        assert_eq!(harness.marked(), "|abc x (x)");
        harness.keys("/ ( <cr>");
        assert_eq!(harness.marked(), "abc x |(x)", "no notice of a bad pattern");
    }

    #[test]
    fn test_gn_selects_or_acts_on_the_next_match_and_dot_repeats_cgn() {
        let mut harness = Harness::new("|ab x ab y ab");
        harness.keys("/ a b <cr> g g g n");
        assert_eq!(harness.mode(), Mode::Visual);
        harness.keys("<esc> 0 c g n X <esc>");
        assert_eq!(
            harness.marked(),
            "|X x ab y ab",
            "the match under the cursor"
        );
        harness.keys(". .");
        assert_eq!(harness.marked(), "X x X y |X", "each next match");
        let mut harness = Harness::new("ab x a|b");
        harness.keys("/ a b <cr> $ d g N");
        assert_eq!(
            harness.marked(),
            "ab x| ",
            "back to the match under the cursor"
        );
        let mut harness = Harness::new("|ab x ab");
        harness.keys("/ a b <cr> g g v g n g n d");
        assert_eq!(
            harness.marked(),
            "|",
            "the selection stretched to the next match"
        );
    }

    #[test]
    fn test_the_search_count_is_the_match_at_or_before_the_cursor_of_all() {
        let mut harness = Harness::new("|ab ab ab");
        let count = |harness: &Harness| {
            let count = harness.editor.search_count(harness.view)?;
            Some((count.current, count.total))
        };
        assert_eq!(count(&harness), None, "nothing searched yet");
        harness.keys("/ a b <cr>");
        assert_eq!(count(&harness), Some((2, 3)));
        harness.keys("n n");
        assert_eq!(count(&harness), Some((1, 3)), "wrapped to the first");
        harness.keys("x");
        assert_eq!(count(&harness), Some((0, 2)), "counted again once edited");
        harness.keys("u");
        assert_eq!(count(&harness), Some((1, 3)));
        harness.keys("/ b");
        assert_eq!(count(&harness), Some((1, 3)), "the pattern being typed");
        harness.keys("x");
        assert_eq!(count(&harness), Some((0, 0)), "bx matches nothing");
        harness.keys("<esc> : n o h <cr>");
        assert_eq!(count(&harness), None, "hidden matches are not counted");
    }

    #[test]
    fn test_the_shown_search_is_the_one_typed_else_the_one_painted() {
        let mut harness = Harness::new("|ab ab ab");
        let shown = |harness: &Harness| {
            let shown = harness.editor.shown_search(harness.view)?;
            Some((shown.pattern, shown.is_backward))
        };
        assert_eq!(shown(&harness), None, "nothing searched yet");
        harness.keys("? a");
        assert_eq!(shown(&harness), Some(("a".into(), true)), "as it is typed");
        harness.keys("b <cr>");
        assert_eq!(shown(&harness), Some(("ab".into(), true)), "painted");
        harness.editor.hide_search();
        assert_eq!(shown(&harness), None, "hidden, as :noh hides it");
        harness.keys("n");
        assert_eq!(
            shown(&harness),
            Some(("ab".into(), true)),
            "n shows it again"
        );
    }
}

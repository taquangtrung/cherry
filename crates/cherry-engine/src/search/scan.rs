//! Finding the matches of a compiled pattern in a document: the count-th
//! one from a place, the nearest one, those of a line, and how many there
//! are. A scan starts near where it looks from when the pattern allows, and
//! only the match found is turned from byte offsets into char offsets, the
//! slow part of reading one.

use std::cell::RefCell;
use std::ops::Range;

use regex::Regex;

use crate::document::{Document, line_of, start_of_line};
use crate::editor::DocumentId;

use super::pattern::stays_in_line;
use super::{Direction, SearchCount};

// ========================================================================
// Constants
// ========================================================================

/// The lines above the cursor's a backward search looks in first.
const NEARBY_LINES: usize = 256;

/// How many times further up it looks each time it finds too few.
const NEARBY_GROWTH: usize = 8;

/// The most matches a search count counts before it stops.
const MAX_SEARCH_COUNT: usize = 9999;

// ========================================================================
// Data Structures
// ========================================================================

/// Counts the matches of one pattern, keeping where they are until the text
/// changes, so asking again as the cursor moves scans nothing.
#[derive(Clone, Debug, Default)]
pub(crate) struct MatchCounter {
    /// What it counted last.
    counted: RefCell<Option<CountedMatches>>,
}

/// The matches of a pattern in one version of a document.
#[derive(Clone, Debug)]
struct CountedMatches {
    /// Whether there are more than were counted.
    is_capped: bool,
    /// The text they are in.
    source: TextVersion,
    /// The byte offset each starts at, in order.
    starts: Vec<usize>,
}

/// One version of a document's text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct TextVersion {
    /// The document.
    pub document: DocumentId,
    /// Its version, raised by every change.
    pub version: u64,
}

/// A pattern being looked for in a document.
struct Scan<'a> {
    /// The document.
    document: &'a Document,
    /// Whether the pattern never matches across lines, so scanning from any
    /// line's start finds the matches scanning from the top does.
    is_in_line: bool,
    /// The pattern.
    regex: &'a Regex,
    /// Whether matches of no text are passed over.
    skips_empty: bool,
    /// The document's text.
    text: String,
}

// ========================================================================
// CountedMatches Implementations
// ========================================================================

impl CountedMatches {
    /// The matches of `regex` in `document`, at `source`.
    fn of(regex: &Regex, document: &Document, source: TextVersion) -> Self {
        let text = document.to_string();
        let mut found = regex.find_iter(&text).map(|found| found.start());
        let starts = found.by_ref().take(MAX_SEARCH_COUNT).collect();
        Self {
            is_capped: found.next().is_some(),
            source,
            starts,
        }
    }
}

// ========================================================================
// MatchCounter Implementations
// ========================================================================

impl MatchCounter {
    /// How many matches `regex`, always the same for one counter, has in
    /// `document`, now at `source`, and which the char offset `cursor` is on
    /// or last passed.
    pub(super) fn count(
        &self,
        regex: &Regex,
        document: &Document,
        source: TextVersion,
        cursor: usize,
    ) -> SearchCount {
        let mut counted = self.counted.borrow_mut();
        let matches = match counted.take().filter(|counted| counted.source == source) {
            Some(current) => counted.insert(current),
            None => counted.insert(CountedMatches::of(regex, document, source)),
        };
        let cursor = document.char_to_byte(cursor.min(document.len_chars()));
        SearchCount {
            current: matches.starts.partition_point(|start| *start <= cursor),
            is_capped: matches.is_capped,
            total: matches.starts.len(),
        }
    }
}

// ========================================================================
// Scan Implementations
// ========================================================================

impl<'a> Scan<'a> {
    /// A scan of `document` for `regex`.
    fn new(document: &'a Document, regex: &'a Regex) -> Self {
        Self {
            document,
            is_in_line: stays_in_line(regex.as_str()),
            regex,
            skips_empty: false,
            text: document.to_string(),
        }
    }

    /// This scan passing over matches of no text.
    fn skipping_empty(self) -> Self {
        Self {
            skips_empty: true,
            ..self
        }
    }

    /// The byte ranges of the matches from line `line` on, scanning from
    /// the top when the pattern may match across lines.
    fn matches_from(&self, line: usize) -> impl Iterator<Item = Range<usize>> {
        let line = if self.is_in_line { line } else { 0 };
        let start = self
            .document
            .char_to_byte(start_of_line(self.document, line));
        self.regex
            .find_iter(&self.text[start..])
            .map(move |found| start + found.start()..start + found.end())
            .filter(|range| !(self.skips_empty && range.is_empty()))
    }

    /// The count-th match back from the last one `is_before` holds for, as
    /// it does for every match up to some place on line `line` and none
    /// after it. Looks further and further up until it finds enough.
    fn nth_before(
        &self,
        line: usize,
        count: usize,
        is_before: impl Fn(&Range<usize>) -> bool,
    ) -> Option<Range<usize>> {
        let mut reach = NEARBY_LINES;
        loop {
            let first = line.saturating_sub(reach);
            let mut before: Vec<_> = self.matches_from(first).take_while(&is_before).collect();
            if let Some(index) = before.len().checked_sub(count) {
                return Some(before.swap_remove(index));
            }
            if first == 0 || !self.is_in_line {
                return None;
            }
            reach = reach.saturating_mul(NEARBY_GROWTH);
        }
    }
}

// ========================================================================
// Functions
// ========================================================================

/// The char ranges of the non-empty matches of `regex` in `text`, a line.
pub(crate) fn line_matches(regex: &Regex, text: &str) -> Vec<(usize, usize)> {
    regex
        .find_iter(text)
        .filter(|found| !found.is_empty())
        .map(|found| {
            let start = text[..found.start()].chars().count();
            (start, start + found.as_str().chars().count())
        })
        .collect()
}

/// The char range of the non-empty match of `regex` in `document` at
/// `cursor` or the nearest going `direction`, wrapping around; `past` is how
/// far beyond the cursor the match must reach.
pub(super) fn nearest_match(
    document: &Document,
    regex: &Regex,
    direction: Direction,
    cursor: usize,
    past: usize,
) -> Option<Range<usize>> {
    let scan = Scan::new(document, regex).skipping_empty();
    let line = line_of(document, cursor);
    let found = match direction {
        Direction::Backward => cursor
            .checked_sub(past)
            .map(|limit| document.char_to_byte(limit))
            .and_then(|limit| scan.nth_before(line, 1, |range| range.start <= limit))
            .or_else(|| scan.nth_before(line_of(document, document.len_chars()), 1, |_| true)),
        Direction::Forward => {
            let limit = document.char_to_byte(cursor + past);
            scan.matches_from(line)
                .find(|range| range.end > limit)
                .or_else(|| scan.matches_from(0).next())
        }
    }?;
    Some(document.byte_to_char(found.start)..document.byte_to_char(found.end))
}

/// The char offset of the count-th match of `regex` in `document` going
/// `direction` from `from`, and whether finding it wrapped past an end;
/// `None` when nothing matches.
pub(super) fn nth_match(
    document: &Document,
    regex: &Regex,
    direction: Direction,
    count: Option<usize>,
    from: usize,
) -> Option<(usize, bool)> {
    let scan = Scan::new(document, regex);
    let count = count.unwrap_or(1).max(1);
    let line = line_of(document, from);
    let from = document.char_to_byte(from);
    let found = match direction {
        Direction::Backward => scan.nth_before(line, count, |range| range.start < from),
        Direction::Forward => scan
            .matches_from(line)
            .filter(|range| range.start > from)
            .nth(count - 1),
    };
    if let Some(found) = found {
        return Some((document.byte_to_char(found.start), false));
    }
    let starts: Vec<usize> = scan.matches_from(0).map(|range| range.start).collect();
    let total = starts.len();
    if total == 0 {
        return None;
    }
    // How many more matches to go once at the end the search wraps past, 0
    // for the first one there; fewer than `count` were left before it.
    let index = match direction {
        Direction::Backward => {
            let left = starts.partition_point(|start| *start < from);
            total - 1 - (count - left - 1) % total
        }
        Direction::Forward => {
            let left = total - starts.partition_point(|start| *start <= from);
            (count - left - 1) % total
        }
    };
    Some((document.byte_to_char(starts[index]), true))
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Editor;
    use crate::options::EditorOptions;
    use crate::search::pattern::{CaseRule, compile};

    /// Runs `check` on a document of many short lines, wide characters and
    /// blank lines among them, for patterns that do and do not stay in a
    /// line, with every match's char range from one scan of the whole text.
    fn each_pattern(check: impl Fn(&Document, &Regex, &[Range<usize>])) {
        let text: String = (0..700)
            .map(|line| match line % 7 {
                0 => "\n".to_string(),
                1 => format!("é{line} ab\n"),
                _ => format!("中{line}\n"),
            })
            .collect();
        let mut editor = Editor::new(EditorOptions::default());
        let id = editor.open_document(&text);
        let document = editor.document(id).unwrap();
        for pattern in ["ab", "^", "$", "é1", "é1\\b", "x*", "b\\n", "[^a]b", "zz"] {
            let regex = compile(pattern, CaseRule::Exact).unwrap();
            let all: Vec<_> = regex
                .find_iter(&text)
                .map(|found| {
                    let start = text[..found.start()].chars().count();
                    start..start + found.as_str().chars().count()
                })
                .collect();
            check(document, &regex, &all);
        }
    }

    #[test]
    fn test_the_count_th_match_is_the_one_a_scan_of_the_whole_text_gives() {
        each_pattern(|document, regex, all| {
            let len = document.len_chars();
            for from in [0, 1, len / 2, len / 2 + 3, len - 1, len] {
                for count in [1, 2, 90, 1501] {
                    let after: Vec<_> = all.iter().filter(|range| range.start > from).collect();
                    let before: Vec<_> = all.iter().filter(|range| range.start < from).collect();
                    // Walk the matches one at a time, as pressing `n` does.
                    let forward = after.iter().copied().chain(all.iter().cycle());
                    let backward = before.iter().rev().copied().chain(all.iter().rev().cycle());
                    let nth = |direction| nth_match(document, regex, direction, Some(count), from);
                    let expect =
                        |left: usize, mut walk: Box<dyn Iterator<Item = &Range<usize>> + '_>| {
                            (!all.is_empty())
                                .then(|| (walk.nth(count - 1).unwrap().start, count > left))
                        };
                    let place = format!("{regex} from {from} count {count}");
                    let expected = expect(after.len(), Box::new(forward));
                    assert_eq!(nth(Direction::Forward), expected, "{place}");
                    let expected = expect(before.len(), Box::new(backward));
                    assert_eq!(nth(Direction::Backward), expected, "back, {place}");
                }
            }
        });
    }

    #[test]
    fn test_the_nearest_match_is_the_one_a_scan_of_the_whole_text_gives() {
        each_pattern(|document, regex, all| {
            let all: Vec<_> = all.iter().filter(|range| !range.is_empty()).collect();
            let len = document.len_chars();
            for cursor in [0, 1, len / 2, len / 2 + 3, len - 2] {
                for past in [0, 1] {
                    let nearest =
                        |direction| nearest_match(document, regex, direction, cursor, past);
                    let ahead = all.iter().find(|range| range.end > cursor + past);
                    let ahead = ahead.or(all.first()).copied().cloned();
                    let place = format!("{regex} at {cursor} past {past}");
                    assert_eq!(nearest(Direction::Forward), ahead, "{place}");
                    let behind = all.iter().rfind(|range| range.start + past <= cursor);
                    let behind = behind.or(all.last()).copied().cloned();
                    assert_eq!(nearest(Direction::Backward), behind, "back, {place}");
                }
            }
        });
    }
}

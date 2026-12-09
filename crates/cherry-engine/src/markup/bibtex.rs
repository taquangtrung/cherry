//! Tidying a BibTeX file, as commands [`register_bibtex_commands`] adds to
//! an editor (with no keys): `sort_entries_by_key_asc` and
//! `sort_entries_by_key_desc` sort its entries by their keys, ignoring
//! case, and `sort_entries_by_year_asc` and `sort_entries_by_year_desc`
//! by their `year` fields, the entries with none last, then by key.
//!
//! Each entry takes along the text above it (a comment, blank lines); the
//! text before the first entry, `@string`, `@preamble`, and `@comment`
//! entries stay first, in their order.

use std::cmp::Ordering;

use crate::{CommandContext, CommandError, CommandInfo, Edit, Editor};

use super::style::state;

// ========================================================================
// Constants
// ========================================================================

/// The languages the commands work in, by the names hosts give them.
const BIBTEX: &[&str] = &["bibtex"];

/// The entry types that are no references, kept first.
const SPECIAL_TYPES: [&str; 3] = ["comment", "preamble", "string"];

/// The field the year sorts read.
const YEAR_FIELD: &str = "year";

/// What a command runs.
type Run = fn(&mut CommandContext<'_>);

/// Each command: its description and what it runs.
const COMMANDS: &[(CommandInfo, Run)] = &[
    (
        CommandInfo::new(
            "sort_entries_by_key_asc",
            "BibTeX: Sort Entries by Key Ascending",
        )
        .languages(BIBTEX),
        |cx| sort(cx, SortBy::Key, false),
    ),
    (
        CommandInfo::new(
            "sort_entries_by_key_desc",
            "BibTeX: Sort Entries by Key Descending",
        )
        .languages(BIBTEX),
        |cx| sort(cx, SortBy::Key, true),
    ),
    (
        CommandInfo::new(
            "sort_entries_by_year_asc",
            "BibTeX: Sort Entries by Year Ascending",
        )
        .languages(BIBTEX),
        |cx| sort(cx, SortBy::Year, false),
    ),
    (
        CommandInfo::new(
            "sort_entries_by_year_desc",
            "BibTeX: Sort Entries by Year Descending",
        )
        .languages(BIBTEX),
        |cx| sort(cx, SortBy::Year, true),
    ),
];

// ========================================================================
// Data Structures
// ========================================================================

/// What entries are sorted by.
#[derive(Clone, Copy)]
enum SortBy {
    /// Their keys.
    Key,
    /// Their years, then their keys.
    Year,
}

/// One entry and the text above it.
struct Entry {
    /// Its key, lowercased.
    key: String,
    /// Whether it is a `@string`, `@preamble`, or `@comment`.
    special: bool,
    /// Its text and the text above it, up to the next entry's.
    text: String,
    /// Its `year` field, when it has a number there.
    year: Option<u32>,
}

// ========================================================================
// Functions
// ========================================================================

/// Registers the BibTeX commands the module docs list in `editor`, with
/// no keys. Fails when one of their ids is taken, as when called twice.
pub fn register_bibtex_commands(editor: &mut Editor) -> Result<(), CommandError> {
    for (info, run) in COMMANDS {
        editor.register_described_command(info, *run)?;
    }
    Ok(())
}

/// Sorts the entries of the document by `by`, Z to A when `descending`,
/// as one edit, the cursor to the start.
fn sort(cx: &mut CommandContext<'_>, by: SortBy, descending: bool) {
    let Some((document, _)) = state(cx) else {
        return;
    };
    let text = document.slice(0..document.len_chars());
    let (head, mut entries) = entries(&text);
    let order = |a: &Entry, b: &Entry| {
        let order = match by {
            SortBy::Key => a.key.cmp(&b.key),
            SortBy::Year => match (a.year, b.year) {
                (Some(a), Some(b)) if descending => b.cmp(&a),
                (Some(a), Some(b)) => a.cmp(&b),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            }
            .then_with(|| a.key.cmp(&b.key)),
        };
        match (by, descending) {
            (SortBy::Key, true) => order.reverse(),
            _ => order,
        }
    };
    entries.sort_by(|a, b| b.special.cmp(&a.special).then_with(|| order(a, b)));
    let sorted: String = entries.iter().map(|entry| entry.text.as_str()).collect();
    let sorted = format!("{head}{}", with_break(&sorted, text.ends_with('\n')));
    if sorted != text {
        let len = document.len_chars();
        cx.editor
            .apply_edits(cx.view, vec![Edit::new(0..len, sorted)]);
        cx.editor.set_cursor(cx.view, 0);
    }
}

/// The text before the first entry of `text` and its entries, each with
/// the text above it and a line break after it.
fn entries(text: &str) -> (&str, Vec<Entry>) {
    let starts: Vec<usize> = text
        .match_indices('@')
        .map(|(at, _)| at)
        .filter(|at| {
            text[..*at]
                .rsplit('\n')
                .next()
                .is_some_and(|before| before.trim().is_empty())
        })
        .collect();
    let Some(first) = starts.first() else {
        return (text, Vec::new());
    };
    let mut entries = Vec::new();
    let mut from = *first;
    for (index, start) in starts.iter().enumerate() {
        let end = entry_end(text, *start);
        let next = starts.get(index + 1).copied();
        // The text after an entry up to the next goes with the next,
        // from the line after the entry's end.
        let until = match next {
            Some(next) => text[end..next].find('\n').map_or(next, |at| end + at + 1),
            None => text.len(),
        };
        entries.push(entry(&text[from..until], *start - from));
        from = until;
    }
    (&text[..*first], entries)
}

/// The entry whose `@` is at `at` in `text`, its text above it before.
fn entry(text: &str, at: usize) -> Entry {
    let body = &text[at + 1..];
    let kind: String = body
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .collect::<String>()
        .to_lowercase();
    let key = body
        .split_once(['{', '('])
        .map(|(_, rest)| {
            rest.split(',')
                .next()
                .unwrap_or_default()
                .trim()
                .to_lowercase()
        })
        .unwrap_or_default();
    Entry {
        key,
        special: SPECIAL_TYPES.contains(&kind.as_str()),
        text: with_break(text, true),
        year: year(body),
    }
}

/// The number in the `year` field of `body`, an entry's text.
fn year(body: &str) -> Option<u32> {
    let lower = body.to_lowercase();
    let mut search = 0;
    while let Some(found) = lower[search..].find(YEAR_FIELD) {
        let at = search + found;
        search = at + YEAR_FIELD.len();
        let before = lower[..at].chars().next_back();
        if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let Some(value) = lower[search..].trim_start().strip_prefix('=') else {
            continue;
        };
        let digits: String = value
            .trim_start_matches([' ', '\t', '{', '"'])
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        return digits.parse().ok();
    }
    None
}

/// Where the entry whose `@` is at `start` in `text` ends: past the
/// bracket closing its first, or the text's end.
fn entry_end(text: &str, start: usize) -> usize {
    let mut depth = 0usize;
    for (offset, c) in text[start..].char_indices() {
        match c {
            '{' | '(' => depth += 1,
            '}' | ')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return start + offset + c.len_utf8();
                }
            }
            _ => {}
        }
    }
    text.len()
}

/// `text` ending in one line break when `wanted`, else in none.
fn with_break(text: &str, wanted: bool) -> String {
    let trimmed = text.trim_end_matches('\n');
    match wanted {
        true => format!("{trimmed}\n"),
        false => trimmed.to_string(),
    }
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use crate::{Editor, EditorOptions};

    use super::*;

    /// The text of `text` after running the command `id`.
    fn ran(text: &str, id: &str) -> String {
        let mut editor = Editor::new(EditorOptions::default());
        register_bibtex_commands(&mut editor).unwrap();
        let document = editor.open_document(text);
        let view = editor.new_view(document).unwrap();
        editor.run_command(view, id, None).unwrap();
        editor.document(document).unwrap().to_string()
    }

    const FILE: &str = "% refs\n@string{j = \"J\"}\n\n@article{Zed,\n  year = {2001},\n}\n\n% old one\n@book{alpha, title={A {B}}, year=1999}\n@misc{mid}\n";

    #[test]
    fn test_entries_sort_by_key_with_their_comments_and_specials_first() {
        assert_eq!(
            ran(FILE, "sort_entries_by_key_asc"),
            "% refs\n@string{j = \"J\"}\n\n% old one\n@book{alpha, title={A {B}}, year=1999}\n@misc{mid}\n\n@article{Zed,\n  year = {2001},\n}\n"
        );
        assert!(
            ran(FILE, "sort_entries_by_key_desc")
                .ends_with("@book{alpha, title={A {B}}, year=1999}\n")
        );
    }

    #[test]
    fn test_entries_sort_by_year_with_the_yearless_last() {
        let sorted = ran(FILE, "sort_entries_by_year_desc");
        let keys: Vec<usize> = ["Zed", "alpha", "mid"]
            .iter()
            .map(|key| sorted.find(key).unwrap())
            .collect();
        assert!(keys[0] < keys[1] && keys[1] < keys[2], "{sorted}");
        let sorted = ran(FILE, "sort_entries_by_year_asc");
        assert!(sorted.find("alpha") < sorted.find("Zed"), "{sorted}");
    }
}

//! The tag text objects: after an operator or in a visual mode, `it` is the
//! text between the tags of the XML or HTML element around the cursor, and
//! `at` the element with its tags, as in Vim.
//!
//! The cursor may be anywhere in the element, its tags included, and a
//! count picks an outer element. Tag names match whatever their case. A tag
//! left open (`<br>`), one that closes itself (`<br/>`), and one inside a
//! comment open no element. A `>` inside a quoted attribute or inside
//! braces, as JSX writes, does not end its tag.

use std::ops::Range;

use super::command::CommandContext;
use super::document::Document;
use super::operator::Operand;
use super::text_object::{Growth, Reach, select_object};

// ========================================================================
// Constants
// ========================================================================

/// The most chars a tag may take, so a `<` that opens none (a comparison)
/// is not followed far.
const MAX_TAG_CHARS: usize = 10_000;

/// What opens a comment.
const COMMENT_OPEN: &str = "<!--";

/// What closes a comment.
const COMMENT_CLOSE: &str = "-->";

// ========================================================================
// Data Structures
// ========================================================================

/// A tag of the text.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Tag {
    /// The chars it takes, with its angle brackets.
    chars: Range<usize>,
    /// What it does.
    kind: TagKind,
    /// Its name, in lowercase.
    name: String,
}

/// What a tag does.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TagKind {
    /// `</a>`: ends an element.
    Close,
    /// `<a/>`: is an element whole.
    Empty,
    /// `<a>`: starts an element.
    Open,
}

// ========================================================================
// Functions
// ========================================================================

/// `at`: the element around the cursor, with its tags.
pub(crate) fn around_tag(cx: &mut CommandContext<'_>) {
    tags(cx, Reach::Around);
}

/// `it`: what is between the tags of the element around the cursor.
pub(crate) fn inner_tag(cx: &mut CommandContext<'_>) {
    tags(cx, Reach::Inner);
}

/// Selects or operates on the element around the cursor, by `reach`.
fn tags(cx: &mut CommandContext<'_>, reach: Reach) {
    let find =
        move |document: &Document, at: usize, count: usize| tag_object(document, at, count, reach);
    select_object(cx, &find, Growth::Enclosing);
}

/// The object of the `count`-th element around `at`, counted outward.
fn tag_object(document: &Document, at: usize, count: usize, reach: Reach) -> Option<Operand> {
    let text: Vec<char> = document.rope().chars().collect();
    let mut open: Vec<Tag> = Vec::new();
    let mut outward = 0;
    let mut from = 0;
    while let Some(tag) = next_tag(&text, from) {
        from = tag.chars.end;
        match tag.kind {
            TagKind::Empty => {}
            TagKind::Open => open.push(tag),
            TagKind::Close => {
                let Some(index) = open.iter().rposition(|open| open.name == tag.name) else {
                    continue;
                };
                // The tags opened since were never closed.
                let opening = open[index].chars.clone();
                open.truncate(index);
                if !(opening.start..tag.chars.end).contains(&at) {
                    continue;
                }
                outward += 1;
                if outward == count {
                    return Some(Operand::Charwise(match reach {
                        Reach::Around => opening.start..tag.chars.end,
                        Reach::Inner => opening.end..tag.chars.start,
                    }));
                }
            }
        }
    }
    None
}

/// The first tag of `text` at or after `from`, comments passed over.
fn next_tag(text: &[char], from: usize) -> Option<Tag> {
    let mut at = from;
    while at < text.len() {
        if text[at] != '<' {
            at += 1;
        } else if starts_with(&text[at..], COMMENT_OPEN) {
            let body = at + COMMENT_OPEN.len();
            at = (body..text.len())
                .find(|end| starts_with(&text[*end..], COMMENT_CLOSE))
                .map_or(body, |end| end + COMMENT_CLOSE.len());
        } else if let Some(tag) = tag_at(text, at) {
            return Some(tag);
        } else {
            at += 1;
        }
    }
    None
}

/// The tag whose `<` is at `start` of `text`; `None` when none starts there.
fn tag_at(text: &[char], start: usize) -> Option<Tag> {
    let closes = text.get(start + 1) == Some(&'/');
    let name_start = start + 1 + usize::from(closes);
    if !text.get(name_start)?.is_alphabetic() {
        return None;
    }
    let is_name = |c: &&char| !c.is_whitespace() && !matches!(c, '/' | '<' | '>');
    let name: String = text[name_start..].iter().take_while(is_name).collect();
    let mut quote = None;
    let mut depth = 0_usize;
    let limit = text.len().min(start + MAX_TAG_CHARS);
    for at in name_start + name.chars().count()..limit {
        let c = text[at];
        match (quote, c) {
            (Some(open), _) if c == open => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '{') => depth += 1,
            (None, '}') => depth = depth.saturating_sub(1),
            (None, '>') if depth == 0 => {
                let kind = match (closes, text[at - 1]) {
                    (true, _) => TagKind::Close,
                    (false, '/') => TagKind::Empty,
                    (false, _) => TagKind::Open,
                };
                return Some(Tag {
                    chars: start..at + 1,
                    kind,
                    name: name.to_lowercase(),
                });
            }
            (None, '<') if depth == 0 => return None,
            (None, _) => {}
        }
    }
    None
}

/// Whether `text` starts with `prefix`.
fn starts_with(text: &[char], prefix: &str) -> bool {
    let mut chars = text.iter();
    prefix.chars().all(|c| chars.next() == Some(&c))
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use crate::testing::assert_keys;

    #[test]
    fn test_tag_objects_take_the_inside_or_the_element_and_a_count_goes_out() {
        assert_keys("<a>o|ne</a> x", "d i t", "<a>|</a> x");
        assert_keys("x <a>o|ne</a> y", "d a t", "x | y");
        assert_keys("<a><b>o|ne</b> two</a>", "d 2 i t", "<a>|</a>");
        assert_keys("<a><b>one</b> t|wo</a>", "d i t", "<a>|</a>");
        assert_keys("<|a>one</a>", "c i t x <esc>", "<a>|x</a>");
        assert_keys("<a>one</|a>", "d i t", "<a>|</a>");
        assert_keys("<p>\n  o|ne\n</p>", "d i t", "<p>|</p>");
        assert_keys("<a>|</a>", "c i t x <esc>", "<a>|x</a>");
        assert_keys("no |tag < here", "d i t", "no |tag < here");
    }

    #[test]
    fn test_only_tags_that_pair_up_make_an_element() {
        assert_keys("<p>a<br>b|c<img/>d</P>", "d i t", "<p>|</P>");
        assert_keys("<a>o|ne<!-- </a> --> two</a>", "d i t", "<a>|</a>");
        assert_keys(
            "<a x=\"b>c\" y={() => 1}>o|ne</a>",
            "d i t",
            "<a x=\"b>c\" y={() => 1}>|</a>",
        );
        assert_keys("<div><div>a</div>b|c</div>", "d i t", "<div>|</div>");
        assert_keys("<a>if x < 1 t|hen</a>", "d i t", "<a>|</a>");
    }

    #[test]
    fn test_tag_objects_select_in_visual_mode_and_go_out_when_typed_again() {
        assert_keys("<a>x<b>o|ne</b></a>", "v i t d", "<a>x<b>|</b></a>");
        assert_keys("<a>x<b>o|ne</b></a>", "v i t i t d", "<a>|</a>");
        assert_keys("<a>x<b>o|ne</b></a>", "v a t d", "<a>x|</a>");
    }
}

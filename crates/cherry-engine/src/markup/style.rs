//! Writing in a markup language, one command for every language that has
//! the thing, as commands [`register_style_commands`] adds to an editor
//! (with no keys; bind the ones wanted with [`Editor::bind`]):
//!
//! - `toggle_bold`, `toggle_italic`, `toggle_code`, `toggle_math`, and
//!   `toggle_strikethrough` wrap the selection, or the word under the
//!   cursor, in the document's markup for it (`**` in Markdown,
//!   `\textbf{…}` in LaTeX), or unwrap the span the cursor is in. With
//!   neither, they type an empty pair and leave the cursor in it.
//! - `toggle_latex_emph`, `toggle_latex_sans`, and
//!   `toggle_latex_small_caps` do the same with the styles only LaTeX has.
//! - `insert_link` makes the selection, or the word under the cursor, a
//!   link, and leaves the cursor in Insert mode where its address goes.
//! - `word_count` says how many words the selection, or the document,
//!   holds: its prose, without the markup's commands, tags, code, and math.
//!
//! The markup is the document's by its name's extension
//! ([`Markup::from_extension`]); a style command in a document with no
//! markup, or whose markup has no such style, says so and changes nothing.

use std::ops::Range;

use crate::{
    CommandContext, CommandError, CommandInfo, Document, Edit, Editor, HostRequest, Mode,
    NoticeLevel, NoticeRequest, Position,
};

// ========================================================================
// Constants
// ========================================================================

/// The languages a style command works in, by the names hosts give them.
const MARKUP_LANGUAGES: &[&str] = &["html", "latex", "markdown", "org", "typst"];

/// What a command runs.
type Run = fn(&mut CommandContext<'_>);

/// Each command: its description and what it runs.
const COMMANDS: &[(CommandInfo, Run)] = &[
    (
        CommandInfo::new("insert_link", "Markup: Insert Link").languages(MARKUP_LANGUAGES),
        insert_link,
    ),
    (
        CommandInfo::new("toggle_latex_emph", "LaTeX: Toggle Emphasis").languages(&["latex"]),
        toggle_emphasis,
    ),
    (
        CommandInfo::new("toggle_latex_sans", "LaTeX: Toggle Sans Serif").languages(&["latex"]),
        toggle_sans_serif,
    ),
    (
        CommandInfo::new("toggle_latex_small_caps", "LaTeX: Toggle Small Caps")
            .languages(&["latex"]),
        toggle_small_caps,
    ),
    (
        CommandInfo::new("toggle_bold", "Markup: Toggle Bold").languages(MARKUP_LANGUAGES),
        toggle_bold,
    ),
    (
        CommandInfo::new("toggle_code", "Markup: Toggle Code").languages(MARKUP_LANGUAGES),
        toggle_code,
    ),
    (
        CommandInfo::new("toggle_italic", "Markup: Toggle Italic").languages(MARKUP_LANGUAGES),
        toggle_italic,
    ),
    (
        CommandInfo::new("toggle_math", "Markup: Toggle Math").languages(MARKUP_LANGUAGES),
        toggle_math,
    ),
    (
        CommandInfo::new("toggle_strikethrough", "Markup: Toggle Strikethrough")
            .languages(MARKUP_LANGUAGES),
        toggle_strikethrough,
    ),
    (
        CommandInfo::new("word_count", "File: Word Count"),
        word_count,
    ),
];

/// The command that enters Insert mode, for a link's address.
const ENTER_INSERT: &str = "insert_before_cursor";

/// The LaTeX commands whose braced argument is a name, never prose: an
/// environment, a label, a key, a file.
const LATEX_NAME_ARGUMENTS: [&str; 11] = [
    "begin",
    "cite",
    "documentclass",
    "end",
    "eqref",
    "include",
    "input",
    "label",
    "ref",
    "usepackage",
    "includegraphics",
];

// ========================================================================
// Data Structures
// ========================================================================

/// A markup language the style commands write.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Markup {
    /// HTML, its styles as tags.
    Html,
    /// LaTeX, its styles as commands.
    Latex,
    /// Markdown, its styles as markers.
    Markdown,
    /// Org, its styles as markers.
    Org,
    /// Typst, its styles as markers and functions.
    Typst,
}

/// A style of a run of text, written in each markup its own way.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InlineStyle {
    /// Bold, or strong.
    Bold,
    /// Inline code, or typewriter.
    Code,
    /// LaTeX's emphasis, which turns italic back upright inside italic.
    Emphasis,
    /// Italic.
    Italic,
    /// Inline math.
    Math,
    /// LaTeX's sans-serif face.
    SansSerif,
    /// LaTeX's small capitals.
    SmallCaps,
    /// Struck through.
    Strikethrough,
}

/// What a style command acts on.
enum Target {
    /// Nothing: an empty pair is typed.
    Empty,
    /// Chars to wrap, or to unwrap when the style is around or at their
    /// ends already.
    Range(Range<usize>),
    /// A run of the style the cursor is in, delimiters and all, to unwrap.
    Span(Range<usize>),
}

// ========================================================================
// Markup Implementations
// ========================================================================

impl Markup {
    /// The markup of files with extension `extension` (`"md"`, without the
    /// dot), ignoring case; `None` for a format with none here.
    pub fn from_extension(extension: &str) -> Option<Self> {
        let markup = match extension.to_ascii_lowercase().as_str() {
            "htm" | "html" | "xhtml" => Self::Html,
            "latex" | "ltx" | "tex" => Self::Latex,
            "markdown" | "md" => Self::Markdown,
            "org" => Self::Org,
            "typ" => Self::Typst,
            _ => return None,
        };
        Some(markup)
    }

    /// What opens and closes a run in `style`; `None` for a style this
    /// markup does not write.
    pub fn delimiters(self, style: InlineStyle) -> Option<(&'static str, &'static str)> {
        use InlineStyle::{
            Bold, Code, Emphasis, Italic, Math, SansSerif, SmallCaps, Strikethrough,
        };
        let pair = match (self, style) {
            (Self::Html, Bold) => ("<strong>", "</strong>"),
            (Self::Html, Code) => ("<code>", "</code>"),
            (Self::Html, Italic) => ("<em>", "</em>"),
            (Self::Html, Strikethrough) => ("<s>", "</s>"),
            (Self::Latex, Bold) => ("\\textbf{", "}"),
            (Self::Latex, Code) => ("\\texttt{", "}"),
            (Self::Latex, Emphasis) => ("\\emph{", "}"),
            (Self::Latex, Italic) => ("\\textit{", "}"),
            (Self::Latex, SansSerif) => ("\\textsf{", "}"),
            (Self::Latex, SmallCaps) => ("\\textsc{", "}"),
            (Self::Markdown, Bold) => ("**", "**"),
            (Self::Markdown, Code) => ("`", "`"),
            (Self::Markdown, Italic) => ("_", "_"),
            (Self::Markdown, Strikethrough) => ("~~", "~~"),
            (Self::Org, Bold) => ("*", "*"),
            (Self::Org, Code) => ("~", "~"),
            (Self::Org, Italic) => ("/", "/"),
            (Self::Org, Strikethrough) => ("+", "+"),
            (Self::Typst, Bold) => ("*", "*"),
            (Self::Typst, Code) => ("`", "`"),
            (Self::Typst, Italic) => ("_", "_"),
            (Self::Typst, Strikethrough) => ("#strike[", "]"),
            (Self::Html | Self::Latex | Self::Markdown | Self::Org | Self::Typst, Math) => {
                return (self != Self::Html).then_some(("$", "$"));
            }
            _ => return None,
        };
        Some(pair)
    }

    /// A link to fill in around `text`, as a snippet: its address the
    /// first tab stop.
    fn link_snippet(self, text: &str) -> String {
        let text = escape_snippet(text);
        match self {
            Self::Html => format!("<a href=\"$1\">{text}</a>"),
            Self::Latex => format!("\\\\href{{$1\\}}{{{text}\\}}"),
            Self::Markdown => format!("[{text}]($1)"),
            Self::Org => format!("[[$1][{text}]]"),
            Self::Typst => format!("#link(\"$1\")[{text}]"),
        }
    }

    /// `text` with what this markup writes around its prose taken out,
    /// for counting words.
    fn prose(self, text: &str) -> String {
        match self {
            Self::Html => without_tags(text),
            Self::Latex => latex_prose(text),
            Self::Markdown => markdown_prose(text),
            Self::Org => text
                .lines()
                .filter(|line| !line.trim_start().starts_with("#+"))
                .collect::<Vec<_>>()
                .join("\n"),
            Self::Typst => typst_prose(text),
        }
    }
}

// ========================================================================
// InlineStyle Implementations
// ========================================================================

impl InlineStyle {
    /// The style's name in a sentence.
    fn name(self) -> &'static str {
        match self {
            Self::Bold => "bold",
            Self::Code => "inline code",
            Self::Emphasis => "emphasis",
            Self::Italic => "italic",
            Self::Math => "inline math",
            Self::SansSerif => "sans serif",
            Self::SmallCaps => "small caps",
            Self::Strikethrough => "strikethrough",
        }
    }
}

// ========================================================================
// Functions
// ========================================================================

/// Registers the commands the module docs list in `editor`, with no keys.
/// Fails when one of their ids is taken, as when called twice.
pub fn register_style_commands(editor: &mut Editor) -> Result<(), CommandError> {
    for (info, run) in COMMANDS {
        editor.register_described_command(info, *run)?;
    }
    Ok(())
}

/// `toggle_bold`.
fn toggle_bold(cx: &mut CommandContext<'_>) {
    toggle(cx, InlineStyle::Bold);
}

/// `toggle_code`.
fn toggle_code(cx: &mut CommandContext<'_>) {
    toggle(cx, InlineStyle::Code);
}

/// `toggle_italic`.
fn toggle_italic(cx: &mut CommandContext<'_>) {
    toggle(cx, InlineStyle::Italic);
}

/// `toggle_math`.
fn toggle_math(cx: &mut CommandContext<'_>) {
    toggle(cx, InlineStyle::Math);
}

/// `toggle_strikethrough`.
fn toggle_strikethrough(cx: &mut CommandContext<'_>) {
    toggle(cx, InlineStyle::Strikethrough);
}

/// `toggle_latex_emph`.
fn toggle_emphasis(cx: &mut CommandContext<'_>) {
    toggle(cx, InlineStyle::Emphasis);
}

/// `toggle_latex_sans`.
fn toggle_sans_serif(cx: &mut CommandContext<'_>) {
    toggle(cx, InlineStyle::SansSerif);
}

/// `toggle_latex_small_caps`.
fn toggle_small_caps(cx: &mut CommandContext<'_>) {
    toggle(cx, InlineStyle::SmallCaps);
}

/// Wraps the selection or the word under the cursor in `style`, or unwraps
/// the span of it the cursor is in; with neither, types an empty pair and
/// leaves the cursor in it.
fn toggle(cx: &mut CommandContext<'_>, style: InlineStyle) {
    let Some((open, close)) = markup_of(cx).and_then(|markup| markup.delimiters(style)) else {
        return notice(
            cx,
            NoticeLevel::Error,
            format!("No {} in this file's markup", style.name()),
        );
    };
    let Some((document, cursor)) = state(cx) else {
        return;
    };
    let selected = selection(cx, document);
    let target = match selected.clone() {
        Some(range) => Target::Range(range),
        None => match enclosing_span(document, cursor, open, close) {
            Some(span) => Target::Span(span),
            None => word_at(document, cursor).map_or(Target::Empty, Target::Range),
        },
    };
    let (edits, cursor) = match target {
        Target::Span(span) => (
            vec![
                Edit::new(span.start..span.start + chars(open), ""),
                Edit::new(span.end - chars(close)..span.end, ""),
            ],
            cursor.saturating_sub(chars(open)).max(span.start),
        ),
        Target::Range(range) => match wrapped(document, &range, open, close) {
            Some(edits) => (edits, range.start.saturating_sub(chars(open))),
            None => (
                vec![
                    Edit::new(range.start..range.start, open),
                    Edit::new(range.end..range.end, close),
                ],
                range.start + chars(open),
            ),
        },
        Target::Empty => {
            let snippet = format!("{}$0{}", escape_snippet(open), escape_snippet(close));
            return insert_snippet(cx, &snippet);
        }
    };
    cx.editor.apply_edits(cx.view, edits);
    cx.editor.select(cx.view, cursor..cursor);
}

/// `insert_link`.
fn insert_link(cx: &mut CommandContext<'_>) {
    let Some(markup) = markup_of(cx) else {
        return notice(
            cx,
            NoticeLevel::Error,
            "No links in this file's markup".into(),
        );
    };
    let Some((document, cursor)) = state(cx) else {
        return;
    };
    let range = selection(cx, document)
        .or_else(|| word_at(document, cursor))
        .unwrap_or(cursor..cursor);
    let text = document.slice(range.clone());
    cx.editor
        .apply_edits(cx.view, vec![Edit::new(range.clone(), "")]);
    cx.editor.select(cx.view, range.start..range.start);
    insert_snippet(cx, &markup.link_snippet(&text));
}

/// `word_count`: the words of the selection, or of the whole document.
fn word_count(cx: &mut CommandContext<'_>) {
    let Some((document, _)) = state(cx) else {
        return;
    };
    let selected = selection(cx, document);
    let text = document.slice(selected.clone().unwrap_or(0..document.len_chars()));
    let prose = markup_of(cx).map_or(text.clone(), |markup| markup.prose(&text));
    let words = count_words(&prose);
    let unit = if words == 1 { "word" } else { "words" };
    let message = match selected {
        Some(_) => format!("{words} {unit} in the selection"),
        None => format!("{words} {unit}"),
    };
    notice(cx, NoticeLevel::Info, message);
}

/// Goes to Insert mode, then types `snippet` at the cursor.
pub(super) fn insert_snippet(cx: &mut CommandContext<'_>, snippet: &str) {
    if cx.editor.run_command(cx.view, ENTER_INSERT, None).is_ok() {
        cx.editor.insert_snippet(cx.view, snippet);
    }
}

/// Shows the user `message`.
pub(super) fn notice(cx: &mut CommandContext<'_>, level: NoticeLevel, message: String) {
    cx.editor
        .request(HostRequest::Notice(NoticeRequest { level, message }));
}

/// The markup of the document `cx` runs in, by its name's extension.
fn markup_of(cx: &CommandContext<'_>) -> Option<Markup> {
    let view = cx.editor.view(cx.view)?;
    let name = cx.editor.document_name(view.document())?;
    let (_, extension) = name.rsplit_once('.')?;
    Markup::from_extension(extension)
}

/// The document of the view `cx` runs in and its cursor.
pub(super) fn state<'a>(cx: &'a CommandContext<'_>) -> Option<(&'a Document, usize)> {
    let view = cx.editor.view(cx.view)?;
    Some((cx.editor.document(view.document())?, view.cursor()))
}

/// The chars the visual selection of the view `cx` runs in covers: from
/// the first char to past the last, a line selection without its last
/// line's break; `None` outside the visual modes.
pub(super) fn selection(cx: &CommandContext<'_>, document: &Document) -> Option<Range<usize>> {
    let view = cx.editor.view(cx.view)?;
    let anchor = view.visual_anchor()?;
    let (start, end) = (anchor.min(view.cursor()), anchor.max(view.cursor()));
    match view.mode() {
        Mode::VisualLine => {
            let first = position(document, start).line;
            let last = position(document, end).line;
            let last_len = document.line_text(last).unwrap_or_default().chars().count();
            Some(line_start(document, first)..line_start(document, last) + last_len)
        }
        _ => Some(start..document.next_grapheme_boundary(end)),
    }
}

/// The edits taking the delimiters off `range` when it is wrapped in them
/// already: just outside it, or at its own ends.
fn wrapped(
    document: &Document,
    range: &Range<usize>,
    open: &str,
    close: &str,
) -> Option<Vec<Edit>> {
    let (open_len, close_len) = (chars(open), chars(close));
    let outside = range.start >= open_len
        && range.end + close_len <= document.len_chars()
        && document.slice(range.start - open_len..range.start) == open
        && document.slice(range.end..range.end + close_len) == close;
    if outside {
        return Some(vec![
            Edit::new(range.start - open_len..range.start, ""),
            Edit::new(range.end..range.end + close_len, ""),
        ]);
    }
    let text = document.slice(range.clone());
    let inside = text.chars().count() >= open_len + close_len
        && text.starts_with(open)
        && text.ends_with(close);
    inside.then(|| {
        vec![
            Edit::new(range.start..range.start + open_len, ""),
            Edit::new(range.end - close_len..range.end, ""),
        ]
    })
}

/// The run delimited by `open` and `close` on the cursor's line that holds
/// `cursor`, delimiters included. A pair of like markers (`**`) pairs off
/// left to right; a close of `}` is the one matching the open's brace.
fn enclosing_span(
    document: &Document,
    cursor: usize,
    open: &str,
    close: &str,
) -> Option<Range<usize>> {
    let line = position(document, cursor).line;
    let start = line_start(document, line);
    let text: Vec<char> = document.line_text(line)?.chars().collect();
    let at = cursor - start;
    let open: Vec<char> = open.chars().collect();
    let close: Vec<char> = close.chars().collect();
    let found = |from: usize, needle: &[char]| -> Option<usize> {
        (from..text.len().saturating_sub(needle.len() - 1)).find(|i| text[*i..].starts_with(needle))
    };
    let mut from = 0;
    while let Some(open_at) = found(from, &open) {
        let inner = open_at + open.len();
        let close_at = match close.as_slice() {
            ['}'] => matching_brace(&text, inner)?,
            _ => found(inner, &close)?,
        };
        let end = close_at + close.len();
        if (open_at..end).contains(&at) {
            return Some(start + open_at..start + end);
        }
        from = end;
    }
    None
}

/// Where the `}` closing a brace opened just before `from` is in `text`.
fn matching_brace(text: &[char], from: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (offset, c) in text.iter().enumerate().skip(from) {
        match c {
            '{' => depth += 1,
            '}' if depth == 0 => return Some(offset),
            '}' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// The chars of the word (letters, digits, underscores) at `offset`.
fn word_at(document: &Document, offset: usize) -> Option<Range<usize>> {
    let len = document.len_chars();
    let is_word = |at: usize| {
        at < len
            && document
                .slice(at..at + 1)
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_')
    };
    if !is_word(offset) {
        return None;
    }
    let mut start = offset;
    while start > 0 && is_word(start - 1) {
        start -= 1;
    }
    let mut end = offset;
    while is_word(end) {
        end += 1;
    }
    Some(start..end)
}

/// How many words `text` holds: runs of letters and digits, an apostrophe
/// or hyphen inside one keeping it one word.
fn count_words(text: &str) -> usize {
    let joins = |c: char| matches!(c, '\'' | '\u{2019}' | '-');
    text.split(|c: char| !c.is_alphanumeric() && !joins(c))
        .filter(|word| word.chars().any(char::is_alphanumeric))
        .count()
}

/// LaTeX's prose: no comments, no math, no command names, and no names in
/// the arguments of the commands that take one (`\label{…}`).
fn latex_prose(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut prose = String::new();
    let mut at = 0;
    while at < chars.len() {
        match chars[at] {
            '%' => {
                while at < chars.len() && chars[at] != '\n' {
                    at += 1;
                }
            }
            '$' => {
                at += 1;
                while at < chars.len() && chars[at] != '$' {
                    at += 1;
                }
                at += 1;
            }
            '\\' => {
                let name_start = at + 1;
                at = name_start;
                while at < chars.len() && chars[at].is_ascii_alphabetic() {
                    at += 1;
                }
                if at == name_start {
                    at += 1;
                    continue;
                }
                let name: String = chars[name_start..at].iter().collect();
                if LATEX_NAME_ARGUMENTS.contains(&name.as_str()) {
                    at = skip_arguments(&chars, at);
                }
                prose.push(' ');
            }
            c => {
                prose.push(c);
                at += 1;
            }
        }
    }
    prose
}

/// Past the `[…]` and `{…}` arguments starting at `at` in `chars`.
fn skip_arguments(chars: &[char], mut at: usize) -> usize {
    while let Some(&opening @ ('{' | '[')) = chars.get(at) {
        let closing = if opening == '{' { '}' } else { ']' };
        let mut depth = 0usize;
        while at < chars.len() {
            match chars[at] {
                c if c == opening => depth += 1,
                c if c == closing => {
                    depth -= 1;
                    if depth == 0 {
                        at += 1;
                        break;
                    }
                }
                _ => {}
            }
            at += 1;
        }
    }
    at
}

/// Markdown's prose: no fenced code, no inline code, no link addresses,
/// and no tags.
fn markdown_prose(text: &str) -> String {
    let mut in_fence = false;
    let mut kept = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence {
            kept.push(line);
        }
    }
    let text = without_tags(&kept.join("\n"));
    let mut prose = String::new();
    let mut rest = text.as_str();
    while let Some(at) = rest.find(['`', ']']) {
        prose.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        rest = match rest.as_bytes()[at] {
            b'`' => after.split_once('`').map_or("", |(_, rest)| rest),
            _ => match after.strip_prefix('(') {
                Some(address) => address.split_once(')').map_or("", |(_, rest)| rest),
                None => after,
            },
        };
        prose.push(' ');
    }
    prose.push_str(rest);
    prose
}

/// Typst's prose: no math, no `#` code, its function names and arguments
/// in parentheses gone, the content in brackets kept.
fn typst_prose(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut prose = String::new();
    let mut at = 0;
    while at < chars.len() {
        match chars[at] {
            '$' => {
                at += 1;
                while at < chars.len() && chars[at] != '$' {
                    at += 1;
                }
                at += 1;
            }
            '#' => {
                at += 1;
                while at < chars.len()
                    && (chars[at].is_alphanumeric() || matches!(chars[at], '.' | '-' | '_'))
                {
                    at += 1;
                }
                if chars.get(at) == Some(&'(') {
                    let mut depth = 0usize;
                    while at < chars.len() {
                        match chars[at] {
                            '(' => depth += 1,
                            ')' => {
                                depth -= 1;
                                if depth == 0 {
                                    at += 1;
                                    break;
                                }
                            }
                            _ => {}
                        }
                        at += 1;
                    }
                }
                prose.push(' ');
            }
            c => {
                prose.push(c);
                at += 1;
            }
        }
    }
    prose
}

/// `text` with every `<…>` tag taken out.
fn without_tags(text: &str) -> String {
    let mut prose = String::new();
    let mut in_tag = false;
    for c in text.chars() {
        match (c, in_tag) {
            ('<', false) => in_tag = true,
            ('>', true) => {
                in_tag = false;
                prose.push(' ');
            }
            (c, false) => prose.push(c),
            (_, true) => {}
        }
    }
    prose
}

/// `text` with the chars a snippet reads (`$`, `}`, `\`) escaped.
pub(super) fn escape_snippet(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '$' | '}' | '\\') {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

/// How many chars `text` has.
fn chars(text: &str) -> usize {
    text.chars().count()
}

/// The char offset where line `line` of `document` starts.
fn line_start(document: &Document, line: usize) -> usize {
    document
        .position_to_char(Position { column: 0, line })
        .unwrap_or_else(|| document.len_chars())
}

/// The line and column of char `offset` of `document`.
fn position(document: &Document, offset: usize) -> Position {
    document.char_to_position(offset).unwrap_or_default()
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use crate::{Editor, EditorOptions};

    use super::*;

    /// What running the command `id` does to `text`, in a file named
    /// `name`, with the cursor at char `cursor`, or the selection
    /// `selected`: the text, the cursor, and the notice it gave.
    fn ran(name: &str, text: &str, at: Range<usize>, id: &str) -> (String, usize, Option<String>) {
        let mut editor = Editor::new(EditorOptions::default());
        register_style_commands(&mut editor).unwrap();
        let document = editor.open_document(text);
        editor.set_document_name(document, Some(name));
        let view = editor.new_view(document).unwrap();
        editor.select(view, at);
        editor.run_command(view, id, None).unwrap();
        let notice = editor
            .take_requests()
            .into_iter()
            .find_map(|request| match request {
                HostRequest::Notice(NoticeRequest { message, .. }) => Some(message),
                _ => None,
            });
        let shown = editor.document(document).unwrap().to_string();
        (shown, editor.view(view).unwrap().cursor(), notice)
    }

    /// The text after running `id` with the cursor at `cursor`.
    fn text(name: &str, text: &str, cursor: usize, id: &str) -> String {
        ran(name, text, cursor..cursor, id).0
    }

    #[test]
    fn test_one_command_writes_each_markups_own_bold() {
        assert_eq!(text("a.md", "a word b", 3, "toggle_bold"), "a **word** b");
        assert_eq!(
            text("a.tex", "a word b", 3, "toggle_bold"),
            "a \\textbf{word} b"
        );
        assert_eq!(text("a.typ", "a word b", 3, "toggle_bold"), "a *word* b");
        assert_eq!(text("a.org", "a word b", 3, "toggle_italic"), "a /word/ b");
        assert_eq!(
            text("a.html", "a word b", 3, "toggle_code"),
            "a <code>word</code> b"
        );
        assert_eq!(
            text("a.typ", "a word", 3, "toggle_strikethrough"),
            "a #strike[word]"
        );
    }

    #[test]
    fn test_the_span_the_cursor_is_in_unwraps_from_anywhere_in_it() {
        assert_eq!(text("a.md", "a **word** b", 5, "toggle_bold"), "a word b");
        assert_eq!(
            text("a.md", "a **word** b", 2, "toggle_bold"),
            "a word b",
            "on its marker"
        );
        assert_eq!(
            text("a.tex", "a \\textbf{x {y} z} b", 4, "toggle_bold"),
            "a x {y} z b",
            "on the command's name, its braces matched"
        );
        assert_eq!(
            text("a.md", "**one** two **three**", 9, "toggle_bold"),
            "**one** **two** **three**",
            "between two spans, the word wraps"
        );
    }

    #[test]
    fn test_a_selection_wraps_whole_and_unwraps_at_its_ends() {
        let (shown, cursor, _) = ran("a.md", "one two three", 4..7, "toggle_italic");
        assert_eq!((shown.as_str(), cursor), ("one _two_ three", 5));
        assert_eq!(
            ran("a.md", "one _two_ three", 4..9, "toggle_italic").0,
            "one two three"
        );
    }

    #[test]
    fn test_a_style_the_markup_lacks_says_so_and_changes_nothing() {
        let (shown, _, notice) = ran("a.tex", "a word", 3..3, "toggle_strikethrough");
        assert_eq!(shown, "a word");
        assert_eq!(
            notice.as_deref(),
            Some("No strikethrough in this file's markup")
        );
        let (shown, _, notice) = ran("a.rs", "a word", 3..3, "toggle_bold");
        assert_eq!(
            (shown.as_str(), notice.is_some()),
            ("a word", true),
            "no markup"
        );
        assert_eq!(
            text("a.tex", "a word", 3, "toggle_latex_small_caps"),
            "a \\textsc{word}"
        );
    }

    #[test]
    fn test_with_no_word_an_empty_pair_is_typed_around_the_cursor() {
        let (shown, cursor, _) = ran("a.tex", "a  b", 2..2, "toggle_math");
        assert_eq!((shown.as_str(), cursor), ("a $$ b", 3));
    }

    #[test]
    fn test_a_link_takes_the_word_and_waits_for_its_address() {
        let (shown, cursor, _) = ran("a.md", "see docs here", 5..5, "insert_link");
        assert_eq!((shown.as_str(), cursor), ("see [docs]() here", 11));
        assert_eq!(
            text("a.tex", "see docs", 5, "insert_link"),
            "see \\href{}{docs}"
        );
    }

    #[test]
    fn test_words_are_counted_in_the_prose_without_the_markup() {
        let latex = "\\section{Two words} % a comment\nSee \\ref{fig:x} and $x + y$ here.";
        assert_eq!(
            ran("a.tex", latex, 0..0, "word_count").2.as_deref(),
            Some("5 words")
        );
        let markdown = "# Title\nA [link](http://example.com) and `code`.\n```\nfenced code\n```";
        assert_eq!(
            ran("a.md", markdown, 0..0, "word_count").2.as_deref(),
            Some("4 words")
        );
        assert_eq!(
            ran("a.txt", "it's well-known", 0..0, "word_count")
                .2
                .as_deref(),
            Some("2 words"),
            "any file, an apostrophe and a hyphen inside a word"
        );
        assert_eq!(
            ran("a.txt", "one two three", 4..7, "word_count")
                .2
                .as_deref(),
            Some("1 word in the selection")
        );
    }
}

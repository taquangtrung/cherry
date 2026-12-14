//! The markup of LaTeX to conceal: the command and braces around text set
//! in a style (`\textbf{…}`, `\emph{…}`, `\texttt{…}` and the rest) and
//! around a heading's title (`\section{…}`, `\section*{…}`, from `\part` to
//! `\subparagraph`), so the text shows alone, and the backslash before an
//! escaped char (`\%`, `\&`), so the char shows as printed. Commands
//! inside others hide too (`\textbf{a \emph{b}}`).
//! Comments, math (`$…$`, `\(…\)`, `\[…\]`), `\verb`, and verbatim
//! environments are left as they are, as is a command whose argument does
//! not close on its line.

use std::ops::Range;

// ========================================================================
// Constants
// ========================================================================

/// The commands setting their one argument in a style.
const STYLES: [&str; 11] = [
    "emph",
    "textbf",
    "textit",
    "textmd",
    "textrm",
    "textsc",
    "textsf",
    "textsl",
    "texttt",
    "textup",
    "underline",
];

/// The commands starting a heading, their argument its title.
const HEADINGS: [&str; 7] = [
    "chapter",
    "paragraph",
    "part",
    "section",
    "subparagraph",
    "subsection",
    "subsubsection",
];

/// The environments whose text is never marked up.
const VERBATIM: [&str; 5] = ["Verbatim", "comment", "lstlisting", "minted", "verbatim"];

/// The chars a backslash makes themselves.
const ESCAPED: [char; 7] = ['#', '$', '%', '&', '_', '{', '}'];

/// The char that starts a command.
const BACKSLASH: char = '\\';

/// The char that starts a comment, running to the line's end.
const COMMENT: char = '%';

/// The char around inline math.
const DOLLAR: char = '$';

/// What `*` after a heading's command makes it: unnumbered.
const STAR: char = '*';

/// The command whose argument is literal, between a delimiter of its own.
const VERB: &str = "verb";

// ========================================================================
// Functions
// ========================================================================

/// The char ranges of the markup of the LaTeX `text` to conceal, as the
/// module docs say, in order.
pub fn latex_conceals(text: &str) -> Vec<Range<usize>> {
    let mut conceals = Vec::new();
    let mut verbatim: Option<String> = None;
    let mut start = 0;
    for line in text.split('\n') {
        let chars: Vec<char> = line.chars().collect();
        match &verbatim {
            Some(name) => {
                if line.contains(&format!("\\end{{{name}}}")) {
                    verbatim = None;
                }
            }
            None => match verbatim_begun(line) {
                Some(name) => verbatim = Some(name.to_string()),
                None => conceal_span(&chars, 0..code_end(&chars), start, &mut conceals),
            },
        }
        start += chars.len() + 1;
    }
    conceals
}

/// The verbatim environment `line` begins and leaves open, if any.
fn verbatim_begun(line: &str) -> Option<&'static str> {
    VERBATIM.into_iter().find(|name| {
        line.contains(&format!("\\begin{{{name}}}")) && !line.contains(&format!("\\end{{{name}}}"))
    })
}

/// Where the code of the line `chars` ends: at its comment, if it has one.
fn code_end(chars: &[char]) -> usize {
    let mut at = 0;
    while at < chars.len() {
        match chars[at] {
            BACKSLASH => at += 2,
            COMMENT => return at,
            _ => at += 1,
        }
    }
    chars.len()
}

/// Adds the conceals of the chars of `chars` in `span`, a line's code or a
/// command's argument; `start` is where the line starts in the text.
fn conceal_span(
    chars: &[char],
    span: Range<usize>,
    start: usize,
    conceals: &mut Vec<Range<usize>>,
) {
    let mut at = span.start;
    while at < span.end {
        at = match chars[at] {
            BACKSLASH => conceal_command(chars, at, span.end, start, conceals),
            DOLLAR => past_math(chars, at, span.end),
            _ => at + 1,
        };
    }
}

/// Adds the conceals of the command at `at`, ending by `end`; where to read
/// on from.
fn conceal_command(
    chars: &[char],
    at: usize,
    end: usize,
    start: usize,
    conceals: &mut Vec<Range<usize>>,
) -> usize {
    let name: String = chars[at + 1..end]
        .iter()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect();
    let after = at + 1 + name.len();
    if name.is_empty() {
        return match chars.get(at + 1) {
            Some(c) if ESCAPED.contains(c) && at + 1 < end => {
                conceals.push(start + at..start + at + 1);
                at + 2
            }
            Some('(') => past(chars, at + 2, end, &[BACKSLASH, ')']).unwrap_or(end),
            Some('[') => past(chars, at + 2, end, &[BACKSLASH, ']']).unwrap_or(end),
            _ => at + 2,
        };
    }
    if name == VERB {
        return past_verb(chars, after, end);
    }
    let mut open = after;
    if HEADINGS.contains(&name.as_str()) && chars.get(open) == Some(&STAR) {
        open += 1;
    }
    let marks_up = STYLES.contains(&name.as_str()) || HEADINGS.contains(&name.as_str());
    if !marks_up || open >= end || chars[open] != '{' {
        return after;
    }
    let Some(close) = closing_brace(chars, open, end) else {
        return after;
    };
    conceals.push(start + at..start + open + 1);
    conceal_span(chars, open + 1..close, start, conceals);
    conceals.push(start + close..start + close + 1);
    close + 1
}

/// The `}` closing the `{` at `open`, braces inside it paired, before
/// `end`.
fn closing_brace(chars: &[char], open: usize, end: usize) -> Option<usize> {
    let mut depth = 0;
    let mut at = open;
    while at < end {
        match chars[at] {
            BACKSLASH => at += 1,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(at);
                }
            }
            _ => {}
        }
        at += 1;
    }
    None
}

/// Where to read on past the inline math the `$` at `at` opens (`$…$` or
/// `$$…$$`); past the `$` alone when it does not close by `end`.
fn past_math(chars: &[char], at: usize, end: usize) -> usize {
    let closer: &[char] = match chars.get(at + 1) {
        Some(&DOLLAR) => &[DOLLAR, DOLLAR],
        _ => &[DOLLAR],
    };
    past(chars, at + closer.len(), end, closer).unwrap_or(at + 1)
}

/// Where to read on past the first unescaped `closer` from `from`, or
/// `None` when none comes before `end`.
fn past(chars: &[char], from: usize, end: usize, closer: &[char]) -> Option<usize> {
    let mut at = from;
    while at + closer.len() <= end {
        if chars[at..at + closer.len()] == *closer {
            return Some(at + closer.len());
        }
        at += match (chars[at], closer[0]) {
            // `\)` closes `\(`: there the backslash is the closer's own.
            (BACKSLASH, BACKSLASH) => 1,
            (BACKSLASH, _) => 2,
            _ => 1,
        };
    }
    None
}

/// Where to read on past the argument of the `\verb` whose name ends at
/// `after`: from its delimiter (after a `*`, if any) to the next one.
fn past_verb(chars: &[char], after: usize, end: usize) -> usize {
    let open = match chars.get(after) {
        Some(&STAR) => after + 1,
        _ => after,
    };
    let Some(&delimiter) = chars.get(open).filter(|_| open < end) else {
        return end;
    };
    chars[open + 1..end]
        .iter()
        .position(|c| *c == delimiter)
        .map_or(end, |found| open + 1 + found + 1)
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    /// The text `text` shows once its conceals hide.
    fn shown(text: &str) -> String {
        let hidden = latex_conceals(text);
        text.chars()
            .enumerate()
            .filter(|(at, _)| !hidden.iter().any(|range| range.contains(at)))
            .map(|(_, c)| c)
            .collect()
    }

    #[test]
    fn test_styles_and_headings_hide_and_their_text_shows() {
        assert_eq!(
            shown(r"A \textbf{bold} and \emph{it} \texttt{x}"),
            "A bold and it x"
        );
        assert_eq!(shown(r"\section{Intro}"), "Intro");
        assert_eq!(shown(r"\subsection*{Aside}"), "Aside");
        assert_eq!(
            shown(r"\textbf{a \emph{b} c}"),
            "a b c",
            "inside others too"
        );
        assert_eq!(shown(r"\textbf{a {b} c}"), "a {b} c", "braces inside pair");
    }

    #[test]
    fn test_escaped_chars_show_as_printed() {
        assert_eq!(shown(r"50\% \& \$5 a\_b"), "50% & $5 a_b");
    }

    #[test]
    fn test_what_is_not_marked_up_is_left_alone() {
        assert_eq!(
            shown(r"\textbf{open"),
            r"\textbf{open",
            "no closer on its line, no conceal"
        );
        assert_eq!(
            shown(r"\cite{key} \ref{a}"),
            r"\cite{key} \ref{a}",
            "other commands"
        );
        assert_eq!(
            shown(r"x % \textbf{note}"),
            r"x % \textbf{note}",
            "comments"
        );
        assert_eq!(
            shown(r"$\textbf{v}$ \(a\_b\)"),
            r"$\textbf{v}$ \(a\_b\)",
            "math"
        );
        assert_eq!(
            shown(r"costs \$5 or \textbf{\$6}"),
            "costs $5 or $6",
            "an escaped $ opens no math"
        );
        assert_eq!(
            shown(r"a $ b \emph{c}"),
            "a $ b c",
            "a $ that never closes is a char"
        );
        assert_eq!(shown(r"\verb|\emph{x}|"), r"\verb|\emph{x}|", "\\verb");
        assert_eq!(shown(r"\section[Short]{Long}"), r"\section[Short]{Long}");
    }

    #[test]
    fn test_verbatim_environments_are_left_alone() {
        let text = "\\begin{verbatim}\n\\textbf{x}\n\\end{verbatim}\n\\textbf{y}";
        assert_eq!(
            shown(text),
            "\\begin{verbatim}\n\\textbf{x}\n\\end{verbatim}\ny"
        );
    }
}

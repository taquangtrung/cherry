//! Search patterns compiled: which case they match, why one does not parse,
//! and whether one can match across lines.

use regex::{Regex, RegexBuilder};

use crate::options::EditorOptions;

// ========================================================================
// Constants
// ========================================================================

/// The char that escapes the next one in a pattern.
const ESCAPE: char = '\\';

/// The letters that, escaped, never match a line break: word edges, word
/// characters, and digits.
const IN_LINE_ESCAPES: [char; 4] = ['B', 'b', 'd', 'w'];

// ========================================================================
// Data Structures
// ========================================================================

/// How a pattern treats case.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CaseRule {
    /// Case matches exactly.
    Exact,
    /// Any case.
    Ignore,
    /// Any case unless the pattern has an uppercase letter.
    Smart,
}

/// A pattern compiled, kept so that compiling it again is free (`:g`
/// running `:s` on each line).
#[derive(Clone, Debug)]
pub(crate) struct CompiledPattern {
    /// Whether it was compiled ignoring case.
    ignore_case: bool,
    /// The pattern as typed.
    pattern: String,
    /// The pattern compiled.
    regex: Regex,
}

// ========================================================================
// CaseRule Implementations
// ========================================================================

impl CaseRule {
    /// The rule `options` ask for in a typed pattern.
    pub(crate) fn from_options(options: &EditorOptions) -> Self {
        match (options.ignore_case, options.smart_case) {
            (false, _) => Self::Exact,
            (true, false) => Self::Ignore,
            (true, true) => Self::Smart,
        }
    }
}

// ========================================================================
// Functions
// ========================================================================

/// `pattern` compiled under `case`, or why it does not compile, in one
/// line.
pub(crate) fn compile(pattern: &str, case: CaseRule) -> Result<Regex, String> {
    build_regex(pattern, ignores_case(pattern, case))
}

/// `pattern` compiled under `case` as [`compile`] does, taken from `cache`
/// when it holds the same pattern compiled the same way, else kept there.
pub(crate) fn compile_cached(
    cache: &mut Option<CompiledPattern>,
    pattern: &str,
    case: CaseRule,
) -> Result<Regex, String> {
    let ignore_case = ignores_case(pattern, case);
    if let Some(cached) = cache
        .as_ref()
        .filter(|cached| cached.pattern == pattern && cached.ignore_case == ignore_case)
    {
        return Ok(cached.regex.clone());
    }
    let regex = build_regex(pattern, ignore_case)?;
    *cache = Some(CompiledPattern {
        ignore_case,
        pattern: pattern.to_string(),
        regex: regex.clone(),
    });
    Ok(regex)
}

/// Whether `pattern` is sure never to match a line break, nor to ask where
/// the text starts or ends. A class in brackets, a group with flags, and
/// most escapes may, so a pattern with one is taken as one that does.
pub(super) fn stays_in_line(pattern: &str) -> bool {
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        let is_safe = match c {
            ESCAPE => chars
                .next()
                .is_some_and(|c| IN_LINE_ESCAPES.contains(&c) || c.is_ascii_punctuation()),
            '(' => chars.peek() != Some(&'?'),
            '[' | '\n' => false,
            _ => true,
        };
        if !is_safe {
            return false;
        }
    }
    true
}

/// `pattern` compiled, ignoring case or not, multi-line, or the notice
/// saying why it does not parse.
fn build_regex(pattern: &str, ignore_case: bool) -> Result<Regex, String> {
    RegexBuilder::new(pattern)
        .case_insensitive(ignore_case)
        .multi_line(true)
        .build()
        .map_err(|err| {
            let text = err.to_string();
            let reason = text.lines().last().unwrap_or_default();
            let reason = reason.trim_start_matches("error: ");
            format!("Invalid pattern {pattern}: {reason}")
        })
}

/// Whether `pattern` matches ignoring case under `case`.
fn ignores_case(pattern: &str, case: CaseRule) -> bool {
    match case {
        CaseRule::Exact => false,
        CaseRule::Ignore => true,
        CaseRule::Smart => !has_uppercase(pattern),
    }
}

/// Whether `pattern` has an uppercase letter that is not escaped.
fn has_uppercase(pattern: &str) -> bool {
    let mut escaped = false;
    for c in pattern.chars() {
        if !escaped && c.is_uppercase() {
            return true;
        }
        escaped = !escaped && c == ESCAPE;
    }
    false
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a_cached_pattern_is_reused_only_under_the_same_case_rule() {
        let mut cache = None;
        let smart = compile_cached(&mut cache, "ab", CaseRule::Smart).unwrap();
        assert!(smart.is_match("AB"));
        let again = compile_cached(&mut cache, "ab", CaseRule::Ignore).unwrap();
        assert!(again.is_match("AB"), "the same pattern ignoring case");
        let exact = compile_cached(&mut cache, "ab", CaseRule::Exact).unwrap();
        assert!(!exact.is_match("AB"));
        let other = compile_cached(&mut cache, "cd", CaseRule::Exact).unwrap();
        assert!(other.is_match("cd") && !other.is_match("ab"));
        assert!(compile_cached(&mut cache, "(", CaseRule::Exact).is_err());
    }

    #[test]
    fn test_only_a_pattern_sure_to_miss_line_breaks_stays_in_a_line() {
        for pattern in ["a.b", r"\<cat\>", r"\d+\.", "(a|b)$", "^é", r"\\"] {
            assert!(stays_in_line(pattern), "{pattern}");
        }
        for pattern in [
            r"a\nb", "a\nb", r"\s", r"\W", "[^a]", "(?s).", r"\A", r"\z", "\\",
        ] {
            assert!(!stays_in_line(pattern), "{pattern}");
        }
    }
}

//! What a command is called and where it runs: the one description a host
//! lists it by in a command palette, a key hint, or help, written beside
//! the command.

// ========================================================================
// Constants
// ========================================================================

/// What separates a title's group from what the command does.
const GROUP_SEPARATOR: &str = ": ";

// ========================================================================
// Data Structures
// ========================================================================

/// A command's description: its id, its title, the words a search finds
/// it by, and where it runs. Written once, in a `const`, beside the
/// command it describes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommandInfo {
    /// The id it is registered and bound by, in snake case and read in
    /// English order, made only of its title's words: `swap_words`.
    pub id: &'static str,
    /// Whether it only makes sense from a key, such as a text object, an
    /// operator, or a motion by a character, so a palette leaves it out.
    pub keys_only: bool,
    /// More words a search finds it by, such as the name another editor
    /// gives it: `transpose`. Never an id: nothing binds by them.
    pub keywords: &'static [&'static str],
    /// The languages it works in, by the name a host gives each
    /// (`markdown`, `latex`); empty when it works in every one.
    pub languages: &'static [&'static str],
    /// Its group and what it does, in title case: `Edit: Swap Words`.
    pub title: &'static str,
}

// ========================================================================
// CommandInfo Implementations
// ========================================================================

impl CommandInfo {
    /// A command run from anywhere, in every language, found by its title
    /// alone.
    pub const fn new(id: &'static str, title: &'static str) -> Self {
        Self {
            id,
            keys_only: false,
            keywords: &[],
            languages: &[],
            title,
        }
    }

    /// The same command, run from a key alone.
    pub const fn keys_only(self) -> Self {
        Self {
            keys_only: true,
            ..self
        }
    }

    /// The same command, found by `keywords` too.
    pub const fn keywords(self, keywords: &'static [&'static str]) -> Self {
        Self { keywords, ..self }
    }

    /// The same command, working in `languages` alone.
    pub const fn languages(self, languages: &'static [&'static str]) -> Self {
        Self { languages, ..self }
    }

    /// The group the title names, before its colon: `Edit`.
    pub fn group(&self) -> &'static str {
        self.title
            .split_once(GROUP_SEPARATOR)
            .map_or("", |(group, _)| group)
    }

    /// What the command does, the title after its group: `Swap Words`.
    pub fn name(&self) -> &'static str {
        self.title
            .split_once(GROUP_SEPARATOR)
            .map_or(self.title, |(_, name)| name)
    }

    /// Whether it works in the language named `language`.
    pub fn works_in(&self, language: &str) -> bool {
        self.languages.is_empty() || self.languages.contains(&language)
    }
}

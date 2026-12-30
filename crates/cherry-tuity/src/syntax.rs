//! The colors of highlighted code: what each highlight name of the engine's
//! `syntax` module is drawn in, from a tuity theme.

use cherry_engine::HighlightId;
use cherry_engine::syntax::highlight_name;
use tuity::style::{Role, Style, Theme};

// ========================================================================
// Constants
// ========================================================================

/// What separates the parts of a highlight name, general to specific.
const PART_SEPARATOR: char = '.';

/// The highlight names drawn in a style of their own; any other takes its
/// parent's (`function.method` that of `function`), or stays as the text
/// around it. The custom roles are those tuity highlights Markdown code
/// with, so a theme colors both alike.
const SYNTAX_STYLES: &[SyntaxStyle] = &[
    SyntaxStyle::new("attribute", "syntax.tag", Role::Info),
    SyntaxStyle::new("boolean", "syntax.constant", Role::Warning),
    SyntaxStyle::new("comment", "syntax.comment", Role::Dim),
    SyntaxStyle::new("constant", "syntax.constant", Role::Warning),
    SyntaxStyle::new("constructor", "syntax.type", Role::Title),
    SyntaxStyle::new("escape", "syntax.escape", Role::Warning),
    SyntaxStyle::new("function", "syntax.function", Role::Info),
    SyntaxStyle::new("keyword", "syntax.keyword", Role::Accent),
    SyntaxStyle::new("number", "syntax.number", Role::Warning),
    SyntaxStyle::new("string", "syntax.string", Role::Success),
    SyntaxStyle::new("string.escape", "syntax.escape", Role::Warning),
    SyntaxStyle::new("text.literal", "syntax.string", Role::Success),
    SyntaxStyle::new("text.reference", "syntax.markup.link", Role::Link),
    SyntaxStyle::new("text.title", "syntax.markup.heading", Role::Title),
    SyntaxStyle::new("text.uri", "syntax.markup.link", Role::Link),
    SyntaxStyle::new("type", "syntax.type", Role::Title),
];

// ========================================================================
// Data Structures
// ========================================================================

/// How one highlight name is drawn.
#[derive(Clone, Copy, Debug)]
struct SyntaxStyle {
    /// The custom role a theme sets its style with.
    custom: &'static str,
    /// The role drawn while the theme leaves the custom one unset.
    fallback: Role,
    /// The highlight name.
    name: &'static str,
}

// ========================================================================
// SyntaxStyle Implementations
// ========================================================================

impl SyntaxStyle {
    /// The highlight `name`, drawn as `custom` or else as `fallback`.
    const fn new(name: &'static str, custom: &'static str, fallback: Role) -> Self {
        Self {
            custom,
            fallback,
            name,
        }
    }
}

// ========================================================================
// Functions
// ========================================================================

/// The style of text highlighted as `id` in `theme`; unset for a name with
/// no style of its own.
pub(crate) fn highlight_style(id: HighlightId, theme: &Theme) -> Style {
    let mut name = highlight_name(id);
    while let Some(current) = name {
        if let Some(style) = SYNTAX_STYLES.iter().find(|style| style.name == current) {
            return theme
                .custom_style(style.custom)
                .unwrap_or_else(|| theme.style(style.fallback));
        }
        name = current
            .rsplit_once(PART_SEPARATOR)
            .map(|(parent, _)| parent);
    }
    Style::new()
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use cherry_engine::syntax::HIGHLIGHT_NAMES;
    use tuity::style::Color;

    use super::*;

    /// The style of the highlight named `name` in `theme`.
    fn style_of(name: &str, theme: &Theme) -> Style {
        let index = HIGHLIGHT_NAMES
            .iter()
            .position(|known| *known == name)
            .expect("a highlight name");
        highlight_style(HighlightId::new(index as u16), theme)
    }

    #[test]
    fn test_a_name_takes_its_own_style_then_its_parent_s_then_none() {
        let red = Style::new().fg(Color::Indexed(1));
        let theme = Theme::dark().with_style(Role::Custom("syntax.function"), red);
        assert_eq!(style_of("function.method", &theme), red);
        assert_eq!(
            style_of("string.escape", &theme),
            theme.style(Role::Warning)
        );
        assert_eq!(
            style_of("string.special", &theme),
            theme.style(Role::Success)
        );
        assert_eq!(style_of("variable", &theme), Style::new());
    }

    #[test]
    fn test_every_styled_name_is_one_a_highlighter_gives() {
        for style in SYNTAX_STYLES {
            assert!(HIGHLIGHT_NAMES.contains(&style.name), "{}", style.name);
        }
    }
}

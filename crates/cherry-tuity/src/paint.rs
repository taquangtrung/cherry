//! Cherry's painted cells as tuity text, and its cursor as tuity's.
//!
//! Cherry paints a view into a [`Surface`] of cells, each with a semantic
//! [`Style`] (a selection, a search match, a line number) for the host to
//! color. [`lines`] turns a surface into one tuity [`Line`] per row, the
//! cells of one style merged into a span, styled by a function the host
//! gives; [`cell_style`] is the usual one, from a tuity [`Theme`]'s roles,
//! and [`cell_style_with`] the same with syntax colors of the host's own.
//! [`cursor`] places Cherry's cursor on the frame with the shape its mode
//! asks for: a bar in Insert, an underline in Replace, a block elsewhere.

use cherry_engine::{
    Cell, Cursor as CherryCursor, CursorShape as CherryShape, DecorationKind, HighlightId,
    Style as CherryStyle, Surface,
};
use tuity::cell::{Cursor, CursorShape};
use tuity::geometry::Point;
use tuity::style::{Attributes, Role, Style, Theme, UnderlineStyle};
use tuity::text::{Line, Span};

#[cfg(any(feature = "syntax-engine", feature = "syntax-textmate"))]
use crate::syntax;

// ========================================================================
// Functions
// ========================================================================

/// One line per row of `surface`, adjacent cells of one style merged into a
/// span. `style` gives each cell's style from the cell, its column, and its
/// row, so a host can restyle some cells, as under a mouse selection of its
/// own. The empty second cell of a wide character is skipped: the
/// character's span already takes both columns.
pub fn lines(surface: &Surface, style: impl Fn(&Cell, u16, u16) -> Style) -> Vec<Line> {
    (0..surface.rows())
        .map(|row| {
            let mut spans: Vec<Span> = Vec::new();
            for column in 0..surface.cols() {
                let Some(cell) = surface.cell(column, row) else {
                    continue;
                };
                if cell.symbol.is_empty() {
                    continue;
                }
                let style = style(cell, column, row);
                match spans.last_mut() {
                    Some(last) if last.style == style => {
                        last.content.to_mut().push_str(&cell.symbol)
                    }
                    _ => spans.push(Span::styled(cell.symbol.clone(), style)),
                }
            }
            Line::new(spans)
        })
        .collect()
}

/// The style of `cell` in `theme`: what the user acted on (a selection, a
/// search match, an extra cursor) stands out, the gutter and folds are dim,
/// and text keeps the theme's text style. A decoration under the cell
/// underlines it, curly for an error or a warning. With a `syntax` feature,
/// highlighted text takes the theme's color for what it is.
pub fn cell_style(cell: &Cell, theme: &Theme) -> Style {
    cell_style_with(cell, theme, |id| highlight_style(id, theme))
}

/// The style of `cell` as [`cell_style`] gives it, highlighted text in the
/// style `highlight` gives its id: for a host whose highlighter numbers its
/// highlights its own way.
pub fn cell_style_with(
    cell: &Cell,
    theme: &Theme,
    highlight: impl Fn(HighlightId) -> Style,
) -> Style {
    let ink = cell.highlight.map_or(Style::new(), &highlight);
    let style = match cell.style {
        CherryStyle::Background(id) => theme.style(Role::Text).patch(highlight(id)).patch(ink),
        CherryStyle::Highlight | CherryStyle::Selection => ink.patch(theme.style(Role::Selection)),
        CherryStyle::SearchCurrent => theme.style(Role::Selection).with(Attributes::BOLD),
        CherryStyle::SearchMatch => theme.style(Role::Warning),
        CherryStyle::MatchingBracket | CherryStyle::Phrase(_) => theme.style(Role::Accent),
        CherryStyle::CursorLineNumber => theme.style(Role::Text),
        CherryStyle::Folded | CherryStyle::LineNumber => theme.style(Role::Dim),
        CherryStyle::Inlay => theme.style(Role::Dim).patch(ink),
        CherryStyle::Sign(kind) => sign_style(kind, theme),
        CherryStyle::ExtraCursor => theme.style(Role::Text).with(Attributes::REVERSED),
        CherryStyle::Preedit => theme.style(Role::Text).underlined(UnderlineStyle::Single),
        // Text, the cursor line, and a mark a later Cherry adds all draw as
        // text.
        _ => theme.style(Role::Text).patch(ink),
    };
    match cell.underline {
        Some(DecorationKind::Error | DecorationKind::Warning) => {
            style.underlined(UnderlineStyle::Curly)
        }
        Some(_) => style.underlined(UnderlineStyle::Single),
        None => style,
    }
}

/// `cursor`, from a surface drawn with its top left at `origin`, as the
/// tuity cursor to set on the frame, in the shape Cherry asked for.
pub fn cursor(cursor: CherryCursor, origin: Point) -> Cursor {
    Cursor {
        position: Point::new(
            origin.x.saturating_add(cursor.column),
            origin.y.saturating_add(cursor.row),
        ),
        shape: cursor_shape(cursor.shape),
    }
}

/// `shape`, Cherry's cursor shape, as tuity's.
pub fn cursor_shape(shape: CherryShape) -> CursorShape {
    match shape {
        CherryShape::Bar => CursorShape::Bar,
        CherryShape::Underline => CursorShape::Underline,
        // A block, and a shape a later Cherry adds.
        _ => CursorShape::Block,
    }
}

/// The style of text highlighted as `id` in `theme`, unset for an id the
/// engine's `syntax` module does not make.
#[cfg(any(feature = "syntax-engine", feature = "syntax-textmate"))]
fn highlight_style(id: HighlightId, theme: &Theme) -> Style {
    syntax::highlight_style(id, theme)
}

/// Unset: with no `syntax` feature, only the host knows what an id means.
#[cfg(not(any(feature = "syntax-engine", feature = "syntax-textmate")))]
fn highlight_style(_id: HighlightId, _theme: &Theme) -> Style {
    Style::new()
}

/// The style of a sign in the gutter: an error or a warning in its role,
/// other signs dim.
fn sign_style(kind: DecorationKind, theme: &Theme) -> Style {
    match kind {
        DecorationKind::Error => theme.style(Role::Error),
        DecorationKind::Warning => theme.style(Role::Warning),
        _ => theme.style(Role::Dim),
    }
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use cherry_engine::keys::{Timestamp, parse_sequence};
    use cherry_engine::{EditingStyle, Editor, EditorOptions, render_view};
    use tuity::style::Color;

    use super::*;

    /// `text` in a 6 by 1 view after `keys`, painted, and its cursor.
    fn painted(text: &str, keys: &str) -> (Surface, Option<CherryCursor>) {
        let options = EditorOptions {
            editing_style: EditingStyle::Vim,
            ..EditorOptions::default()
        };
        let mut editor = Editor::new(options);
        let document = editor.open_document(text);
        let view = editor.new_view(document).expect("the document is open");
        editor.resize_view(view, 6, 1);
        let keys = match keys {
            "" => Vec::new(),
            keys => parse_sequence(keys).expect("valid keys"),
        };
        for key in keys {
            editor.handle_key(view, key, Timestamp::default());
        }
        let mut surface = Surface::new(0, 0);
        let cursor = render_view(&editor, view, &mut surface);
        (surface, cursor)
    }

    #[test]
    fn test_a_wide_character_takes_two_columns_without_a_blank_after_it() {
        let (surface, _) = painted("漢a", "");
        let row = &lines(&surface, |_, _, _| Style::new())[0];
        assert_eq!(row.spans[0].content, "漢a   ");
        assert_eq!(row.width(), 6);
    }

    #[test]
    fn test_the_cursor_takes_the_shape_of_the_editors_mode() {
        let origin = Point::new(2, 5);
        let (_, normal) = painted("ab", "");
        let normal = cursor(normal.expect("in sight"), origin);
        assert_eq!(
            normal,
            Cursor {
                position: origin,
                shape: CursorShape::Block
            }
        );
        let (_, insert) = painted("ab", "A");
        let insert = cursor(insert.expect("in sight"), origin);
        assert_eq!(insert.shape, CursorShape::Bar);
        assert_eq!(insert.position, Point::new(4, 5), "after the text");
        let (_, replace) = painted("ab", "R");
        assert_eq!(
            cursor_shape(replace.expect("in sight").shape),
            CursorShape::Underline
        );
    }

    #[test]
    fn test_a_selection_stands_out_and_an_error_curls_its_underline() {
        let theme = Theme::dark();
        let (surface, _) = painted("ab", "v l");
        let selected = surface.cell(0, 0).expect("a cell");
        assert_eq!(cell_style(selected, &theme), theme.style(Role::Selection));
        let mut marked = selected.clone();
        marked.style = CherryStyle::Text;
        marked.underline = Some(DecorationKind::Error);
        assert_eq!(
            cell_style(&marked, &theme),
            theme.style(Role::Text).underlined(UnderlineStyle::Curly)
        );
    }

    #[test]
    fn test_a_highlight_colors_text_and_a_selection_but_not_a_search_match() {
        let theme = Theme::dark();
        let red = Style::new().fg(Color::Indexed(1));
        let (surface, _) = painted("ab", "");
        let mut cell = surface.cell(0, 0).expect("a cell").clone();
        cell.highlight = Some(HighlightId::new(900));
        let style = |cell: &Cell| cell_style_with(cell, &theme, |_| red);
        assert_eq!(style(&cell).fg, red.fg);
        cell.style = CherryStyle::Selection;
        assert_eq!(style(&cell).fg, red.fg);
        assert_eq!(style(&cell).bg, theme.style(Role::Selection).bg);
        cell.style = CherryStyle::SearchMatch;
        assert_eq!(style(&cell), theme.style(Role::Warning));
    }
}

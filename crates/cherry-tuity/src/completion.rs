//! The completion menu of an editor view: a bordered popup by the text being
//! completed, the characters typed marked in each match and the match that
//! would be taken selected, with what that match is for in a card beside it.

use cherry_engine::{Completion, CompletionItem};
use tuity::geometry::{Point, Rect, Size};
use tuity::model::{fuzzy, scroll_to_show};
use tuity::style::{Role, Theme};
use tuity::text::{Line, SanitizeOptions, Span, Text, sanitize};
use tuity::ui::{Frame, Widget, WidgetId};
use tuity::widgets::{Block, Borders, Paragraph, Placement, Popup};

// ========================================================================
// Constants
// ========================================================================

/// The cells the border takes across, and down.
const BORDER_CELLS: u16 = 2;

/// The ids of what the menu draws, under the view's.
const POPUP_CHILD: usize = 0;
const BORDER_CHILD: usize = 1;
const CARD_CHILD: usize = 2;

/// What parts a match from what is said of it.
const DETAIL_GAP: &str = "  ";

/// The widest the card beside the menu is, and the least room it is shown
/// in, borders included.
const MAX_CARD_WIDTH: u16 = 48;
const MIN_CARD_WIDTH: u16 = 16;

/// The most rows of text the card shows.
const MAX_CARD_ROWS: u16 = 10;

/// The most matches shown at once.
const MAX_ROWS: usize = 8;

// ========================================================================
// Data Structures
// ========================================================================

/// Where a menu was drawn, for telling what a click in it is on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MenuArea {
    /// The card beside the menu, empty when there is none.
    card: Rect,
    /// The index of the match in the first row.
    first: usize,
    /// The menu, its border included.
    menu: Rect,
    /// The rows of matches.
    rows: Rect,
}

// ========================================================================
// MenuArea Implementations
// ========================================================================

impl MenuArea {
    /// Whether `point` is over the menu or its card.
    pub(crate) fn contains(&self, point: Point) -> bool {
        self.menu.contains(point) || self.card.contains(point)
    }

    /// The index of the match at `point`, if it is on one.
    pub(crate) fn item_at(&self, point: Point) -> Option<usize> {
        self.rows
            .contains(point)
            .then(|| self.first + usize::from(point.y - self.rows.y))
    }
}

// ========================================================================
// Functions
// ========================================================================

/// Draws `completion` over the frame, below `anchor` (the cell where the
/// completed text starts) or above it when only there it fits, for the view
/// `id`, which presses on it go to; returns where, or `None` for a menu
/// with no match.
pub(crate) fn draw_completion(
    frame: &mut Frame<'_>,
    completion: &Completion,
    anchor: Point,
    id: WidgetId,
    theme: &Theme,
) -> Option<MenuArea> {
    let items = completion.items();
    let selected = completion.highlighted()?;
    let shown = items.len().min(MAX_ROWS);
    let first = scroll_to_show(0, selected, shown);
    let rows: Vec<Line> = items[first..first + shown]
        .iter()
        .map(|item| completion_row(item, completion.typed(), theme))
        .collect();
    let widest = rows.iter().map(Line::width).max().unwrap_or(0);
    let size = Size::new(
        cells(widest).saturating_add(BORDER_CELLS),
        cells(shown) + BORDER_CELLS,
    );
    let mut popup = Popup::new(id.child(POPUP_CHILD), Placement::Below(anchor), size);
    let inner = popup.show(frame, theme, |frame, area| {
        let inner = Block::new(id.child(BORDER_CHILD), Borders::ALL).draw(frame, area, theme);
        for (index, (y, row)) in (inner.y..inner.bottom()).zip(&rows).enumerate() {
            let row_area = Rect::new(inner.x, y, inner.width, 1);
            frame.draw_line(row_area, row);
            if first + index == selected {
                frame.patch_style(row_area, theme.style(Role::Selection));
            }
        }
        // The view's own, so a press neither reaches what is under the menu
        // nor takes the keyboard from the view.
        frame.focus().register(id, area);
        inner
    });
    let menu = popup.rect();
    let card = items[selected]
        .documentation
        .as_deref()
        .filter(|documentation| !documentation.trim().is_empty())
        .and_then(|documentation| draw_card(frame, documentation, menu, anchor, id, theme));
    Some(MenuArea {
        card: card.unwrap_or_default(),
        first,
        menu,
        rows: inner,
    })
}

/// Draws `documentation` in a card beside `menu`, on the side with more
/// room, away from the row of `anchor`; returns where, or `None` when
/// neither side has room.
fn draw_card(
    frame: &mut Frame<'_>,
    documentation: &str,
    menu: Rect,
    anchor: Point,
    id: WidgetId,
    theme: &Theme,
) -> Option<Rect> {
    let text = sanitize(documentation.trim(), SanitizeOptions::default());
    let text = Text::raw(text.into_owned());
    frame.overlay(|frame| {
        let screen = frame.area();
        let (left, right) = (menu.x - screen.x, screen.right() - menu.right());
        let widest = text.width();
        let width = cells(widest)
            .saturating_add(BORDER_CELLS)
            .clamp(MIN_CARD_WIDTH, MAX_CARD_WIDTH);
        // The right side unless the card only fits, or fits better, left.
        let is_right = right >= width || right >= left;
        let width = width.min(if is_right { right } else { left });
        if width < MIN_CARD_WIDTH {
            return None;
        }
        let mut paragraph = Paragraph::new(id.child(CARD_CHILD), text);
        let rows = cells(paragraph.measure(width - BORDER_CELLS, theme)).min(MAX_CARD_ROWS);
        let height = rows + BORDER_CELLS;
        // Level with the menu's edge by the text, so never over its line.
        let is_below = menu.y > anchor.y;
        let area = if is_below {
            Rect::new(0, menu.y, width, height.min(screen.bottom() - menu.y))
        } else {
            let height = height.min(menu.bottom() - screen.y);
            Rect::new(0, menu.bottom() - height, width, height)
        };
        let area = Rect {
            x: if is_right {
                menu.right()
            } else {
                menu.x - width
            },
            ..area
        };
        frame.fill(area, theme.style(Role::Text));
        let inner = Block::new(id.child(BORDER_CHILD), Borders::ALL).draw(frame, area, theme);
        paragraph.draw(frame, inner, theme);
        frame.focus().register(id, area);
        Some(area)
    })
}

/// `count` as cells, at most what a screen can have.
fn cells(count: usize) -> u16 {
    u16::try_from(count).unwrap_or(u16::MAX)
}

/// The row `item` is shown as, the characters of its label that `typed`
/// matched marked, then its detail.
fn completion_row(item: &CompletionItem, typed: &str, theme: &Theme) -> Line {
    let positions = fuzzy::score(typed, &item.label).map_or_else(Vec::new, |found| found.positions);
    let (text, matched) = (theme.style(Role::Text), theme.style(Role::Accent));
    let mut row = fuzzy::highlight(&item.label, &positions, text, matched);
    if let Some(detail) = &item.detail {
        row.push(Span::styled(
            format!("{DETAIL_GAP}{detail}"),
            theme.style(Role::Dim),
        ));
    }
    row
}

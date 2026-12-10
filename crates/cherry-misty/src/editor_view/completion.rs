//! The completion popup of an [`EditorView`](crate::EditorView): Cherry's
//! open completion menu shown as misty's
//! [`CompletionList`](misty::widgets::CompletionList) under the text being
//! completed, on the cell grid as the code it completes, each match's kind
//! on a chip in its palette color, the characters typed marked, and the
//! selected match's documentation in a card beside it.

use cherry_engine::{Completion, CompletionItem, CompletionKind};
use misty::grid::CellColor;
use misty::widgets::{CompletionList, CompletionRow};
use misty::{Frame, LabelFont, Rect, TextColor, Theme, ThemeToken, Widget, fuzzy_score};

// ========================================================================
// Constants
// ========================================================================

/// The palette colors a kind's chip is tinted with: the terminal's
/// standard colors, so a theme recolors them.
const RED: u8 = 1;
const GREEN: u8 = 2;
const YELLOW: u8 = 3;
const BLUE: u8 = 4;
const MAGENTA: u8 = 5;
const CYAN: u8 = 6;

// ========================================================================
// Functions
// ========================================================================

/// Draws `completion` in the frame's overlay below `anchor` (the cell
/// where the completed text starts, in physical pixels), or above it when
/// there is no room below, in `theme`'s colors.
pub(crate) fn draw_completion(
    frame: &mut Frame,
    completion: &Completion,
    anchor: Rect,
    theme: &Theme,
) {
    let items = completion.items();
    if items.is_empty() {
        return;
    }
    let typed = completion.typed();
    let rows = items
        .iter()
        .map(|item| completion_row(item, typed))
        .collect();
    let mut list = CompletionList::new(rows, anchor);
    list.set_selected(completion.highlighted());
    frame.with_label_font(LabelFont::Cells, |frame| {
        let bounds = frame.bounds();
        list.draw(frame, bounds, theme);
    });
}

/// The row `item` is shown as, the characters of its label `typed` matched
/// marked.
fn completion_row(item: &CompletionItem, typed: &str) -> CompletionRow {
    let matches = fuzzy_score(typed, &item.label).map_or_else(Vec::new, |found| found.positions);
    let mut row = CompletionRow::new(item.label.as_str()).with_matches(matches);
    if let Some((letter, color)) = item.kind.map(kind_mark) {
        row = row.with_kind(letter).with_kind_color(color);
    }
    if let Some(detail) = &item.detail {
        row = row.with_detail(detail.as_str());
    }
    if let Some(documentation) = &item.documentation {
        row = row.with_documentation(documentation.as_str());
    }
    if let Some(source) = &item.source {
        row = row.with_source(source.as_str());
    }
    row
}

/// The letter a kind of match is marked with, and the color of its chip: a
/// palette color, so a theme change recolors it, or the muted color.
fn kind_mark(kind: CompletionKind) -> (char, TextColor) {
    let (letter, tone) = match kind {
        CompletionKind::Class => ('c', Some(YELLOW)),
        CompletionKind::Constant => ('#', Some(RED)),
        CompletionKind::Enum => ('e', Some(YELLOW)),
        CompletionKind::Field => ('p', Some(CYAN)),
        CompletionKind::File => ('/', None),
        CompletionKind::Function => ('f', Some(MAGENTA)),
        CompletionKind::Keyword => ('k', Some(BLUE)),
        CompletionKind::Method => ('m', Some(MAGENTA)),
        CompletionKind::Module => ('n', Some(BLUE)),
        CompletionKind::Snippet => ('s', Some(GREEN)),
        CompletionKind::Text => ('w', None),
        CompletionKind::Type => ('t', Some(YELLOW)),
        CompletionKind::Variable => ('v', Some(CYAN)),
        _ => ('?', None),
    };
    let color = match tone {
        Some(index) => TextColor::Palette(CellColor::Indexed(index)),
        None => ThemeToken::Muted.into(),
    };
    (letter, color)
}

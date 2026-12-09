//! The view's scrollbar: misty's [`misty::widgets::Scrollbar`] down the
//! view's right edge, shown while the text's screen rows overflow the
//! view. Misty says how it looks, when it shows and fades, and how the
//! pointer drags it; this keeps it in screen rows, the unit the engine
//! scrolls the view by.

use cherry_engine::ViewRows;
use std::time::Instant;

use misty::widgets::{ScrollMetrics, Scrollbar as MistyScrollbar, ScrollbarResponse};
use misty::{Frame, Input, Point, Rect, ScrollbarShow, Theme};

// ========================================================================
// Constants
// ========================================================================

/// How wide the strip the scrollbar takes at the view's right is, in
/// logical pixels.
pub(super) const STRIP_WIDTH: f32 = MistyScrollbar::TRACK_WIDTH;

// ========================================================================
// Data Structures
// ========================================================================

/// The scrollbar's state between frames.
#[derive(Debug, Default)]
pub(super) struct Scrollbar {
    /// Misty's bar, in screen rows.
    bar: MistyScrollbar,
    /// When scrollbars show, as the theme last drawn in said.
    show: ScrollbarShow,
}

// ========================================================================
// Scrollbar Implementations
// ========================================================================

impl Scrollbar {
    /// Lays the scrollbar out in `strip` for `rows` and draws it in
    /// `theme`'s colors as of `now`; nothing while the rows fit the view.
    pub(super) fn draw(
        &mut self,
        frame: &mut Frame,
        strip: Rect,
        rows: Option<ViewRows>,
        theme: &Theme,
        now: Instant,
    ) {
        self.show = theme.scrollbar_show;
        match rows {
            Some(rows) => {
                let metrics =
                    ScrollMetrics::new(rows.total as f32, rows.shown as f32, rows.top as f32);
                self.bar.set(strip, metrics, frame.scale_factor(), now);
            }
            None => self.bar.clear(),
        }
        self.bar.draw(frame, theme, now);
    }

    /// When its next frame is due at `now`, while it fades; `None` once it
    /// is still.
    pub(super) fn next_frame(&self, now: Instant) -> Option<Instant> {
        self.bar.next_frame(self.show, now)
    }

    /// Reacts to the pointer `input`, as misty's bar does. Returns whether
    /// the scrollbar took the input, and the screen row the view's top is
    /// to go to, if the thumb moved.
    pub(super) fn handle(&mut self, input: &Input) -> (bool, Option<usize>) {
        match self.bar.handle(input, Instant::now()) {
            ScrollbarResponse::ScrollTo(top) => (true, Some(top.round() as usize)),
            ScrollbarResponse::Took => (true, None),
            _ => (false, None),
        }
    }

    /// Whether the bar is lit: the pointer over it, or dragging.
    pub(super) fn is_lit(&self) -> bool {
        self.bar.is_lit()
    }

    /// Whether `point` is over the strip, while the scrollbar shows.
    pub(super) fn is_over(&self, point: Point) -> bool {
        self.bar.is_over(point)
    }
}

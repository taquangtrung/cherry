//! [`EditorView`]: one view of a Cherry [`Editor`] as a tuity widget. The
//! app owns the editor and lends it for each call, as it lends a transcript
//! its blocks, so the editor's documents stay the app's to open, save, and
//! read.
//!
//! While it has the keyboard, keys go to Cherry's keymap and a paste goes
//! in at the cursor as one undo step. Drawing sizes the view to its area,
//! paints it in the theme's roles, and places the cursor in the shape the
//! editor's mode asks for.

use std::time::Instant;

use cherry_engine::keys::Timestamp;
use cherry_engine::{Edit, Editor, Handled, Surface, ViewId, render_view};
use tuity::app::{EventCx, Frame, Response, Theme, Widget, WidgetId};
use tuity::backend::Input;
use tuity::core::geometry::{Point, Rect};

use crate::keys::to_cherry;
use crate::paint::{cell_style, cursor, lines};

// ========================================================================
// Data Structures
// ========================================================================

/// A view of a Cherry editor, drawn and fed input as a tuity widget.
#[derive(Debug)]
pub struct EditorView {
    /// Where it was last drawn.
    area: Rect,
    /// The origin of the timestamps it gives Cherry.
    epoch: Instant,
    /// Whether it has the keyboard.
    focused: bool,
    /// Its id.
    id: WidgetId,
    /// The cells the view was last painted into.
    surface: Surface,
    /// The editor's view it shows.
    view: ViewId,
}

/// An [`EditorView`] lent its editor for one call: the widget tuity
/// draws and routes input to.
#[derive(Debug)]
pub struct LentEditor<'a> {
    /// The editor lent.
    editor: &'a mut Editor,
    /// The widget.
    widget: &'a mut EditorView,
}

/// What an editor view did with an input.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum EditorResponse {
    /// The input was not for it, or Cherry bound nothing to the key.
    Ignored,
    /// Cherry took it.
    Used,
}

// ========================================================================
// EditorView Implementations
// ========================================================================

impl EditorView {
    /// A widget showing `view` of the editor it will be lent.
    pub fn new(id: WidgetId, view: ViewId) -> Self {
        Self {
            area: Rect::default(),
            epoch: Instant::now(),
            focused: false,
            id,
            surface: Surface::new(0, 0),
            view,
        }
    }

    /// The editor's view it shows.
    pub fn view(&self) -> ViewId {
        self.view
    }

    /// The widget lent `editor`, for one call.
    pub fn lend<'a>(&'a mut self, editor: &'a mut Editor) -> LentEditor<'a> {
        LentEditor {
            editor,
            widget: self,
        }
    }

    /// `now` on the clock Cherry's timestamps count from.
    fn timestamp(&self, now: Instant) -> Timestamp {
        Timestamp::from_duration(now.saturating_duration_since(self.epoch))
    }
}

// ========================================================================
// LentEditor Implementations
// ========================================================================

impl Widget for LentEditor<'_> {
    type Output = ();
    type Response = EditorResponse;

    fn id(&self) -> WidgetId {
        self.widget.id
    }

    fn handle(&mut self, input: &Input, cx: &mut EventCx<'_>) -> EditorResponse {
        let view = self.widget.view;
        let used = match input {
            Input::Key(key) if self.widget.focused => to_cherry(*key).is_some_and(|key| {
                let now = self.widget.timestamp(cx.now());
                self.editor.handle_key(view, key, now) == Handled::Consumed
            }),
            Input::Paste(text) if self.widget.focused => paste(self.editor, view, text),
            _ => false,
        };
        match used {
            true => EditorResponse::Used,
            false => EditorResponse::Ignored,
        }
    }

    fn draw(&mut self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        let widget = &mut *self.widget;
        widget.area = area;
        frame.focus().register(widget.id, area);
        self.editor
            .resize_view(widget.view, area.width, area.height);
        let shown = render_view(self.editor, widget.view, &mut widget.surface);
        let rows = lines(&widget.surface, |cell, _, _| cell_style(cell, theme));
        for (y, row) in (area.y..area.bottom()).zip(&rows) {
            frame.draw_line(Rect::new(area.x, y, area.width, 1), row);
        }
        if let Some(shown) = shown.filter(|_| widget.focused) {
            frame.set_cursor(Some(cursor(shown, Point::new(area.x, area.y))));
        }
    }

    /// A row per line of the document, so an editor in a column grows with
    /// its text; give it a height to scroll a long one instead.
    fn measure(&self, _width: u16, _theme: &Theme) -> usize {
        let view = self.editor.view(self.widget.view);
        view.and_then(|view| self.editor.document(view.document()))
            .map_or(1, |document| document.line_count().max(1))
    }

    fn set_focused(&mut self, focused: bool) {
        self.widget.focused = focused;
    }

    fn is_focused(&self) -> bool {
        self.widget.focused
    }
}

// ========================================================================
// EditorResponse Implementations
// ========================================================================

impl Response for EditorResponse {
    fn is_ignored(&self) -> bool {
        *self == Self::Ignored
    }
}

// ========================================================================
// Functions
// ========================================================================

/// Puts `text` in at the cursor of `view` as one undo step, its line breaks
/// made `\n`; whether there was text to put in.
fn paste(editor: &mut Editor, view: ViewId, text: &str) -> bool {
    let Some(at) = editor.view(view).map(|view| view.cursor()) else {
        return false;
    };
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    if text.is_empty() {
        return false;
    }
    editor.apply_edits(
        view,
        vec![Edit {
            range: at..at,
            text,
        }],
    );
    true
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use cherry_engine::{EditingStyle, EditorOptions};
    use tuity::app::{Application, Effect};
    use tuity::core::cell::CursorShape;
    use tuity::core::geometry::Size;
    use tuity::testing::TestWindow;

    use super::*;

    /// An editor in Vim style and the widget showing its one view.
    struct Notes {
        editor: Editor,
        view: EditorView,
    }

    impl Notes {
        fn new(text: &str) -> Self {
            let options = EditorOptions {
                editing_style: EditingStyle::Vim,
                ..EditorOptions::default()
            };
            let mut editor = Editor::new(options);
            let document = editor.open_document(text);
            let view = editor.new_view(document).expect("the document is open");
            Self {
                editor,
                view: EditorView::new(WidgetId::new("notes"), view),
            }
        }

        fn text(&self) -> String {
            let view = self.editor.view(self.view.view()).expect("the view");
            let document = self.editor.document(view.document()).expect("its document");
            document.text_with_line_endings()
        }
    }

    impl Application for Notes {
        type Message = Effect;

        fn handle(&mut self, input: &Input, cx: &mut EventCx<'_>) {
            let view = &mut self.view;
            let editor = &mut self.editor;
            cx.dispatch(input, |_, input, cx| {
                !view.lend(editor).handle(input, cx).is_ignored()
            });
            cx.request_redraw();
        }

        fn update(&mut self, _message: Effect, _cx: &mut EventCx<'_>) {}

        fn draw(&mut self, frame: &mut Frame<'_>, theme: &Theme) {
            let area = frame.area();
            if frame.focus().focused().is_none() {
                frame.focus().focus(self.view.id);
            }
            let mut lent = self.view.lend(&mut self.editor);
            frame.focus().sync(&mut lent);
            lent.draw(frame, area, theme);
        }
    }

    #[test]
    fn test_keys_edit_through_cherrys_keymap_and_the_cursor_follows_the_mode() {
        let mut window = TestWindow::new(Notes::new("world"), Size::new(12, 2));
        assert_eq!(window.rows()[0], "world");
        assert_eq!(
            window.cursor().map(|cursor| cursor.shape),
            Some(CursorShape::Block)
        );
        window.key("i").type_text("hello ");
        assert_eq!(window.rows()[0], "hello world");
        assert_eq!(
            window.cursor().map(|cursor| cursor.shape),
            Some(CursorShape::Bar)
        );
        window.key("<esc>").key("u");
        assert_eq!(window.app().text(), "world", "one undo step");
    }

    #[test]
    fn test_a_paste_goes_in_at_the_cursor_as_one_undo_step() {
        let mut window = TestWindow::new(Notes::new("ab"), Size::new(12, 3));
        window.key("l").paste("x\r\ny");
        assert_eq!(window.app().text(), "ax\nyb");
        window.key("u");
        assert_eq!(window.app().text(), "ab");
    }
}

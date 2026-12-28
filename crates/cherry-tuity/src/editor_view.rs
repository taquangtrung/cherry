//! [`EditorView`]: one view of a Cherry [`Editor`] as a tuity widget. The
//! app owns the editor and lends it for each call, as it lends a transcript
//! its blocks, so the editor's documents stay the app's to open, save, and
//! read.
//!
//! While it has the keyboard, keys go to Cherry's keymap and a paste goes
//! in at the cursors as one undo step. A press over the view moves the
//! cursor (Shift extends the selection), a drag selects, a double click
//! selects a word and a triple click a line, and the wheel scrolls. Drawing
//! sizes the view to its area, paints it in the theme's roles, and places
//! the cursor in the shape the editor's mode asks for; an open prompt (`:`,
//! `/`) takes the bottom row, and the cursor with it.
//!
//! Some of what an editor does waits on time: a half-typed key sequence, a
//! completion menu, highlighting left to do. The app passes
//! [`Application::about_to_wait`](tuity::ui::Application::about_to_wait) on
//! to [`Widget::about_to_wait`], which settles what is due and says when to
//! come back.

use std::mem;
use std::time::Instant;

use cherry_engine::{
    Editor, Handled, MouseEvent, MouseEventKind, Surface, ViewId, render_prompt, render_view,
};
use tuity::backend::{Input, PointerButton};
use tuity::geometry::{Point, Rect};
use tuity::key::Mods;
use tuity::style::Theme;
use tuity::ui::{EventCx, Frame, Response, Widget, WidgetId};

use crate::clock;
use crate::keys::{mods_to_cherry, to_cherry};
use crate::paint::{cell_style, cursor, lines};

// ========================================================================
// Constants
// ========================================================================

/// The rows one notch of the wheel scrolls in Cherry. tuity counts the
/// wheel in rows, so a turn of fewer rows still scrolls one notch.
const ROWS_PER_NOTCH: u16 = 3;

// ========================================================================
// Data Structures
// ========================================================================

/// A view of a Cherry editor, drawn and fed input as a tuity widget.
#[derive(Debug)]
pub struct EditorView {
    /// Where the text was last drawn, the prompt's row left out.
    area: Rect,
    /// Whether it has the keyboard.
    focused: bool,
    /// Its id.
    id: WidgetId,
    /// Whether the primary button is held from a press over the text.
    pressed: bool,
    /// The cells the prompt was last painted into.
    prompt_surface: Surface,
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
            focused: false,
            id,
            pressed: false,
            prompt_surface: Surface::new(0, 0),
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

    /// The Cherry mouse events `input` makes over the text as last drawn,
    /// `clicks` presses into a multiple click: none for an input that is not
    /// the pointer's or falls outside the text, several for a wheel turned
    /// several notches.
    fn mouse_events(&mut self, input: &Input, clicks: u8) -> Vec<MouseEvent> {
        match input {
            Input::PointerButton(button) if button.button == PointerButton::Left => {
                if !button.pressed {
                    let was_pressed = mem::take(&mut self.pressed);
                    return was_pressed
                        .then(|| self.event_near(MouseEventKind::Release, button.position))
                        .flatten()
                        .into_iter()
                        .collect();
                }
                // Shift extends the selection, so its presses are not counted.
                let kind = match clicks {
                    _ if button.mods.contains(Mods::SHIFT) => MouseEventKind::Press,
                    2 => MouseEventKind::DoubleClick,
                    3 => MouseEventKind::TripleClick,
                    _ => MouseEventKind::Press,
                };
                let press = self.event_at(kind, button.position);
                self.pressed = press.is_some();
                press
                    .map(|press| press.with_mods(mods_to_cherry(button.mods)))
                    .into_iter()
                    .collect()
            }
            Input::PointerMoved(moved)
                if self.pressed && moved.button == Some(PointerButton::Left) =>
            {
                self.event_near(MouseEventKind::Drag, moved.position)
                    .into_iter()
                    .collect()
            }
            Input::Wheel(wheel) if wheel.rows != 0 => {
                let kind = match wheel.rows > 0 {
                    true => MouseEventKind::ScrollDown,
                    false => MouseEventKind::ScrollUp,
                };
                let notches = wheel.rows.unsigned_abs().div_ceil(ROWS_PER_NOTCH);
                self.event_at(kind, wheel.position)
                    .map(|notch| vec![notch; usize::from(notches)])
                    .unwrap_or_default()
            }
            _ => Vec::new(),
        }
    }

    /// An event of `kind` in the cell at `point`, when it is over the text.
    fn event_at(&self, kind: MouseEventKind, point: Point) -> Option<MouseEvent> {
        self.area
            .contains(point)
            .then(|| MouseEvent::new(kind, point.x - self.area.x, point.y - self.area.y))
    }

    /// An event of `kind` in the cell of the text nearest `point`, for a
    /// drag that left it; `None` when the text has no cells.
    fn event_near(&self, kind: MouseEventKind, point: Point) -> Option<MouseEvent> {
        let last = Point::new(
            self.area.right().checked_sub(1)?,
            self.area.bottom().checked_sub(1)?,
        );
        let near = Point::new(
            point.x.min(last.x).max(self.area.x),
            point.y.min(last.y).max(self.area.y),
        );
        self.event_at(kind, near)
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
        let handled = match input {
            Input::Key(key) if self.widget.focused => to_cherry(*key)
                .map_or(Handled::Ignored, |key| {
                    self.editor.handle_key(view, key, clock::stamp(cx.now()))
                }),
            Input::Paste(text) if self.widget.focused => self.editor.paste_text(view, text),
            _ => {
                let mut handled = Handled::Ignored;
                for event in self.widget.mouse_events(input, cx.click_count()) {
                    if self.editor.handle_mouse(view, event) == Handled::Consumed {
                        handled = Handled::Consumed;
                    }
                }
                handled
            }
        };
        match handled {
            Handled::Consumed => {
                cx.request_redraw();
                EditorResponse::Used
            }
            Handled::Ignored => EditorResponse::Ignored,
        }
    }

    fn draw(&mut self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        let widget = &mut *self.widget;
        frame.focus().register(widget.id, area);
        let has_prompt = self
            .editor
            .view(widget.view)
            .is_some_and(|view| view.prompt().is_some());
        let (text, prompt) = area.split_bottom(u16::from(has_prompt));
        widget.area = text;
        self.editor
            .resize_view(widget.view, text.width, text.height);
        let mut shown = render_view(self.editor, widget.view, &mut widget.surface);
        draw_surface(frame, &widget.surface, text, theme);
        let mut origin = Point::new(text.x, text.y);
        if has_prompt {
            shown = render_prompt(self.editor, widget.view, &mut widget.prompt_surface);
            draw_surface(frame, &widget.prompt_surface, prompt, theme);
            origin = Point::new(prompt.x, prompt.y);
        }
        if let Some(shown) = shown.filter(|_| widget.focused) {
            frame.set_cursor(Some(cursor(shown, origin)));
        }
    }

    /// Settles whatever of the editor is due (every view's half-typed keys,
    /// a completion menu, highlighting), asking for a frame when something
    /// changed, and says when to come back. What it settled may have left
    /// requests, so take the editor's after it.
    fn about_to_wait(&mut self, cx: &mut EventCx<'_>) -> Option<Instant> {
        if self.editor.tick(clock::stamp(cx.now())) {
            cx.request_redraw();
        }
        self.editor.deadline().map(clock::instant)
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

/// Draws the rows of `surface` into `area` in the roles of `theme`.
fn draw_surface(frame: &mut Frame<'_>, surface: &Surface, area: Rect, theme: &Theme) {
    let rows = lines(surface, |cell, _, _| cell_style(cell, theme));
    for (y, row) in (area.y..area.bottom()).zip(&rows) {
        frame.draw_line(Rect::new(area.x, y, area.width, 1), row);
    }
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use cherry_engine::{EditingStyle, EditorOptions, Mode};
    use tuity::cell::CursorShape;
    use tuity::geometry::Size;
    use tuity::testing::TestWindow;
    use tuity::ui::{Application, Effect};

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

        fn about_to_wait(&mut self, cx: &mut EventCx<'_>) -> Option<Instant> {
            self.view.lend(&mut self.editor).about_to_wait(cx)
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

    #[test]
    fn test_an_open_prompt_takes_the_bottom_row_the_cursor_and_a_paste() {
        let mut window = TestWindow::new(Notes::new("one\ntwo\nsix"), Size::new(12, 4));
        window.key("/").paste("si\n");
        assert_eq!(window.rows(), ["one", "two", "six", "/si"]);
        let cursor = window.cursor().expect("the prompt has the cursor");
        assert_eq!(cursor.position, Point::new(3, 3));
        assert_eq!(cursor.shape, CursorShape::Bar);
        window.key("<cr>");
        assert_eq!(window.rows(), ["one", "two", "six", ""]);
        let cursor = window.cursor().expect("the text has it back");
        assert_eq!(cursor.position, Point::new(0, 2));
        assert_eq!(window.app().text(), "one\ntwo\nsix");
    }

    #[test]
    fn test_the_mouse_moves_the_cursor_selects_by_clicks_and_drags_and_scrolls() {
        let mut window = TestWindow::new(Notes::new("one two\nsix"), Size::new(12, 2));
        window.click(Point::new(5, 0)).key("x");
        assert_eq!(window.app().text(), "one to\nsix");
        window.advance(Duration::from_secs(1));
        window.click(Point::new(1, 0)).click(Point::new(1, 0));
        window.key("d");
        assert_eq!(window.app().text(), " to\nsix", "a double click is a word");
        window.drag(Point::new(0, 0), Point::new(1, 0)).key("d");
        assert_eq!(window.app().text(), "o\nsix");

        let text: String = (0..20).map(|line| format!("{line}\n")).collect();
        let mut window = TestWindow::new(Notes::new(&text), Size::new(12, 4));
        window.wheel(Point::new(0, 0), 3);
        assert_eq!(window.rows()[0], "3");
        window.wheel(Point::new(0, 0), -1);
        assert_eq!(window.rows()[0], "0");
    }

    #[test]
    fn test_a_half_typed_sequence_settles_when_its_timeout_passes() {
        let mut notes = Notes::new("ab");
        notes
            .editor
            .bind(Mode::Normal, &["Q"], "delete_char")
            .expect("a command");
        notes
            .editor
            .bind(Mode::Normal, &["Q Q"], "undo")
            .expect("a command");
        let timeout = notes.editor.options().key_timeout;
        let mut window = TestWindow::new(notes, Size::new(12, 1));
        window.key("Q");
        assert_eq!(window.rows()[0], "ab", "it may yet be the longer one");
        window.advance(timeout);
        assert_eq!(window.rows()[0], "b", "drawn with no further input");
    }
}

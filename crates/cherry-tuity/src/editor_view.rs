//! [`EditorView`]: one view of a Cherry [`Editor`] as a tuity widget. The
//! app owns the editor and lends it for each call, as it lends a transcript
//! its blocks, so the editor's documents stay the app's to open, save, and
//! read.
//!
//! While it has the keyboard, keys go to Cherry's keymap and a paste goes
//! in at the cursors as one undo step. A press over the view moves the
//! cursor (Shift extends the selection), a drag selects, a double click
//! selects a word and a triple click a line, and the wheel scrolls. A press
//! on a match of an open completion menu takes the match. Drawing
//! sizes the view to its area, paints it in the theme's roles, and places
//! the cursor in the shape the editor's mode asks for; an open prompt (`:`,
//! `/`) takes the bottom row, and the cursor with it, and an open
//! completion menu shows by the text it completes.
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
use tuity::style::{Style, Theme};
use tuity::ui::{Effect, EventCx, Frame, Response, Widget, WidgetId};

use crate::clipboard::EditorClipboard;
use crate::clock;
use crate::completion::{MenuArea, draw_completion};
use crate::keys::{mods_to_cherry, to_cherry};
use crate::paint::{cell_style, cell_style_with, cursor, lines};

// ========================================================================
// Constants
// ========================================================================

/// The command that types the match chosen in a completion menu and closes
/// it.
const ACCEPT_COMPLETION: &str = "accept_completion";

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
    /// The clipboard whose copies it sends to the terminal, if any.
    clipboard: Option<EditorClipboard>,
    /// Whether it has the keyboard.
    focused: bool,
    /// The style of each highlight id, or `None` for the theme's.
    highlight_styles: Option<Vec<Style>>,
    /// Its id.
    id: WidgetId,
    /// Where the completion menu was last drawn, while one is open.
    menu: Option<MenuArea>,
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
            clipboard: None,
            focused: false,
            highlight_styles: None,
            id,
            menu: None,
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

    /// Sends what is copied to `clipboard` on to the terminal after each
    /// input and wait. Give the editor a clone of the same one with
    /// [`Editor::set_clipboard`].
    pub fn set_clipboard(&mut self, clipboard: EditorClipboard) {
        self.clipboard = Some(clipboard);
    }

    /// Draws text highlighted as the id `n` in `styles[n]`, in place of the
    /// theme's syntax colors: what a host whose own highlighter numbers its
    /// highlights sets. An id past the end draws as plain text.
    pub fn set_highlight_styles(&mut self, styles: Vec<Style>) {
        self.highlight_styles = Some(styles);
    }

    /// The widget lent `editor`, for one call.
    pub fn lend<'a>(&'a mut self, editor: &'a mut Editor) -> LentEditor<'a> {
        LentEditor {
            editor,
            widget: self,
        }
    }

    /// Sends the text the editor copied, if any, to the terminal.
    fn send_copied(&self, cx: &mut EventCx<'_>) {
        if let Some(text) = self
            .clipboard
            .as_ref()
            .and_then(EditorClipboard::take_copied)
        {
            cx.push(Effect::Copy(text));
        }
    }

    /// Draws the rows of `surface` into `area` in the roles of `theme` and
    /// the view's highlight styles.
    fn draw_surface(&self, frame: &mut Frame<'_>, surface: &Surface, area: Rect, theme: &Theme) {
        let rows = lines(surface, |cell, _, _| match &self.highlight_styles {
            Some(styles) => cell_style_with(cell, theme, |id| {
                let style = styles.get(usize::from(id.index()));
                style.copied().unwrap_or_default()
            }),
            None => cell_style(cell, theme),
        });
        for (y, row) in (area.y..area.bottom()).zip(&rows) {
            frame.draw_line(Rect::new(area.x, y, area.width, 1), row);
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

impl LentEditor<'_> {
    /// Takes `input` when it is a press or a turn of the wheel over the open
    /// completion menu, so the text under the menu never sees it: a press of
    /// the primary button on a match types the match and closes the menu.
    /// Returns whether it took it.
    fn take_menu_input(&mut self, input: &Input) -> bool {
        let (point, is_pick) = match input {
            Input::PointerButton(button) if button.pressed => {
                (button.position, button.button == PointerButton::Left)
            }
            Input::Wheel(wheel) => (wheel.position, false),
            _ => return false,
        };
        let Some(menu) = self.widget.menu.filter(|menu| menu.contains(point)) else {
            return false;
        };
        let view = self.widget.view;
        if let Some(index) = menu.item_at(point).filter(|_| is_pick)
            && self.editor.select_completion(view, index)
        {
            let accepted = self.editor.run_command(view, ACCEPT_COMPLETION, None);
            debug_assert!(accepted.is_ok(), "a built-in command");
        }
        true
    }
}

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
            _ if self.take_menu_input(input) => Handled::Consumed,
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
        self.widget.send_copied(cx);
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
        widget.draw_surface(frame, &widget.surface, text, theme);
        let mut origin = Point::new(text.x, text.y);
        if has_prompt {
            shown = render_prompt(self.editor, widget.view, &mut widget.prompt_surface);
            widget.draw_surface(frame, &widget.prompt_surface, prompt, theme);
            origin = Point::new(prompt.x, prompt.y);
        }
        if let Some(shown) = shown.filter(|_| widget.focused) {
            frame.set_cursor(Some(cursor(shown, origin)));
        }
        let completion = self
            .editor
            .view(widget.view)
            .and_then(|view| view.completion());
        widget.menu = completion.and_then(|completion| {
            let (column, row) = self.editor.screen_cell(widget.view, completion.anchor())?;
            let anchor = Point::new(text.x + column, text.y + row);
            draw_completion(frame, completion, anchor, widget.id, theme)
        });
    }

    /// Settles whatever of the editor is due (every view's half-typed keys,
    /// a completion menu, highlighting), asking for a frame when something
    /// changed, and says when to come back. What it settled may have left
    /// requests, so take the editor's after it.
    fn about_to_wait(&mut self, cx: &mut EventCx<'_>) -> Option<Instant> {
        if self.editor.tick(clock::stamp(cx.now())) {
            cx.request_redraw();
        }
        self.widget.send_copied(cx);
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
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use cherry_engine::{
        CompletionAnswer, CompletionItem, CompletionProvider, CompletionRequest, EditingStyle,
        EditorOptions, Mode,
    };
    use tuity::cell::CursorShape;
    use tuity::geometry::Size;
    use tuity::style::Role;
    use tuity::testing::TestWindow;
    use tuity::ui::Application;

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
    fn test_the_completion_menu_opens_by_the_text_and_follows_the_match_chosen() {
        let words: Vec<String> = (0..12).map(|word| format!("ab{word:02}")).collect();
        let notes = Notes::new(&format!("\n{}", words.join(" ")));
        let mut window = TestWindow::new(notes, Size::new(12, 14));
        window.key("i").type_text("x ab").key("<C-x>").key("<C-n>");
        let rows = window.rows();
        assert_eq!(rows[0], "x ab00");
        assert_eq!(rows[1..4], ["ab┌────┐1 ab", "  │ab00│", "  │ab01│"]);
        assert_eq!(rows[10], "  └────┘", "eight matches at most");
        let selection = Theme::dark().style(Role::Selection).bg;
        assert_eq!(window.cell(Point::new(3, 2)).style.bg, selection);
        assert_ne!(window.cell(Point::new(3, 3)).style.bg, selection);
        for _ in 0..9 {
            window.key("<C-n>");
        }
        assert_eq!(window.rows()[9], "  │ab09│", "scrolled to the match typed");
        assert_eq!(window.cell(Point::new(3, 9)).style.bg, selection);
        window.key("<esc>");
        assert_eq!(window.rows()[2], "", "closed with the menu");
    }

    #[test]
    fn test_a_click_on_a_match_types_it_and_leaves_the_text_under_the_menu_alone() {
        let notes = Notes::new("\nab1 ab2 ab3\nlast line\nend");
        let mut window = TestWindow::new(notes, Size::new(20, 8));
        window.key("i").type_text("ab").key("<C-x>").key("<C-n>");
        assert_eq!(window.rows()[2..4], ["│ab1│line", "│ab2│"]);
        window.click(Point::new(0, 2)).wheel(Point::new(1, 2), 3);
        assert_eq!(
            window.rows()[0],
            "ab1",
            "the border and the wheel do nothing"
        );
        window.click(Point::new(2, 4));
        assert_eq!(window.rows()[0..3], ["ab3", "ab1 ab2 ab3", "last line"]);
        // The keyboard stays with the text, after the match typed.
        window.type_text("!");
        assert_eq!(window.rows()[0], "ab3!");
    }

    #[test]
    fn test_the_chosen_matchs_documentation_shows_beside_the_menu_where_it_fits() {
        /// Offers one match with documentation and one without.
        #[derive(Debug)]
        struct Documented;
        impl CompletionProvider for Documented {
            fn complete(&self, _request: &CompletionRequest<'_>) -> CompletionAnswer {
                CompletionAnswer::Items(vec![
                    CompletionItem::new("abs").with_documentation("The absolute\tvalue of it."),
                    CompletionItem::new("abc"),
                ])
            }
        }
        let open = |text: &str, keys: &str, size: Size| {
            let mut notes = Notes::new(text);
            let view = notes.editor.view(notes.view.view()).expect("the view");
            let document = view.document();
            notes
                .editor
                .set_completion_providers(document, vec![Box::new(Documented)]);
            let mut window = TestWindow::new(notes, size);
            window.type_text(keys).key("<C-x>").key("<C-o>");
            window
        };
        let mut window = open("", "ia", Size::new(24, 6));
        assert_eq!(
            window.rows(),
            [
                "abs",
                "┌───┐┌─────────────────┐",
                "│abs││The absolute     │",
                "│abc││value of it.     │",
                "└───┘└─────────────────┘",
                "",
            ]
        );
        window.click(Point::new(8, 2));
        assert_eq!(window.rows()[0], "abs", "a click on the card does nothing");
        window.key("<C-n>");
        assert_eq!(window.rows()[2], "│abs│", "nothing to say of the other");

        let window = open("", "ia", Size::new(18, 6));
        assert_eq!(window.rows()[2], "│abs│", "no room on either side");

        let window = open("\n\n\n\n\n", "GA                    a", Size::new(26, 6));
        let rows = window.rows();
        assert!(
            rows[4].ends_with(" abs"),
            "the line stays in sight: {rows:?}"
        );
        assert!(rows[1].contains("The absolute"), "left, above: {rows:?}");
    }

    #[test]
    fn test_a_copy_to_the_clipboard_reaches_the_terminal_once_and_pastes_back() {
        let clipboard = EditorClipboard::default();
        let mut notes = Notes::new("one");
        notes.editor.set_clipboard(clipboard.clone());
        notes.view.set_clipboard(clipboard);
        let mut window = TestWindow::new(notes, Size::new(12, 2));
        window.type_text("\"+yiw");
        assert_eq!(window.effects(), [Effect::Copy("one".to_string())]);
        window.type_text("\"*yl\"+P");
        assert_eq!(window.effects(), [], "the primary selection stays here");
        assert_eq!(window.app().text(), "oneone");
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

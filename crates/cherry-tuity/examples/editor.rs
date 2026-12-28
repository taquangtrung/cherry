//! A file editor in the terminal: a Cherry view over a status line.
//!
//! It opens the file named on the command line, or an empty text when there
//! is none, and does what the editor asks for: `:w` saves, `:q` quits, `:r`
//! reads a file in, and notices show on the status line. `--vim`, `--emacs`,
//! and `--standard` pick the editing style; Cherry's own otherwise.
//!
//! ```sh
//! cargo run -p cherry-tuity --example editor -- --vim notes.txt
//! ```

use std::env;
use std::error::Error;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::Instant;

use cherry_tuity::EditorView;
use cherry_tuity::engine::{
    Document, DocumentId, EditingStyle, Editor, EditorOptions, HostRequest, ReadIntoRequest,
};
use tuity::backend::Input;
use tuity::runtime::{RunOptions, run};
use tuity::style::{Role, Theme};
use tuity::text::Line;
use tuity::ui::{Application, EventCx, Frame, Response, Widget, WidgetId};
use tuity::widgets::{Segment, StatusLine};

// ========================================================================
// Constants
// ========================================================================

/// The id of the editor's view.
const EDITOR: WidgetId = WidgetId::new("editor");

/// The id of the status line.
const STATUS: WidgetId = WidgetId::new("status");

/// The rows the status line takes.
const STATUS_ROWS: u16 = 1;

/// The priorities of the status line's segments: a narrow window drops the
/// lowest first.
const NAME_PRIORITY: u8 = 1;
const NOTICE_PRIORITY: u8 = 2;

/// The name shown for a text with no file.
const NO_NAME: &str = "[No Name]";

/// What marks a name whose changes are not saved.
const MODIFIED_MARK: &str = " [+]";

/// The arguments that pick an editing style.
const STYLE_FLAGS: [(&str, EditingStyle); 3] = [
    ("--emacs", EditingStyle::Emacs),
    ("--standard", EditingStyle::Standard),
    ("--vim", EditingStyle::Vim),
];

// ========================================================================
// Data Structures
// ========================================================================

/// The app: the editor, the widget showing its one view, and the file.
struct App {
    /// The document being edited.
    document: DocumentId,
    /// The editor, which the app owns and lends to the widget.
    editor: Editor,
    /// The last notice, shown on the status line until the next key.
    notice: String,
    /// The file the document is saved to.
    path: Option<PathBuf>,
    /// The widget showing the editor's view.
    view: EditorView,
}

// ========================================================================
// App Implementations
// ========================================================================

impl App {
    /// An app editing the file at `path` in `style`, or an empty text when
    /// there is no path or no file there yet.
    fn open(path: Option<PathBuf>, style: EditingStyle) -> io::Result<Self> {
        let text = match &path {
            Some(path) if path.exists() => fs::read_to_string(path)?,
            Some(_) | None => String::new(),
        };
        let mut editor = Editor::new(EditorOptions {
            editing_style: style,
            line_numbers: true,
            ..EditorOptions::default()
        });
        let document = editor.open_document(&text);
        let name = path.as_ref().map(|path| path.display().to_string());
        editor.set_document_name(document, name.as_deref());
        let view = editor
            .new_view(document)
            .expect("the document was just opened");
        Ok(Self {
            document,
            editor,
            notice: String::new(),
            path,
            view: EditorView::new(EDITOR, view),
        })
    }

    /// Does what the editor asked for since the last call.
    fn act_on_requests(&mut self, cx: &mut EventCx<'_>) {
        for request in self.editor.take_requests() {
            match request {
                HostRequest::Notice(notice) => self.notice = notice.message,
                HostRequest::Quit(_) => cx.quit(),
                HostRequest::ReadInto(read) => self.read_into(read),
                HostRequest::Save(_) => self.save(),
                // This app has one file and no fields: the rest is not for it.
                _ => {}
            }
            cx.request_redraw();
        }
    }

    /// Reads the file `read` names, else the one being edited, into the
    /// text.
    fn read_into(&mut self, read: ReadIntoRequest) {
        let Some(path) = read.path.map(PathBuf::from).or_else(|| self.path.clone()) else {
            self.notice = "No file name to read".to_string();
            return;
        };
        match fs::read_to_string(&path) {
            Ok(text) => self.editor.insert_lines(read.view, read.line, &text),
            Err(err) => self.notice = format!("Cannot read {}: {err}", path.display()),
        }
    }

    /// Writes the document to its file and tells the editor it is saved.
    fn save(&mut self) {
        let Some(path) = &self.path else {
            self.notice = "No file name to save to".to_string();
            return;
        };
        let text = self
            .editor
            .document(self.document)
            .map(Document::text_with_line_endings)
            .unwrap_or_default();
        self.notice = match fs::write(path, text) {
            Ok(()) => {
                self.editor.mark_saved(self.document);
                "Written".to_string()
            }
            Err(err) => format!("Cannot write {}: {err}", path.display()),
        };
    }

    /// The document's name, marked while it has changes not saved.
    fn title(&self) -> String {
        let name = self.editor.document_name(self.document);
        let mark = match self.editor.is_modified(self.document) {
            true => MODIFIED_MARK,
            false => "",
        };
        format!("{}{mark}", name.unwrap_or(NO_NAME))
    }
}

impl Application for App {
    type Message = ();

    fn handle(&mut self, input: &Input, cx: &mut EventCx<'_>) {
        if matches!(input, Input::Key(_)) && !self.notice.is_empty() {
            self.notice.clear();
            cx.request_redraw();
        }
        let (view, editor) = (&mut self.view, &mut self.editor);
        cx.dispatch(input, |_, input, cx| {
            !view.lend(editor).handle(input, cx).is_ignored()
        });
        self.act_on_requests(cx);
    }

    fn update(&mut self, _message: (), _cx: &mut EventCx<'_>) {}

    fn draw(&mut self, frame: &mut Frame<'_>, theme: &Theme) {
        let (body, status) = frame.area().split_bottom(STATUS_ROWS);
        if frame.focus().focused().is_none() {
            frame.focus().focus(EDITOR);
        }
        let mut lent = self.view.lend(&mut self.editor);
        frame.focus().sync(&mut lent);
        lent.draw(frame, body, theme);
        let notice = Line::styled(self.notice.clone(), theme.style(Role::Info));
        StatusLine::new(STATUS)
            .left(Segment::new(Line::raw(self.title()), NAME_PRIORITY))
            .right(Segment::new(notice, NOTICE_PRIORITY))
            .draw(frame, status, theme);
    }

    /// Settles what waits on time in the editor: half-typed keys, menus,
    /// highlighting.
    fn about_to_wait(&mut self, cx: &mut EventCx<'_>) -> Option<Instant> {
        let next = self.view.lend(&mut self.editor).about_to_wait(cx);
        self.act_on_requests(cx);
        next
    }
}

// ========================================================================
// Functions
// ========================================================================

/// Edits the file named on the command line until the editor quits.
fn main() -> Result<(), Box<dyn Error>> {
    let mut path = None;
    let mut style = EditingStyle::Cherry;
    for argument in env::args_os().skip(1) {
        match STYLE_FLAGS.iter().find(|(flag, _)| argument == *flag) {
            Some((_, picked)) => style = *picked,
            None => path = Some(PathBuf::from(argument)),
        }
    }
    let app = App::open(path, style)?;
    run(RunOptions::default(), |_waker| app)?;
    Ok(())
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use tuity::geometry::Size;
    use tuity::testing::TestWindow;

    use super::*;

    const WINDOW: Size = Size::new(60, 6);

    #[test]
    fn test_a_file_is_edited_saved_and_closed() {
        let path = env::temp_dir().join(format!("cherry-tuity-{}.txt", std::process::id()));
        fs::write(&path, "one\n").expect("the file is written");
        let app = App::open(Some(path.clone()), EditingStyle::Vim).expect("it opens");
        let mut window = TestWindow::new(app, WINDOW);
        window.key("x");
        assert!(window.find(MODIFIED_MARK).is_some(), "{:?}", window.rows());
        window.type_text(":q").key("<cr>");
        assert!(!window.should_quit(), "the changes are not saved");
        window.type_text(":w").key("<cr>");
        assert!(window.find("Written").is_some(), "{:?}", window.rows());
        assert!(window.find(MODIFIED_MARK).is_none(), "{:?}", window.rows());
        let saved = fs::read_to_string(&path).expect("it is there");
        fs::remove_file(&path).expect("it is removed");
        assert_eq!(saved, "ne\n");
        window.type_text(":q").key("<cr>");
        assert!(window.should_quit());
    }
}

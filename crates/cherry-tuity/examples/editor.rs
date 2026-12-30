//! A text editor in the terminal: Cherry on tuity, editing the file named on
//! the command line (or an unnamed buffer). `i` inserts, Escape returns to
//! Normal mode, `:w` saves, and `:q` quits. A file in a language with a
//! TextMate grammar is colored, `C-x C-n` in Insert mode completes a word
//! from a menu, and `"+y` copies to the terminal's clipboard.
//!
//! ```sh
//! cargo run -p cherry-tuity --features syntax-textmate --example editor -- notes.txt
//! ```

use std::env;
use std::error::Error;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::Instant;

use cherry_tuity::engine::syntax::TextMateGrammars;
use cherry_tuity::engine::{DocumentId, Editor, EditorOptions, HostRequest};
use cherry_tuity::tuity::backend::Input;
use cherry_tuity::tuity::runtime::{RunOptions, run};
use cherry_tuity::tuity::style::{Role, Theme};
use cherry_tuity::tuity::ui::{Application, EventCx, Frame, Response, Widget, WidgetId};
use cherry_tuity::{EditorClipboard, EditorView};

// ========================================================================
// Constants
// ========================================================================

/// The editor's id.
const EDITOR: WidgetId = WidgetId::new("editor");

/// The rows the status line takes.
const STATUS_ROWS: u16 = 1;

/// The name of a buffer with no file.
const UNNAMED: &str = "[No Name]";

// ========================================================================
// Data Structures
// ========================================================================

/// An editor over a status line.
struct App {
    /// The documents and views.
    editor: Editor,
    /// The file the document is saved to, or `None` for an unnamed buffer.
    path: Option<PathBuf>,
    /// What the status line says: the last notice, or the file's name.
    status: String,
    /// The one view.
    view: EditorView,
}

// ========================================================================
// App Implementations
// ========================================================================

impl App {
    /// An app editing the file at `path`, or an empty buffer when there is
    /// no path or no file there yet.
    fn open(path: Option<PathBuf>) -> Result<Self, Box<dyn Error>> {
        let text = match path.as_ref().map(fs::read_to_string) {
            Some(Err(error)) if error.kind() != ErrorKind::NotFound => return Err(error.into()),
            Some(Ok(text)) => text,
            Some(Err(_)) | None => String::new(),
        };
        let mut editor = Editor::new(EditorOptions {
            line_numbers: true,
            ..EditorOptions::default()
        });
        let clipboard = EditorClipboard::default();
        editor.set_clipboard(clipboard.clone());
        let document = editor.open_document(&text);
        if let Some(path) = &path {
            TextMateGrammars::new().configure(&mut editor, document, path);
        }
        let view = editor.new_view(document).ok_or("the document is open")?;
        let mut view = EditorView::new(EDITOR, view);
        view.set_clipboard(clipboard);
        let status = path
            .as_ref()
            .map_or_else(|| UNNAMED.to_string(), |path| path.display().to_string());
        Ok(Self {
            editor,
            path,
            status,
            view,
        })
    }

    /// Acts on what the editor asked, oldest first.
    fn act_on_requests(&mut self, cx: &mut EventCx<'_>) {
        for request in self.editor.take_requests() {
            match request {
                HostRequest::Notice(notice) => self.status = notice.message,
                HostRequest::Quit(_) => cx.quit(),
                HostRequest::Save(save) => self.save(save.document),
                // A request this app has no use for.
                _ => {}
            }
            cx.request_redraw();
        }
    }

    /// Writes `document` to its file and says how it went.
    fn save(&mut self, document: DocumentId) {
        let (Some(path), Some(text)) = (&self.path, self.editor.document(document)) else {
            self.status = "No file to save to: name one on the command line".to_string();
            return;
        };
        self.status = match fs::write(path, text.text_with_line_endings()) {
            Ok(()) => {
                self.editor.mark_saved(document);
                format!("Saved {}", path.display())
            }
            Err(error) => format!("Cannot save {}: {error}", path.display()),
        };
    }
}

impl Application for App {
    type Message = ();

    fn handle(&mut self, input: &Input, cx: &mut EventCx<'_>) {
        let (editor, view) = (&mut self.editor, &mut self.view);
        cx.dispatch(input, |id, input, cx| {
            id == EDITOR && !view.lend(editor).handle(input, cx).is_ignored()
        });
        if matches!(input, Input::Resized(_)) {
            cx.request_redraw();
        }
        self.act_on_requests(cx);
    }

    fn update(&mut self, _message: (), _cx: &mut EventCx<'_>) {}

    fn draw(&mut self, frame: &mut Frame<'_>, theme: &Theme) {
        if frame.focus().focused().is_none() {
            frame.focus().focus(EDITOR);
        }
        let (text, status) = frame.area().split_bottom(STATUS_ROWS);
        let mut lent = self.view.lend(&mut self.editor);
        frame.focus().sync(&mut lent);
        lent.draw(frame, text, theme);
        frame.draw_str(status, &self.status, theme.style(Role::Dim));
    }

    fn about_to_wait(&mut self, cx: &mut EventCx<'_>) -> Option<Instant> {
        let next = self.view.lend(&mut self.editor).about_to_wait(cx);
        self.act_on_requests(cx);
        next
    }
}

// ========================================================================
// Functions
// ========================================================================

/// Runs the editor on the file named on the command line until it quits.
fn main() -> Result<(), Box<dyn Error>> {
    let app = App::open(env::args_os().nth(1).map(PathBuf::from))?;
    run(RunOptions::default(), |_waker| app)?;
    Ok(())
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use std::process;
    use std::time::Duration;

    use cherry_tuity::tuity::geometry::{Point, Size};
    use cherry_tuity::tuity::testing::TestWindow;

    use super::*;

    #[test]
    fn test_a_file_opens_in_color_saves_and_quits() {
        let path = env::temp_dir().join(format!("cherry-tuity-editor-{}.rs", process::id()));
        fs::write(&path, "fn a() {}\n").expect("the temporary directory is writable");
        let app = App::open(Some(path.clone())).expect("the file opens");
        let mut window = TestWindow::new(app, Size::new(80, 4));
        // Coloring is work done between frames.
        window.advance(Duration::from_secs(1));
        let start = window.find("fn a()").expect("the text shows");
        let keyword = Theme::dark().style(Role::Accent);
        assert_eq!(window.cell(start).style.fg, keyword.fg);
        assert_ne!(window.cell(Point::new(start.x + 7, 0)).style.fg, keyword.fg);
        window.key("x").type_text(":w").key("<cr>");
        let saved = fs::read_to_string(&path);
        fs::remove_file(&path).expect("the file was just written");
        assert_eq!(saved.expect("still there"), "n a() {}\n");
        assert!(window.rows()[3].starts_with("Saved "));
        window.type_text(":q").key("<cr>");
        assert!(window.should_quit());
    }
}

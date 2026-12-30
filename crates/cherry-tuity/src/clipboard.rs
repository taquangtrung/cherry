//! The clipboard of an editor in a terminal. A terminal lets an app set the
//! system clipboard but seldom read it, so copies go out to it and also stay
//! here for the editor to paste; what other apps copied comes in as the
//! terminal's own paste.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use cherry_engine::{Clipboard, ClipboardSelection, MemoryClipboard};

// ========================================================================
// Data Structures
// ========================================================================

/// The clipboard behind registers `+` and `*` in a terminal. Its clones
/// share one text: give one to the editor and one to each view, which sends
/// what the editor copies to the terminal (OSC 52).
///
/// ```
/// use cherry_tuity::engine::{Editor, EditorOptions};
/// use cherry_tuity::tuity::ui::WidgetId;
/// use cherry_tuity::{EditorClipboard, EditorView};
///
/// let clipboard = EditorClipboard::default();
/// let mut editor = Editor::new(EditorOptions::default());
/// editor.set_clipboard(clipboard.clone());
/// let document = editor.open_document("hello\n");
/// let view = editor.new_view(document).expect("the document is open");
/// let mut widget = EditorView::new(WidgetId::new("editor"), view);
/// widget.set_clipboard(clipboard);
/// ```
#[derive(Clone, Debug, Default)]
pub struct EditorClipboard {
    /// What the clones share.
    shared: Arc<Mutex<SharedText>>,
}

/// The text the clones of an [`EditorClipboard`] share.
#[derive(Debug, Default)]
struct SharedText {
    /// What was copied last, to paste.
    kept: MemoryClipboard,
    /// What was copied and not yet sent to the terminal.
    unsent: Option<String>,
}

// ========================================================================
// EditorClipboard Implementations
// ========================================================================

impl EditorClipboard {
    /// Takes the text copied since the last call, if any, to send to the
    /// terminal; a view given the clipboard does it by itself.
    pub fn take_copied(&self) -> Option<String> {
        self.lock().unsent.take()
    }

    /// The shared text. A panic elsewhere cannot leave it half written, so
    /// a poisoned lock is still good.
    fn lock(&self) -> MutexGuard<'_, SharedText> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Clipboard for EditorClipboard {
    fn read(&mut self, selection: ClipboardSelection) -> Option<String> {
        self.lock().kept.read(selection)
    }

    fn write(&mut self, selection: ClipboardSelection, text: &str) {
        let mut shared = self.lock();
        shared.kept.write(selection, text);
        // The primary selection stays in the editor: terminals disagree on
        // whether an app may set it.
        if selection == ClipboardSelection::Clipboard {
            shared.unsent = Some(text.to_string());
        }
    }
}

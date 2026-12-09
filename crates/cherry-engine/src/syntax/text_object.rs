//! Structural text objects: `af` and `if` (a function, its body), `ac` and
//! `ic` (a class or type, its body), registered as host commands through
//! Cherry's public command API and answered by the document's
//! highlighter, and `select_function`, with no keys, which selects the
//! function around the cursor as `vaf` does.

use crate::{CommandContext, CommandError, CommandInfo, Editor, Mode};

use super::highlighter::{CLASS_OBJECT, FUNCTION_OBJECT};

// ========================================================================
// Constants
// ========================================================================

/// Each text object: its command, its keys, the object, and whether it is
/// the whole object.
const TEXT_OBJECTS: &[(CommandInfo, &str, &str, bool)] = &[
    (
        CommandInfo::new("around_class", "Text Object: Around Class").keys_only(),
        "a c",
        CLASS_OBJECT,
        true,
    ),
    (
        CommandInfo::new("around_function", "Text Object: Around Function").keys_only(),
        "a f",
        FUNCTION_OBJECT,
        true,
    ),
    (
        CommandInfo::new("inside_class", "Text Object: Inside Class").keys_only(),
        "i c",
        CLASS_OBJECT,
        false,
    ),
    (
        CommandInfo::new("inside_function", "Text Object: Inside Function").keys_only(),
        "i f",
        FUNCTION_OBJECT,
        false,
    ),
];

/// The command that selects the function around the cursor.
const SELECT_FUNCTION: CommandInfo = CommandInfo::new("select_function", "Select: Select Function");

/// The modes text objects are bound in.
const OBJECT_MODES: [Mode; 3] = [Mode::OperatorPending, Mode::Visual, Mode::VisualLine];

// ========================================================================
// Functions
// ========================================================================

/// Registers `af`, `if`, `ac`, and `ic` in `editor`, in operator-pending
/// and the visual modes: after an operator they act on the function or
/// class around the cursor (the count-th enclosing one), in a visual mode
/// they select it. They ask the document's highlighter, so they find
/// nothing (cancelling an operator) in a document with none, or in a
/// language with no such structure. Registers `select_function` too.
/// Fails when the command ids
/// (`around_function`, ...) are taken, as when called twice.
pub fn register_text_objects(editor: &mut Editor) -> Result<(), CommandError> {
    for (info, keys, object, around) in TEXT_OBJECTS {
        let (object, around) = (*object, *around);
        let run = move |cx: &mut CommandContext<'_>| {
            let count = cx.count_or_one();
            let found = cx.editor.view(cx.view).and_then(|view| {
                let document = cx.editor.document(view.document())?;
                let highlighter = cx.editor.highlighter(view.document())?;
                highlighter.text_object(document, object, around, view.cursor(), count)
            });
            cx.act_on_text_object(found);
        };
        editor.register_described_command(info, run)?;
        for mode in OBJECT_MODES {
            editor.bind(mode, &[keys], info.id)?;
        }
    }
    editor.register_described_command(&SELECT_FUNCTION, select_function)
}

/// `select_function`: selects the function around the cursor, the
/// count-th enclosing one, in Visual mode; nothing outside every function.
fn select_function(cx: &mut CommandContext<'_>) {
    let count = cx.count_or_one();
    let found = cx.editor.view(cx.view).and_then(|view| {
        let document = cx.editor.document(view.document())?;
        let highlighter = cx.editor.highlighter(view.document())?;
        highlighter.text_object(document, FUNCTION_OBJECT, true, view.cursor(), count)
    });
    if let Some(range) = found {
        cx.editor.select(cx.view, range);
    }
}

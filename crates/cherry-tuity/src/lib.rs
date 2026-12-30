//! Cherry, the modal text editor, on the tuity terminal UI library. The
//! editor itself is the toolkit-free [`cherry-engine`](engine) crate, and
//! tuity knows nothing of it; this crate is where they meet, for a terminal
//! app built on both, as `cherry-misty` is for a misty app:
//!
//! - [`keys`] converts tuity's keys to Cherry's and back, without loss; the
//!   two key notations agree, and its tests hold them to it.
//! - [`paint`] turns the cells Cherry paints into tuity lines, styled from
//!   a tuity theme or by the app, and Cherry's cursor into tuity's, in the
//!   shape the editor's mode asks for.
//! - [`EditorView`] shows one view of a Cherry
//!   [`Editor`](cherry_engine::Editor) as a tuity widget: keys through
//!   Cherry's keymap, pastes at the cursor, the mouse, the prompt, and the
//!   completion menu, drawn in the theme's roles.
//! - [`EditorClipboard`] sends what the editor copies to the terminal's
//!   clipboard.
//! - [`clock`] turns tuity's `Instant`s into Cherry's timestamps and back.
//!
//! An app drawing Cherry into a frame of its own (a prompt with a marker
//! column, say) uses [`keys`] and [`paint`] and leaves the widget. The
//! engine is re-exported as [`engine`], and tuity as [`tuity`], so the app's
//! versions are the ones this crate was built against.
//!
//! The features are the engine's: `serde` for saved undo histories and
//! keymap files, and `syntax` (or one grammar of it, such as `syntax-rust`)
//! or `syntax-textmate` for the engine's `syntax` module, whose highlights
//! are drawn in the theme's colors.

mod clipboard;
pub mod clock;
mod completion;
mod editor_view;
pub mod keys;
pub mod paint;
#[cfg(any(feature = "syntax-engine", feature = "syntax-textmate"))]
mod syntax;

pub use cherry_engine as engine;
pub use clipboard::EditorClipboard;
pub use editor_view::{EditorResponse, EditorView, LentEditor};
pub use tuity;

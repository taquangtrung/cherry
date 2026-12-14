//! Optional modules for the Cherry editor, for markup and plain-text
//! formats, built on Cherry's public API alone:
//!
//! - [`markdown_conceals`] finds the Markdown markers to hide (`**`, `_`,
//!   backticks, a heading's `#`s, a link's brackets and URL), for
//!   [`Editor::set_conceals`](crate::Editor::set_conceals), and
//!   [`latex_conceals`] LaTeX's (`\textbf{…}`, `\section{…}`, `\%`).
//! - [`heading_numbers`] numbers a Markdown document's headings (`1.`,
//!   `1.2.`), for a host to show where their hidden `#`s were.
//! - [`outline()`] gives the outline of a document in one of the [`Format`]s
//!   an outline is written for: Markdown headings, INI and TOML sections,
//!   YAML and JSON keys, LaTeX sections, and KDL nodes.
//! - [`register_markdown_commands`] adds commands for writing Markdown:
//!   heading steps, promoting and demoting, task boxes, and renumbering a
//!   list.
//! - [`register_bibtex_commands`] adds commands that sort a BibTeX
//!   file's entries by key or by year.
//! - [`register_latex_commands`] adds commands for writing LaTeX:
//!   starting and renaming an environment, toggling display math, and
//!   extracting a new command.
//! - [`register_style_commands`] adds the commands every markup has its
//!   own way of writing: bold, italic, code, math, and strikethrough, a
//!   link, and a word count, in Markdown, LaTeX, Typst, Org, or HTML by the
//!   document's [`Markup`].
//!
//! ```
//! use cherry_engine::{Editor, EditorOptions};
//! use cherry_engine::markup::{markdown_conceals, outline, Format};
//!
//! let text = "# Notes\nSome **bold** text.\n";
//! let mut editor = Editor::new(EditorOptions::default());
//! let document = editor.open_document(text);
//! editor.set_conceals(document, "markdown", markdown_conceals(text));
//! let headings = outline(Format::Markdown, text);
//! assert_eq!(headings[0].title, "Notes");
//! cherry_engine::markup::register_markdown_commands(&mut editor).expect("ids are free");
//! ```

mod bibtex;
mod conceal;
mod latex;
mod markdown;
mod numbering;
mod outline;
mod style;

pub use bibtex::register_bibtex_commands;
pub use conceal::{latex_conceals, markdown_conceals};
pub use latex::register_latex_commands;
pub use markdown::register_markdown_commands;
pub use numbering::{HeadingNumber, heading_numbers};
pub use outline::{Format, OutlineEntry, outline};
pub use style::{InlineStyle, Markup, register_style_commands};

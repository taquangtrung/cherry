//! The markup markers to conceal, for
//! [`Editor::set_conceals`](crate::Editor::set_conceals), one module per
//! markup: what hides leaves the text it marks up, read as it would be
//! printed.

mod latex;
mod markdown;

pub use latex::latex_conceals;
pub use markdown::markdown_conceals;

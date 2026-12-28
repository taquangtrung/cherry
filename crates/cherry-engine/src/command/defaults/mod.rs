//! The commands the editor registers, by id, and the keys each mode binds
//! to them by default, one table per mode, one file per editing style.

mod cherry;
mod commands;
mod emacs;
mod shared;
mod standard;
mod vim;

pub(super) use self::cherry::{
    CHERRY_INSERT_BINDINGS, CHERRY_MOTION_BINDINGS, CHERRY_NORMAL_BINDINGS, CHERRY_PROMPT_BINDINGS,
    CHERRY_VISUAL_BINDINGS,
};
pub(super) use self::commands::COMMANDS;
pub(super) use self::emacs::{
    EMACS_INSERT_BINDINGS, EMACS_PROMPT_BINDINGS, EMACS_STYLE_BINDINGS, EMACS_STYLE_PROMPT_BINDINGS,
};
pub(super) use self::shared::{INSERT_BINDINGS, PROMPT_BINDINGS};
pub(super) use self::standard::STANDARD_INSERT_BINDINGS;
pub(super) use self::vim::{
    BLOCK_BINDINGS, MOTION_BINDINGS, NORMAL_BINDINGS, OPERATOR_PENDING_BINDINGS, REPLACE_BINDINGS,
    SCROLL_BINDINGS, TEXT_OBJECT_BINDINGS, VIM_INSERT_BINDINGS, VIM_PROMPT_BINDINGS,
    VISUAL_BINDINGS,
};

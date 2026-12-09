//! Commands: the registry that maps command ids to the functions that run
//! them, the default key tables that bind keys to those ids, one table per
//! mode, and the keys a host binds on top.
//!
//! Each built-in command is written once, with its [`CommandInfo`] (id,
//! title, search words) and the function that runs it; a key table binds
//! default keys to ids. Every id a table binds must be registered.
//!
//! # Host commands
//!
//! A host adds commands of its own with
//! [`Editor::register_command`](crate::Editor::register_command) and binds
//! keys to them, or to built-in ids, with
//! [`Editor::bind`](crate::Editor::bind). Host commands and built-ins are
//! equals: both run with a [`CommandContext`], and a key the host binds is
//! a user binding, so it wins over a default on the same keys.
//! [`Editor::override_keys`](crate::Editor::override_keys) replaces all the
//! keys of an id in a mode, the way a user's configuration rebinds.

mod defaults;
mod info;

use std::borrow::Borrow;
use std::collections::HashMap;
use std::fmt;
use std::mem;
use std::ops::Range;
use std::sync::Arc;

use crate::keys::{
    Binding, HelpRow, InvalidSpec, Key, KeyTable, Keymap, ParseError, TableError, parse_sequence,
};
use thiserror::Error;

use super::editor::{DocumentId, Editor, ViewId};
use super::operator::Operand;
use super::options::EditingStyle;
use super::prompt::{self, PROMPT_LINE_COMMANDS};
use super::text_object;
use super::view::Mode;

use self::defaults::{
    BLOCK_BINDINGS, CHERRY_INSERT_BINDINGS, CHERRY_MOTION_BINDINGS, CHERRY_NORMAL_BINDINGS,
    CHERRY_PROMPT_BINDINGS, CHERRY_VISUAL_BINDINGS, COMMANDS, EMACS_INSERT_BINDINGS,
    EMACS_PROMPT_BINDINGS, EMACS_STYLE_BINDINGS, EMACS_STYLE_PROMPT_BINDINGS, INSERT_BINDINGS,
    MOTION_BINDINGS, NORMAL_BINDINGS, OPERATOR_PENDING_BINDINGS, PROMPT_BINDINGS, REPLACE_BINDINGS,
    SCROLL_BINDINGS, STANDARD_INSERT_BINDINGS, TEXT_OBJECT_BINDINGS, VIM_INSERT_BINDINGS,
    VIM_PROMPT_BINDINGS, VISUAL_BINDINGS,
};

pub use self::info::CommandInfo;

// ========================================================================
// Data Structures
// ========================================================================

/// The function a built-in command id runs.
type BuiltinFn = fn(&mut CommandContext<'_>);

/// What a command waiting for a character (`q`, `@`) runs with it.
pub(crate) type CharFn = fn(&mut CommandContext<'_>, char);

/// The function a command id runs. Shared, so it can be called while the
/// editor it is called with is borrowed mutably.
type CommandFn = Arc<dyn Fn(&mut CommandContext<'_>) + Send + Sync>;

/// The name a command is registered and bound by: `undo`, or one a host
/// builds at runtime, such as `openwith:firefox`. Cheap to clone (the text
/// is shared), made from a `&str` or a `String`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CommandId(Arc<str>);

/// What a command runs with: the editor, the view the keys were typed in,
/// the count typed before them, and the register selected with `"`.
#[derive(Debug)]
pub struct CommandContext<'a> {
    /// The count typed before the command, if any; after an operator, the
    /// counts typed before the operator and before the motion multiplied.
    pub count: Option<usize>,
    /// The editor the command acts on.
    pub editor: &'a mut Editor,
    /// The register selected with `"` before the command (or before its
    /// operator), if any: a char from `a` to `z`, `A` to `Z`, `0` to `9`,
    /// or one of `" - _ + *`.
    pub register: Option<char>,
    /// The view the keys were typed in.
    pub view: ViewId,
}

/// Why a command could not be registered or its keys bound.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
#[non_exhaustive]
pub enum CommandError {
    /// A command with this id is already registered; ids are never
    /// replaced, so a host cannot silently change what a built-in does.
    #[error("a command named {0:?} is already registered")]
    DuplicateId(String),
    /// An ex command name is not a run of ASCII letters, so it could
    /// never be typed apart from its arguments.
    #[error("{0:?} is not an ex command name: use ASCII letters only")]
    InvalidExName(String),
    /// A key spec does not parse, or no spec was given where one is needed.
    #[error("{:?} for {:?} is not a key sequence: {}", .0.spec, .0.id, .0.error)]
    InvalidSpec(InvalidSpec),
    /// No command is registered under this id.
    #[error("no command is named {0:?}")]
    UnknownId(String),
}

/// A key that may follow the keys pending in a view, for a key hint
/// popup (see [`Editor::key_hints`](crate::Editor::key_hints)).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeyHint {
    /// The command the pending keys and this key run, if they are bound.
    pub command: Option<CommandId>,
    /// Whether longer bindings continue past this key, so that typing it
    /// may wait for more.
    pub continues: bool,
    /// The key to type next.
    pub key: Key,
    /// What the command does, its title without its group, for a
    /// described command; `None` for a host command or a key that only
    /// continues.
    pub title: Option<&'static str>,
}

/// The keys in force: the default key tables (with the user's overrides),
/// the keys the host bound, and the keymap made of both.
#[derive(Clone, Debug)]
pub(crate) struct KeyBindings {
    /// The keys the host bound, in the order bound.
    host: Vec<HostBinding>,
    /// The keymap dispatch reads, one layer per mode.
    keymap: Keymap<KeyLayer, CommandId>,
    /// The default key table of each mode.
    tables: HashMap<Mode, KeyTable>,
}

/// Command ids, the functions they run, and the descriptions of those
/// described.
#[derive(Clone)]
pub(crate) struct Registry {
    /// The function of each registered id.
    commands: HashMap<CommandId, CommandFn>,
    /// The description of each described command, in the order registered.
    described: Vec<&'static CommandInfo>,
}

/// A command waiting for the next key, typed as a character, to run with:
/// the register of `q` and `@`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PendingChar {
    /// The count the command was typed with.
    pub count: Option<usize>,
    /// The register selected for the command.
    pub register: Option<char>,
    /// What runs with the character.
    pub run: CharFn,
}

/// A key sequence the host bound to a command in a mode.
#[derive(Clone, Debug)]
struct HostBinding {
    /// The document the keys are bound in alone, or `None` for every one.
    document: Option<DocumentId>,
    /// The command id.
    id: CommandId,
    /// The keys.
    keys: Vec<Key>,
    /// The mode the keys are bound in.
    mode: Mode,
}

/// A layer of the keymap: the keys of a mode in every document, or in one
/// document alone, which win over every document's.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum KeyLayer {
    /// One document's own keys in a mode.
    Document(DocumentId, Mode),
    /// A mode's keys in every document.
    Mode(Mode),
}

// ========================================================================
// CommandId Implementations
// ========================================================================

impl CommandId {
    /// The id as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Borrow<str> for CommandId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CommandId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for CommandId {
    fn from(id: &str) -> Self {
        Self(Arc::from(id))
    }
}

impl From<String> for CommandId {
    fn from(id: String) -> Self {
        Self(Arc::from(id))
    }
}

// ========================================================================
// CommandContext Implementations
// ========================================================================

impl CommandContext<'_> {
    /// Acts on the chars `found` as a text object bound in operator-pending
    /// and visual modes does: after an operator, runs it over them (`daf`);
    /// in a visual mode, selects them, from their first char to their last
    /// (`vaf`). When nothing was found (`None`, or an empty range), a
    /// waiting operator is cancelled and a selection kept. A host
    /// registers its own text objects this way: a command that finds the
    /// range, bound with [`Editor::bind`](crate::Editor::bind) in
    /// [`Mode::OperatorPending`], [`Mode::Visual`], and [`Mode::VisualLine`].
    pub fn act_on_text_object(&mut self, found: Option<Range<usize>>) {
        match found.filter(|range| !range.is_empty()) {
            Some(range) => text_object::act_on_operand(self, &Operand::Charwise(range)),
            None if self.editor.view_ref(self.view).mode() == Mode::OperatorPending => {
                self.editor.set_mode(self.view, Mode::Normal);
            }
            None => {}
        }
    }

    /// The count typed, or one when none was.
    pub fn count_or_one(&self) -> usize {
        self.count.unwrap_or(1)
    }
}

// ========================================================================
// KeyBindings Implementations
// ========================================================================

impl KeyBindings {
    /// The default key tables of `style`, with no overrides and no host
    /// keys.
    pub(crate) fn new(style: EditingStyle) -> Self {
        let mut bindings = Self {
            host: Vec::new(),
            keymap: Keymap::new(),
            tables: default_tables(style),
        };
        bindings.rebuild_keymap();
        bindings
    }
    /// Binds each of `specs` to `id` in `mode`, keeping the keys `id`
    /// already has. Rejected, binding nothing, when a spec does not parse
    /// or none is given.
    pub(crate) fn bind(
        &mut self,
        mode: Mode,
        specs: &[&str],
        id: CommandId,
    ) -> Result<(), CommandError> {
        let sequences = parse_specs(id.as_str(), specs)?;
        if sequences.is_empty() {
            return Err(empty_spec(id.as_str()));
        }
        for keys in sequences {
            self.bind_host(HostBinding {
                document: None,
                id: id.clone(),
                keys,
                mode,
            });
        }
        Ok(())
    }

    /// Binds each of `specs` to `id` in `mode` in `document` alone, where
    /// they win over every document's keys. Rejected, binding nothing,
    /// when a spec does not parse or none is given.
    pub(crate) fn bind_in_document(
        &mut self,
        document: DocumentId,
        mode: Mode,
        specs: &[&str],
        id: CommandId,
    ) -> Result<(), CommandError> {
        let sequences = parse_specs(id.as_str(), specs)?;
        if sequences.is_empty() {
            return Err(empty_spec(id.as_str()));
        }
        for keys in sequences {
            self.bind_host(HostBinding {
                document: Some(document),
                id: id.clone(),
                keys,
                mode,
            });
        }
        Ok(())
    }

    /// Drops every key bound in `document` alone.
    pub(crate) fn drop_document(&mut self, document: DocumentId) {
        let before = self.host.len();
        self.host
            .retain(|binding| binding.document != Some(document));
        if self.host.len() != before {
            self.rebuild_keymap();
        }
    }

    /// The bindings of the default key table of `mode`, in table order,
    /// with the table's keys in force.
    pub(crate) fn help_rows(&self, mode: Mode) -> Vec<HelpRow> {
        self.tables
            .get(&mode)
            .map_or_else(Vec::new, KeyTable::help_rows)
    }

    /// The keymap dispatch reads.
    pub(crate) fn keymap(&self) -> &Keymap<KeyLayer, CommandId> {
        &self.keymap
    }

    /// Gives `id` the keys `specs` in `mode` in place of all it had there,
    /// its defaults and the keys the host bound; no specs unbinds it.
    /// Rejected, changing nothing, when a spec does not parse.
    pub(crate) fn override_keys(
        &mut self,
        mode: Mode,
        id: CommandId,
        specs: &[&str],
    ) -> Result<(), CommandError> {
        let sequences = parse_specs(id.as_str(), specs)?;
        self.host.retain(|binding| {
            binding.mode != mode || binding.id != id || binding.document.is_some()
        });
        match self.tables.get_mut(&mode) {
            Some(table) if table.contains(id.as_str()) => {
                table
                    .override_keys(id.as_str(), specs)
                    .map_err(table_error)?;
            }
            Some(_) | None => {
                let added = sequences.into_iter().map(|keys| HostBinding {
                    document: None,
                    id: id.clone(),
                    keys,
                    mode,
                });
                self.host.extend(added);
            }
        }
        self.rebuild_keymap();
        Ok(())
    }

    /// Puts the default key tables of `style` in place of those in force,
    /// dropping the user's overrides of them; the host's keys stay.
    pub(crate) fn set_editing_style(&mut self, style: EditingStyle) {
        self.tables = default_tables(style);
        self.rebuild_keymap();
    }

    /// Records `binding` and binds it into the keymap as a user binding.
    fn bind_host(&mut self, binding: HostBinding) {
        let layer = match binding.document {
            Some(document) => KeyLayer::Document(document, binding.mode),
            None => KeyLayer::Mode(binding.mode),
        };
        self.keymap
            .bind_user(layer, &binding.keys, binding.id.clone())
            .expect("a parsed sequence is never empty");
        self.host.push(binding);
    }

    /// Makes the keymap afresh: the tables first, then the host's keys.
    fn rebuild_keymap(&mut self) {
        self.keymap = Keymap::new();
        for (mode, table) in &self.tables {
            table
                .bind_into(&mut self.keymap, KeyLayer::Mode(*mode))
                .expect("the key tables bind no empty sequence");
        }
        for binding in mem::take(&mut self.host) {
            self.bind_host(binding);
        }
    }
}

// ========================================================================
// Registry Implementations
// ========================================================================

impl Registry {
    /// The registry of the editor's own commands.
    pub(crate) fn new() -> Self {
        let builtins = COMMANDS
            .iter()
            .map(|(info, run)| (info, Arc::new(*run) as CommandFn));
        let line_commands = PROMPT_LINE_COMMANDS.iter().map(|(info, command)| {
            let command = *command;
            let run = move |cx: &mut CommandContext<'_>| prompt::run_line_command(cx, command);
            (info, Arc::new(run) as CommandFn)
        });
        let (commands, described) = builtins
            .chain(line_commands)
            .map(|(info, run)| ((CommandId::from(info.id), run), info))
            .unzip();
        Self {
            commands,
            described,
        }
    }

    /// Every described command, in the order registered.
    pub(crate) fn described(&self) -> &[&'static CommandInfo] {
        &self.described
    }

    /// The description of the command `id`, when it has one.
    pub(crate) fn info(&self, id: &str) -> Option<&'static CommandInfo> {
        self.described.iter().copied().find(|info| info.id == id)
    }

    /// Every registered command id, in no order.
    pub(crate) fn ids(&self) -> impl Iterator<Item = &str> {
        self.commands.keys().map(CommandId::as_str)
    }

    /// The function `id` runs, or `None` when no command has the id.
    pub(crate) fn get(&self, id: &str) -> Option<CommandFn> {
        self.commands.get(id).cloned()
    }

    /// The id as registered, for binding keys to it.
    pub(crate) fn id(&self, id: &str) -> Result<CommandId, CommandError> {
        self.commands
            .get_key_value(id)
            .map(|(id, _)| id.clone())
            .ok_or_else(|| CommandError::UnknownId(id.to_string()))
    }

    /// Registers `run` under `id`. Rejected when `id` is taken.
    pub(crate) fn register(&mut self, id: CommandId, run: CommandFn) -> Result<(), CommandError> {
        if self.commands.contains_key(&id) {
            return Err(CommandError::DuplicateId(id.to_string()));
        }
        self.commands.insert(id, run);
        Ok(())
    }

    /// Registers `run` under the id `info` describes, with `info`.
    /// Rejected when the id is taken.
    pub(crate) fn register_described(
        &mut self,
        info: &'static CommandInfo,
        run: CommandFn,
    ) -> Result<(), CommandError> {
        self.register(CommandId::from(info.id), run)?;
        self.described.push(info);
        Ok(())
    }
}

impl fmt::Debug for Registry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut ids: Vec<_> = self.commands.keys().collect();
        ids.sort();
        f.debug_struct("Registry").field("commands", &ids).finish()
    }
}

// ========================================================================
// Functions
// ========================================================================

/// Makes the view wait for the next key, typed as a character, to call
/// `run` with, keeping the command's count and register; any other key
/// cancels it (and a waiting operator).
pub(crate) fn await_char(cx: &mut CommandContext<'_>, run: CharFn) {
    let pending = PendingChar {
        count: cx.count,
        register: cx.register,
        run,
    };
    cx.editor.view_mut(cx.view).set_pending_char(Some(pending));
}

/// The error for binding `id` to no keys.
fn empty_spec(id: &str) -> CommandError {
    CommandError::InvalidSpec(InvalidSpec {
        error: ParseError::Empty,
        id: id.to_string(),
        spec: String::new(),
    })
}

/// The key sequences `specs` write, for binding them to `id`.
fn parse_specs(id: &str, specs: &[&str]) -> Result<Vec<Vec<Key>>, CommandError> {
    specs
        .iter()
        .map(|spec| {
            parse_sequence(spec).map_err(|error| {
                CommandError::InvalidSpec(InvalidSpec {
                    error,
                    id: id.to_string(),
                    spec: spec.to_string(),
                })
            })
        })
        .collect()
}

/// The default key table of each mode in `style`: Vim's keys, with
/// Cherry's own on keys Vim leaves unbound in every style but Vim's.
fn default_tables(style: EditingStyle) -> HashMap<Mode, KeyTable> {
    let is_vim = style == EditingStyle::Vim;
    let extras = |extras: &[&'static [Binding]]| if is_vim { Vec::new() } else { extras.to_vec() };
    let prompt: Vec<&'static [Binding]> = match style {
        EditingStyle::Cherry | EditingStyle::Standard => {
            vec![
                PROMPT_BINDINGS,
                EMACS_PROMPT_BINDINGS,
                CHERRY_PROMPT_BINDINGS,
            ]
        }
        EditingStyle::Emacs => vec![
            PROMPT_BINDINGS,
            EMACS_PROMPT_BINDINGS,
            EMACS_STYLE_PROMPT_BINDINGS,
        ],
        EditingStyle::Vim => vec![PROMPT_BINDINGS, VIM_PROMPT_BINDINGS],
    };
    let visual = [
        VISUAL_BINDINGS,
        MOTION_BINDINGS,
        TEXT_OBJECT_BINDINGS,
        SCROLL_BINDINGS,
    ];
    let visual_extras = extras(&[CHERRY_VISUAL_BINDINGS, CHERRY_MOTION_BINDINGS]);
    let layers: [(Mode, Vec<&'static [Binding]>); 8] = [
        (Mode::CommandLine, prompt),
        (Mode::Insert, insert_layers(style).to_vec()),
        (Mode::Replace, vec![REPLACE_BINDINGS]),
        (
            Mode::Normal,
            [NORMAL_BINDINGS, MOTION_BINDINGS, SCROLL_BINDINGS]
                .into_iter()
                .chain(extras(&[CHERRY_NORMAL_BINDINGS, CHERRY_MOTION_BINDINGS]))
                .collect(),
        ),
        (
            Mode::OperatorPending,
            [
                OPERATOR_PENDING_BINDINGS,
                MOTION_BINDINGS,
                TEXT_OBJECT_BINDINGS,
            ]
            .into_iter()
            .chain(extras(&[CHERRY_MOTION_BINDINGS]))
            .collect(),
        ),
        (Mode::Visual, [&visual[..], &visual_extras].concat()),
        (
            Mode::VisualBlock,
            [&visual[..], &visual_extras, &[BLOCK_BINDINGS]].concat(),
        ),
        (Mode::VisualLine, [&visual[..], &visual_extras].concat()),
    ];
    layers
        .into_iter()
        .map(|(mode, layers)| {
            let table = KeyTable::layered(&layers).expect("the default key tables parse");
            (mode, table)
        })
        .collect()
}

/// The layers of the default Insert mode table of `style`: the keys of
/// every style, with those of `style` on top.
fn insert_layers(style: EditingStyle) -> &'static [&'static [Binding]] {
    match style {
        EditingStyle::Cherry => &[
            INSERT_BINDINGS,
            EMACS_INSERT_BINDINGS,
            CHERRY_INSERT_BINDINGS,
        ],
        EditingStyle::Emacs => &[INSERT_BINDINGS, EMACS_INSERT_BINDINGS, EMACS_STYLE_BINDINGS],
        EditingStyle::Standard => &[INSERT_BINDINGS, STANDARD_INSERT_BINDINGS],
        EditingStyle::Vim => &[INSERT_BINDINGS, VIM_INSERT_BINDINGS],
    }
}

/// A key table's error as a command error.
fn table_error(error: TableError) -> CommandError {
    match error {
        TableError::InvalidSpec(invalid) => CommandError::InvalidSpec(invalid),
        TableError::RepeatedId(id) => CommandError::DuplicateId(id),
        TableError::UnknownId(id) => CommandError::UnknownId(id),
    }
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_every_bound_id_is_registered_and_bound_once() {
        let registry = Registry::new();
        let styles = [
            EditingStyle::Cherry,
            EditingStyle::Emacs,
            EditingStyle::Standard,
            EditingStyle::Vim,
        ];
        for style in styles {
            let bindings = KeyBindings::new(style);
            let duplicates = bindings.keymap().duplicates();
            assert!(duplicates.is_empty(), "{style:?}: {duplicates:?}");
        }
        let tables = [
            BLOCK_BINDINGS,
            CHERRY_INSERT_BINDINGS,
            CHERRY_MOTION_BINDINGS,
            CHERRY_NORMAL_BINDINGS,
            CHERRY_PROMPT_BINDINGS,
            CHERRY_VISUAL_BINDINGS,
            EMACS_INSERT_BINDINGS,
            EMACS_PROMPT_BINDINGS,
            EMACS_STYLE_BINDINGS,
            EMACS_STYLE_PROMPT_BINDINGS,
            INSERT_BINDINGS,
            MOTION_BINDINGS,
            NORMAL_BINDINGS,
            OPERATOR_PENDING_BINDINGS,
            PROMPT_BINDINGS,
            REPLACE_BINDINGS,
            SCROLL_BINDINGS,
            STANDARD_INSERT_BINDINGS,
            TEXT_OBJECT_BINDINGS,
            VIM_INSERT_BINDINGS,
            VIM_PROMPT_BINDINGS,
            VISUAL_BINDINGS,
        ];
        for bindings in tables {
            for binding in bindings {
                assert!(registry.get(binding.id).is_some(), "{}", binding.id);
            }
        }
    }
}

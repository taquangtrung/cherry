//! Every command Cherry describes is named one way: a snake-case id made of
//! its title's words, a `Group: What It Does` title in title case, and
//! lowercase search words.

use std::collections::HashSet;

use cherry_engine::{CommandInfo, Editor, EditorOptions, markup};

// ========================================================================
// Constants
// ========================================================================

/// The groups a title may name, before its colon.
const GROUPS: &[&str] = &[
    "BibTeX",
    "Completion",
    "Cursors",
    "Edit",
    "Editor",
    "File",
    "Fold",
    "Highlight",
    "LaTeX",
    "Macro",
    "Markdown",
    "Markup",
    "Mode",
    "Navigate",
    "Prompt",
    "S-Expression",
    "Scroll",
    "Search",
    "Select",
    "Text Object",
];

/// The words a title writes in lowercase, unless one starts it.
const SMALL_WORDS: &[&str] = &[
    "a", "an", "and", "as", "at", "by", "for", "from", "in", "of", "on", "or", "the", "to", "with",
];

// ========================================================================
// Functions
// ========================================================================

/// An editor with every command Cherry describes registered.
fn editor() -> Editor {
    let mut editor = Editor::new(EditorOptions::default());
    markup::register_bibtex_commands(&mut editor).expect("the ids are free");
    markup::register_latex_commands(&mut editor).expect("the ids are free");
    markup::register_markdown_commands(&mut editor).expect("the ids are free");
    markup::register_style_commands(&mut editor).expect("the ids are free");
    #[cfg(feature = "syntax-engine")]
    cherry_engine::syntax::register_text_objects(&mut editor).expect("the ids are free");
    editor
}

/// The words of `title`, lowercase, split at anything but a letter or a
/// digit.
fn title_words(title: &str) -> Vec<String> {
    title
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// Whether `part` of an id is a word of `words`, the start of one
/// (`prev`), a run of them written as one (`sexp`), or one made plural.
fn in_title(part: &str, words: &[String]) -> bool {
    let singular = part.strip_suffix('s').unwrap_or(part);
    (0..words.len()).any(|start| {
        let run = words[start..].concat();
        run.starts_with(part) || run.starts_with(singular)
    })
}

/// What is wrong with the name of `info`, one line each.
fn faults(info: &CommandInfo) -> Vec<String> {
    let mut faults = Vec::new();
    let snake = info.id.split('_').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    });
    if !snake {
        faults.push("the id is not snake case".to_string());
    }
    let words = title_words(info.title);
    for part in info.id.split('_').filter(|part| !in_title(part, &words)) {
        faults.push(format!("`{part}` is not in the title"));
    }
    if !GROUPS.contains(&info.group()) {
        faults.push(format!("`{}` is no group", info.group()));
    }
    let name = info.name();
    let lower = name
        .split([' ', '-'])
        .skip(1)
        .filter(|word| !SMALL_WORDS.contains(&word.trim_end_matches(',')))
        .chain(name.split(' ').take(1))
        .filter(|word| word.starts_with(|c: char| c.is_ascii_lowercase()));
    for word in lower {
        faults.push(format!("`{word}` is not in title case"));
    }
    if name.contains('…') || name.ends_with('.') {
        faults.push("the title ends in punctuation".to_string());
    }
    let keywords = info.keywords.iter().filter(|word| {
        word.is_empty()
            || !word.chars().all(|c| c.is_ascii_lowercase())
            || words.contains(&word.to_string())
    });
    for word in keywords {
        faults.push(format!(
            "the keyword `{word}` is not one new lowercase word"
        ));
    }
    faults
}

// ========================================================================
// Tests
// ========================================================================

#[test]
fn test_every_described_command_is_named_by_the_rules() {
    let editor = editor();
    let faults: Vec<String> = editor
        .commands()
        .iter()
        .flat_map(|info| {
            faults(info)
                .into_iter()
                .map(|fault| format!("{} (\"{}\"): {fault}", info.id, info.title))
        })
        .collect();
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn test_every_described_command_has_its_own_id_and_title() {
    let editor = editor();
    let (mut ids, mut titles) = (HashSet::new(), HashSet::new());
    for info in editor.commands() {
        assert!(ids.insert(info.id), "{} is described twice", info.id);
        assert!(
            titles.insert(info.title),
            "\"{}\" titles two commands",
            info.title
        );
        assert_eq!(editor.command(info.id), Some(*info));
    }
}

#[test]
fn test_a_key_hint_titles_a_command_by_what_it_does() {
    let mut editor = Editor::new(EditorOptions::default());
    let document = editor.open_document("text\n");
    let view = editor.new_view(document).expect("the document is open");
    let hints = editor.key_hints(view);
    let title = |key: &str| {
        hints
            .iter()
            .find(|hint| hint.key.to_string() == key)
            .and_then(|hint| hint.title)
    };
    assert_eq!(title("x"), Some("Delete Character"));
}

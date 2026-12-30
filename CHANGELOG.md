# Changelog

Every published crate releases together at one version. The API may change between versions; such changes are marked **Breaking**.

## Unreleased

- Search a long document much faster with `/`, `?`, `n`, `N`, `gn`, and `gN`.
- Paint lit phrases and occurrences without compiling a pattern on every frame.
- Keep the matches `search_count` counted until the text or the pattern changes.
- Close the completion menu when a click, a command, or an edit leaves it behind, so a later key cannot replace the text in between.
- Add `select_completion`, which chooses a match of the menu by its index.
- Add `:set` options `ignorecase`, `smartcase`, `scrolloff`, and `cursorline`.
- **Breaking:** Add `cursor_line`, `ignore_case`, and `smart_case` to `EditorOptions`.
- Show the completion menu in the tuity `EditorView`, with documentation beside it and matches to click.
- Draw highlighted code in the theme's colors on tuity, with the `syntax` features.
- Add `EditorClipboard` for tuity, which copies to the terminal's clipboard.
- Add an example editor for tuity.

## 0.0.5 - 2026-12-28

- Add `cherry-tuity`, the editor as a tuity widget, as `cherry::tuity`.
- Add the tag text objects `it` and `at`.
- Read right-to-left and mixed-direction lines in visual order.
- Paste text whole, as one undo step, with `paste_text`.
- Mark the search match the cursor is on.
- Report the search a view shows with `shown_search`, and hide it with `hide_search`.
- Let a document write itself on quit with `set_autowrite`.
- Let one view leave out the sign column.
- Conceal LaTeX's style and heading commands.
- Add `C-Home`, `C-End`, `M-<`, and `M->` to go to the first and last line.
- Move and delete by words with Ctrl and the arrows.
- Give Insert mode the desktop selection and undo keys.
- Select a paragraph with `M-i`, and comment with `C-/`.
- Yank to the line end with `Y`, as `D` and `C` do.

## 0.0.4 - 2026-12-13

- Release with no change to the editor.

## 0.0.3 - 2026-12-13

- Move off yanked versions of dependencies.

## 0.0.2 - 2026-12-13

- **Breaking:** Name commands with snake-case ids.
- **Breaking:** Rename the option `screen_row_motions` to `display_line_motions`.
- **Breaking:** Make `break_indent` a `BreakIndent` rather than a switch.
- Add editing styles: Cherry's own, Vim's, Emacs's, and a desktop editor's.
- Highlight automatic completions without typing them, after a pause if asked.
- Tell a completion source the grammar's scopes at the cursor.
- Light the occurrences of the word at the cursor only once it rests, if asked.
- Move left and right across lines with `line_crossing_char_motions`.
- Add commands to sort, deduplicate, and reverse lines, and to step through folds.
- Add style, link, and word count commands for Markdown and LaTeX.
- Paint a search only in the view that made it.

## 0.0.1 - 2026-11-08

- First release.

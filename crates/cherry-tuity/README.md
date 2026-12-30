# cherry-tuity

Cherry Editor on the [tuity](https://crates.io/crates/tuity) terminal UI library, for a terminal app built on both. The editor itself is the toolkit-free [`cherry-engine`](https://github.com/taquangtrung/cherry) crate, and tuity knows nothing of it: tuity owns its key values and draws lines of styled cells, and the engine paints rows of cells for any toolkit. This crate is the one place they meet:

- `keys`: converts tuity's keys to Cherry's and back, without loss; the two key notations agree, and its tests hold them to it.
- `paint`: turns the cells Cherry paints into tuity lines, styled from a tuity theme or by the app, and Cherry's cursor into tuity's, in the shape the editor's mode asks for.
- `EditorView`: one view of a Cherry `Editor` as a tuity widget, with keys through Cherry's keymap, pastes at the cursors, the mouse, the prompt on the bottom row, and the completion menu (a click takes a match, and the chosen one's documentation shows beside it), drawn in the theme's roles. With `syntax-textmate` or a `syntax` feature, code takes the theme's colors.
- `EditorClipboard`: the clipboard behind registers `+` and `*`, which sends copies to the terminal's (OSC 52); what other apps copied comes in as the terminal's paste.
- `clock`: turns tuity's `Instant`s into Cherry's timestamps and back, on one timeline for every view.

The app keeps the `Editor` and does two things for it: it passes `Application::about_to_wait` on to the view's, which settles half-typed keys, completion menus, and highlighting when they are due, and it takes the editor's requests (save, quit, a notice) after each input and wait.

An app drawing Cherry into a frame of its own (a prompt with a marker column, say) uses `keys` and `paint` and leaves the widget. The engine is re-exported as `cherry_tuity::engine` and tuity as `cherry_tuity::tuity`, so the app's versions are the ones this crate was built against.

From the repository root, the checks and an example editor:

```bash
make tuity
cargo run -p cherry-tuity --features syntax-textmate --example editor -- notes.txt
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/taquangtrung/cherry/blob/main/LICENSE-APACHE))
- MIT license ([LICENSE-MIT](https://github.com/taquangtrung/cherry/blob/main/LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

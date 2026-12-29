# Changelog

Changes to the `gpui-deck` library and the `gpui-deck-cli` command, newest first.
Both share one version.

## Unreleased

## 0.0.10 - 2026-12-29

- Expose `input::EditorState` and the highlighting traits for applications with
  their own parsers. Switching languages refreshes highlighting in place.

## 0.0.9 - 2026-12-22

Breaking changes:

- `on_context_menu` takes a closure instead of an `Rc`, without the `NativeMenu`
  argument, which was always empty. `NativeMenu` and `NativeMenuItem` are removed.

Behavior changes:

- Focus that moves behind an open Dialog, AlertDialog, Drawer or Sheet returns to it.
  A Toast stays reachable. Mount popups for a dialog's controls inside its popup.

New:

- `PopupMenu` with `MenuState::open_for` opens a command menu at a position, such as
  the one an Input's `on_context_menu` gives, and returns focus to that input.
- `MenuState::set_item_disabled` changes whether a command can run.
- An input with a context menu offers it to assistive technology.
- `gpui-deck --version` and `-V` print the installed CLI version.
- The documentation has an [Input page](https://gpui-deck.andongmin.com/en/docs/components/input/).

Fixes:

- Assistive technology can no longer edit or operate an Input, Textarea, Select,
  Slider, Resizable or ContextMenu behind an open dialog.

## 0.0.8 - 2026-12-22

- Apps from `gpui-deck init` and the downloadable block apps include a
  `rust-toolchain.toml` that selects Rust 1.100.1. They failed to build when the
  default Rust was older. For an app created with 0.0.6 or 0.0.7, copy
  [the file](https://github.com/andongmin94/gpui-deck/blob/main/crates/cli/templates/rust-toolchain.toml)
  into its root directory.

## 0.0.7 - 2026-12-22

Behavior changes:

- On Windows and Linux, Shift+Delete in Input and Textarea cuts the selection to the
  clipboard instead of deleting it, and no longer deletes the next character when
  nothing is selected. Ctrl+Insert copies and Shift+Insert pastes.
- Shift+F10 and the Menu key open an Input's context menu at the caret. An input
  without a menu leaves the key to its parent.
- A scrollbar that shows while scrolling appears only when the user scrolls, not when
  the application moves the content.

Fixes:

- Number masks without a group separator apply their fraction limit.
- Case-insensitive search in an input matches non-ASCII letters.
- An auto-growing Textarea shrinks on the first frame after it widens.
- Up from a selection moves one row from the selection's start.
- Triple-clicking a line that ends in CRLF leaves the line break out of the selection.
- The lockfile used by `cargo install gpui-deck-cli --locked` no longer contains the
  yanked `serde` 1.0.229 and `pin-project-lite` 0.2.17.

## 0.0.6 - 2026-12-17

Includes the changes prepared as 0.0.5, which was not published.

Breaking changes:

- GPUI Deck requires Zed's official `gpui` and `gpui_platform` 0.3.0 instead of the
  `gpui-pre` 0.3.12 snapshots, and Rust 1.100.1. Applications must move to the same
  GPUI release, in which windows open asynchronously; see the
  [installation guide](https://gpui-deck.andongmin.com/en/docs/installation/).
- The input module no longer exports the code-editor state, decorations, diagnostics,
  display mapping, highlighting and language-provider types. `Input` and `Textarea`
  with their state, search, wrapping and token types remain public. Use
  `wrap_row_count()` instead of `display_map().wrap_row_count()`.

Behavior changes:

- Line breaks pasted into a single-line Input become spaces.
- Undo, Redo and Escape that an input does not use reach its parent.
- `Progress` treats `NaN` as zero.
- The unmasked value of a number drops an all-zero fraction with its point:
  `1,000.00` is `1000`, not `1000.`.

Fixes:

- Leaving an input commits its IME composition.
- Double-clicking Hangul selects the whole word.
- The caret stays in place when a number mask regroups digits.
- Textarea wraps correctly in its first layout, and an auto-growing one has the right
  height on its first frame.
- Deleting to the start or end of a line never splits a CRLF line break.
- Select exposes Expand and Collapse to assistive technology.

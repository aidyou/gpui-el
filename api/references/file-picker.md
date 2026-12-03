# FilePicker

## When to use

Use `el_file_picker` when a form action needs to choose a file or directory and
must start in a caller directory or restrict file extensions. The platform
prompt used by GPUI only accepts files/directories, multiple and a prompt, so it
cannot express those two requirements; this component browses the filesystem
inside a native `gpui-el` dialog instead.

The component renders a button. Clicking it opens a modal browser; the host owns
the result through `onpick`.

```rust
use gpui_el::el_file_picker;

let project = el_file_picker()
    .id("project-directory")
    .directories()
    .initial_directory("/home/me/projects")
    .onpick({
        let view = cx.entity();
        move |paths, _, cx| {
            view.update(cx, |this, cx| {
                this.project = paths.first().cloned();
                cx.notify();
            });
        }
    });
```

File mode with an extension filter:

```rust
use gpui_el::el_file_picker;

let config = el_file_picker()
    .id("config-file")
    .files()
    .extensions(["toml", ".json"])
    .initial_directory("/home/me/projects/app")
    .onpick(|paths, _, _| println!("{paths:?}"));
```

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_file_picker()`, `FilePicker::new()` | — | Creates the trigger button. Set `.id()` when more than one renders. |
| `id` | `ElementId` | Keys the open state, selected paths and dialog rows. |
| `label` | `SharedString` | Trigger text; defaults to the localized "Choose file/folder". |
| `title` | `SharedString` | Dialog title; defaults to the localized "Select a file/folder". |
| `mode` / `files()` / `directories()` | `FilePickerMode::Files` | Files returns selected files; directories returns the directory currently open. |
| `initial_directory` | `impl Into<PathBuf>` | Directory used the first time the dialog opens. A file path uses its parent; a missing path falls back to the process directory. |
| `extensions` | `IntoIterator<Item = impl Into<String>>` | File-mode allow list. A leading dot is optional; an empty list shows every file. Directories are always shown. |
| `multiple` | `bool` · `false` | Allows toggling more than one file. Directory mode always returns one path. |
| `width` | `f32` · `560` | Dialog width in logical pixels. |
| `onpick` | `Fn(Vec<PathBuf>, &mut Window, &mut App)` | Confirmed paths; the picker closes before the handler runs. |

## Behavior

- The first open starts in `initial_directory`; later opens resume the last
  directory.
- Clicking a directory navigates into it. Clicking a file toggles it (or
  replaces the selection when `multiple(false)`).
- Hidden dotfiles and dot-directories are omitted.
- Confirming a directory returns the directory currently open, so navigate into
  the target folder and press Select.
- The dialog is a `gpui-el` modal, so it uses the library's layer registry and
  remains above host dialog surfaces.
- Directory reads are synchronous. Very large or network-mounted directories
  block the UI while they are listed.

[Source](../../src/file_picker.rs)

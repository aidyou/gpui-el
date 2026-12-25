# FilePicker

## When to use

Use `el_file_picker` when a form action needs to choose a file or directory and
must start in a caller directory or restrict file extensions. The platform
prompt used by GPUI only accepts files/directories, multiple and a prompt, so it
cannot express those two requirements; this component opens a modal browser
inside the host window.

The component renders a button. Clicking it opens the browser; the host owns the
result through `onpick`. The overlay is modal inside the host window, centered
horizontally and vertically, and its width and body height shrink to fit the
host. Keeping this in-window avoids the compositor-level modal grab and IME
focus issues that a separate native dialog window can leave behind on KDE/X11
and Wayland.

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

File mode with an extension filter and multi-select:

```rust
use gpui_el::el_file_picker;

let config = el_file_picker()
    .id("config-file")
    .files()
    .multiple(true)
    .extensions(["toml", ".json"])
    .initial_directory("/home/me/projects/app")
    .onpick(|paths, _, _| println!("{paths:?}"));
```

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_file_picker()`, `FilePicker::new()` | — | Creates the trigger button. Set `.id()` when more than one renders. |
| `id` | `ElementId` | Trigger button identity. The browser state is kept per trigger and reused across opens. |
| `label` | `SharedString` | Trigger text; defaults to the localized "Choose file/folder". |
| `title` | `SharedString` | Dialog title; defaults to the localized "Select a file/folder". |
| `mode` / `files()` / `directories()` | `FilePickerMode::Files` | Files returns selected files; directories returns the directory currently open. |
| `initial_directory` | `impl Into<PathBuf>` | Directory used on each open when provided; otherwise the in-window picker remembers the last location. A file path uses its parent; a missing path falls back to the process directory. |
| `disabled` / `loading` | `bool` · `false` | Prevents reopening from the trigger. Loading also shows the button's busy indicator. |
| `extensions` | `IntoIterator<Item = impl Into<String>>` | File-mode allow list. A leading dot is optional; an empty list shows every file. Directories are always shown. |
| `multiple` | `bool` · `false` | Allows Shift/Ctrl/Cmd multi-select and toggling more than one file. Directory mode always returns one path. |
| `width` | `f32` · `760` | Preferred width in logical pixels; clamped so the centered card stays inside the window. |
| `onpick` | `Fn(Vec<PathBuf>, &mut Window, &mut App)` | Confirmed paths; the picker closes after the handler accepts. |

## Browser

- **Places** lists Home, Desktop, Documents, Downloads, Pictures, Music, Videos
  and the filesystem root in platform order when those directories exist.
  `XDG_*` values are used on Linux when present.
- The **breadcrumb** shows every ancestor; click one to navigate there.
- **Search** is a toolbar icon that opens a floating field. It filters
  recursively below the current directory, with a bounded depth/result count.
  Clearing the field returns to the current directory.
- **New folder** is a toolbar plus button that opens an inline name field.
  Enter or Create makes one directory directly under the open directory,
  refreshes the list and focuses the new entry; an active search is cleared.
  Empty, dot-prefixed, path-separator and duplicate names keep the field open
  with a localized error. Escape or Cancel closes the field and returns focus
  to the browser.
- **Double-click** a directory to enter it; double-click a file to select and
  confirm it. A single click focuses/selects without leaving the directory.
- **Shift+click** extends a range from the last anchor. **Ctrl+click** on
  Windows/Linux and **Cmd+click** on macOS toggles one file.
- Keyboard: Up/Down move the focused row, Home/End jump, Enter enters a
  directory or confirms a file, Space toggles selection, Backspace goes up (or
  clears a search), Alt+Up goes up, Ctrl/Cmd+F opens search, and Escape closes
  search before closing the picker.
- Hidden dotfiles and dot-directories are omitted.
- Directory reads and recursive searches run on GPUI's background executor. A
  navigation or query change invalidates the previous read, so a slow folder
  cannot replace a newer result.
- Confirming a directory returns the directory currently open, so navigate into
  the target folder and press Select.

[Source](../../src/file_picker.rs)

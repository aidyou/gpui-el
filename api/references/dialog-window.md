# DialogWindow: Native Dialog Windows

`DialogWindow` is the window-level counterpart to `Dialog`. Instead of painting
a modal scrim inside the parent view, it asks the platform for a real dialog
window (`WindowKind::Dialog`). The operating system owns modality, focus
handoff, parent dimming, and window placement.

Use it when a task should be a separate desktop window. Use `Dialog` (see
[dialog.md](dialog.md)) when the modal should stay inside the current view tree.

## Basic usage

```rust
use gpui::{prelude::*, div};
use gpui_el::{DialogWindowResult, DialogWindowState, el_dialog_window};

fn open_confirm(
    cx: &mut gpui::App,
    parent: &gpui::Window,
) -> gpui::Task<gpui_el::Result<gpui::WindowHandle<gpui_el::DialogWindowView>>> {
    let state = cx.new(|_| DialogWindowState::default());

    let confirm_state = state.clone();
    let cancel_state = state.clone();
    el_dialog_window(state)
        .title("Delete project")
        .message("This action cannot be undone.")
        .confirm_text("Delete")
        .cancel_text("Keep")
        .body(|_, _| div().child("Optional custom content"))
        .onconfirm(move |_, cx| {
            debug_assert_eq!(
                confirm_state.read(cx).result,
                DialogWindowResult::Confirmed
            );
        })
        .oncancel(move |_, cx| {
            debug_assert_eq!(
                cancel_state.read(cx).result,
                DialogWindowResult::Cancelled
            );
        })
        .open(cx, parent)
}
```

Await the returned task outside the synchronous GPUI update to get the handle
and handle errors, or detach it if neither is needed. Dropping a pending task
cancels window creation.

The shared state is an entity, not a serialized payload. Create it in the
parent view, pass it to `el_dialog_window`, and read `state.read(cx).result`
after the callbacks fire. `open` must run while the parent window is active,
because the platform uses the active window as the dialog's parent.

## Data types

```rust
pub enum DialogWindowResult {
    Pending,   // default; window still open
    Confirmed, // primary action or Cmd/Ctrl+Enter
    Cancelled, // Cancel, Escape, or the custom close button
}

pub struct DialogWindowState {
    pub result: DialogWindowResult,
}
```

`DialogWindowView` is the root view rendered inside the native window. The
library creates it; hosts normally interact only with `DialogWindowState` and
the returned `WindowHandle<DialogWindowView>`.

## Builder API

| API | Type / default | Behavior |
| --- | --- | --- |
| `el_dialog_window(state)` | `Entity<DialogWindowState>` | Creates a builder for a native dialog window. |
| `DialogWindow::new(state)` | same | Equivalent constructor. |
| `title(text)` | `SharedString` / localized confirm label | Sets the window/sheet title. The fallback is the same localized confirm string used by Popconfirm, not a separate "dialog" message. |
| `message(text)` | `SharedString` / empty | Sets the selectable text body ([`SelectableText`](selectable-text.md)); copy with `Cmd+C`/`Ctrl+C`. |
| `body(render)` | `Fn(&mut Window, &mut App) -> impl IntoElement` / none | Replaces the text body with custom content while keeping the scrollable body area and standard action row. |
| `footer(render)` | `Fn(&mut Window, &mut App) -> impl IntoElement` / none | Replaces the standard Cancel/Confirm row with host content; the sheet padding, top border and surface remain. |
| `auto_close(bool)` | `true` | When `false`, Confirm, Cancel and dismissal still run their handlers but leave the window open; the host closes it explicitly. |
| `dismissible(bool)` | `true` | When `false`, Escape and the titlebar close control are ignored. |
| `confirm_text(text)` | `SharedString` / localized "Confirm" | Sets the primary action label. |
| `cancel_text(text)` | `SharedString` / localized "Cancel" | Sets the secondary action label. |
| `show_cancel(show)` | `bool` / `true` | Shows or hides the Cancel button. Escape still reports cancellation. |
| `titlebar(custom)` | `bool` / `true` | `true` draws the library `TitleBar` without window controls; `false` uses the platform titlebar. |
| `modal(modal)` | `bool` / `true` | `true` uses `WindowKind::Dialog`; `false` uses `WindowKind::Floating` so the parent stays interactive. |
| `size(width, height)` | `f32, f32` / `460.0, 220.0` | Requests the content size in logical pixels. Finite values are clamped to at least `160.0`; non-finite values fall back to the defaults. |
| `onconfirm(handler)` | `Fn(&mut Window, &mut App)` / none | Runs after a successful confirmation. |
| `oncancel(handler)` | `Fn(&mut Window, &mut App)` / none | Runs after the Cancel button. |
| `ondismiss(handler)` | `Fn(&mut Window, &mut App)` / falls back to `oncancel` | Runs on Escape or the custom titlebar close button; a raw platform close bypasses it. |
| `open(cx, parent)` | `(&mut App, &Window) -> gpui::Task<Result<WindowHandle<DialogWindowView>>>` | Opens the window asynchronously. A platform failure is `Error::Window`. |

## Result and lifecycle

The dialog writes `DialogWindowResult` into the shared state **before** invoking
the callback and removing its window.

| User action | `state.result` | Callback |
| --- | --- | --- |
| Confirm button | `Confirmed` | `onconfirm` |
| `Cmd+Enter` / `Ctrl+Enter` | `Confirmed` | `onconfirm` |
| Cancel button | `Cancelled` | `oncancel` |
| Escape | `Cancelled` | `ondismiss`, or `oncancel` if `ondismiss` is unset |
| Custom titlebar close button | `Cancelled` | `ondismiss`, or `oncancel` if `ondismiss` is unset |

The dialog ignores every call after the first resolved result, so the state
does not flip between outcomes. Start each dialog with a fresh
`DialogWindowState::default()` (`Pending`); a state that is already resolved is
not overwritten, and the window is not removed by a later resolution request.

The confirm button receives initial focus through a deferred focus call. Both
action buttons are tab stops. Plain Enter/Space activate the focused button
through GPUI's native button behavior; modified Enter and Escape are handled by
the dialog itself.

With `auto_close(false)` the state stays `Pending` and the window stays mounted
after Confirm, Cancel or dismissal. The host can then show progress or errors,
run retry/alternate actions, and close the window explicitly with
`window.remove_window()`. A custom `footer` typically pairs with this mode
because the standard action buttons are replaced; focus stays with the host
content instead of the library confirm button.

## Keyboard and focus

- `Escape`: cancel/dismiss.
- `Cmd+Enter` or `Ctrl+Enter` (either modifier) confirms. Alt and Shift must
  not be held.
- Tab: move between the action-row controls and any focusable content in the
  body.
- The root element has dialog semantics and uses the title as its accessible
  label.

## Platform behavior

| Platform | Modal (`modal(true)`) | Modeless (`modal(false)`) |
| --- | --- | --- |
| macOS | Platform sheet attached to the parent window; requested placement is replaced by the sheet; not movable. | Floating window; movable by the custom titlebar. |
| Windows | Owned popup dialog; the owner window is disabled while it is open. | Floating window; parent remains interactive. |
| X11 / Wayland | Toplevel marked transient and modal to its parent. | Floating window; parent remains interactive. |

Other window properties set by `open`:

- `focus: true`, `show: true`.
- `is_resizable: false`, `is_minimizable: false`.
- Movable on Linux/Windows; macOS modal sheets are not movable.
- Custom titlebar uses `WindowDecorations::Client` and no platform titlebar; a
  platform titlebar passes the title through `TitlebarOptions` and leaves
  `window_decorations` unset.
- Linux uses a transparent window background so the library frame can draw its
  shadow gutter; macOS and Windows use an opaque background.
- The dialog window uses the fixed app id `gpui-el-dialog`.
- The requested size is centered on the parent bounds before the platform
  applies its own sheet placement.

With the default `titlebar(true)`, the window root is wrapped in
`WindowFrame` and draws a compact `TitleBar` (`tokens::sheet::TITLE_HEIGHT`),
a scrollable body, and a right-aligned footer with Cancel then Confirm. The
custom titlebar close button is a text/circle button with the localized
"Close" accessibility label. Set `titlebar(false)` to let the platform draw
the titlebar instead.

## Relationship to `MessageBox::open_window`

`MessageBox` normally renders an in-window `Dialog` overlay. Calling
`open_window(cx, parent)` on a `MessageBox` instead opens this native
`DialogWindow` and returns the same
`gpui::Task<Result<WindowHandle<DialogWindowView>>>`:

```rust
use gpui_el::{MessageBoxKind, el_message_box};

el_message_box()
    .id("delete-confirm")
    .kind(MessageBoxKind::Warning)
    .title("Delete project")
    .message("This action cannot be undone.")
    .onconfirm(|_, _| { /* confirmed */ })
    .oncancel(|_, _| { /* cancelled */ })
    .onclose(|_, _| { /* dismissed */ })
    .open_window(cx, parent).await?;
```

Bridge details:

- `confirm_text`, `cancel_text`, `show_cancel`, `title`, and `message` are
  forwarded.
- `onconfirm` and `oncancel` are forwarded unchanged.
- `onclose` is forwarded as `ondismiss`. Escape and the close button therefore
  report through `onclose`. The bridge always installs an `ondismiss` wrapper,
  so the direct `DialogWindow` fallback to `oncancel` is not used when
  `onclose` is unset; in that case the dismissal callback is a no-op.
- The native presentation creates its own internal `DialogWindowState`; it is
  not returned, so observe the outcome through callbacks rather than reading
  the state entity.
- `kind` is an in-window MessageBox decoration and is not forwarded; the native
  dialog has no severity icon.
- A custom `footer` is ignored because the native window owns its action row.
- `inset`, `chrome_inset`, and `backdrop_radius` are overlay-only parameters and
  are not forwarded to the native window.
- If `title` is omitted, the native title falls back to the localized confirm
  label, as with `DialogWindow`.

## Notes and limitations

- `DialogWindow` does not paint a scrim or cover the parent titlebar; the OS
  owns all of that.
- Only Escape and the custom titlebar close button invoke the dismissal path
  in this implementation. A raw platform close that removes the window without
  going through the dialog's own resolution path leaves the shared state at
  `Pending`; do not rely on `ondismiss` for a native close that bypasses the
  dialog's own controls.
- The window is not resizable or minimizable in this implementation, and its
  app id is fixed.
- `open` requires an active parent window. Without one, the platform may reject
  the request and `open` returns `Error::Window`.
- The host owns the window lifecycle. The dialog closes itself after
  Confirm/Cancel/Escape, but the host can close the returned handle early.
- `body` replaces only the text body; the action row and scrolling behavior
  remain the dialog's.
- The dialog does not serialize data across the boundary. Use the shared
  `Entity<DialogWindowState>` and host-owned entities.
- `DialogWindow` is not part of the in-window modal registry used by
  `has_active_modal`; it is a separate OS-level window.

## Source files

- [src/dialog_window.rs](../../src/dialog_window.rs)
- [src/message_box.rs](../../src/message_box.rs) (`open_window` bridge)
- [src/titlebar.rs](../../src/titlebar.rs)
- [src/window_frame.rs](../../src/window_frame.rs)
- [src/locale.rs](../../src/locale.rs)
- [src/error.rs](../../src/error.rs)

## See also

- [dialog.md](dialog.md) for the in-window Dialog overlay.
- [message-box.md](message-box.md) for the overlay MessageBox and its native
  window bridge.
- [titlebar.md](titlebar.md) for titlebar slots and platform controls.
- [window-frame.md](window-frame.md) for the Linux client-side frame used by
  the dialog.
- [application.md](application.md) for `Locale`, `Theme`, and `Result`.

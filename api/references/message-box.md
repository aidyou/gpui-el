# MessageBox

Controlled confirmation surface composed from [Dialog](dialog.md), with a
severity icon, message body, and cancel/confirm actions. Source:
[`src/message_box.rs`](../../src/message_box.rs) · Gallery:
[`examples/gallery/pages/message_box.rs`](../../examples/gallery/pages/message_box.rs)

## When to use

Use MessageBox for a standard confirm/cancel question ("Discard changes?").
Use [Dialog](dialog.md) when the body needs custom content or a custom action
set, and [Popconfirm](popconfirm.md) for an inline action confirmation.

## Controlled overlay

```rust
use gpui_el::{MessageBoxKind, el_message_box};

let confirm_view = cx.entity();
let cancel_view = confirm_view.clone();
let close_view = confirm_view.clone();
el_message_box()
    .id("discard-box")
    .open(self.discard_open)
    .kind(MessageBoxKind::Warning)
    .title("Discard changes?")
    .message("This action cannot be undone.")
    .onconfirm(move |_, cx| {
        confirm_view.update(cx, |this, cx| {
            this.discard_open = false;
            cx.notify();
        });
        perform_discard(cx);
    })
    .oncancel(move |_, cx| {
        cancel_view.update(cx, |this, cx| {
            this.discard_open = false;
            cx.notify();
        });
    })
    .onclose(move |_, cx| {
        close_view.update(cx, |this, cx| {
            this.discard_open = false;
            cx.notify();
        });
    });
```

Mount it at the window root like a Dialog. The component does not change
`open`: each action reports and the host closes the box. With the built-in row,
Confirm holds initial focus and the row orders Cancel then Confirm. Give each
box a unique id; the shared default id would collide with another default-id
box. Without `.onconfirm`/`.oncancel`/`.onclose`, the corresponding action has
no effect and the box stays open.

## Options

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_message_box()`, `MessageBox::new()` | `MessageBox` | Create a box. The default id is a fixed library code location, shared by every default-id box. |
| `.id(impl Into<ElementId>)` | fixed library location | Stable id for the composed dialog and focus handles. |
| `.open(bool)` | `false` | Controlled visibility. |
| `.title(impl Into<SharedString>)` | confirm label | Header title. |
| `.message(impl Into<SharedString>)` | empty | Body text. |
| `.kind(MessageBoxKind)` | `Info` | `Info`, `Success`, `Warning`, `Error`; chooses icon and accent. |
| `.confirm_text(impl Into<SharedString>)` | localized | Primary action label. |
| `.cancel_text(impl Into<SharedString>)` | localized | Secondary action label. |
| `.show_cancel(bool)` | `true` | Show the cancel action. |
| `.footer(impl IntoElement)` | built-in row | Replaces the action row for the overlay form. |
| `.inset(f32)` | unset | Forwarded host shadow/client gutter. |
| `.chrome_inset(f32)` | unset | Forwarded host chrome height. |
| `.backdrop_radius(f32)` | unset | Forwarded backdrop corner radius. |

The overlay uses a 420 px sheet and hides the dialog close button. With the
default action row, Confirm receives focus; a custom `.footer(...)` replaces
that row and its focus target. Message text is selectable and copyable with
[`SelectableText`](selectable-text.md) (`Cmd+C`/`Ctrl+C`).

## Events

| Handler | Payload | Notes |
| --- | --- | --- |
| `.onconfirm(...)` | `&mut Window, &mut App` | Confirm button or `Cmd/Ctrl+Enter`; host closes. |
| `.oncancel(...)` | `&mut Window, &mut App` | Cancel button; host closes. |
| `.onclose(...)` | `&mut Window, &mut App` | Backdrop/Escape dismissal; host synchronizes `open`. |

## Native dialog window

```rust
use gpui_el::el_message_box;

let handle = el_message_box()
    .title("Delete project?")
    .message("The project and its files will be removed.")
    .onconfirm(|_, _| { /* apply the confirmed action in the host */ })
    .oncancel(|_, _| {})
    .onclose(|_, _| {})
    .open_window(cx, window).await?;
```

`open_window(self, cx: &mut App, parent: &Window) -> gpui::Task<Result<WindowHandle<DialogWindowView>>>`
opens a real platform dialog window (a sheet on macOS, an owned modal window on
Windows/Linux) through `el_dialog_window`. Await the task outside the synchronous
GPUI update callback, or detach it if you do not need the handle or error.
This convenience method creates its own dialog state. Use the callbacks to
observe an outcome, or use [DialogWindow](dialog-window.md) directly if the
host needs to hold the result entity.

Limitations of `open_window`:

- The native action row is owned by the component; a custom `.footer(...)` is
  ignored.
- Escape and the component's title-bar close action invoke `onclose`; Cancel
  invokes `oncancel`. Do not assume an external removal of the native window
  invokes these callbacks.

# Dialog

Controlled in-window modal with title/body/footer regions, backdrop and Escape
dismissal, focus entry and restoration, and sheet or floating presentation.
Source: [`src/dialog.rs`](../../src/dialog.rs) · Gallery:
[`examples/gallery/pages/dialog.rs`](../../examples/gallery/pages/dialog.rs)

## When to use

Use Dialog for a focused task or confirmation inside the current window. Use
[Drawer](drawer.md) for an edge panel, [MessageBox](message-box.md) for a
standard confirm/cancel question, and
[DialogWindow](dialog-window.md) when the task must own a separate platform
window.

## Basic usage

Mount one dialog at the window root and drive `open` from host state:

```rust
use gpui_el::el_dialog;

let view = cx.entity();
el_dialog()
    .id("rename-dialog")
    .open(self.rename_open)
    .title("Rename")
    .child(self.rename_form())
    .footer(actions_row)
    .onclose(move |_, cx| {
        view.update(cx, |this, cx| {
            this.rename_open = false;
            cx.notify();
        });
    });
```

`onclose` reports an approved user close request (close button, modal backdrop,
or Escape once any guard allows it); the host sets `open(false)`. `onclosing`
fires on any switch to closed, including host-driven changes.

## Presentation

`DialogPresentation::Auto` (default) is desktop-first:

- modal dialogs present as a top-attached **sheet** (default 560 px wide);
- non-modal dialogs and dialogs with explicit `draggable`, `align_center`, or
  `top` keep the movable **floating card** (50% width, 15% top offset).

`.sheet()` and `.floating()` force either form; `fullscreen(true)` overrides
both. Header, body and footer own their insets; the dialog panel itself is
never padded. Default `DialogTokens` use `16 × 4` px for the header, `16 × 16`
px for the body, and `16 × 12` px for the footer; the panel radius comes from
the active platform preset. Host `Theme::dialog(DialogOverrides)` patches
individual region insets without adding padding to the panel.

## Options

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_dialog()`, `Dialog::new()` | `Dialog` | Create a dialog. The default id is a fixed library code location, shared by every default-id dialog. |
| `.id(impl Into<ElementId>)` | fixed library location | Stable id for the overlay state. |
| `.open(bool)` | `false` | Controlled visibility. |
| `.presentation(DialogPresentation)`, `.sheet()`, `.floating()` | `Auto` | Choose the desktop form. |
| `.title(impl Into<SharedString>)` | unset | Title row. |
| `.header(impl IntoElement)` | unset | Custom header; replaces the title row. |
| `.child(impl IntoElement)` | empty | Scrollable body. |
| `.footer(impl IntoElement)` | unset | Action row. |
| `.width(f32)` | sheet 560 / card 50% | Panel width; 160 px floor when the viewport allows, then clamped to the viewport. |
| `.background(impl Into<Hsla>)` | theme surface | Override the dialog surface color. |
| `.radius(f32)` | platform panel radius | Override the floating-card corner radius. |
| `.border(bool)` | `false` | Draw a hairline around the floating card. |
| `.title_divider(bool)` | `false` | Draw the title/body hairline on floating cards; sheets already draw it. |
| `.top(f32)` | card 15% | Top offset; forces the floating card. |
| `.inset(f32)` | unset | Host client/shadow gutter subtracted from the viewport. |
| `.reserved_right(f32)` | `0` | Keeps a docked host surface on the right clear of the centered content; the backdrop still covers the window. |
| `.chrome_inset(f32)` | unset | Height of host chrome above a sheet; floating cards and fullscreen ignore it. |
| `.backdrop_radius(f32)` | `0` | Rounds the backdrop to match a rounded window. |
| `.fullscreen(bool)` | `false` | Full-window panel. |
| `.align_center(bool)` | `false` | Vertical centering for the floating card. |
| `.center(bool)` | `false` | Centers the title/header and footer content. |
| `.modal(bool)` | `true` | Blocks background input and traps focus. |
| `.show_backdrop(bool)` | `true` | Draws the veil while `modal`; no backdrop is rendered when `modal` is false. |
| `.close_on_click_modal(bool)` | `true` | Backdrop press requests close; only meaningful while `modal`. |
| `.close_on_press_escape(bool)` | `true` | Escape requests close. |
| `.show_close(bool)` | `true` | Header close button. |
| `.draggable(bool)` | `false` | Drag by the title/header (close button excluded). |
| `.overflow(bool)` | `false` | When draggable, allows moving beyond the viewport; the panel size stays clamped. |
| `.initial_focus(FocusHandle)` | unset | First focused control; otherwise the panel takes focus. |
| `.accessibility_label(impl Into<SharedString>)` | unset | Accessible dialog name. |
| `.before_close(impl Fn(&mut Window, &mut App) -> bool)` | unset | Synchronous close guard. |
| `.before_close_async(Fn -> Future<Output = bool>)` | unset | Async guard; replaces the sync guard. While it is pending, further close requests are ignored. |

The last guard set on the builder wins. While an async guard is pending,
another close request neither replaces nor cancels it; `onclose` reports only
if the future resolves `true`. Changing `open` invalidates the pending result.
`show_backdrop` draws the veil only while `modal` is true; a non-modal dialog
renders no backdrop, so `show_backdrop` and `close_on_click_modal` have no
effect. With `modal(true)`, `show_backdrop(false)` hides only the tint; the
transparent backdrop still blocks input and still honors `close_on_click_modal`.

## Events

| Handler | Payload | Notes |
| --- | --- | --- |
| `.onopen`, `.onopened` | `&mut Window, &mut App` | Opening starts / animation settles. |
| `.onconfirm` | `&mut Window, &mut App` | `Cmd+Enter`/`Ctrl+Enter`; the host closes. |
| `.onclose` | `&mut Window, &mut App` | A user close request was approved. |
| `.onclosing`, `.onclosed` | `&mut Window, &mut App` | Closing starts / settles and focus is restored. |

## State and focus ownership

- The dialog never mutates `open`; every close path is a request reported to
  the host. Keep the flag in your view and re-render; without `.onclose`, a user
  close request is ignored. A non-modal dialog (`modal(false)`) still registers
  with the window layer registry, so `has_active_modal` is true even though
  background input remains live.
- Wrap the overlay with `.inset(WINDOW_SHADOW_SIZE)` when it is mounted inside
  [`WindowFrame`](window-frame.md), and pass the real titlebar height through
  `.chrome_inset(...)` so the sheet starts below custom chrome.
- Modal input blocking is native. This GPUI version has no accesskit "modal"
  attribute, so assistive technology sees a dialog role but not a modality
  flag; background blocking is still enforced by the component.

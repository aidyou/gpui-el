# Popconfirm

Click-triggered confirmation bubble with a warning icon, question, and
cancel/confirm actions that close the popup automatically. Source:
[`src/popconfirm.rs`](../../src/popconfirm.rs) · Gallery:
[`examples/gallery/pages/popconfirm.rs`](../../examples/gallery/pages/popconfirm.rs)

## When to use

Use Popconfirm for an inline, low-ceremony confirmation of a row or toolbar
action. Use [MessageBox](message-box.md) or [Dialog](dialog.md) when the
question needs a title, long text, or a custom form.

## Basic usage

```rust
use gpui_el::{ButtonType, el_button, el_popconfirm};

el_popconfirm()
    .id("delete-row")
    .title("Delete this row?")
    .confirm_text("Delete")
    .confirm_type(ButtonType::Danger)
    .onconfirm(|_, _| remove_row())
    .oncancel(|_, _| {})
    .child(el_button().id("delete-row-trigger").label("Delete"));
```

The trigger is the `child`; activation is always a click. There is no
`trigger(...)` setter.

## Options

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_popconfirm()`, `Popconfirm::new()` | `Popconfirm` | Create a popconfirm. The default id is a fixed library code location, shared by every default-id popconfirm. |
| `.id(impl Into<ElementId>)` | fixed library location | Stable, sibling-unique id. |
| `.child(impl IntoElement)` | empty | Trigger content. |
| `.title(impl Into<SharedString>)` | empty | Question text. |
| `.confirm_text(impl Into<SharedString>)` | localized | Confirm label. |
| `.cancel_text(impl Into<SharedString>)` | localized | Cancel label. |
| `.confirm_type(ButtonType)` | `Primary` | Confirm button style. |
| `.cancel_type(ButtonType)` | `Default` | Cancel button style; `Default` renders a text button. |
| `.icon_color(u32)` | theme warning | Warning icon color as `0xRRGGBB`. |
| `.hide_icon(bool)` | `false` | Removes the warning icon. |
| `.width(f32)` | auto (240–320) | Fixed content width, at least 150 px but still capped by the 320 px/viewport popup limit. |
| `.placement(PopupPlacement)` | `BottomStart` | Defaults to the trigger's leading edge, like a desktop context confirmation. |
| `.effect(TooltipEffect)` | `Light` | `Light` or `Dark` surface. |
| `.visible(bool)` | unset | Controlled visibility. |
| `.disabled(bool)` | `false` | Suppresses the popup. |
| `.hide_after(Duration)` | 200 ms | Accepted for parity; click-triggered close is immediate, so it has no visible effect. |
| `.accessibility_label(impl Into<SharedString>)` | unset | Accessible popup name. |

## Events

| Handler | Payload | Notes |
| --- | --- | --- |
| `.onconfirm(impl Fn(&mut Window, &mut App))` | no event argument | Fired after the popup has already closed itself. |
| `.oncancel(impl Fn(&mut Window, &mut App))` | no event argument | Cancel path; the popup also closes. |

Because the callbacks carry no payload, bind the row identity in the closure
(`move |_, _| remove_row(row_id)`) rather than looking it up from the event.

## Controlled visibility

`visible` is optional and authoritative: when set, the popup opens and closes
to match the value. Both actions close the internal state before invoking the
handler, so a controlled popup that must disappear has to flip its own
`visible(false)` in `onconfirm`/`oncancel`; otherwise the next render reopens
it.

## Keyboard and native notes

- Enter/Space on a focused trigger opens the popup and moves focus to the
  confirm action; closing restores the previous focus, avoiding an accidental
  destructive activation from the trigger.
- Content sizes itself between 240 and 320 px unless `.width(...)` is set, and
  the question scrolls separately from the action row on short windows.
- Like Popover, this is a native anchored overlay, not a platform window and
  not a modal: it does not block background input.

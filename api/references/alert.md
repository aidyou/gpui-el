# Alert

Inline, non-blocking status message with an optional description, semantic
color, and dismiss control. Source:
[`src/alert.rs`](../../src/alert.rs) · Gallery:
[`examples/gallery/pages/alert.rs`](../../examples/gallery/pages/alert.rs)

## When to use

Use Alert for persistent in-page feedback: a saved state, a validation summary,
a deprecation notice. Use [Message](message.md) or
[Notification](notification.md) for transient toasts, and
[MessageBox](message-box.md) when the user must decide something.

## Basic usage

```rust
use gpui_el::{FeedbackType, el_alert};

el_alert()
    .id("profile-saved")
    .title("Saved")
    .description("Your profile changes are stored.")
    .kind(FeedbackType::Success)
    .show_icon(true);
```

Alerts are inline elements with no backdrop and no focus trap, so they can be
placed directly in a form or card.

## Options

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_alert()`, `Alert::new()` | `Alert` | Create an alert. The default id is a fixed library code location, shared by every default-id alert. |
| `.id(impl Into<ElementId>)` | fixed library location | Stable, sibling-unique id. Also keys the internal dismissed state. |
| `.title(impl Into<SharedString>)` | empty | Heading text. |
| `.description(impl Into<SharedString>)` | unset | Secondary line. Whichever of `.description` and `.content` is called last wins. |
| `.content(impl IntoElement)` | unset | Native body; it clears an earlier description, while a later `.description` takes precedence again. |
| `.kind(FeedbackType)` | `Info` | `Primary`, `Info`, `Success`, `Warning`, `Error`. |
| `.effect(FeedbackEffect)` | `Light` | `Light` tinted surface or `Dark` solid semantic fill. |
| `.closable(bool)` | `true` | Shows the dismiss control. |
| `.close_text(impl Into<SharedString>)` | unset | Renders a text close button instead of the icon button. |
| `.show_icon(bool)` | `false` | Shows the semantic type icon. |
| `.center(bool)` | `false` | Centers the content row. |
| `.accessibility_label(impl Into<SharedString>)` | unset | Accessible name for the alert region. |

## Events

| Handler | Payload | Notes |
| --- | --- | --- |
| `.onclose(impl Fn(&mut Window, &mut App))` | no event argument | Runs after the alert hides itself. |

## Dismissal and state ownership

`closable` is on by default and the component owns a small per-id "visible"
flag. Clicking close hides the alert and then reports `onclose`; the host does
not need to remove it from the tree. Because the flag is keyed by the element
id, an alert that was closed stays hidden while that id keeps rendering. To
show a fresh alert, render a different `.id(...)` (or remove it from the tree
so the keyed state is dropped). Because the default id is shared, closing one
default-id alert hides every alert that uses it; give each alert an explicit
id.

If the host needs to control visibility itself, set `.closable(false)` and
render the alert conditionally from application state.

## Availability

The close button and icons resolve through the active icon pack. Icons default
to Element Plus even when `gpui_el::init` was never called; `init` only changes
the default pack (see [Application setup](application.md)). Title and description text render through
[`SelectableText`](selectable-text.md), so users can drag to select and copy
them with `Cmd+C`/`Ctrl+C`. Text is supplied by the caller and is not localized;
the default close accessibility label follows `Locale` (English unless set).

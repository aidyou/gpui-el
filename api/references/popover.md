# Popover

Titled, light popup built on the native tooltip positioning and interaction
model, with rich body content and pointer-enterable panels. Source:
[`src/popover.rs`](../../src/popover.rs) · Gallery:
[`examples/gallery/pages/popover.rs`](../../examples/gallery/pages/popover.rs)

## When to use

Use Popover when the popup needs a title, formatted body content, or controls
the pointer can enter. Use [Tooltip](tooltip.md) for a one-line hint and
[Popconfirm](popconfirm.md) for a confirm/cancel decision.

## Basic usage

```rust
use gpui::{div, prelude::*};
use gpui_el::{PopupPlacement, el_button, el_popover};

el_popover()
    .id("account-popover")
    .title("Account")
    .content(
        div()
            .flex()
            .flex_col()
            .gap(gpui::px(4.))
            .child("ada@example.com")
            .child(el_button().id("sign-out").small().label("Sign out")),
    )
    .width(260.)
    .placement(PopupPlacement::BottomEnd)
    .child(el_button().id("account-trigger").label("Account"));
```

The popup is an anchored overlay on the window's popup layer, with the same
viewport fallback as Tooltip. It is not a Dialog: there is no backdrop or focus
trap.

## Defaults differ from Tooltip

| Setting | Popover |
| --- | --- |
| `trigger` | `TooltipTrigger::Click` |
| `effect` | `TooltipEffect::Light` |
| `enterable` | `true` |
| `show_arrow` | `true` |
| `offset` | 0 |
| `placeholder width` | auto 180–320; an explicit `width` is still capped at 320 / viewport |

Set `.trigger(TooltipTrigger::Hover)` explicitly if the panel should open on
hover; hover panels are still enterable by default.

## Options

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_popover()`, `Popover::new()` | `Popover` | Create a popover. The default id is a fixed library code location, shared by every default-id popover. |
| `.id(impl Into<ElementId>)` | fixed library location | Stable, sibling-unique id. |
| `.child(impl IntoElement)` | empty | Trigger content. |
| `.title(impl Into<SharedString>)` | unset | Header line. |
| `.content(impl IntoElement)` | empty | Rich body. |
| `.width(f32)` | auto (180–320) | Requested fixed width, ≥ 150 px but capped by the 320 px/viewport popup limit. |
| `.placement(PopupPlacement)` | `Bottom` | Twelve placements. |
| `.effect(TooltipEffect)` | `Light` | `Light` or `Dark`. |
| `.trigger(TooltipTrigger)` | `Click` | `Hover`, `Click`, `Focus`, `ContextMenu`. |
| `.visible(bool)` | unset | Controlled visibility. |
| `.disabled(bool)` | `false` | Suppresses the popup. |
| `.offset(f32)` | 0 | Distance from the trigger. |
| `.show_arrow(bool)` | `true` | Popper arrow. |
| `.enterable(bool)` | `true` | Keep open while the pointer is over the panel. |
| `.show_after(Duration)` | 100 ms | Hover open delay. |
| `.hide_after(Duration)` | 200 ms | Close delay for hover/focus triggers; click toggle, outside click, and Escape close immediately. |
| `.auto_close(Duration)` | `Duration::ZERO` | Timeout close when non-zero. |
| `.accessibility_label(impl Into<SharedString>)` | unset | Accessible popup name. |

## Events

| Handler | Payload | Notes |
| --- | --- | --- |
| `.onshow(impl Fn(&mut App))` | no window | Panel became visible. |
| `.onhide(impl Fn(&mut App))` | no window | Panel closed. |

## State and focus

- `visible` is optional. When set, the popup follows it exactly; user
  interaction still reports through `onshow`/`onhide` so the host can keep its
  flag in sync.
- Click and context-menu popovers track focus inside the panel and restore the
  previous focus on close. Hover popovers do not take focus.
- Enter/Space on a focused trigger opens the panel.
- Body text uses 14 px (unlike the 12 px tooltip hint).


## Dismissing from content

Content rows can close their popover with
`gpui_el::dismiss_popover(id, window, cx)`. This targets the same keyed popup
state as the trigger, so focus returns to the trigger and outside-click/Escape
behavior stays consistent.

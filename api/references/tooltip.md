# Tooltip

Short explanatory hint anchored to a trigger, with twelve placements,
dark/light effects, hover/click/focus/context-menu activation, and delayed
show/hide. Source: [`src/tooltip.rs`](../../src/tooltip.rs) · Gallery:
[`examples/gallery/pages/tooltip.rs`](../../examples/gallery/pages/tooltip.rs)

## When to use

Use Tooltip for a short, non-interactive hint: an icon button's meaning, a
truncated label, a keyboard shortcut. Use [Popover](popover.md) for rich or
interactive content and [Popconfirm](popconfirm.md) for a decision.

## Basic usage

```rust
use gpui_el::{PopupPlacement, el_button, el_tooltip};

el_tooltip()
    .id("save-hint")
    .content("Save document")
    .placement(PopupPlacement::TopStart)
    .child(el_button().id("save").label("Save"));
```

`content` accepts any `IntoElement`, so plain text and small native rows both
work. The popup is an anchored native overlay on the window's top layer, not a
separate window; it flips to a fallback placement when it would leave the
viewport.

```rust
use gpui_el::{TooltipTrigger, el_tooltip};

el_tooltip()
    .id("rename-hint")
    .content("Rename")
    .trigger(TooltipTrigger::Focus)
    .focus_handle(self.rename_focus.clone())
    .child(self.rename_button());
```

## Options

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_tooltip()`, `Tooltip::new()` | `Tooltip` | Create a tooltip. The default id is a fixed library code location, shared by every default-id tooltip. |
| `.id(impl Into<ElementId>)` | fixed library location | Stable, sibling-unique id. |
| `.child(impl IntoElement)` | empty | Trigger content. |
| `.content(impl IntoElement)` | empty | Popup content. |
| `.placement(PopupPlacement)` | `Bottom` | One of twelve placements. |
| `.fallback_placements(iterable)` | empty | Ordered fallbacks on overflow. |
| `.effect(TooltipEffect)` | `Light` | `Light` or `Dark` surface. |
| `.trigger(TooltipTrigger)` | `Hover` | `Hover`, `Click`, `Focus`, `ContextMenu`. |
| `.visible(bool)` | unset | Controlled visibility. |
| `.disabled(bool)` | `false` | Suppresses the popup. |
| `.offset(f32)` | 12 | Distance from the trigger, clamped to ≥ 0. |
| `.width(f32)` | unset | Requested fixed content width; the popup still uses the 320 px/viewport cap. |
| `.padding(f32)` | 5 vertical / 11 horizontal | Sets both paddings. |
| `.content_text_size(f32)` | 12 | Body text size. |
| `.show_arrow(bool)` | `false` | Popper arrow. |
| `.enterable(bool)` | `false` | Keep open while the pointer is over the content. |
| `.show_after(Duration)` | 100 ms | Hover-only open delay; other triggers open immediately. |
| `.hide_after(Duration)` | 200 ms | Delay for leaving enterable content or a focus trigger; other close paths are immediate. |
| `.auto_close(Duration)` | `Duration::ZERO` | Close after a timeout when non-zero. |
| `.focus_handle(FocusHandle)` | unset | Bind focus entry/exit to the trigger or an ancestor. |
| `.accessibility_label(impl Into<SharedString>)` | unset | Accessible popup name. |

`PopupPlacement` is `Top`, `TopStart`, `TopEnd`, `Bottom`, `BottomStart`,
`BottomEnd`, `Left`, `LeftStart`, `LeftEnd`, `Right`, `RightStart`, `RightEnd`.

## Events

| Handler | Payload | Notes |
| --- | --- | --- |
| `.onshow(impl Fn(&mut App))` | no window | Popup became visible. |
| `.onhide(impl Fn(&mut App))` | no window | Popup closed. |

## Focus and activation

- `TooltipTrigger::Focus` needs `.focus_handle(...)` pointing at the real
  trigger or an ancestor; GPUI reports descendant focus through that handle, so
  a wrapper can own the hint while an inner button stays the tab stop.
- Click and context-menu popups move focus into the content when it is
  focusable and restore the previous focus on close. Hover hints never steal
  focus.
- Enter/Space inside the trigger subtree is a fallback open path for wrappers
  that cannot provide a focus handle.

## Native limits

The popup is always capped at `min(320 px, viewport - 8 px)`, even when
`.width(...)` is set. Tooltips are hints, not dialogs: they have no backdrop,
no focus trap, and no scroll container. Use Popover for multi-line interactive
panels.

# Scrollbar

## When to use

Use `Scrollbar` when content needs Element Plus styled scrollbar chrome.
GPUI's native scroll containers do not draw scrollbars themselves, so this
component wraps content in an overflow viewport and draws the Theme Chalk thumb
bars: 6 px wide, inset 2 px, with a 4 px radius.

## Minimal example

```rust
use gpui::{div, prelude::*, px};
use gpui_el::{ScrollbarEvent, el_scrollbar};

el_scrollbar()
    .height(240.)
    .onscroll(|event: &ScrollbarEvent, _window, _cx| {
        let _ = (event.scroll_left, event.scroll_top);
    })
    .child(div().h(px(800.)).child("Scrollable content"));
```

## API

`el_scrollbar() -> Scrollbar` assigns a call-site `ElementId`. Use
`Scrollbar::new(id)` or `.id(id)` when several scrollbars are created at the
same call site so each keeps its own scroll state.

Sizing:

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `height` | `f32` | fill parent | Fixes viewport height; non-finite is ignored. |
| `max_height` | `f32` | none | Scrolls only after content exceeds this height. |
| `native` | `bool` | `false` | Skips custom thumbs and leaves the plain overflow viewport. |
| `keyboard` | `bool` | `true` | Lets the viewport own scroll keys and focus. Set `false` for visual chrome inside another keyboard target, such as a select popup. |

With neither `height` nor `max_height`, the component uses `height: 100%` of
its parent. With only `max_height`, the root stays content-sized so the clamp
applies to the viewport rather than stretching the root.

Thumb appearance:

| Builder | Type | Default |
| --- | --- | --- |
| `always` | `bool` | `false`; the thumb appears during scrolling, edge hover, or drag, then hides when idle |
| `follow_system_visibility` | `bool` | `false`; when true, follows the platform auto-hide preference |
| `inactive_color` | `impl Into<Hsla>` | secondary text at 30% opacity |
| `active_color` | `impl Into<Hsla>` | secondary text at 50% opacity |
| `min_size` | `f32` | 20 logical px; values `<= 0` use 20 |

Calling `always(...)` leaves system-follow mode and restores an explicit
visibility setting. `follow_system_visibility` does not replace custom thumbs
with operating-system-drawn scrollbars. A thumb is never shown on an axis
where the content fits, even with `always(true)`.

Components with an internal `el_scrollbar`, such as `AutoComplete`,
`ColorPicker`, `Select`, and `Table`, use the same auto-hide behavior by
default. Use `.scrollbar_always(true)` on an individual component to keep its
thumbs visible where content overflows, or `.scrollbar_always(false)` to
restore auto-hide. This setting does not change viewport size or how content
scrolls.

Behavior:

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `handle` | `ScrollHandle` | internal handle | Read offset/max or set the offset imperatively. |
| `onscroll` | `Fn(&ScrollbarEvent, &mut Window, &mut App)` | none | Reports native wheel/drag and keyboard scrolling, in logical pixels. |
| `onreached` | `distance: f32, Fn(&ScrollbarDirection, &mut Window, &mut App)` | none / `0` | Reports a newly reached edge. |

## Events and state

`ScrollbarEvent` has public `scroll_left` and `scroll_top` fields. They are
positive, DOM-like positions: content scrolled down/right produces positive
values. `onreached` receives `ScrollbarDirection::Top`, `Bottom`, `Left`, or
`Right` only when a scroll crosses into an edge region that it was not in
before; the `distance` argument widens that region.

Scroll state lives in the component, keyed by its element ID. A host can clone a
`ScrollHandle` into its own state and call `set_offset(...)` / read `offset()`
and `max_offset()`; this is the native replacement for the upstream imperative
scroll exposes. The host owns the content and any "load more" logic driven by
`onreached`.

The viewport is one tab stop with a visible focus ring. Arrow keys scroll
40 px, PageUp/PageDown scroll one viewport, Home/End jump to the start/end, and
handled keys do not bubble to an outer scroller. The wheel is also stopped at
this viewport.

Clicking the track centers the thumb on the pointer and jumps directly to that
scroll position; dragging the thumb continues from there.

## Native differences

- In auto-hide mode, thumbs also appear while scrolling and hide after the
  idle delay once scrolling, edge hover, and dragging have ended.
- The gradient `mask` property, `wrap`/`view` class and style hooks, and the
  `noresize` flag are not reproduced; layout owns geometry here.
- Content wider than the viewport must state a width (for example
  `div().w(px(1200.))`). GPUI has no inline-block wrapper that sizes a block
  child to its contents.
- `native(true)` removes only the custom thumb chrome; the viewport still owns
  wheel/keyboard scrolling.

## Source

- [`src/scrollbar.rs`](../../src/scrollbar.rs)
- Gallery: [`examples/gallery/pages/scrollbar.rs`](../../examples/gallery/pages/scrollbar.rs)

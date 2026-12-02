# Splitter

## When to use

Use `Splitter` to divide an area into two or more resizable panels. Layout can
be horizontal (side by side) or vertical, panels can have size limits, and a
divider can expose collapse/expand arrows.

## Minimal example

```rust
use gpui::prelude::*;
use gpui_el::{
    SplitterCollapseEvent, SplitterResizeEvent, el_splitter, el_splitter_panel,
};

el_splitter()
    .horizontal()
    .panel(
        el_splitter_panel()
            .size(220.)
            .min(120.)
            .collapsible(true)
            .child("Navigation"),
    )
    .panel(el_splitter_panel().min(200.).child("Content"))
    .onresize(|event: &SplitterResizeEvent, _window, _cx| {
        let _ = (event.index, &event.sizes);
    })
    .oncollapse(|event: &SplitterCollapseEvent, _window, _cx| {
        let _ = (event.index, event.side, &event.sizes);
    });
```

The splitter sizes itself with `size_full()`, so place it in a parent with a
bounded main-axis size (typically a filled page region).

## API

`el_splitter() -> Splitter` assigns a call-site ID; use `Splitter::new(id)` or
`.id(id)` for repeated splitters at one call site.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `layout` | `SplitterLayout` | `Horizontal` | `horizontal` places panels side by side; `vertical` stacks them. |
| `vertical` / `horizontal` | — | — | Convenience aliases. |
| `lazy` | `bool` | `false` | During a drag, move only the divider line; apply sizes on release. |
| `panel` | `SplitterPanel` | none | Add one panel. |
| `panels` | `IntoIterator<Item = SplitterPanel>` | none | Add several panels. |
| `line_color` | `impl Into<Hsla>` | theme border | 1 px divider line. |
| `active_color` | `impl Into<Hsla>` | theme brand | Divider line while hovered. |
| `arrow_color` | `impl Into<Hsla>` | secondary text | Collapse-arrow color. |

`SplitterPanel`:

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `size` | `f32` | fill leftover | Initial size in logical pixels. |
| `min` | `f32` | 0 | Dragging stops here. |
| `max` | `f32` | unbounded | Dragging stops here. |
| `resizable` | `bool` | `true` | A divider is draggable only when both adjacent panels are resizable. |
| `collapsible` | `bool` | `false` | Shows collapse arrows on this panel's divider; collapse ignores `min`. |

`el_splitter_panel()` creates a resizable, non-collapsible panel that fills
leftover space. Panels without explicit sizes share the remaining space
equally; explicit sizes are honored first and clamped to each panel's
`min`/`max`, then all sizes are scaled down proportionally if they overflow the
container.

## Events and state

All callbacks receive `&mut Window` and `&mut App`:

- `onresize_start(Fn(&SplitterResizeEvent, ...))` when a divider drag starts.
- `onresize(Fn(&SplitterResizeEvent, ...))` while dragging, and for keyboard
  resizing. `onresize_start`/`onresize_end` are pointer-only.
- `onresize_end(Fn(&SplitterResizeEvent, ...))` when the drag ends.
- `oncollapse(Fn(&SplitterCollapseEvent, ...))` when an arrow collapses or
  restores a side.

`SplitterResizeEvent { index, sizes }` reports the divider index (between panel
`index` and `index + 1`) and every panel size. `SplitterCollapseEvent { index,
side, sizes }` adds `SplitterSide::Start` or `End`. `sizes` is a shared
`SplitterSizes` (`Rc<[f32]>`) of logical pixels.

Panel sizes are component state, not controlled builder values: the parent can
re-render without resetting a drag, and callbacks are notifications rather than
an API for setting sizes. There is no `.sizes(...)` method. Sizes are measured
from the container at paint time; the first frame falls back to flex panels and
then the component initializes/clamps its internal sizes. Resizable dividers
are keyboard-focusable: arrow keys move 10 px (40 px with Shift) and fire
`onresize`.

## Native differences

- Sizes are logical pixels only; there is no upstream mix of pixels and
  percentages.
- `lazy(true)` moves only the line during the drag and applies the new sizes at
  release, using component state for the offset. `onresize` still fires during
  a lazy drag with the prospective sizes; only the painted panels are deferred.
- Collapse arrows are always rendered at low opacity rather than only on hover,
  and resizable dividers are keyboard-focusable, unlike the upstream `div`.
- The 16 px divider hit area contains a 1 px visible line; use
  `line_color`/`active_color` rather than styling the hit area.

## Source

- [`src/splitter.rs`](../../src/splitter.rs)
- Gallery: [`examples/gallery/pages/splitter.rs`](../../examples/gallery/pages/splitter.rs)

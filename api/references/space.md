# Space

## When to use

Use `Space` for consistent gaps between a small set of inline elements. It is a
spacing container, not a control-size preset: its presets map to the active
theme's 4/8/12/16 px `tiny / small / default / large` spacing tokens (including
host `SpacingOverrides`) and can be overridden independently on each axis.

## Minimal example

```rust
use gpui::prelude::*;
use gpui_el::{SpaceSize, SpaceAlignment, el_button, el_space};

el_space()
    .size(SpaceSize::Default) // 12 px
    .alignment(SpaceAlignment::Center)
    .child(el_button().label("Cancel"))
    .child(el_button().primary().label("Save"));

// Vertical stack with a custom gap.
el_space()
    .vertical()
    .gap(12., 8.)
    .children([el_button().label("One"), el_button().label("Two")]);
```

## API

`el_space() -> Space` defaults to horizontal, `SpaceSize::Small` (8 px), and
center alignment.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `size` | `SpaceSize` | `Small` | `Tiny` 4 px, `Small` 8 px, `Default` 12 px, `Large` 16 px (resolved from the active theme spacing tokens). |
| `tiny` / `small` / `large` | — | — | Convenience aliases for the presets. |
| `gap` | `f32, f32` | preset | `gap(horizontal, vertical)` in logical pixels; invalid values fall back per axis. |
| `direction` | `Direction` | `Horizontal` | `Vertical` sets a column. |
| `vertical` | — | horizontal | Convenience for a column. |
| `wrap` | `bool` | `false` | Enables flex wrapping; a horizontal wrap also uses equal x/y preset gaps. |
| `alignment` | `SpaceAlignment` | `Center` | `Start`, `Center`, `End`, `Stretch`, `Baseline`. |
| `fill` | `bool` | `false` | Items grow to fill and wrap. |
| `fill_ratio` | `f32` | 100 | Minimum percentage width per item when filling; valid range 0–100. |
| `spacer` | `Fn() -> impl IntoElement` | none | Draws a separator between adjacent items. |
| `child` / `children` | `IntoElement` | none | Contents. |

Without an explicit `gap`, a horizontal non-wrapping space uses
`(preset, 0)`, a vertical space uses `(0, preset)`, and a horizontal `wrap` or
`fill` space uses `(preset, preset)`. A vertical `wrap` or `fill` space still
uses `(0, preset)`. `fill_ratio` is ignored unless `fill` is enabled. The
spacer factory is called once for every gap and is inserted between children,
not before or after them.

## Events and state

None. `Space` owns no state and exposes no callbacks. The host owns child
visibility and content; the component only arranges the children it receives.
There is no `Space` ID.

## Native differences

- `SpaceSize` is the spacing scale, not the control-size scale; `Small` is 8 px
  even though a small button is 24 px tall. Use `Tiny` (4 px) between a control
  and its inline label.
- Spacing is implemented with flex gaps. There is no margin-collapsing model and
  no per-child margin API.
- A custom spacer is an element factory, not a CSS pseudo-element; use it for a
  divider or dot between items.

## Source

- [`src/layout.rs`](../../src/layout.rs)
- Gallery: [`examples/gallery/pages/space.rs`](../../examples/gallery/pages/space.rs)

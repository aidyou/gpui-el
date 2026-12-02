# Container, Header, Footer, Aside, Main

## When to use

Use these page-shell regions to build an Element Plus `el-container` layout:
a flexible container with fixed-height bars, a fixed-width side region, and a
flexible scrolling main region.

## Minimal example

```rust
use gpui::prelude::*;
use gpui_el::{el_aside, el_container, el_footer, el_header, el_main};

el_container()
    .child(el_header().child("Header"))
    .child(
        el_container()
            .child(el_aside().width(200.).child("Aside"))
            .child(el_main().child("Main content")),
    )
    .child(el_footer().child("Footer"));
```

## API

### Container

`el_container()`, `Container::new()`, `.direction(Direction)`, `.vertical()`,
and `.child`/`.children`. The default direction is automatic: the container is
vertical when it has a direct `Header` or `Footer` child, otherwise horizontal.
Only direct children participate in this detection; wrap regions in a nested
container to get the usual header/content/footer shell. Set `direction` or call
`.vertical()` to override detection.

The container is `flex_auto` with zero minimum width and height, so it fills its
parent flex slot and can shrink.

### Header and Footer

`el_header()` and `el_footer()` create fixed-height regions, 60 logical pixels
by default, with 20 px horizontal padding. They do not scroll and are
`flex_shrink_0`.

| Builder | Type | Default |
| --- | --- | --- |
| `height` | `f32` | 60; invalid values reset to 60 |
| `background` | `impl Into<Hsla>` | none; fills the whole region |
| `child` / `children` | `IntoElement` | none |

Use `Header::new()` / `Footer::new()` if you construct them directly. They have
no ID and own no interactive state.

### Aside

`el_aside()` assigns a call-site ID. `Aside::new(id)` names one explicitly;
`Aside::default()` uses `"el-aside"`. Use `.id(...)` for repeated side regions
created in a loop.

| Builder | Type | Default |
| --- | --- | --- |
| `width` | `f32` | 300; invalid values reset to 300 |
| `background` | `impl Into<Hsla>` | none |
| `end_border` | `impl Into<Hsla>` | none; adds a full-height right divider |
| `child` / `children` | `IntoElement` | none |

An `Aside` is a fixed-width region that scrolls its overflowing content. Its
wheel events stop propagation at the region boundary.

### Main

`el_main()` assigns a call-site ID. `Main::new(id)` names one explicitly;
`Main::default()` uses `"el-main"`.

| Builder | Type | Default |
| --- | --- | --- |
| `padding` | `f32` | 20; invalid values reset to 20 |
| `child` / `children` | `IntoElement` | none |

`Main` takes the remaining flex space and scrolls its overflowing content. Its
wheel events also stop propagation.

## Events and state

These regions expose no callbacks and own no application state. The host owns
which region is visible, responsive widths, titles, and all content. Scroll
offsets are owned by the native GPUI scroll containers; `Container` itself does
not scroll. Use a separate `Scrollbar` when custom scrollbar chrome is needed
inside a region.

## Native differences

- There is no responsive breakpoint API or collapse behavior for side regions;
  choose widths in host state.
- `Header`, `Footer`, `Aside`, and `Main` are ordinary flex regions, not nested
  route outlets; the host composes them.
- There is no `el-container` gap/margin API. Put spacing inside a region or use
  `Space`.
- `Aside`/`Main` scroll themselves and stop wheel propagation rather than
  delegating to an outer scroller.

## Source

- [`src/layout.rs`](../../src/layout.rs)
- Gallery: [`examples/gallery/pages/container.rs`](../../examples/gallery/pages/container.rs)

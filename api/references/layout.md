# Layout: Row and Col

## When to use

Use `Row` and `Col` for the Element Plus 24-column flex grid. A row owns the
gutter, justification, and cross-axis alignment; columns declare spans, offsets,
and responsive breakpoint overrides.

## Minimal example

```rust
use gpui::prelude::*;
use gpui_el::{ColSpec, RowAlign, RowJustify, el_col, el_row};

el_row()
    .gutter(20.)
    .justify(RowJustify::SpaceBetween)
    .align(RowAlign::Middle)
    .col(el_col().span(8).child("Left"))
    .col(el_col().span(8).offset(8).child("Right"));

// Responsive: 24 units below 768 px, 12 units from 768 px, 6 from 1920 px.
el_row().container_query("responsive-row").col(
    el_col()
        .span(24)
        .sm(12)
        .xl(ColSpec { span: Some(6), ..Default::default() })
        .child("Responsive"),
);
```

## Row API

`el_row() -> Row` resolves its gutters from the active theme's spacing tokens
(`12 px` horizontal and `12 px` vertical by default), with start justification
and stretch alignment.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `gutter` | `f32` | theme `row_gutter_x` / `row_gutter_y` | Logical pixels; sets both horizontal and vertical gutters. Negative/non-finite values clamp to 0. |
| `gutter_xy` | `f32, f32` | theme | Sets horizontal and vertical gutters independently. |
| `vertical_gutter` | `f32` | same as horizontal | Sets only the vertical gap between wrapped lines; negative/non-finite values clamp to 0. |
| `justify` | `RowJustify` | `Start` | `Start`, `End`, `Center`, `SpaceBetween`, `SpaceAround`, `SpaceEvenly`. |
| `align` | `RowAlign` | `Stretch` | `Stretch`, `Top`, `Middle`, `Bottom`. |
| `col` | `Col` | none | Append one typed column. |
| `cols` | `IntoIterator<Item = Col>` | none | Append several columns. |
| `container_query` | `impl Into<ElementId>` | viewport | Resolve breakpoints against the row's laid-out width instead of the window. |

The horizontal gutter is split in half at each column edge, and the row applies
a negative half-gutter horizontal margin so the outer edges stay aligned.
Columns receive half-gutter horizontal padding. The vertical gutter becomes the
row's wrapped-line gap; an explicit `gutter(0)` or `vertical_gutter(0)` disables
it. Host themes can change defaults through `SpacingOverrides::row_gutter_x` and
`row_gutter_y`.

## Col API

`el_col() -> Col` spans all 24 units by default. Span and placement values are
`u8` and are clamped to the 24-unit grid when resolved.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `span` | `u8` | 24 | Width in grid units; `0` hides the column. |
| `offset` | `u8` | 0 | Blank space before the column. |
| `push` | `u8` | 0 | Visually shift right. |
| `pull` | `u8` | 0 | Visually shift left. |
| `xs` | `impl Into<ColSpec>` | none | Below 768 px. |
| `sm` | `impl Into<ColSpec>` | none | 768 px and above. |
| `md` | `impl Into<ColSpec>` | none | 992 px and above. |
| `lg` | `impl Into<ColSpec>` | none | 1200 px and above. |
| `xl` | `impl Into<ColSpec>` | none | 1920 px and above. |

`ColSpec` has optional `span`, `offset`, `push`, and `pull` fields. A bare
`u8` converts to a span-only spec: `.sm(12)`. From `sm` upward, unspecified
properties inherit from the lower active breakpoints, so a column can change
only `offset` at one breakpoint while keeping its span. `xs` is mobile-only and
does not carry into `sm`; use the unprefixed setters (`span`, `offset`, `push`,
`pull`), `sm`, or a later breakpoint for values that should persist on wider
windows.

## Events and state

Rows and columns have no events and own no application state. Host state owns
the content and any dynamic span decisions. When `container_query` is used, the
row measures itself at paint time and re-renders only when the active
breakpoint count changes; keep the ID stable and unique among sibling container
queries.

## Native differences

- Breakpoints resolve against the window viewport by default, even if the row
  sits inside a narrower parent. Use `container_query` for container-relative
  breakpoints.
- `push`/`pull` are visual relative shifts, not reordering; they do not move
  the column in the accessibility or flex order.
- There is no CSS `display: none` wrapper for a zero span; a zero-span column is
  omitted entirely and occupies no space.
- The row applies a negative half-gutter margin and each column applies
  half-gutter horizontal padding; with a horizontal gutter active, every column
  also gets a 1 px minimum height. Wrapping adds the vertical gutter as a flex
  row gap.

## Source

- [`src/grid.rs`](../../src/grid.rs)
- Gallery: [`examples/gallery/pages/layout.rs`](../../examples/gallery/pages/layout.rs)

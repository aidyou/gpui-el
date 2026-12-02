# Icon

## When to use

Use `Icon` for an inline glyph that inherits the current text style, or
`el_icon(name)` for one of the bundled Element Plus / Tabler SVGs. Icons are
decorative by default; give the surrounding control an accessible label.

## Minimal example

```rust
use gpui::prelude::*;
use gpui_el::{Icon, IconPack, el_icon};

el_icon("plus");                  // Element Plus name
el_icon("arrow-down");            // kebab-case is accepted
Icon::from_pack(IconPack::Tabler, "heart").size(20.);
```

## API

`el_icon(name) -> Icon` is shorthand for `Icon::named(name)`. Names accept
Element Plus component names (`ArrowDown`) or kebab-case (`arrow-down`).

Sources:

| Constructor | Use |
| --- | --- |
| `Icon::named(name)` | Resolve through the app-wide `IconPack`, then fall back to Element Plus. |
| `Icon::from_pack(pack, name)` | Force one pack with the exact normalized name; no fallback and no alias mapping (`close` is not rewritten to `x`). |
| `Icon::from_svg(&'static [u8])` | Embed SVG bytes without an application asset source. |
| `Icon::new(char)` | Use a glyph from the inherited font and its fallbacks. |
| `Icon::from_font(family, char)` | Use a glyph from an installed or registered icon font. |

`el_icon` and `Icon::named` apply a small Element Plus to Tabler alias map when
the application pack is Tabler (for example `close` to `x`); `Icon::from_pack`
does not.

Styling:

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `size` | `f32` | inherited font size | Non-positive/non-finite restores inheritance. |
| `color` | `impl Into<Hsla>` | inherited text color | Foreground only. |
| `rotate` | `f32` radians | `0` | Clockwise rotation; non-finite becomes `0`. |
| `spin` | `LoadingMotion` | none | Continuous rotation. |
| `spin_speed` | `MotionSpeed` | theme speed | Only affects `spin`. |

`Icon` is `Clone` and needs no ID. An unknown named icon renders an empty box
of the requested size, reserving layout instead of panicking.

`IconPack` is an application global and defaults to `IconPack::ElementPlus`.
`IconPack::set(cx)` changes the preference and refreshes windows;
`pack.names()` lists names and `pack.category(name)` returns Tabler categories.
Call `register_icon_font(cx, bytes)` once at startup before using
`Icon::from_font`; its `Result` reports a rejected font.

## Events and state

Icons are passive and have no events or slots, and own no state. The application
owns the selected pack, registered font bytes, and any animation timing. `spin`
honors reduced-motion settings; `rotate` is static and must be re-rendered by
the caller to animate.

## Native differences

- An icon-only button, link, or tag should carry `accessibility_label`; the icon
  itself has no accessible name.
- Font glyphs are rasterized through a generated SVG when spun or rotated,
  because GPUI transforms SVG output rather than text runs.
- There is no CSS font-codepoint API; bundled packs are SVGs and require no font
  registration.

## Source

- [`src/icon.rs`](../../src/icon.rs)
- Gallery: [`examples/gallery/pages/icon.rs`](../../examples/gallery/pages/icon.rs)

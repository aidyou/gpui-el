# Icon

## When to use

Use `Icon` for an inline glyph that inherits the current text style, or
`el_icon(name)` for a named SVG or registered icon-font glyph. Icons are
decorative by default; give the surrounding control an accessible label.

## Minimal example

```rust
use gpui::prelude::*;
use gpui_el::{
    Icon, IconPack, el_icon, register_icon_font, register_icon_font_pack, register_icon_pack,
};

// Element Plus names require the `icons-element-plus` feature.
el_icon("plus");
el_icon("ArrowDown"); // kebab-case is accepted
Icon::from_pack(IconPack::ElementPlus, "plus").size(20.);

// A generated SVG bundle can be registered once and used through el_icon.
register_icon_pack(APP_ICONS)?;
IconPack::Custom.set(cx);
el_icon("app-icon");

// A named icon font: register the bytes, then the name -> glyph map.
register_icon_font(cx, APP_FONT)?;
register_icon_font_pack("App Icons", APP_GLYPHS)?;
IconPack::CustomFont.set(cx);
el_icon("app-chat");
```

## API

`el_icon(name) -> Icon` is shorthand for `Icon::named(name)`. Names accept
Element Plus component names (`ArrowDown`) or kebab-case (`arrow-down`).

Sources:

| Constructor | Use |
| --- | --- |
| `Icon::named(name)` | Resolve through the app-wide `IconPack`, then fall back to Element Plus. |
| `Icon::from_pack(pack, name)` | Force one pack with the exact normalized name; no fallback. |
| `Icon::from_svg(&'static [u8])` | Embed SVG bytes without an application asset source. |
| `Icon::new(char)` | Use a glyph from the inherited font and its fallbacks. |
| `Icon::from_font(family, char)` | Use a glyph from an installed or registered icon font. |

`IconPack::ElementPlus` is bundled only when the `icons-element-plus` feature is
enabled. `IconPack::Custom` resolves names registered with
`register_icon_pack(&'static [(name, svg)])`; the generated bundle from the icon
packager uses this path. `IconPack::CustomFont` resolves names registered with
`register_icon_font_pack(family, &'static [(name, char)])` and renders each
glyph with that font; register the font bytes with `register_icon_font` or the
`fonts` argument of `el_init!` first.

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
`pack.names()` lists names and `pack.category(name)` returns embedded category
metadata (the bundled packs currently return `None`). Call
`register_icon_font(cx, bytes)` once at startup before using `Icon::from_font`;
its `Result` reports a rejected font. Call `register_icon_pack(icons)` once
before selecting `IconPack::Custom`, or `register_icon_font_pack(family, icons)`
once before selecting `IconPack::CustomFont`; invalid or duplicate names return
`Error::IconPack`. `el_init!`'s `fonts` list is remembered for transformed
glyphs as well as normal text rendering.

## Events and state

Icons are passive and have no events or slots, and own no state. The application
owns the selected pack, registered font bytes, and any animation timing. `spin`
honors reduced-motion settings; `rotate` is static and must be re-rendered by
the caller to animate.

## Native differences

- An icon-only button, link, or tag should carry `accessibility_label`; the icon
  itself has no accessible name.
- Font glyphs are rasterized through a generated SVG when spun or rotated,
  because GPUI transforms SVG output rather than text runs. Fonts registered
  with `register_icon_font` or `el_init!` use their real outlines; other
  installed fonts fall back to a text SVG.

## Source

- [`src/icon.rs`](../../src/icon.rs)
- Gallery: [`examples/gallery/pages/icon.rs`](../../examples/gallery/pages/icon.rs)
- Packager: [el-icon-packager](https://aidyou.github.io/el-icon-packager/) ([source](https://github.com/aidyou/el-icon-packager)) (Phosphor Regular v2.1.1, Lucide, Iconoir; favorites and bundle export)
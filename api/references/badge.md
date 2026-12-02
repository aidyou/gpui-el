# Badge

## When to use

Use `Badge` for a small numeric, textual, or dot marker attached to arbitrary
content. With a child it positions itself over the child's top-right corner;
without a child it renders inline as its own marker.

## Minimal example

```rust
use gpui::{div, prelude::*, px, rgb};
use gpui_el::{el_badge, el_button};

el_badge().value(5).child(el_button().label("Inbox"));
el_badge().value(120).max(99.).child(el_button().label("Messages"));
el_badge().value("New").child(el_button().label("Updates"));
el_badge().dot(true).child(div().size(px(40.)).bg(rgb(0xf0f2f5)));
```

## API

`el_badge()` and `Badge::new()` assign a call-site ID; use `.id(id)` for badges
created at one call site. Defaults are danger color, `max = 99`, `show_zero =
true`, no value, not a dot, not hidden, no offset, and no inset.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `child` | `impl IntoElement` | none | Anchor content. Without it the badge is inline. |
| `value` | `impl Into<BadgeValue>` | none | `usize`, `u32`, `i32`, `f64`, `&str`, `String`, or `SharedString`. |
| `content` | `impl IntoElement` | none | Custom marker content; takes precedence over `value`. |
| `max` | `f64` | 99 | Values greater than `max` display as `"{max}+"`. |
| `dot` | `bool` | `false` | Draws an 8 px dot and suppresses numeric/text values; custom content still renders inside the dot. |
| `hidden` | `bool` | `false` | Hides the marker while keeping the wrapped child. |
| `kind` / `primary` / `success` / `info` / `warning` / `danger` | `BadgeType` (`TagType`) | `Danger` | Shared semantic color roles. |
| `show_zero` | `bool` | `true` | With `false`, a numeric zero is not visible. |
| `color` | `impl Into<Hsla>` | semantic color | Background override only. |
| `ring_color` | `impl Into<Hsla>` | theme background | Separating 1 px ring. |
| `offset` | `f32, f32` | `(0, 0)` | `offset(x, y)`; positive x moves right, positive y moves down. |
| `inset` | `bool` | `false` | Clamps the top/right edges inside the anchor. |

A badge is visible when it is not hidden and has a dot, custom content, or a
non-empty display value. Numeric zero follows `show_zero`; empty text is
invisible. Numeric values use GPUI's `f64` display, so fractional values are
preserved. `max` also accepts fractional values, and the comparison is
strictly greater than `max`.

`color` changes the fill but keeps the semantic `on_brand` text color and ring.
The default ring is the theme background color, not the fill, so the marker
stays outlined over avatars and images. `inset` clamps only the top and right
coordinates to the anchor bounds; without it the marker may overlap the anchor
edge.

## Events and state

Badges are passive: no callbacks and no internal application state. The host
owns the value, max, visibility, and any attached control's behavior. The badge
does not add an `onclick`; put interaction on the child or on a surrounding
button. Its accessible label is a localized template around the formatted value
(for example `Badge: 12`), falling back to the localized badge label when no
value is displayed.

## Native differences

- `BadgeType` is an alias of `TagType`; there is no separate badge palette.
- The badge is a native element wrapper, not a CSS pseudo-element or absolutely
  positioned portal; without a child it participates in normal layout.
- `max` and numeric values are `f64`, not integer-only; `max=99` with value
  `99` shows `99`, while `100` shows `99+`.
- `offset` follows the upstream tuple direction but is applied to GPUI's
  top/right insets: x moves right, y moves down.

## Source

- [`src/badge.rs`](../../src/badge.rs)
- Gallery: [`examples/gallery/pages/badge.rs`](../../examples/gallery/pages/badge.rs)

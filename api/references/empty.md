# Empty

## When to use

Use `Empty` for a page, panel, or table's empty state: an illustration or
custom image slot, a description, and an optional action row.

## Minimal example

```rust
use gpui::prelude::*;
use gpui_el::{el_button, el_empty, el_icon};

el_empty()
    .description("No projects yet")
    .image(el_icon("folder").size(48.))
    .action(el_button().primary().label("Create project"));

// Default locale description and illustration.
el_empty();
```

## API

`el_empty() -> Empty` and `Empty::new()` assign a call-site ID. Use `.id(id)` if
multiple empty states are created at the same call site. `Empty` is a plain
group with `w_full()`, 40 px vertical padding, centered contents, and an 8 px
gap between image, description, and action.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `description` | `impl Into<SharedString>` | locale empty description | Replaces the text below the image. |
| `image` | `impl IntoElement` | built-in illustration | Replaces the 64 px default drawing. |
| `image_size` | `f32` | 64 | Square slot size; negative values clamp to 0. |
| `action` | `impl IntoElement` | none | A row below the description, typically a button. |

The default illustration is drawn with GPUI canvas primitives and follows the
theme's fills and tinted brand color. Supplying `image` replaces it entirely;
the image slot is centered and uses the theme's secondary text color as its
foreground.

## Events and state

None. `Empty` has no callbacks and owns no state. The host owns the message
(localized or otherwise), conditional visibility, and any action handler.
Compose the action with `el_button`, `el_link`, or custom content.

## Native differences

- The upstream `image` URL string is not mapped; `image` is an element slot.
  Pass `el_icon(...)`, a custom drawing, or an image element.
- The default desktop illustration is 64 px rather than a web image asset.
- There is no separate action component; `action` is simply a content slot.
- The description uses the current `Locale` unless overridden.

## Source

- [`src/empty.rs`](../../src/empty.rs)
- Gallery: [`examples/gallery/pages/empty.rs`](../../examples/gallery/pages/empty.rs)

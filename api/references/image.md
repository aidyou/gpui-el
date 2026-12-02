# Image

## When to use

Use `Image` for an inline image with object fit, loading and error slots,
optional one-frame deferred loading, and an optional fullscreen preview viewer.

## Minimal example

```rust
use gpui::ImageSource;
use gpui_el::{ImageFit, el_image};

el_image("cover.png")
    .alt("Team photo")
    .width(240.)
    .height(160.)
    .fit(ImageFit::Cover);

el_image(ImageSource::from("cover.png")).preview_sources([
    ImageSource::from("cover.png"),
    ImageSource::from("detail.png"),
]);
```

## API

`el_image(source)` and `Image::new(source)` assign a call-site ID. Use `.id(id)`
for repeated images created at one call site.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `alt` | `impl Into<SharedString>` | none | Accessible-name fallback. |
| `accessibility_label` | `impl Into<SharedString>` | none | Overrides `alt`, then the localized image label. |
| `fit` | `ImageFit` (alias of `AvatarFit`) | `Fill` | `Fill`, `Contain`, `Cover`, `None`, `ScaleDown`; inline image only. |
| `width` / `height` | `f32` | none | Logical pixels; negative values clamp to 0. |
| `lazy` | `bool` | `false` | One-frame deferral, not viewport intersection. |
| `placeholder` | `impl IntoElement` | none | Shown while loading or deferred. |
| `error` | `impl IntoElement` | localized error | Shown after failure in a 160×120 px minimum slot. |
| `preview` | `bool` | `false` | Makes the trigger focusable and opens the viewer. |
| `preview_sources` | `IntoIterator<Item = ImageSource>` | empty; uses `source` | Also enables preview; a non-empty list replaces the implicit trigger-source entry in the viewer. |
| `initial_index` | `usize` | 0 | Applied when the element state is first created, not on each open; display is clamped. |
| `infinite` | `bool` | `true` | Wraps previous/next; when false, end controls disable. |
| `close_on_press_escape` | `bool` | `true` | Escape closes the viewer. |
| `hide_on_click_modal` | `bool` | `false` | Allows a backdrop click to close the viewer. |
| `zoom_rate` | `f32` | 1.2 | Clamped to at least 1.01. |
| `scale` | `f32` | 1 | Initial zoom on the first render, clamped to the min/max range. |
| `min_scale` / `max_scale` | `f32` | 0.2 / 7 | Each clamps to at least 0.01; inverted values are normalized. |
| `focus_handle` | `FocusHandle` | local | Host-owned trigger focus; preview mode only. |

The viewer always uses `Contain`, ignores `fit`, and has built-in previous,
next, zoom-out, and zoom-in controls. Left/Right navigate, `+`/`=` and `-` zoom,
`0` resets, and dragging pans. There is no wheel zoom, rotation, toolbar slot,
or external open/close state; `preview_sources` is internal to the component, so
changing it does not reset the current index.

## Events and state

`onload` and `onerror` receive `&mut Window, &mut App` and run once each time
the inline source status transitions to loaded or error, not on every render;
changing the source resets that state. Pre-decoded `ImageSource::Render` values
always report loaded, while resource, custom, and clipboard sources can fail. `onshow` runs when the trigger
opens the viewer and `onclose` when it closes. `onswitch(index, ...)` receives
the new zero-based preview index before the window and app, and runs for
keyboard and button navigation. Preview-image load failures use the built-in
fallback and are not reported through these callbacks. Exercise the preview
focus and close path in a host window; headless tests do not prove platform
focus behavior.

## Native differences

- `srcset` is not mapped; an image has one `ImageSource`.
- Loading and asset resolution come from the host's GPUI image source.
- `lazy` is a one-frame deferral, not Web intersection-observer loading.
- The viewer is a fullscreen `Dialog`, not an in-flow overlay; it does not expose
  its toolbar or image slot for customization.
- Preview visibility is internal. The host cannot programmatically open or close
  the viewer; use the trigger and documented close paths.
- There is no progress, retry, or load-cancellation API; replace the
  `placeholder`/`error` slots or swap the source in host state.

[Source](../../src/image.rs) · [Gallery](../../examples/gallery/pages/image.rs)


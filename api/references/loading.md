# Loading

## When to use

Use `Loading` as a scoped loading mask over content, or as a fullscreen overlay
at the window root. The mask blocks pointer input and, when active with a stable
ID, moves focus to itself and traps Tab until it closes.

## Minimal example

```rust
use gpui::{div, prelude::*, px};
use gpui_el::{LoadingMotion, LoadingSpinner, el_loading};

el_loading()
    .active(self.loading)
    .v_text("Loading data")
    .spinner(LoadingSpinner::Spokes)
    .motion(LoadingMotion::EaseInOut)
    .child(div().h(px(120.)).child("Content stays visible under the mask"));
```

Fullscreen usage: mount `el_loading().fullscreen(true).active(true)` at the
window root so its mask covers the whole window.

## API

`el_loading() -> Loading` creates an inactive scoped mask with a call-site ID.
Use `Loading::new(id)` or `.id(id)` when repeated at one call site. The ID is
needed for focus capture/restore and the busy accessibility state.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `active` | `bool` | `false` | Shows the mask and engages the focus trap. |
| `fullscreen` | `bool` | `false` | Uses a 50 px indicator and `size_full()`; mount at the window root. |
| `v_text` | `impl Into<SharedString>` | none | Text below the spinner. |
| `h_text` | `impl Into<SharedString>` | none | Text to the right of the spinner. |
| `text` | `impl Into<SharedString>` | none | Sets text without changing the current orientation. |
| `spinner` | `LoadingSpinner` | `Circle` | `Circle`, `Spokes`, or `Dots`. |
| `motion` | `LoadingMotion` | `EaseInOut` | `Uniform`, `LinearAcceleration`, `EaseIn`, `EaseInOut`. |
| `speed` / `fast` / `slow` / `normal` | `MotionSpeed` / — | theme speed unless set | `normal()` forces 1.0×; it does not re-read a non-Normal theme speed. |
| `mask_opacity` | `f32` | theme mask alpha | Finite values clamp to 0–1; `0` still blocks pointer input, and non-finite values keep the theme alpha. |
| `color` | `impl Into<Hsla>` | theme brand | Spinner and text color. |
| `background` | `impl Into<Hsla>` | theme mask | Explicit mask background; takes precedence over opacity. |
| `indicator` | `impl IntoElement` | built-in spinner | Replaces the spinner; its own animation is its own responsibility. |
| `loading_icon` | `Icon` | none | Icon replacement that rotates with the selected motion. |
| `child` / `children` | `IntoElement` | none | Content under the mask. |

The default scoped indicator is 42 px; fullscreen is 50 px. `v_text` is the
Element Plus default orientation. `indicator` takes precedence over `spinner`;
`loading_icon` is an icon-specific alternative that applies `spin` and the
chosen speed.

## Events and state

`Loading` has no event callbacks. The `active` flag is host-controlled: keep it
in view state and re-render when an async operation starts or finishes. While
active, the mask occludes pointer input inside the component's area and marks
the parent accessibility node busy. With a stable ID, it also captures focus,
traps Tab, and restores the previously focused element when deactivated.

The root is a relative container sized by its children, unless `fullscreen` is
set. A scoped loading with no children can therefore have no visible area; put
the mask around the content it should cover.

## Native differences

- This is an in-tree overlay, not a portal or dialog window. For a fullscreen
  mask, mount it at the window root yourself.
- `mask_opacity(0)` still blocks pointer input; use `active(false)` to remove
  the mask entirely.
- The built-in spinner is drawn with GPUI canvas/SVG and honors reduced motion;
  custom indicators control their own animation.
- The mask is not a separate accessibility window; it exposes a busy state and
  keeps focus inside the active overlay.

## Source

- [`src/loading.rs`](../../src/loading.rs)
- Gallery: [`examples/gallery/pages/loading.rs`](../../examples/gallery/pages/loading.rs)

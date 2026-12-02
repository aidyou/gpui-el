# Tour

Use `el_tour()` for a sequence of guided tips in a window. Mount it where overlays have room to render, usually near the window root.

```rust
use gpui::{div, prelude::*};
use gpui_el::{el_tour, el_tour_step};

let tour = el_tour()
    .id("first-run")
    .default_open(true)
    .step(el_tour_step("Welcome").description("Start by opening a project."))
    .step(el_tour_step("Settings").description("Change keyboard options here."));

// Mount at the window root so the absolute overlay covers the client area.
div().size_full().child(tour)
```

- `step` / `steps` append `TourStep`s. `el_tour_step(title)` takes optional `description`, custom `content` and `target(|window| Option<Bounds<Pixels>>)`. Target bounds are in the same GPUI window; return `None` for an unavailable target. Step placement, mask, arrow, close button and kind can override tour defaults.
- `open(bool)` and `current(usize)` are controlled (current is zero-based). `default_open` and `default_current` are initial values. Use `placement(PopupPlacement)`, `gap`, `mask`, `show_arrow`, `show_close`, `close_on_press_escape`, `target_area_clickable`, and `kind(TourType)` for presentation and input policy.
- `onchange` reports the new step and `onclose` reports the step being closed, each with `(usize, &mut Window, &mut App)`. `onchange` fires for user Previous/Next. Finishing calls `onfinish` with `(&mut Window, &mut App)` and does not call `onclose`. Update controlled values in the host; do not assume changing a step performs its business action.

## Defaults and controlled state

By default a tour is closed at step 0, with `mask`, `show_arrow`, `show_close`, `close_on_press_escape`, and `target_area_clickable` enabled; placement is `Bottom`, gap 6, and kind `Default`. `default_open` and `default_current` only initialize the keyed state.

`open` and `current`, when set, are authoritative on every render. After a close or finish, set `open(false)` in the host or the tour reopens. `target_area_clickable(false)` only blocks the highlighted target while `mask` is enabled, and the arrow is drawn only for steps that return a target.

[Source](../../src/tour.rs) · [Gallery](../../examples/gallery/pages/tour.rs)

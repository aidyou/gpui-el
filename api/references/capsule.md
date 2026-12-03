# CapsuleSegments

## When to use

Use `el_capsule_segments` for a compact single-selection control that wraps
edge-to-edge segments inside a capsule track. It is useful in dense forms and
popovers where a Select would be too heavy.

The application owns the selected value; `onselect` reports a `SharedString`.
This example stores it in a `String` field (`self.frequency`).

```rust
use gpui_el::{CapsuleOption, el_capsule_segments};

let frequency = el_capsule_segments()
    .id("frequency")
    .selected(self.frequency.clone())
    .accessibility_label("Execution frequency")
    .options([
        CapsuleOption::new("daily", "Daily"),
        CapsuleOption::new("interval", "Interval"),
        CapsuleOption::new("once", "Once"),
    ])
    .onselect({
        let view = cx.entity();
        move |value, _, cx| {
            view.update(cx, |this, cx| {
                this.frequency = value.to_string();
                cx.notify();
            });
        }
    });
```

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_capsule_segments()`, `CapsuleSegments::new()` | — | Empty capsule. Assign an explicit, stable `id` to each instance. |
| `id` | `ElementId` | Stable key for per-option focus state. |
| `options` | `IntoIterator<CapsuleOption>` | Value/label pairs. Values should be unique because they key the rendered options. |
| `selected` | `Into<SharedString>` | Controlled selection. Unknown values select nothing. |
| `clear_selection()` | — | Clears the controlled selection. |
| `height` | `f32` · `30` | Shared segment/track height; non-finite or non-positive values restore 30. |
| `font_size` | `f32` | Label size; otherwise derived as `(height * 0.44).clamp(10, 13)`. |
| `disabled` | `bool` · `false` | Blocks pointer/keyboard activation and removes options from Tab order. |
| `active_color` | `Hsla` · theme brand | Selected segment color. |
| `track_color` | `Hsla` · theme fill | Capsule well fill. |
| `border_color` | `Hsla` · theme border | Track hairline. |
| `text_color` | `Hsla` · theme text | Unselected label color. |
| `accessibility_label` | `SharedString` | Names the group; each option uses its label as its accessible name. |

`CapsuleOption::new(value, label)` is the only option constructor; there is no
per-option disabled flag.

## Events

| Event | Payload | When |
| --- | --- | --- |
| `onselect` | `SharedString, &mut Window, &mut App` | Click or Enter/Space reports the activated option, even if it is already selected. Arrow and Home/End navigation reports only a different value. |

## State and native behavior

- Feed the selected value back through `.selected()`; omit it or call
  `.clear_selection()` to show no selection.
- The control is single-selection only and wraps its options when the host is
  narrower than the row.
- Tab enters at the selected segment (or the first one if no value matches).
  Left/Up and Right/Down move through options and wrap; Home/End move to the
  first/last option. A disabled group has no Tab stop.

[Source: src/capsule.rs](../../src/capsule.rs) · [Gallery page](../../examples/gallery/pages/capsule.rs)

# Slider

## When to use

Use `el_slider` for a single value or a two-handle range. Build one mode with
`.value()` or `.range()`; the reported `SliderValue` matches that mode.

```rust
use gpui_el::{SliderValue, el_slider};

let volume = el_slider()
    .id("volume")
    .value(self.volume)
    .min(0.0)
    .max(100.0)
    .step(1.0)
    .oninput({
        let view = cx.entity();
        move |value, _, cx| {
            let SliderValue::Single(value) = value else {
                return;
            };
            view.update(cx, |this, cx| {
                this.volume = value;
                cx.notify();
            });
        }
    });
```

Range mode:

```rust
use gpui_el::{SliderValue, el_slider};

let view = cx.entity();
el_slider()
    .id("price-range")
    .range(self.low, self.high)
    .oninput(move |value, _, cx| {
        if let SliderValue::Range(low, high) = value {
            view.update(cx, |this, cx| {
                this.low = low;
                this.high = high;
                cx.notify();
            });
        }
    });
```

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_slider()`, `Slider::new()` | — | Single slider at 0. Set an ID (or attach a handler) before rendering. |
| `id` | `ElementId` | Keys drag, focus, and measured runway state. Required unless a handler assigns a call-site ID; a slider with neither renders nothing. |
| `value` | `f32` | Selects single mode and sets the controlled value. |
| `range(low, high)` | `(f32, f32)` | Selects range mode. Handles may cross; reports are ordered low to high. |
| `min`, `max` | `f32` · `0` / `100` | Value bounds; keep `min <= max`, because arrow/Page stepping calls `f32::clamp` and panics on an inverted range. |
| `step` | `f32` · `1` | Snap size; values round to the nearest step, including across the gap to `max`. A non-positive or larger-than-range step disables snapping. |
| `step_at_marks` | `bool` · `false` | Restrict values to configured marks. |
| `size`, `large`, `small` | `SliderSize::Default` | 40/32/24 px rows; 6 px runway and 20 px handle. |
| `disabled` | `bool` · `false` | Read-only and out of the Tab order; uses neutral disabled colors. |
| `vertical`, `height` | `false` / `f32` · 200 | Vertical control and its overall height. Horizontal sliders fill their container. Both orientations reserve half of the handle hit area at each end so endpoint handles fit inside clipped parents. |
| `show_stops` | `bool` · `false` | Draw a stop at every step boundary. |
| `show_tooltip`, `format_tooltip` | on / `Fn(f32) -> SharedString` | Handle tooltip and its text formatter. |
| `show_input`, `show_input_controls`, `input_size` | `false` / `true` / slider size | InputNumber beside a single horizontal slider; ignored when range, vertical, or `step_at_marks` is active. |
| `active_color`, `inactive_color`, `handle_color`, `focus_color` | `Hsla` | Filled bar, empty runway, handle outline, and focus ring. |
| `marks` | `IntoIterator<SliderMark>` | Labeled breakpoints; points outside `[min, max]` are dropped and the rest sorted. |
| `accessibility_label` | `SharedString` | Names the control; each handle also exposes value, min, max, and orientation. |

`SliderMark { point: f32, label: SharedString }` are public fields.

## Events

| Event | Payload | When |
| --- | --- | --- |
| `oninput` | `SliderValue, &mut Window, &mut App` | During a drag, runway click, or keyboard step, like the web `input` event. |
| `onchange` | `SliderValue, &mut Window, &mut App` | Committed value after a drag, runway click, or keyboard step. |

Keyboard: arrows step by `step`, Page Up/Down by four steps, Home/End jump to
the ends. With `step_at_marks`, arrows and Page Up/Down walk to the adjacent
mark instead. Keyboard reports `onchange` before `oninput`; drags and runway
clicks report `oninput` first, then `onchange` on release.

## State and native behavior

- Always set `.id(...)` unless a handler is attached; an ID-less slider with
  no handlers draws nothing.
- Store `f32` for single mode and `(f32, f32)` for range mode, then feed the
  values back through `.value()` or `.range()`.
- `.value()` and `.range()` each clear the other mode.
- The handle keeps the pointer's offset while dragging, and a drag continues
  after the pointer leaves the slider through a window-level listener.
- A runway click reports `oninput` on press and `onchange` when the pointer is
  released, even if it never moved.
- There is no DOM, so tooltip placement/classes and persistent tooltip
  lifetime are not configurable. Hover enlargement is implemented as a
  20 → 24 px size change because GPUI cannot scale elements.

[Source: src/slider.rs](../../src/slider.rs) · [Gallery page](../../examples/gallery/pages/slider.rs)

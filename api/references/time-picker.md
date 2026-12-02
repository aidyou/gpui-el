# TimePicker

## When to use

Use `el_time_picker` for an hour/minute or hour/minute/second field with
scrolling columns, keyboard stepping, and a confirm/cancel panel. Values are
formatted strings.

```rust
use gpui_el::{TimeFormat, el_time_picker};

let start = el_time_picker()
    .id("start-time")
    .value(self.start.clone())
    .format(TimeFormat::HourMinute)
    .clearable(true)
    .onchange({
        let view = cx.entity();
        move |value, _, cx| {
            view.update(cx, |this, cx| {
                this.start = value;
                cx.notify();
            });
        }
    });
```

Range mode shows two side-by-side fields joined by a `-` label, backed by two
linked spinner groups:

```rust
use gpui_el::el_time_picker;

let view = cx.entity();
el_time_picker()
    .id("business-hours")
    .value_range(self.open.clone(), self.close.clone())
    .onrangechange(move |start, end, _, cx| {
        view.update(cx, |this, cx| {
            this.open = start;
            this.close = end;
            cx.notify();
        });
    });
```

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_time_picker()`, `TimePicker::new()` | — | Empty picker. Both generate the same fixed element ID; set `.id()` when more than one renders in a view. |
| `id` | `ElementId` | Keys panel, drafts, and focus state. |
| `value` | `Option<SharedString>` · `None` | Controlled single time. Strings that do not parse are displayed and committed verbatim. |
| `range(bool)` | `bool` · `false` | Enable start/end range mode. |
| `value_range(start, end)` | `Option<SharedString>` pair | Controlled range; also enables range mode. |
| `format` | `TimeFormat::HourMinute` | `HourMinute` (`HH:mm`) or `HourMinuteSecond` (`HH:mm:ss`) for input, display, and output. |
| `stepper` | `bool` · `false` | Replace scrolling columns with increment/decrement buttons per segment. |
| `size`, `large`, `small` | `InputSize::Default` | 40/32/24 px field heights. |
| `disabled`, `readonly`, `editable` | `false` / `false` / `true` | `disabled` blocks everything; `readonly` blocks edits and the panel but keeps the value selectable/copyable; `editable(false)` blocks text edits while keeping the panel. |
| `disabled_hours`, `disabled_minutes`, `disabled_seconds` | `Fn(u32) -> bool` | Disable individual cells; keyboard stepping skips disabled values. |
| `clearable` | `bool` · `true` | Show the clear control. |
| `placeholder` | `SharedString` | Empty hint. |
| `accessibility_label` | `SharedString` | Accessible field name. |
| `prefix_icon` | `Icon` · Clock | Replace the leading icon. |
| `active_color` | `Hsla` · theme brand | Selected hour/minute/second color. |

## Events

| Event | Payload | When |
| --- | --- | --- |
| `onchange` | `Option<SharedString>, &mut Window, &mut App` | A single-mode column pick or keyboard step (reported immediately while the panel stays open), every blur even when unchanged, clear, or confirm. |
| `onrangechange` | `Option<SharedString>, Option<SharedString>, &mut Window, &mut App` | A side's typed commit on blur, a confirmed range, or a clear changes the pair. |
| `onvisiblechange` | `bool, &mut Window, &mut App` | Time panel opened or closed. |
| `onclear` | `&mut Window, &mut App` | Clear control; the cleared value also arrives through `onchange`/`onrangechange`. |
| `onfocus`, `onblur` | `&mut Window, &mut App` | Inner field focus changes. |

## State and native behavior

- Store `Option<SharedString>` for single mode and a pair for range mode, then
  feed the strings back through `.value()` or `.value_range()`.
- In single mode every column pick or arrow step emits `onchange` immediately;
  Cancel only closes the panel and discards the draft, so values already
  reported remain in application state.
- Range mode uses two side-by-side fields joined by `-`; picks update the draft
  silently, so only a side's typed commit on blur, confirm, or clear reports
  `onrangechange`. Confirming an inverted range is ignored and the panel stays
  open.
- `format` controls the stored/display string precision; changing it means
  existing strings must use the same shape.
- Per-segment disable predicates are supported, but upstream's arbitrary
  disabled-time callback, custom popper configuration, and imperative exposes
  are not mapped.

[Source: src/time_picker.rs](../../src/time_picker.rs) · [Gallery page](../../examples/gallery/pages/time_picker.rs)

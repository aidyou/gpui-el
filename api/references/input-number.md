# InputNumber

## When to use

Use `el_input_number` for numeric text with range clamping, stepping, precision,
and optional form binding. The controlled value is `Option<f64>`; the
application stores both reports: while typing, `oninput` carries the parsed
draft (possibly out of range); `onchange` carries the normalized value.

```rust
use gpui_el::el_input_number;

let quantity = el_input_number()
    .id("quantity")
    .value(self.quantity)
    .min(1.0)
    .max(99.0)
    .precision(0)
    // Typing reports the parsed draft, so the field can display it.
    .oninput({
        let view = cx.entity();
        move |draft, _, cx| {
            view.update(cx, |this, cx| {
                this.quantity = draft;
                cx.notify();
            });
        }
    })
    // Blur and stepping report the clamped/rounded value.
    .onchange({
        let view = cx.entity();
        move |value, _previous, _, cx| {
            view.update(cx, |this, cx| {
                this.quantity = value;
                cx.notify();
            });
        }
    });
```

Typing `120` with `max(99)` reports `Some(120.0)` from `oninput`; blur reports
`onchange(Some(99.0), Some(120.0))`. Storing only `oninput` leaves `120` in
application state, so overwrite the value in `onchange`.

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_input_number()`, `InputNumber::new()` | — | Empty numeric field. Both generate the same fixed element ID; set `.id()` when more than one renders in a view. |
| `id` | `ElementId` | Keys draft text, caret, and focus state. |
| `value` | `Option<f64>` · `None` | Controlled value; non-finite values become `None`. Display is not clamped until a commit. |
| `min`, `max` | `f64` · ±9,007,199,254,740,991 | Clamp on commit/step within the safe-integer range by default; an inverted range collapses to `min`. |
| `step` | `f64` · `1.0` | Increment. Non-finite or non-positive values restore `1.0`. |
| `step_strictly` | `bool` · `false` | Round typed values to a step multiple. |
| `precision` | `u32` · unset | Fixed decimal precision, capped at 15 digits. |
| `value_on_clear` | `InputNumberValueOnClear` · unset | `Min`, `Max`, or `Value(f64)` when the committed text is empty; unset commits a null value. A non-finite `Value` is ignored. |
| `size`, `large`, `small` | `InputSize::Default` | 40/32/24 px heights; widths 180/150/120 px. |
| `align` | `InputNumberAlign::Center` | `Left`, `Center`, or `Right` text alignment. |
| `controls` | `bool` · `true` | Show the increase/decrease controls. |
| `controls_right` | `bool` · `false` | Stack the controls at the right edge instead of the sides. |
| `disabled`, `readonly` | `bool` · `false` | Disable everything, or keep caret/selection/copy without edits. |
| `disabled_scientific` | `bool` · `false` | Strip `e`/`E` so scientific notation cannot be typed. |
| `placeholder`, `accessibility_label` | `SharedString` | Empty hint and accessible name. |
| `prefix`, `suffix` | `IntoElement` | Content inside the field. |
| `decrease_icon`, `increase_icon` | `Icon` | Replace control glyphs. |
| `formatter` | `Fn(f64) -> String` | Formats the displayed/committed value; draft text stays raw. Its text wins over `precision` for display, though precision still rounds the value. |
| `parser` | `Fn(&str) -> String` | Extracts numeric text from an edit that is already character-filtered; the result must still start with a number. |
| `form_field` | `FormHandle`, prop, `FormValidateTrigger` | Binds input/change/blur to a form field and composes existing handlers. |

## Events

| Event | Payload | When |
| --- | --- | --- |
| `oninput` | `Option<f64>, &mut Window, &mut App` | Every parsed edit, control press, or keyboard step. A typed draft is reported as typed (not clamped or step-rounded; precision only truncates decimals), while controls and keys report the verified value. Invalid or empty text reports `None`. |
| `onchange` | `Option<f64>, Option<f64>, &mut Window, &mut App` | Blur or stepping, with the verified value and the last reported value (usually the `oninput` draft, not the previous committed value). Emitted only when the verified value differs from that report. |
| `onfocus`, `onblur` | `&mut Window, &mut App` | Inner text field focus changes. |

## State and native behavior

- Store `Option<f64>` and write it from both events: `oninput` keeps the typed
  draft on screen, `onchange` replaces it with the normalized value.
- The second `onchange` argument is the last report from `oninput`/stepping, so
  `onchange` is skipped when normalization produces no change (typing `007`
  then blurring reports `7` from `oninput` only). Display is not clamped
  either: an out-of-range controlled value renders as given until a commit.
- Arrow keys step once and PageUp/PageDown step ten increments; holding a
  control repeats at 400 ms then every 60 ms. Controls disable at the bounds.
- Clearing reports `None` from `oninput`; blur emits `onchange` only when
  `value_on_clear` resolves to a different value.
- `form_field` updates the form model with canonical text (`number_text`) and
  applies the selected validation trigger; blur validates the last stored value
  (the input draft) and then `onchange` writes the verified value.
- Formatting is display-only. Empty text commits `None` unless
  `value_on_clear` chooses another value.
- Controls, prefix/suffix, and icons are native elements, not DOM slots.

[Source: src/input_number.rs](../../src/input_number.rs) · [Gallery page](../../examples/gallery/pages/input_number.rs)

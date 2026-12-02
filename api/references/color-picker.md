# ColorPicker

## When to use

Use `el_color_picker` for a square color swatch that opens a saturation/value
panel, hue/alpha sliders, presets, and clear/confirm actions. The application
owns the committed color string.

```rust
use gpui_el::{ColorFormat, el_color_picker};

let accent = el_color_picker()
    .id("accent")
    .value(self.accent.clone())
    .format(ColorFormat::Hex)
    .show_alpha(true)
    .clearable(true)
    .predefine(vec!["#409eff".into(), "#67c23a".into(), "#e6a23c".into(), "#f56c6c".into()])
    .onchange({
        let view = cx.entity();
        move |value, _, cx| {
            view.update(cx, |this, cx| {
                this.accent = value;
                cx.notify();
            });
        }
    });
```

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_color_picker()`, `ColorPicker::new()` | — | Empty swatch. Both generate the same fixed element ID; set `.id()` when more than one renders in a view. |
| `id` | `ElementId` | Keys panel, draft, focus, and recent colors. |
| `value` | `Option<SharedString>` · `None` | Controlled committed color. Invalid strings fall back to the primary color for display. |
| `format` | `ColorFormat::Hex` | Output `#rrggbb` / `#rrggbbaa`, `rgb(r, g, b)`, or `rgba(r, g, b, a)`. |
| `show_alpha` | `bool` · `false` | Show the alpha slider, checkerboard, and alpha in Hex output. |
| `size`, `large`, `small` | `InputSize::Default` | 40/32/24 px square swatch. |
| `disabled` | `bool` · `false` | Block interaction and remove the swatch from the Tab order. |
| `clearable` | `bool` · `true` | Show the panel's clear action. |
| `predefine` | `IntoIterator<Item = SharedString>` | Preset swatches; invalid entries are skipped. Use distinct hue families so panels differ visibly. |
| `recent_colors` | `bool` · `false` | Keep up to eight recently confirmed colors, keyed by the picker's ID. |
| `color_source` | `ColorPickerSource`, async provider | Opt-in host service: `SystemPanel` or `Eyedropper`. The provider gets the current sRGB draft and returns `Option<Rgba>`. |
| `accessibility_label` | `SharedString` | Name the trigger. |

## Events

| Event | Payload | When |
| --- | --- | --- |
| `onchange` | `Option<SharedString>, &mut Window, &mut App` | Confirm commits the draft; clear commits `None`. |
| `onactivechange` | `Option<SharedString>, &mut Window, &mut App` | A panel drag, text edit, or preset changes the draft color. |
| `onclear` | `&mut Window, &mut App` | The panel's clear action. The `None` value arrives through `onchange`. |
| `onfocus`, `onblur` | `&mut Window, &mut App` | Trigger focus changes. |

## State and native behavior

- Store `Option<SharedString>` in the format configured by `.format()`.
- `onactivechange` is a preview stream; commit only `onchange` if you need to
  persist a final color. An unparsable text draft marks the panel input invalid
  and blocks confirm until it parses again.
- `color_source` is opt-in. A `SystemPanel` acceptance reports
  `onactivechange`, then `onchange`, and closes; an `Eyedropper` sample only
  updates the draft. The host owns native panel lifetime, cleanup, and focus
  restoration.
- Dragging is tracked while the pointer remains over the control.
- Custom popper configuration and imperative exposes are not mapped.

[Source: src/color_picker.rs](../../src/color_picker.rs) · [Gallery page](../../examples/gallery/pages/color_picker.rs)

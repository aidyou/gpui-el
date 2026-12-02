# Rate

## When to use

Use `el_rate` for a star rating. The application owns the `f32` value and feeds
it back through `.value()`; activation reports the picked score.

```rust
use gpui_el::el_rate;

let rating = el_rate()
    .id("rating")
    .value(self.rating)
    .allow_half(true)
    .show_score(true)
    .score_template("{value} / 5")
    .onchange({
        let view = cx.entity();
        move |value, _, cx| {
            view.update(cx, |this, cx| {
                this.rating = value;
                cx.notify();
            });
        }
    });
```

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_rate()`, `Rate::new(id)` | — | Zero-valued rate. `Rate::new(id)` uses the ID you pass; `el_rate()` generates a fixed element ID, so set `.id()` when rendering several (the hover preview is keyed by it). |
| `id` | `ElementId` | Keys hover preview and keyboard activation. |
| `value` | `f32` · `0` | Controlled rating; clamped to `0..=max`. |
| `max` | `u32` · `5` | Highest score; values below 1 are raised to 1. |
| `size`, `large`, `small` | `RateSize::Default` | 40/32/24 px rows; icons 18/18/14 px. |
| `allow_half` | `bool` · `false` | Enables half-star picking with pointer and arrow keys. |
| `clearable` | `bool` · `false` | Clicking the current value again resets it to zero. |
| `disabled` | `bool` · `false` | Read-only and out of the Tab order; fractional values still display clipped. |
| `show_text` | `bool` · `false` | Shows the matching entry from `texts`. |
| `show_score` | `bool` · `false` | Shows the score via `score_template`; wins over `show_text`. |
| `texts` | `IntoIterator<Item = impl Into<SharedString>>` | One text per whole star; empty uses upstream's English defaults. |
| `score_template` | `SharedString` · `"{value}"` | `{value}` is replaced with the `f32` display. |
| `low_threshold`, `high_threshold` | `f32` · `2` / `4` | Score levels for colors and icons. A value equal to a threshold belongs to that level. |
| `colors` | `[Hsla; 3]` | Active colors low, medium, high; default `$rate-fill-color` at all levels. |
| `icon`, `icons` | `Icon` or `[Icon; 3]` | Active icon(s), low to high; default `StarFilled`. |
| `void_color`, `void_icon` | `Hsla` / `Icon` | Unselected star appearance; defaults `$rate-void-color` and `Star`. |
| `disabled_void_color`, `disabled_void_icon` | `Hsla` / `Icon` | Unselected star appearance in read-only mode. |
| `text_color` | `Hsla` | Score text color. |
| `accessibility_label` | `SharedString` | Defaults to the localized "Rating". |

## Events

| Event | Payload | When |
| --- | --- | --- |
| `onchange` | `f32, &mut Window, &mut App` | Pointer or keyboard selection; not emitted while disabled. Arrow keys step by 1, or 0.5 with `allow_half`. |

## State and native behavior

- Store `f32`; half values require `allow_half` when feeding them back.
- Zero hides `show_text`; `show_score` still prints `0`. `show_score` wins when
  both flags are set.
- Arrow keys only act while an `onchange` handler is attached; the rate is
  focusable whenever it is not disabled.
- The score template substitutes Rust's `f32` display, so `3.0` prints as `3`.
- Icons are typed `Icon` values, not arbitrary elements. GPUI has no transform
  animation, so stars do not scale on hover; the fill still previews the score.

[Source: src/rate.rs](../../src/rate.rs) · [Gallery page](../../examples/gallery/pages/rate.rs)

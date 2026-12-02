# Progress

Use `el_progress(percentage: f32)` for task completion on a 0–100 scale. Set percentage from the host; no completion event is emitted by the visual control.

```rust
use gpui_el::{ProgressStatus, el_progress};

let progress = el_progress(66.).status(ProgressStatus::Success).show_text(true);
```

## API

`el_progress(percentage)` and `Progress::new(percentage)` assign a call-site ID
and clamp finite percentages to 0–100.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `percentage` | `f32` | constructor value | Finite values clamp to 0–100; `NaN` is not normalized. |
| `progress_type` | `ProgressType` | `Line` | `Line` or `Circle`. |
| `circle` | `f32` | — | Switches to `Circle`; clamps diameter to at least 16 px (`progress_type(Circle)` uses 100). |
| `stroke_width` | `f32` | 6 | At least 1 px; a circle caps it at half the diameter. |
| `show_text` | `bool` | `true` | Shows the label. |
| `text_inside` | `bool` | `false` | Line only; places a white label inside the fill. |
| `text` | `impl Into<SharedString>` | none | Replaces the percentage text. |
| `format` | `Fn(f32) -> SharedString` | none | Wins over `text`; default rounds to `N%`. |
| `status` | `ProgressStatus` | `Default` | `Success`, `Warning`, and `Exception` map to colors and icons. |
| `show_status_icon` | `bool` | `true` | For a non-default status, replaces the label with the icon. |
| `color` | `impl Into<Hsla>` | status or brand color | Overrides the fill and status icon color even when a status color is set. |
| `indeterminate` | `bool` | `false` | Unknown fraction; animates the active segment. |
| `striped` | `bool` | `false` | Static stripes on line progress. |
| `striped_flow` | `bool` | `false` | Line progress only; implies `striped` and animates the stripes. |
| `duration` | `f32` | 3 | Cycle period in seconds for indeterminate or flowing-stripe animation; invalid values reset to 3. |

A circle always centers its label, so `text_inside` only affects line progress.
With a non-default status and `show_status_icon(true)`, the numeric/text label
is hidden (except inside a line fill). `indeterminate` displays the localized
indeterminate label and omits the accessibility numeric value.

Animation runs only for indeterminate or flowing stripes, and only while the
window is active with reduced motion off; otherwise the control stays static.
`striped(true)` alone is static. No completion event is emitted. Give the bar a
nearby label, and do not convey completion or errors by color alone.

[Source](../../src/progress.rs) · [Gallery](../../examples/gallery/pages/progress.rs)

# Statistic

Use `el_statistic(f64)` for a read-only numeric highlight; use [Progress](progress.md) when the value measures completion.

```rust
use gpui_el::el_statistic;

let total = el_statistic(1274.5).title("Storage used").precision(1).suffix(" GiB");
```

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `value` | `f64` | constructor value | Rendered number. |
| `precision` | `usize` | 0 | Decimal places, clamped to 15. |
| `decimal_separator` | `impl Into<SharedString>` | `"."` | Used when precision is greater than 0. |
| `group_separator` | `impl Into<SharedString>` | `","` | Empty string disables grouping. |
| `formatter` | `Fn(f64) -> SharedString` | none | Wins over all built-in formatting. |
| `title` / `prefix` / `suffix` | `impl Into<SharedString>` | none | Text slots. |
| `title_content` / `prefix_content` / `suffix_content` | `impl IntoElement` | none | Replace the matching text slot. |
| `value_color` | `impl Into<Hsla>` | primary text | Numeric foreground only. |
| `accessibility_label` | `impl Into<SharedString>` | `title` or locale | Custom `title_content` is not used as the name. |

Built-in formatting pads or truncates fractional digits rather than rounding:
`1.239` with `precision(2)` renders `1.23`, and `1.2` with `precision(4)`
renders `1.2000`. Precision does not add a fractional part to an integer-valued
`f64` (`2.0` still renders `2`). Non-finite values render `NaN`, `Infinity`, or
`-Infinity`. Each text setter clears its `*_content` counterpart and vice versa.

No intrinsic events. For a live number, update the host model and render the new
value.

[Source](../../src/statistic.rs) · [Gallery](../../examples/gallery/pages/statistic.rs)

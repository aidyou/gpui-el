# Charts

Element Plus has no chart component. These native GPUI extensions use the active `gpui-el` theme and draw without a WebView or charting dependency. Use a line for a trend, grouped or stacked bars for comparison, and a pie or donut for parts of a whole.

```rust
use gpui_el::{BarLayout, ChartSeries, el_bar_chart};

let requests = el_bar_chart()
    .id("requests")
    .accessibility_label("Daily requests and error rate")
    .labels(["Mon", "Tue", "Wed"])
    .bar_layout(BarLayout::Stacked)
    .series(ChartSeries::new("Successful", [87., 92., 108.]))
    .series(ChartSeries::new("Failed", [3., 1., 2.]))
    .secondary_line(ChartSeries::new("Error rate", [3.3, 1.1, 1.8]), |v| format!("{v:.1}%"));
```

## Builders

| Builder | Behavior |
| --- | --- |
| `el_line_chart`, `el_bar_chart`, `el_pie_chart` | Creates a categorical line, bar, or pie chart. |
| `id` | Set a unique, stable ID when several charts render together. |
| `labels`, `series` | Category labels and series in matching order. Unlabelled extra samples are ignored. `ChartSeries::with_gaps` accepts `None`; non-finite values are also gaps. |
| `ChartSeries::color` | Overrides the series color, subject to the theme's contrast fallback. |
| `height`, `legend` | Plot height (default 220 logical px, excluding the legend) and legend visibility (on by default). |
| `empty_text`, `accessibility_label` | Override the empty placeholder (`—`) and name the chart. |
| `format_value` | Function for primary tick labels and tooltip values. |
| `smooth` | Line only: enables monotone interpolation without overshoot. |
| `horizontal`, `bar_layout` | Bars only: choose horizontal orientation or `BarLayout::Stacked`. Defaults are vertical and grouped. Positive and negative stacks start at zero independently. |
| `secondary_line` | Vertical bars only: adds a line with an independent right-hand scale, formatter and shared category tooltip. |
| `inner_radius` | Pie only: `0` (default) draws a pie, positive values up to `0.9` draw a donut. Only the first series contributes slices; missing and non-positive samples are ignored. |

Hover shows exact values. The charts do not expose selection events or keyboard data exploration; provide an adjacent summary or table when value-by-value access is required. Geometry, hit testing, and contrast have automated coverage; target-desktop visual and screen-reader checks are separate.

[Source](../../src/chart.rs) · [Gallery](../../examples/gallery/pages/chart.rs)

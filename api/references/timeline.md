# Timeline

Use `el_timeline()` for a set of dated events; use [Steps](steps.md) for ordered stages and their current status.

```rust
use gpui_el::{el_text, el_timeline, el_timeline_item};

let events = el_timeline().item(
    el_timeline_item().timestamp("09:12").success().content(el_text().label("Build passed")),
);
```

- `Timeline`: `item` / `items` append events in display order. `.reverse(true)` reverses that order; `.mode(TimelineMode)` chooses `Start` (default), `End`, `Alternate`, or `AlternateReverse`. The alternate modes start on opposite sides of the track in the resulting display order. Use `.accessibility_label(...)` to name the list.
- `TimelineItem`: `timestamp`, `hide_timestamp`, `timestamp_placement(TimelineTimestampPlacement::Top)` (default `Bottom`), `center`, `node_type(TimelineNodeType)` or semantic shortcuts, `node_size(TimelineNodeSize)`, `color`, `hollow`, `icon(Icon)`, `dot(element)` and `content(element)`.
- No intrinsic events. Put interactive controls inside `content` and wire their callbacks there. Format timestamps in the host; the widget receives display text.

[Source](../../src/timeline.rs) · [Gallery](../../examples/gallery/pages/timeline.rs)

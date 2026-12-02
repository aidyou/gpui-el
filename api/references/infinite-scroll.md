# InfiniteScroll

Use `el_infinite_scroll()` around a finite-height vertical viewport to request more records near its end. It does not fetch, paginate or virtualize the supplied content for you.

```rust
use gpui_el::{el_infinite_scroll, el_text};

let feed = el_infinite_scroll()
    .id("activity-feed")
    .height(280.)
    .content(el_text().label("Most recent event"))
    .onload(|_, _| { /* ask the host to fetch another page */ });
```

| Builder | Purpose |
| --- | --- |
| `content(element)`, `height(f32)` | Child element and viewport height in logical pixels (default 320). |
| `distance(f32)`, `delay(Duration)` | Bottom threshold (default 0 LP) and trigger throttle (default 200 ms). |
| `immediate(bool)` | Allow filling a viewport whose content is initially short, enabled by default. |
| `disabled(bool)`, `loading(bool)`, `finished(bool)` | Suppress load requests when disabled, a request is in flight, or no more records remain. |
| `loading_indicator(element)`, `finished_indicator(element)` | Replace status content. |

Keyboard scrolling is built in: Up/Down scroll 40 px, PageUp/PageDown scroll a
viewport, Home/End jump to the edges, and reaching the bottom can trigger the
same load request. `immediate` performs its short-content overflow check once
per component state. When both `loading` and `finished` are true, the loading
indicator wins.

`onload(|window, cx| ...)` requests work but supplies no page number. Guard duplicate requests in the host, append/replace records after loading, then render updated content and flags. Use a stable ID to preserve scroll state. For extremely large lists use bounded data and a virtualized view such as [Table](table.md).

[Source](../../src/infinite_scroll.rs) · [Gallery](../../examples/gallery/pages/infinite_scroll.rs)

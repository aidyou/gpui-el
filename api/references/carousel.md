# Carousel

Use `el_carousel()` for a small collection of slide elements, not a large virtualized feed.

```rust
use gpui_el::{el_carousel, el_carousel_item, el_text};

let slides = el_carousel().id("walkthrough").height(180.).autoplay(false)
    .item(el_carousel_item("intro").label("Introduction").content(el_text().label("Welcome")))
    .item(el_carousel_item("next").label("Next steps").content(el_text().label("Try a demo")));
```

- `item` / `items` supply named `CarouselItem`s. `active(usize)` is a controlled zero-based index; `initial_index(usize)` defaults to 0 and seeds internal state. `onchange(|next: usize, previous: usize, window, cx| ...)` reports slide changes; re-render `active` in controlled mode.
- Defaults: 300 LP high, horizontal, wrapping, autoplay every 3 seconds, pause on hover, arrows on hover/focus, and inside indicators that activate on hover. Set `height`, `direction(CarouselDirection)` / `vertical()`, `loop_(bool)`, `autoplay(bool)`, `interval(Duration)`, or `pause_on_hover(bool)`.
- Autoplay also stops while the window is inactive, when reduced motion is enabled, and while the carousel has keyboard focus.
- `arrow(CarouselArrow)`, `indicator_position(CarouselIndicatorPosition)` and `trigger(CarouselTrigger)` customize navigation. The slide's accessible name is the `el_carousel_item(name)` value; `CarouselItem::label` adds a visible label under that slide's indicator, useful for image-only slides.

[Source](../../src/carousel.rs) · [Gallery](../../examples/gallery/pages/carousel.rs)

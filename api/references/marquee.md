# TextMarquee

Use `el_text_marquee()` for a single-line title that should stay readable when its container is narrower than the text.

```rust
use gpui::{div, prelude::*, px, rgb};
use gpui_el::el_text_marquee;

let title = div()
    .w(px(240.))
    .text_size(px(13.))
    .child(
        el_text_marquee()
            .id("active-tools")
            .label("Reading files, searching the workspace, and running commands x3")
            .sweep(rgb(0x409eff)),
    );
```

- `label` sets the text; line breaks become spaces so it stays a single shaped line. The marquee fills the available width and stays still when the text fits, so constrain it with the parent.
- `speed(f32)` overrides the scroll speed in logical pixels per second. Prefer `fast()` (60 px/s) or `slow()` (22.5 px/s); `normal()` restores the 36 px/s default. `gap(f32)` sets the blank space between copies (default 32); `hold(Duration)` sets the rest before each scroll (default 1.2 s).
- `sweep(Hsla)` moves a highlight across the glyphs, including while a short title rests. It shares the marquee clock.
- `ignore_reduced_motion(bool)` keeps the motion running when the desktop reports reduced motion. Leave it off for decorative text; turn it on for indeterminate progress feedback whose motion carries the state, as a working title does.
- `animate_when_inactive(bool)` keeps the marquee running when the window loses focus. It is off by default, so the title pauses while the window is inactive.
- `accessibility_label` overrides the accessible name; the label is the default.
- The text style, including size, color and line height, is inherited from the parent element.

Native differences: the component paints its own glyphs so the marquee and sweep share one monotonic clock. The next frame is requested from paint, which keeps GPUI Fast's cached scroll tiles redrawing on X11 instead of replaying a frozen title. Plain text pauses for reduced motion and, unless `animate_when_inactive` is set, while the window is inactive. There are no events.

[Source](../../src/marquee.rs) · [Gallery](../../examples/gallery/pages/marquee.rs)
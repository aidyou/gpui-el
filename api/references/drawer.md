# Drawer

Controlled edge-anchored panel with four directions, pixel or ratio sizing,
resize handles, header/body/footer regions, modal dismissal, and an inline
inspector mode. Source: [`src/drawer.rs`](../../src/drawer.rs) · Gallery:
[`examples/gallery/pages/drawer.rs`](../../examples/gallery/pages/drawer.rs)

## When to use

Use Drawer for supplementary content attached to an edge: filters, details,
settings, an activity panel. Use [Dialog](dialog.md) for a centered focused
task. Use `inspector(true)` when the panel should sit in the layout beside
content instead of covering it.

## Basic usage

```rust
use gpui_el::{DrawerDirection, el_drawer};

let view = cx.entity();
el_drawer()
    .id("details-drawer")
    .open(self.details_open)
    .direction(DrawerDirection::Right)
    .size(360.)                       // logical pixels
    .title("Details")
    .child(self.details_body())
    .footer(self.details_actions())
    .onclose(move |_, cx| {
        view.update(cx, |this, cx| {
            this.details_open = false;
            cx.notify();
        });
    });
```

`size` accepts `impl Into<DrawerSize>`: an `f32` becomes `DrawerSize::Px`, or
use `.size_ratio(0.3)` for a share of the viewport width/height.

## Inspector mode

```rust
use gpui::{div, prelude::*};
use gpui_el::el_drawer;

div()
    .flex()
    .child(self.main_content())
    .child(
        el_drawer()
            .id("inspector")
            .inspector(true)
            .open(self.inspector_open)
            .child(self.inspector_body()),
    );
```

An inspector renders in the parent's layout, occupies no space while closed,
and has no backdrop or focus trap. Unlike an overlay drawer, it does not take
focus on open unless `.initial_focus(...)` is set. `direction` still decides
the size axis and resize edge; the parent decides where the panel sits.

## Options

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_drawer()`, `Drawer::new()` | `Drawer` | Create a drawer. The default id is a fixed library code location, shared by every default-id drawer. |
| `.id(impl Into<ElementId>)` | fixed library location | Stable id for the overlay state. |
| `.open(bool)` | `false` | Controlled visibility. |
| `.inspector(bool)` | `false` | Inline layout panel instead of an overlay. |
| `.direction(DrawerDirection)` | `Right` | `Left`, `Right`, `Top`, `Bottom`. |
| `.size(impl Into<DrawerSize>)` | 30% (overlay) / smaller of 280 px and 45% (inspector) | `DrawerSize::Px` or `DrawerSize::Ratio`; clamped to the viewport. |
| `.size_ratio(f32)` | — | Shorthand for `DrawerSize::Ratio`, clamped to `0..=1`. |
| `.min_size(f32)`, `.max_size(f32)` | unset | Pixel bounds applied after the size resolves. |
| `.resizable(bool)` | `false` | Inner-edge drag handle; `Ctrl+Arrow`/`Shift+Ctrl+Arrow` resize, and plain arrows work when the handle itself is focused. |
| `.title(impl Into<SharedString>)` | unset | Header title. |
| `.header(impl IntoElement)` | unset | Custom header. |
| `.child(impl IntoElement)` | empty | Scrollable body. |
| `.footer(impl IntoElement)` | unset | Footer. |
| `.with_header(bool)` | `true` | Show/hide the header row (including close). |
| `.modal(bool)` | `true` | Blocks background input when not an inspector. |
| `.close_on_click_modal(bool)` | `true` | Backdrop press requests close (overlay drawers only). |
| `.close_on_press_escape(bool)` | `true` | Escape requests close. |
| `.show_close(bool)` | `true` | Header close control. |
| `.initial_focus(FocusHandle)` | unset | First focused control; otherwise the panel takes focus (inspectors only when set). |
| `.accessibility_label(impl Into<SharedString>)` | unset | Accessible panel name. |
| `.before_close(impl Fn(&mut Window, &mut App) -> bool)` | unset | Synchronous close guard. |
| `.before_close_async(Fn -> Future<Output = bool>)` | unset | Async guard; replaces the sync guard. While pending, further close requests are ignored; results from an older open cycle are discarded. |

## Events

| Handler | Payload | Notes |
| --- | --- | --- |
| `.onopen`, `.onopened` | `&mut Window, &mut App` | Opening starts / settles. |
| `.onclosing`, `.onclosed` | `&mut Window, &mut App` | Closing starts / settles and focus returns. |
| `.onclose` | `&mut Window, &mut App` | An approved user close request; host sets `open(false)`. |
| `.onresize(impl Fn(f32, &mut Window, &mut App))` | clamped panel size | Fires on resize drag and arrow-key steps. |

## State ownership

The drawer never writes `open`; user closes are requests gated by
`before_close`/`before_close_async` and then reported through `onclose` (without
an `onclose` handler they are ignored). Mount one drawer per overlay at the
window root (or inline for inspectors); it does not create a platform window. An
open overlay drawer registers with the window layer registry even when
`modal(false)`, so `has_active_modal` is not a test of background blocking;
inspectors do not register.

# WindowFrame and Titlebar Integration

`WindowFrame` draws the client-side frame, rounded border, and shadow that
Linux compositors do not add to client-decorated GPUI windows. On macOS and
Windows the system provides the window shadow, so the component passes its
child through unchanged.

On Linux client decorations the frame is a visual wrapper, not a resize
implementation. It reserves a transparent shadow gutter, reports that gutter
through `Window::set_client_inset`, and publishes the rounded corners through
`Window::set_client_corner_radii`.

## Basic usage

Use transparent-titlebar window options, client decorations on platforms that
support them, and a non-opaque background on Linux so the gutter composites
over the desktop:

```rust
use gpui::{
    App, Context, Render, Window, WindowBackgroundAppearance, WindowDecorations,
    div, prelude::*,
};
use gpui_el::{TitleBar, el_titlebar, el_window_frame};

struct Shell;

impl Render for Shell {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        el_window_frame()
            .radius(10)
            .shadow_size(20.0)
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(
                        el_titlebar()
                            .id("app-titlebar")
                            .window_radius(10)
                            .left(div().child("My App")),
                    )
                    .child(div().flex_1().min_h_0().child("Content")),
            )
    }
}

fn open(cx: &mut App) {
    let mut options = TitleBar::window_options();
    options.window_background = if cfg!(target_os = "linux") {
        WindowBackgroundAppearance::Transparent
    } else {
        WindowBackgroundAppearance::Opaque
    };
    options.window_decorations = if cfg!(target_os = "macos") {
        None
    } else {
        Some(WindowDecorations::Client)
    };
    let _ = cx.open_window(options, |_, cx| cx.new(|_| Shell));
}
```

`TitleBar::window_options()` returns transparent titlebar options with
`app_owns_titlebar_drag: true`. The host still chooses the window background,
decorations, bounds, and minimum size. On macOS, setting
`window_decorations = None` keeps the native traffic lights; on Windows and
Linux, `Some(WindowDecorations::Client)` enables the custom titlebar (the
frame itself only draws on Linux).

If the titlebar uses `glass(true)`, pair it with
`WindowBackgroundAppearance::Blurred` and keep the host surface behind the bar
transparent. Otherwise glass is only a translucent tint.

## `WindowFrame` API

| API | Type / default | Behavior |
| --- | --- | --- |
| `el_window_frame()` | `WindowFrame` | Creates a frame with the default radius and shadow gutter. |
| `WindowFrame::new()` | same | Equivalent constructor; `Default` also calls it. |
| `child(content)` | `impl IntoElement` | Sets the single wrapped child. Wrap the whole window root, including the titlebar. |
| `radius(radius)` | `u32` / `tokens::radius::WINDOW` (10) | Visible window corner radius in logical pixels. `0` draws square corners. macOS ignores it. |
| `shadow_size(size)` | `f32` / `WINDOW_SHADOW_SIZE` (20) | Linux shadow gutter in logical pixels. `0` disables the shadow. Finite negative values clamp to `0`; non-finite values restore the default. |
| `WINDOW_SHADOW_SIZE` | `f32` = `20.0` | Exported default gutter. |

Internally the frame:

- Pads the content by the gutter on each non-tiled edge.
- Paints a two-layer shadow whose opacity differs for light and dark themes.
- Draws a 1 px border using the theme's lighter border color.
- Rounds the surface corners, removing only the corners that touch a tiled
  window edge.
- Calls `set_client_inset(gutter)` and `set_client_corner_radii(radii)` on
  Linux client-decorated windows.

## Platform behavior

| Situation | Result |
| --- | --- |
| Linux with `Decorations::Client` | Draws the gutter, rounded surface, border, and shadow; requires a transparent (or otherwise non-opaque) window background for the gutter. |
| Linux with server decorations | The compositor/desktop draws the window decorations; the frame passes the child through without adding a shadow. |
| macOS | Passes the child through; the system owns the window shadow and shape. |
| Windows | Passes the child through; the system owns the window shadow. |
| Fullscreen | Shadow and rounded corners are removed. |
| Tiled on all edges | Shadow and rounded corners are removed. |
| Tiled on some edges | Tiled edges get no shadow and square corners; free edges keep both. |

On non-Linux platforms the frame still wraps the child in a full-size `div`,
but it does not add a border or shadow.

## Combining with `TitleBar`

The usual layout is:

```text
WindowFrame
  TitleBar
  content (flex_1, min_h_0)
```

Key points:

- Put `TitleBar` first and make the content fill the remaining space. Both
  should live inside the frame's single child tree.
- Match `WindowFrame::radius` with `TitleBar::window_radius`. Both default to
  `tokens::radius::WINDOW` (10), which keeps the top corners aligned.
  `TitleBar::window_radius(0)` leaves rounding to the platform; macOS ignores
  the value because the system window shape is authoritative. `DialogWindow`
  squares its titlebar's top corners with `window_radius(0)` while the
  enclosing frame still controls the window surface.
- `TitleBar::left`, `center`, and `right` are all draggable. Interactive
  children must own mouse-down with `Window::prevent_default`; the library
  `Button` does this automatically.
- `TitleBar::draggable(false)` is appropriate for non-movable windows, such as
  native dialog sheets.
- `TitleBar::show_controls(false)` hides the controls the component draws while
  keeping the custom bar. On macOS the native traffic lights remain; only their
  reserved inset disappears.
- `TitleBar::separator` controls the bottom divider; it defaults to off on
  macOS and on elsewhere.
- `TitleBar::onclose` replaces the close action only where the component draws
  its own close button (Linux client decorations). Windows uses the native
  caption control and macOS uses traffic lights.
- Do not wrap `DialogWindow` content in another `WindowFrame`: the native
  dialog already renders its root through `el_window_frame()`.

## Window options and limits

- On Linux, a client-decorated window with an opaque background will show the
  shadow gutter as an opaque rectangle. Use a transparent background, or a
  blurred background when the titlebar also uses glass.
- The frame does not implement resizing. Windows that already have resize
  handles keep them inside the frame.
- `set_client_inset` reserves the shadow gutter in the window's client area;
  host layout code should treat the frame's child area as the content area.
- The custom titlebar measures the macOS traffic lights and adds the slot gap.
  `MACOS_CONTROLS_INSET` (80 px) is the fallback when native geometry is
  unavailable; `macos_controls_inset` explicitly overrides the total left inset.
- Window control behavior, caption hit-testing, and right-click window menus
  remain platform-specific. GPUI exposes window-level blur, not per-view
  backdrop blur.
- Shadow opacity and border color come from `Theme`; switching the theme
  updates the frame on the next render.
- The frame has no animation and emits no events.

## Source files

- [src/window_frame.rs](../../src/window_frame.rs)
- [src/titlebar.rs](../../src/titlebar.rs)
- [src/theme.rs](../../src/theme.rs) (`tokens::radius::WINDOW`, border colors)
- [src/dialog_window.rs](../../src/dialog_window.rs) (built-in frame usage)
- [src/lib.rs](../../src/lib.rs) (reexports)

## See also

- [titlebar.md](titlebar.md) for slots, platform controls, and window options.
- [dialog-window.md](dialog-window.md) for the native dialog window that uses
  this frame internally.
- [dialog.md](dialog.md) and [message-box.md](message-box.md) for in-window
  modal overlays.
- [application.md](application.md) for `Theme` and `tokens`.

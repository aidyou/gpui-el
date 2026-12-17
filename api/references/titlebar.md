# TitleBar

Custom draggable window chrome with left, center, and right slots plus
platform-native window controls. Source:
[`src/titlebar.rs`](../../src/titlebar.rs) · Gallery:
[`examples/gallery/pages/titlebar.rs`](../../examples/gallery/pages/titlebar.rs)

## When to use

Use TitleBar when the host draws its own window chrome: a frameless or
client-decorated window, a document window with a centered title, or a toolbar
row that must move the window on drag. Server-decorated windows already have a
system titlebar and should not add one.

## Basic usage

```rust
use gpui::{div, prelude::*};
use gpui_el::{TitleBar, el_button, el_titlebar};

// Before opening the window:
let options = TitleBar::window_options();

// Inside the root view:
el_titlebar()
    .id("app-titlebar")
    .left(div().child("Notes"))
    .center(div().child(self.document_title.clone()))
    .right(el_button().id("titlebar-settings").label("Settings"));
```

`TitleBar::window_options()` returns transparent-titlebar `WindowOptions` with
`app_owns_titlebar_drag: true`; start from it when creating the window rather
than hand-writing `TitlebarOptions`.

## Options

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_titlebar()`, `TitleBar::new()` | `TitleBar` | Create the bar. The default id is a fixed library code location, shared by every default-id titlebar. |
| `.id(impl Into<ElementId>)` | fixed library location | Stable id for hover/drag state. |
| `.left(impl IntoElement)` | unset | Leading slot. |
| `.center(impl IntoElement)` | unset | Center slot. |
| `.right(impl IntoElement)` | unset | Trailing tool slot; only controls placed on the right take space from this side. |
| `.height(f32)` | 32 Windows / 40 otherwise | Logical height, clamped to at least 24; non-finite values fall back to the platform default. |
| `.macos_controls_inset(f32)` | auto | Overrides the total left inset while reserving space for macOS traffic lights. Finite values clamp to ≥ 0. |
| `.separator(bool)` | on except macOS | Bottom divider. |
| `.show_controls(bool)` | `true` | Draws the controls the component owns. On macOS `false` does not hide the native traffic lights; it only stops reserving their inset. |
| `.draggable(bool)` | `true` | Drag, double-click zoom, and window menu. |
| `.glass(bool)` | `false` | Translucent material; ignored in high-contrast themes and requires a blurred/transparent window background. |
| `.background(Hsla)` | theme background | Overrides the bar surface while keeping theme text colors. |
| `.border_color(Hsla)` | theme border | Overrides the separator color. |
| `.content_inset(f32)` | 16 | Gap in logical pixels from slot content to the window edge or adjacent controls. |
| `.center_flex(bool)` | `false` | Lets the center slot consume the remaining width instead of balancing the side slots. |
| `.native_controls(bool)` | `true` | On Windows, keeps custom buttons instead of the native caption hit-test area when closing must run a host handler. |
| `.window_radius(u32)` | `tokens::radius::WINDOW` | Integer top-corner radius; `0` leaves the platform shape. |
| `.onclose(impl Fn(&ClickEvent, &mut Window, &mut App))` | unset | Replaces the close action where the component draws it. |

## Events

| Handler | Payload | Notes |
| --- | --- | --- |
| `.onclose(...)` | `&ClickEvent` | Only invoked on platforms where the component draws the close button. |
| `.onzoom(zoomed, handler)` | `&mut Window, &mut App` | Replaces maximize/restore and titlebar double-click with a host action. `zoomed` controls the button glyph and label. `show_maximize(false)` hides the button, and `double_click_zoom(false)` disables the gesture independently. On macOS the component draws a separate button; the host still owns the native green button. |

## Platform behavior

- **macOS** keeps the native traffic lights on the left and ignores
  `window_radius`; `separator` defaults off. `show_controls(false)` cannot hide
  the system lights; it only removes the reserved inset.
- **Windows** uses the platform caption hit-test area and native
  `WindowControlArea` buttons on the right by default. `native_controls(false)`
  keeps app-drawn buttons, which is required when the close action hides to the
  tray instead of closing the native window.
- **Linux** draws window controls only for client-decorated windows;
  right-click opens the window menu when the compositor supports it. Under the
  `LinuxKde` preset the controls are 24 px circular gray buttons (4 px apart)
  using `∨` minimize, `∧` maximize, and `×` close glyphs (restore keeps the
  double-square mark); other presets keep the wider Windows-style caption
  buttons. The KDE button color follows the active light/dark theme.
- All three slots are draggable. Interactive children must own their press;
  library `Button`s already call `Window::prevent_default`, so buttons stay
  clickable while the rest of the bar drags the window.
- `glass(true)` is only a real material when the window was created with
  `WindowBackgroundAppearance::Blurred` and the host surface behind the bar is
  transparent; otherwise it is a translucent tint.

For a rounded Linux window root, wrap the view in
[`WindowFrame`](window-frame.md); the titlebar radius only shapes its own top
corners.

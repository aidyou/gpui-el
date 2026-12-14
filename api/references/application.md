# Application Setup and Shared Types

`gpui-el` keeps a small amount of application-wide state: the UI locale, the
default icon pack, and the theme. Configure it once from the GPUI application
callback, before opening windows. Individual components can still override the
icon source, colors, and animation speed.

## Basic usage

```rust
use gpui_el::{IconPack, Locale, Theme, el_init};

fn configure(cx: &mut gpui::App) -> gpui_el::Result<()> {
    el_init!(cx, locale: Locale::English, icons: IconPack::ElementPlus)?;
    Theme::light().set(cx);
    Ok(())
}
```

`el_init!` is a thin wrapper around `init`:

```rust
pub fn init(
    cx: &mut gpui::App,
    locale: Locale,
    icons: IconPack,
    fonts: &[&'static [u8]],
) -> gpui_el::Result<()>
```

Optional embedded font bytes use the `fonts` argument:

```rust
use gpui_el::{IconPack, Locale, el_init};

el_init!(
    cx,
    locale: Locale::SimplifiedChinese,
    icons: IconPack::ElementPlus,
    fonts: [include_bytes!("assets/ui.ttf")]
)?;
```

## `init` and `el_init!`

- `init` adds the supplied font bytes to the platform text system, remembers
  them for transformed glyphs, sets the global `IconPack`, then sets the global
  `Locale`.
- The font step runs first. If the platform rejects a font, `init` returns
  `Error::Font` and does not apply the icon pack or locale.
- An empty `fonts` slice skips font registration.
- `init` does **not** install a theme. Set one explicitly with
  `Theme::light()`, `Theme::dark()`, or a customized value; otherwise
  `Theme::current` derives a light/dark theme from the window appearance.
- The host application must use the same `gpui-fast` package as the library
  (exported as `gpui`); Cargo must resolve one compatible `>=0.1.22, <0.2`
  version for both, because `App`, `Window`, and window handles are shared
  types. Upstream `gpui` and `gpui-fast` are API-compatible but are distinct
  Cargo packages, so they cannot be mixed in one build.

## `Locale`

```rust
pub enum Locale {
    English,             // default
    SimplifiedChinese,
}
```

`Locale` is `#[non_exhaustive]`. It controls only text supplied by the library,
such as built-in confirmation labels, empty-state descriptions, and
accessibility labels; labels passed by the caller are never translated.

| API | Behavior |
| --- | --- |
| `Locale::set(cx: &mut App)` | Installs the application-wide locale and refreshes open windows. |
| `Locale::current(cx: &App) -> Locale` | Returns the installed locale, or `English` when none was set. |

## `Theme` and `SemanticColors`

`Theme` is a GPUI global. `Theme::set` installs it and refreshes existing
windows; components resolve colors during render, so a theme switch does not
require rebuilding views.

```rust
use gpui::rgb;
use gpui_el::Theme;

Theme::dark()
    .brand_color(rgb(0x123456))
    .high_contrast(true)
    .set(cx);
```

### Theme fields

All fields are public. The builder methods return `Self`, so they can be
chained before `set`.

| Field | Type / default | Meaning |
| --- | --- | --- |
| `dark` | `bool` / `false` for `light()` | Selects the dark token set. |
| `reduced_motion` | `bool` / `false` | Forces animations to settle immediately when the platform does not already report reduced motion. |
| `motion_speed` | `MotionSpeed` / `Normal` | Scales every animation unless a component sets its own speed. |
| `font_family` | `Option<SharedString>` / `None` | Overrides native font selection; missing glyphs still use the system fallback. |
| `high_contrast` | `bool` / `false` | Strengthens text, borders, and focus colors for WCAG-oriented contrast. |
| `brand_color` | `Option<Hsla>` / `None` | Overrides the active accent role. |
| `focus_color` | `Option<Hsla>` / `None` | Overrides the focus ring/outline role. |
| `surface_color` | `Option<Hsla>` / `None` | Overrides the default surface role. |
| `control_color` | `Option<Hsla>` / `None` | Resting fill for text fields and neutral form buttons. |
| `success_color`, `warning_color`, `danger_color`, `info_color` | `Option<Hsla>` / `None` | Override individual feedback roles. |
| `disabled_colors` | `Option<(Hsla, Hsla)>` / `None` | Disabled text color, then disabled fill color. |

### Theme API

| API | Behavior |
| --- | --- |
| `Theme::light()`, `Theme::dark()` | Construct the built-in light or dark defaults. |
| `Theme::default()` | Same as `Theme::light()`. |
| `Theme::set(self, cx: &mut App)` | Installs the global theme and refreshes windows. |
| `Theme::current(cx: &App) -> Theme` | Reads the installed theme. If none exists, returns a fallback derived from the current window appearance without installing it. |
| `Theme::high_contrast(bool)` | Enables the higher-contrast text/border/focus path. |
| `Theme::brand_color`, `focus_color`, `surface_color`, `control_color` | Override the corresponding semantic roles. |
| `Theme::success_color`, `warning_color`, `danger_color`, `info_color` | Override feedback roles. |
| `Theme::disabled_colors(text, fill)` | Override disabled text and fill. |
| `Theme::colors() -> SemanticColors` | Resolve defaults, high-contrast adjustments, and explicit overrides into concrete roles. |

`SemanticColors` is `Copy` and exposes these public fields:

- Accent and focus: `brand`, `on_brand`, `focus`.
- Surfaces: `surface`, `surface_overlay`, `surface_muted`.
- Inactive-window accent: `inactive_accent`, `inactive_on_accent`.
- Inverted hints: `inverse_surface`, `inverse_text`.
- Text: `text_primary`, `text_regular`, `text_secondary`, `text_placeholder`,
  `text_disabled`.
- Disabled fill: `disabled_fill`.
- Borders: `border`, `border_light`.
- Feedback: `success`, `warning`, `danger`, `info`.
- Flags: `high_contrast`, `dark`.

Helper methods convert roles to opaque sRGB integers:
`SemanticColors::to_u32(color)`, `brand_u32()`, `on_brand_u32()`,
`success_u32()`, `warning_u32()`, `danger_u32()`, and `info_u32()`.
`SemanticColors::contrast_ratio(foreground, background)` computes the WCAG 2.x
relative-contrast ratio.

## `tokens`

`gpui_el::tokens` contains the shared logical-pixel metrics used by the
components. These values are constants, not theme fields.

| Module / constant | Values |
| --- | --- |
| `tokens::control_height` | `SMALL = 24.0`, `DEFAULT = 32.0`, `LARGE = 40.0` |
| `tokens::spacing` | `SMALL = 8.0`, `DEFAULT = 12.0`, `LARGE = 16.0` |
| `tokens::radius` | `SMALL = 3.0`, `BASE = 5.0`, `SHEET = 12.0`, `WINDOW = 10.0`, `ROUND = 20.0`; `capsule(width, height)` |
| `tokens::BORDER_WIDTH` | `1.0` |
| `tokens::FONT_WEIGHT_PRIMARY` | `FontWeight::MEDIUM` |
| `tokens::font_size` | `EXTRA_SMALL = 11.0`, `SMALL = 12.0`, `BASE = 13.0`, `MEDIUM = 15.0`, `LARGE = 17.0`, `EXTRA_LARGE = 20.0` |
| `tokens::sheet` | `TITLE_HEIGHT = 44.0`, `PADDING_X = 20.0`, `BODY_PADDING_Y = 16.0`, `FOOTER_PADDING_Y = 12.0`, `DEFAULT_WIDTH = 560.0` |
| `tokens::titlebar` | `HEIGHT = 40.0`, `CONTROL_WIDTH = 35.0`, `PADDING_X = 16.0`, `MACOS_CONTROLS_INSET = 80.0` |

## `IconPack`

`IconPack` selects the named source used by `el_icon`. Element Plus is bundled
only when the `icons-element-plus` feature is enabled; `Custom` uses the SVG
catalog registered by the application, and `CustomFont` maps names to glyphs in
a registered icon font.

```rust
pub enum IconPack {
    ElementPlus, // `icons-element-plus` feature
    Custom,      // register_icon_pack(...)
    CustomFont,  // register_icon_font_pack(...)
}
```

`IconPack` is `#[non_exhaustive]`; match it with a wildcard arm.

```rust
use gpui_el::{
    Icon, IconPack, el_icon, register_icon_font, register_icon_font_pack, register_icon_pack,
};

let default_icon = el_icon("Plus");
let explicit = Icon::from_pack(IconPack::ElementPlus, "Plus");
register_icon_pack(APP_ICONS)?;
IconPack::Custom.set(cx);
let custom = el_icon("app-icon");

register_icon_font(cx, APP_FONT)?;
register_icon_font_pack("App Icons", APP_GLYPHS)?;
IconPack::CustomFont.set(cx);
let font = el_icon("app-chat");
```

| API | Behavior |
| --- | --- |
| `IconPack::set(cx: &mut App)` | Installs the application-wide preference and refreshes windows. |
| `IconPack::current(cx: &App) -> IconPack` | Returns the installed pack, or `ElementPlus`. |
| `IconPack::names(self)` | Iterates all names in the pack, alphabetically. Element Plus names are empty without the feature; custom names are empty until registration. |
| `IconPack::category(self, name: &str)` | Returns embedded category metadata; the bundled packs currently return `None`. |
| `el_icon(name)` | Resolves through the current pack, then Element Plus. Accepts `ArrowDown`, `arrow-down`, and other kebab-case aliases. |
| `Icon::from_pack(pack, name)` | Ignores the application preference and uses the named pack with its exact normalized name; no fallback. |
| `register_icon_pack(icons)` | Registers static `(name, svg)` pairs once; invalid or duplicate names return `Error::IconPack`. |
| `register_icon_font_pack(family, icons)` | Registers static `(name, char)` pairs for a font family once; invalid or duplicate names return `Error::IconPack`. |
| `Icon::from_font(family, glyph)` | Uses a registered or installed font family. |
| `register_icon_font(cx: &App, bytes: &'static [u8]) -> Result<()>` | Registers icon-font bytes once at startup; the family must match the font's internal name. A rejected font is `Error::Font`. |
| `Icon::from_svg(bytes)` | Uses embedded SVG bytes directly. |

Unknown names reserve layout space but draw nothing; they never panic.

## `Error` and `Result`

```rust
pub enum Error {
    Font(Box<dyn std::error::Error + Send + Sync>),
    Window(Box<dyn std::error::Error + Send + Sync>),
    IconPack(String),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
```

- `Error::Font` covers rejected font bytes from `init` and
  `register_icon_font`.
- `Error::Window` covers rejected window creation from `DialogWindow::open`
  and `MessageBox::open_window`.
- `Error::IconPack` covers invalid or duplicate names and repeated registration
  from `register_icon_pack` and `register_icon_font_pack`.
- `Error` is `#[non_exhaustive]`; match with a wildcard arm.
- `From<Box<dyn Error + Send + Sync>>` maps into `Error::Font`, so `?` works
  with boxed errors in setup code.
- Setup failures are returned as `Result`. For per-widget input requirements
  and fallbacks, see the relevant component reference.

## Shared type index

| Type | Values | Used by |
| --- | --- | --- |
| `PopupPlacement` | `Top`, `TopStart`, `TopEnd`, `Bottom` (default), `BottomStart`, `BottomEnd`, `Left`, `LeftStart`, `LeftEnd`, `Right`, `RightStart`, `RightEnd` | Tooltip, Popover, and Popconfirm placement; twelve-way anchored geometry with boundary fallback. |
| `FeedbackType` | `Primary`, `Info` (default), `Success`, `Warning`, `Error` | Alert, Message, Notification, and Result semantics; serialized as snake_case. |
| `FeedbackEffect` | `Light` (default), `Dark` | Alert color treatment. |
| `ResultType` | Alias of `FeedbackType` | `ResultView` semantic kind. |
| `Error` / `Result` | Setup failures / result alias | `init`, `register_icon_font`, `register_icon_pack`, `register_icon_font_pack`, `DialogWindow::open`, `MessageBox::open_window`. |

`ResultView` is named to avoid colliding with the `Result` error alias. It is
created with `el_result()` or `ResultView::new()`, and its kind helpers are
`primary()`, `success()`, `warning()`, `error()`, and `info()`.

## Modal reminder

`Dialog` and `Drawer` are root-level window overlays, and `MessageBox` is built
from `Dialog`. Mount these overlays at the window root rather than inside a
scroll container, so their masks and layer ordering work. While any of them is
open, the window's layer registry reports a modal:

```rust
pub fn has_active_modal(window: &gpui::Window, cx: &gpui::App) -> bool
```

Registration follows the overlay, not `modal`: a Dialog or overlay Drawer with
`modal(false)` still registers, so `has_active_modal` is not a test of
background blocking. Inspector drawers are inline and do not register. Use this
before handling host-level keyboard shortcuts or global actions, so Escape and
navigation go to the topmost modal. The registry is scoped to one window and
releases the modal after its leave animation settles. Native `DialogWindow`s
are real OS windows with their own modality; they do not appear in this
in-window registry.

## Notes and limitations

- Locale, icon pack, and theme are independent globals. Configuring one does
  not configure the others.
- `Theme::current`'s appearance-derived fallback is not installed globally;
  call `Theme::set` if the host needs a stable application-wide theme.
- `el_init!` cannot infer `Locale` or `IconPack`; pass both explicitly.
- Icon names and glyph maps are registered at runtime once per process; the
  bundled Element Plus SVGs remain compile-time feature-gated. Register custom
  SVG or font packs before selecting them.
- `SemanticColors` and `tokens` are the intended public styling surface.
  Several lower-level color helpers in `Theme` are crate-private.

## Source files

- [src/lib.rs](../../src/lib.rs) (`init`, `el_init!`, reexports)
- [src/locale.rs](../../src/locale.rs)
- [src/theme.rs](../../src/theme.rs) (`Theme`, `SemanticColors`, `tokens`)
- [src/icon.rs](../../src/icon.rs) (`IconPack`, `register_icon_font`, `register_icon_pack`, `register_icon_font_pack`)
- [src/error.rs](../../src/error.rs)
- [src/result.rs](../../src/result.rs) (`ResultView`)
- [src/feedback.rs](../../src/feedback.rs)
- [src/popup.rs](../../src/popup.rs)
- [src/layers.rs](../../src/layers.rs)
- [src/motion.rs](../../src/motion.rs)

## See also

- [icon.md](icon.md) for icon names and glyph sources.
- [dialog.md](dialog.md) and [message-box.md](message-box.md) for modal
  overlays.
- [transition.md](transition.md) for `MotionSpeed` and reduced motion.
- [window-frame.md](window-frame.md) for window-level chrome.

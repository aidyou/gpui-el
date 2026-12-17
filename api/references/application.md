# Application Setup and Shared Types

`gpui-el` keeps a small amount of application-wide state: the UI locale, the
default icon pack, and the theme. Configure it once from the GPUI application
callback, before opening windows. Individual components can still override the
icon source, colors, and animation speed.

## Basic usage

```rust
use gpui_el::{IconPack, Locale, PlatformPreset, Theme, el_init};

fn configure(cx: &mut gpui::App) -> gpui_el::Result<()> {
    el_init!(cx, locale: Locale::English, icons: IconPack::ElementPlus)?;
    Theme::light()
        .preset(PlatformPreset::MacOs)
        .brand_color(gpui::rgb(0x7c3aed))
        .set(cx);
    Ok(())
}
```

`Theme::light()` and `Theme::dark()` default to `PlatformPreset::current()`.
Choose another platform preset explicitly for previews, tests, or a host that
wants one platform's design language everywhere.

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
  `Theme::current` derives a light/dark theme from the window appearance and
  current platform preset. `PlatformPreset::current()` selects macOS, Windows,
  or (on Linux) KDE/GNOME from the session environment, falling back to KDE
  when it cannot identify the desktop.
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
| `preset` | `PlatformPreset` / current platform | Selects `MacOs`, `Windows`, `LinuxKde`, or `LinuxGnome` defaults for spacing, radii, accent and font candidates. |
| `spacing` | `SpacingOverrides` / all `None` | Host spacing patch layered over the preset (`tiny`, `small`, `default`, `large`, row gutters, region padding). |
| `card` | `CardOverrides` / all `None` | Host Card region padding overrides. |
| `dialog` | `DialogOverrides` / all `None` | Host Dialog region padding overrides. |
| `menu` | `MenuOverrides` / all `None` | Host menu popup/item geometry overrides. |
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
| `window_radius` | `f32` / `10.0` | Visible corner radius of a host window. |
| `corner_radii` | `CornerRadii` / all `None` | Legacy host overrides layered over the selected preset (`small_control`, `control`, `panel`, `menu`). |

### Theme API

| API | Behavior |
| --- | --- |
| `Theme::light()`, `Theme::dark()` | Construct the built-in light or dark defaults for the current platform preset. |
| `Theme::preset(PlatformPreset)` | Select `MacOs`, `Windows`, `LinuxKde`, or `LinuxGnome` defaults before installing the theme. |
| `Theme::spacing(SpacingOverrides)`, `card(CardOverrides)`, `dialog(DialogOverrides)`, `menu(MenuOverrides)` | Apply host overrides on top of the selected preset; omitted fields inherit the preset. |
| `Theme::corner_radii(CornerRadii)` | Layer `small_control`, `control`, `panel`, and `menu` overrides over the preset radii. |
| `Theme::spacing_tokens() -> SpacingTokens` | Resolve the 4 px spacing scale, row gutters and region padding. |
| `Theme::radii() -> RadiusTokens` | Resolve `small_control`, `control`, `multiline`, `panel`, `table`, `menu`, `sheet`, `window`, and `round` radii, honoring `CornerRadii`. |
| `Theme::card_tokens() -> CardTokens`, `dialog_tokens() -> DialogTokens` | Resolve region padding for Card/Dialog; the root/panel itself is never padded. |
| `Theme::resolved_font(cx) -> Option<SharedString>` | Resolves the host `font_family` override or the active platform's font-candidate order. |
| `Theme::default()` | Same as `Theme::light()`. |
| `Theme::set(self, cx: &mut App)` | Installs the global theme and refreshes windows. |
| `Theme::current(cx: &App) -> Theme` | Reads the installed theme. If none exists, returns a fallback derived from the current window appearance without installing it. |
| `Theme::high_contrast(bool)` | Enables the higher-contrast text/border/focus path. |
| `Theme::brand_color`, `focus_color`, `surface_color`, `control_color` | Override the corresponding semantic roles. |
| `Theme::success_color`, `warning_color`, `danger_color`, `info_color` | Override feedback roles. |
| `Theme::disabled_colors(text, fill)` | Override disabled text and fill. |
| `Theme::colors() -> SemanticColors` | Resolve defaults, high-contrast adjustments, and explicit overrides into concrete roles. |

### Platform presets and resolved geometry

`PlatformPreset` is a closed four-variant enum (`MacOs`, `Windows`,
`LinuxKde`, `LinuxGnome`); preserve exhaustive matching when adding a new
preset. `PlatformPreset::current()` chooses `MacOs` on macOS,
`Windows` on Windows, and `PlatformPreset::detect_linux()` on Linux. Linux
detection reads `XDG_CURRENT_DESKTOP`, then `DESKTOP_SESSION`, recognizes
KDE/Plasma and GNOME/Unity/Cinnamon/MATE, and falls back to `LinuxKde`.

| Preset | Brand (light / dark) | Font candidates (first available) |
| --- | --- | --- |
| `MacOs` | `#007AFF` / `#0A84FF` | SF Pro Text, .AppleSystemUIFont, Inter, PingFang SC |
| `Windows` | `#0F6CBD` / `#115EA3` | Segoe UI Variable Text, Segoe UI, Inter, Microsoft YaHei |
| `LinuxKde` | `#3DAEE9` / `#3DAEE9` | Noto Sans, Cantarell, Ubuntu, Inter |
| `LinuxGnome` | `#3584E4` / `#3584E4` | Cantarell, Noto Sans, Ubuntu, Inter |

Spacing tokens are logical pixels on a 4 px grid for every preset:
`tiny = 4`, `small = 8`, `default = 12`, `large = 16`, `row_gutter_x = 12`,
`row_gutter_y = 12`, and `region_padding = 20`. `SpacingOverrides` replaces
any subset with finite non-negative values; `None` inherits the preset.

| Preset | `small_control` | `control` | `multiline` | `panel` | `table` | `menu` | `sheet` | `window` | `round` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `MacOs` | 4 | 8 | 12 | 16 | 12 | 12 | 12 | 10 | 20 |
| `Windows` | 2 | 4 | 8 | 8 | 8 | 8 | 12 | 10 | 20 |
| `LinuxKde` | 4 | 4 | 8 | 8 | 8 | 4 | 12 | 10 | 20 |
| `LinuxGnome` | 6 | 6 | 12 | 12 | 12 | 12 | 12 | 10 | 20 |

Radii are logical pixels. Existing `CornerRadii` overrides still map onto
`control`/`panel`/`menu` roles. Card and Dialog region tokens share the same
base values across presets: Card header `16 × 8`, body `16 × 16`, footer
`16 × 8`; Dialog header `16 × 4`, body `16 × 16`, footer `16 × 12`, with the
card/dialog radius resolved from the preset `panel` radius. `CardOverrides`
and `DialogOverrides` patch individual region insets without ever padding the
card root or dialog panel.

`MenuOverrides` patches popup and row geometry. `Menu` consumes every field
(`popup_padding_x`, `popup_padding_y`, `popup_radius`, `item_radius`,
`item_inset`, `padding_x`, `font_size`); shared popup-list rows used by
Dropdown, Select, Cascader, TreeSelect, and AutoComplete consume `item_inset`,
`item_radius`, `padding_x`, and `popup_padding_y`. Explicit component methods
(for example `.popup_radius(...)` or `.item_inset(...)`) win over theme values.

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

`gpui_el::tokens` contains shared logical-pixel fallback metrics and
component-specific constants. Platform-dependent defaults used by components
resolve through `Theme::spacing_tokens()`, `Theme::radii()`,
`Theme::card_tokens()`, `Theme::dialog_tokens()`, and `Theme::colors()`, so a
preset or host override reaches components without rebuilding them.

| Module / constant | Values |
| --- | --- |
| `tokens::control_height` | `SMALL = 24.0`, `DEFAULT = 32.0`, `LARGE = 40.0` |
| `tokens::spacing` | `TINY = 4.0`, `SMALL = 8.0`, `DEFAULT = 12.0`, `LARGE = 16.0` |
| `tokens::radius` | `SMALL = 4.0`, `BASE = 4.0`, `SHEET = 12.0`, `WINDOW = 10.0`, `ROUND = 20.0`; `capsule(width, height)` |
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
- `SemanticColors`, the resolved token structs, and `tokens` are the intended
  public styling surface. Several lower-level color helpers in `Theme` are
  crate-private.
- Platform presets define default radii, accent colors, spacing, and font
  candidates. Component instance methods (`.padding()`, `.radius()`,
  `.brand_color()`, etc.) remain the last override and are never replaced by
  theme configuration. Card header/body/footer and Dialog header/body/footer
  own their insets; their roots never take padding.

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

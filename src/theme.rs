//! Theme tokens and resolved semantic roles.
//!
//! Components resolve [`Theme::colors`] for brand, focus, surface, feedback,
//! and disabled roles instead of scattering raw color constants. Hosts can
//! switch light/dark, enable the higher-contrast text/border/focus path, or
//! override individual roles; explicit component-level `active_color`-style
//! overrides remain the last step.

use gpui::{App, BoxShadow, Global, Hsla, SharedString, point, px, rgb};

use crate::motion::MotionSpeed;

/// Host overrides for non-pill corners, in logical pixels. Components keep
/// their own defaults when a role is `None` or the value is invalid.
///
/// ```
/// use gpui_el::{CornerRadii, Theme};
///
/// let theme = Theme::light().corner_radii(CornerRadii {
///     small_control: Some(4.),
///     control: Some(8.),
///     panel: Some(16.),
///     menu: Some(8.),
/// });
/// # let _ = theme;
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CornerRadii {
    pub small_control: Option<f32>,
    pub control: Option<f32>,
    pub panel: Option<f32>,
    /// Corner radius for menus and anchored hints such as tooltips.
    pub menu: Option<f32>,
}

impl CornerRadii {
    const DEFAULT: Self = Self {
        small_control: None,
        control: None,
        panel: None,
        menu: None,
    };

    fn valid(radius: Option<f32>) -> Option<f32> {
        radius.filter(|value| value.is_finite() && *value >= 0.)
    }

    pub(crate) fn for_control(self, small: bool) -> Option<f32> {
        Self::valid(if small {
            self.small_control
        } else {
            self.control
        })
    }

    pub(crate) fn panel(self) -> Option<f32> {
        Self::valid(self.panel)
    }

    pub(crate) fn menu(self) -> Option<f32> {
        Self::valid(self.menu)
    }
}

/// Built-in desktop platform presets.
///
/// Each preset provides the spacing, radius, font and accent defaults used by
/// components. A host can select one and still apply per-token overrides on
/// the resulting [`Theme`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum PlatformPreset {
    MacOs,
    Windows,
    LinuxKde,
    LinuxGnome,
}

impl Default for PlatformPreset {
    fn default() -> Self {
        Self::current()
    }
}

impl PlatformPreset {
    /// The current platform's default preset. On Linux this checks the desktop
    /// environment and falls back to KDE when it cannot be identified.
    pub fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::detect_linux()
        }
    }

    /// Detect KDE/Plasma or GNOME-family desktops from the session environment.
    pub fn detect_linux() -> Self {
        let desktop = std::env::var("XDG_CURRENT_DESKTOP")
            .or_else(|_| std::env::var("DESKTOP_SESSION"))
            .unwrap_or_default()
            .to_ascii_lowercase();
        if desktop.contains("kde") || desktop.contains("plasma") {
            Self::LinuxKde
        } else if desktop.contains("gnome")
            || desktop.contains("unity")
            || desktop.contains("cinnamon")
            || desktop.contains("mate")
        {
            Self::LinuxGnome
        } else {
            Self::LinuxKde
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::MacOs => "macOS",
            Self::Windows => "Windows",
            Self::LinuxKde => "Linux KDE",
            Self::LinuxGnome => "Linux GNOME",
        }
    }

    fn brand(self, dark: bool) -> u32 {
        match self {
            Self::MacOs => {
                if dark {
                    0x0a84ff
                } else {
                    0x007aff
                }
            }
            Self::Windows => {
                if dark {
                    0x115ea3
                } else {
                    0x0f6cbd
                }
            }
            Self::LinuxKde => 0x3daee9,
            Self::LinuxGnome => 0x3584e4,
        }
    }

    fn font_candidates(self) -> &'static [&'static str] {
        match self {
            Self::MacOs => &[
                "SF Pro Text",
                ".AppleSystemUIFont",
                "Inter",
                "PingFang SC",
                "Hiragino Sans GB",
                "Noto Sans CJK SC",
                "Helvetica Neue",
                "Helvetica",
                "Arial",
            ],
            Self::Windows => &[
                "Segoe UI Variable Text",
                "Segoe UI",
                "Inter",
                "Microsoft YaHei",
                "微软雅黑",
                "Noto Sans",
                "Arial",
            ],
            Self::LinuxKde => &[
                "Noto Sans",
                "Cantarell",
                "Ubuntu",
                "Inter",
                "Noto Sans CJK SC",
                "Helvetica Neue",
                "Arial",
            ],
            Self::LinuxGnome => &[
                "Cantarell",
                "Noto Sans",
                "Ubuntu",
                "Inter",
                "Noto Sans CJK SC",
                "Helvetica Neue",
                "Arial",
            ],
        }
    }

    fn spacing(self) -> SpacingTokens {
        SpacingTokens {
            tiny: 4.,
            small: 8.,
            default: 12.,
            large: 16.,
            row_gutter_x: 12.,
            row_gutter_y: 12.,
            region_padding: 20.,
        }
    }

    fn radii(self) -> RadiusTokens {
        match self {
            Self::MacOs => RadiusTokens {
                small_control: 4.,
                control: 8.,
                multiline: 12.,
                panel: 16.,
                table: 12.,
                menu: 12.,
                sheet: 12.,
                window: tokens::radius::WINDOW,
                round: tokens::radius::ROUND,
            },
            Self::Windows => RadiusTokens {
                small_control: 2.,
                control: 4.,
                multiline: 8.,
                panel: 8.,
                table: 8.,
                menu: 8.,
                sheet: 12.,
                window: tokens::radius::WINDOW,
                round: tokens::radius::ROUND,
            },
            Self::LinuxKde => RadiusTokens {
                small_control: 4.,
                control: 4.,
                multiline: 8.,
                panel: 8.,
                table: 8.,
                menu: 4.,
                sheet: 12.,
                window: tokens::radius::WINDOW,
                round: tokens::radius::ROUND,
            },
            Self::LinuxGnome => RadiusTokens {
                small_control: 6.,
                control: 6.,
                multiline: 12.,
                panel: 12.,
                table: 12.,
                menu: 12.,
                sheet: 12.,
                window: tokens::radius::WINDOW,
                round: tokens::radius::ROUND,
            },
        }
    }

    fn card(self) -> CardTokens {
        CardTokens {
            header_padding_x: 16.,
            header_padding_y: 8.,
            body_padding_x: 16.,
            body_padding_y: 16.,
            footer_padding_x: 16.,
            footer_padding_y: 8.,
            radius: self.radii().panel,
        }
    }

    fn dialog(self) -> DialogTokens {
        DialogTokens {
            header_padding_x: 16.,
            header_padding_y: 4.,
            body_padding_x: 16.,
            body_padding_y: 16.,
            footer_padding_x: 16.,
            footer_padding_y: 12.,
            radius: self.radii().panel,
        }
    }

    pub(crate) fn large_button_is_pill(self) -> bool {
        matches!(self, Self::MacOs)
    }
}

/// Resolved spacing roles. Values are logical pixels; the base scale follows
/// a 4 px grid, while lower-level native metrics stay with their component.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpacingTokens {
    pub tiny: f32,
    pub small: f32,
    pub default: f32,
    pub large: f32,
    pub row_gutter_x: f32,
    pub row_gutter_y: f32,
    pub region_padding: f32,
}

/// Resolved corner roles. Platform-native radii may be off the spacing grid
/// when that is an explicit part of the platform specification.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadiusTokens {
    pub small_control: f32,
    pub control: f32,
    pub multiline: f32,
    pub panel: f32,
    pub table: f32,
    pub menu: f32,
    pub sheet: f32,
    pub window: f32,
    pub round: f32,
}

/// Resolved Card region padding. The Card root itself never receives padding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardTokens {
    pub header_padding_x: f32,
    pub header_padding_y: f32,
    pub body_padding_x: f32,
    pub body_padding_y: f32,
    pub footer_padding_x: f32,
    pub footer_padding_y: f32,
    pub radius: f32,
}

/// Resolved Dialog region padding. The dialog panel itself never receives padding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialogTokens {
    pub header_padding_x: f32,
    pub header_padding_y: f32,
    pub body_padding_x: f32,
    pub body_padding_y: f32,
    pub footer_padding_x: f32,
    pub footer_padding_y: f32,
    pub radius: f32,
}

/// Host overrides for spacing roles. `None` inherits the selected preset.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpacingOverrides {
    pub tiny: Option<f32>,
    pub small: Option<f32>,
    pub default: Option<f32>,
    pub large: Option<f32>,
    pub row_gutter_x: Option<f32>,
    pub row_gutter_y: Option<f32>,
    pub region_padding: Option<f32>,
}

/// Host overrides for Card region padding.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CardOverrides {
    pub header_padding_x: Option<f32>,
    pub header_padding_y: Option<f32>,
    pub body_padding_x: Option<f32>,
    pub body_padding_y: Option<f32>,
    pub footer_padding_x: Option<f32>,
    pub footer_padding_y: Option<f32>,
}

/// Host overrides for Dialog region padding.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DialogOverrides {
    pub header_padding_x: Option<f32>,
    pub header_padding_y: Option<f32>,
    pub body_padding_x: Option<f32>,
    pub body_padding_y: Option<f32>,
    pub footer_padding_x: Option<f32>,
    pub footer_padding_y: Option<f32>,
}

/// Host overrides for menu surface geometry. Row heights and hover policy stay
/// with the component's platform style.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MenuOverrides {
    pub popup_padding_x: Option<f32>,
    pub popup_padding_y: Option<f32>,
    pub popup_radius: Option<f32>,
    pub item_radius: Option<f32>,
    pub item_inset: Option<f32>,
    pub padding_x: Option<f32>,
    pub font_size: Option<f32>,
}

/// Element Plus light/dark defaults and native rendering preferences.
#[derive(Clone, Debug)]
pub struct Theme {
    pub dark: bool,
    pub reduced_motion: bool,
    /// Scales every animation duration; components honor it unless they set
    /// their own [`MotionSpeed`].
    pub motion_speed: MotionSpeed,
    /// Overrides native font selection; missing glyphs still use system fallback.
    pub font_family: Option<SharedString>,
    /// Strengthens text, borders, and focus for WCAG-oriented contrast.
    pub high_contrast: bool,
    /// Explicit semantic overrides; `None` keeps the Element Plus default.
    pub brand_color: Option<Hsla>,
    pub focus_color: Option<Hsla>,
    pub surface_color: Option<Hsla>,
    /// Resting fill for text fields and neutral form buttons. Hosts use this
    /// to keep every dialog control on one readable surface.
    pub control_color: Option<Hsla>,
    pub success_color: Option<Hsla>,
    pub warning_color: Option<Hsla>,
    pub danger_color: Option<Hsla>,
    pub info_color: Option<Hsla>,
    /// Disabled text, then disabled fill.
    pub disabled_colors: Option<(Hsla, Hsla)>,
    /// Visible corner radius of the host window. Dialogs round their backdrop
    /// with this so the mask never paints over the transparent corners.
    pub window_radius: f32,
    /// Application content corners, independent of the window geometry.
    pub corner_radii: CornerRadii,
    /// Platform specification selected for spacing, radius, typography and accent defaults.
    pub preset: PlatformPreset,
    /// Optional host spacing overrides layered over the selected preset.
    pub spacing: SpacingOverrides,
    /// Optional Card region padding overrides.
    pub card: CardOverrides,
    /// Optional Dialog region padding overrides.
    pub dialog: DialogOverrides,
    /// Optional Menu surface geometry overrides.
    pub menu: MenuOverrides,
}

/// Resolved semantic colors. Components should prefer these roles over the
/// raw `PRIMARY`/`SUCCESS`/... tokens so a host theme can restyle the whole
/// library consistently.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SemanticColors {
    pub brand: Hsla,
    pub on_brand: Hsla,
    pub focus: Hsla,
    pub surface: Hsla,
    pub surface_overlay: Hsla,
    pub surface_muted: Hsla,
    /// Neutralized accent used when the window is not key/active. macOS turns
    /// a primary button or switch track gray in an inactive window; Windows
    /// and Linux may keep more of the accent, but the neutral pair is safe for
    /// all three. Components opt in only while `window.is_window_active()` is
    /// false.
    pub inactive_accent: Hsla,
    pub inactive_on_accent: Hsla,
    /// Inverted hint surface and foreground used by compact tooltips such as
    /// button/slider/table hints. Light themes use a dark hint; dark themes
    /// use a light one, so the pair stays readable without component-local
    /// constants.
    pub inverse_surface: Hsla,
    pub inverse_text: Hsla,
    pub text_primary: Hsla,
    pub text_regular: Hsla,
    pub text_secondary: Hsla,
    pub text_placeholder: Hsla,
    pub text_disabled: Hsla,
    pub disabled_fill: Hsla,
    pub border: Hsla,
    pub border_light: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    pub info: Hsla,
    pub high_contrast: bool,
    pub dark: bool,
}

impl SemanticColors {
    /// Opaque sRGB form of a role, for components that blend channels.
    pub fn to_u32(color: Hsla) -> u32 {
        let rgb = color.to_rgb();
        let channel = |value: f32| (value.clamp(0., 1.) * 255.).round() as u32;
        (channel(rgb.r) << 16) | (channel(rgb.g) << 8) | channel(rgb.b)
    }

    pub fn brand_u32(&self) -> u32 {
        Self::to_u32(self.brand)
    }

    pub fn on_brand_u32(&self) -> u32 {
        Self::to_u32(self.on_brand)
    }

    pub fn success_u32(&self) -> u32 {
        Self::to_u32(self.success)
    }

    pub fn warning_u32(&self) -> u32 {
        Self::to_u32(self.warning)
    }

    pub fn danger_u32(&self) -> u32 {
        Self::to_u32(self.danger)
    }

    pub fn info_u32(&self) -> u32 {
        Self::to_u32(self.info)
    }

    /// WCAG 2.x relative-contrast ratio between two opaque colors.
    pub fn contrast_ratio(foreground: Hsla, background: Hsla) -> f32 {
        fn channel(value: f32) -> f32 {
            if value <= 0.03928 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        }
        let luminance = |color: Hsla| {
            let rgb = color.to_rgb();
            0.2126 * channel(rgb.r) + 0.7152 * channel(rgb.g) + 0.0722 * channel(rgb.b)
        };
        let (a, b) = (luminance(foreground), luminance(background));
        let (high, low) = if a > b { (a, b) } else { (b, a) };
        (high + 0.05) / (low + 0.05)
    }
}

impl Global for Theme {}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

impl Theme {
    pub fn light() -> Self {
        Self {
            dark: false,
            reduced_motion: false,
            motion_speed: MotionSpeed::Normal,
            font_family: None,
            high_contrast: false,
            brand_color: None,
            focus_color: None,
            surface_color: None,
            control_color: None,
            success_color: None,
            warning_color: None,
            danger_color: None,
            info_color: None,
            disabled_colors: None,
            window_radius: tokens::radius::WINDOW,
            corner_radii: CornerRadii::DEFAULT,
            preset: PlatformPreset::current(),
            spacing: SpacingOverrides::default(),
            card: CardOverrides::default(),
            dialog: DialogOverrides::default(),
            menu: MenuOverrides::default(),
        }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            reduced_motion: false,
            motion_speed: MotionSpeed::Normal,
            font_family: None,
            high_contrast: false,
            brand_color: None,
            focus_color: None,
            surface_color: None,
            control_color: None,
            success_color: None,
            warning_color: None,
            danger_color: None,
            info_color: None,
            disabled_colors: None,
            window_radius: tokens::radius::WINDOW,
            corner_radii: CornerRadii::DEFAULT,
            preset: PlatformPreset::current(),
            spacing: SpacingOverrides::default(),
            card: CardOverrides::default(),
            dialog: DialogOverrides::default(),
            menu: MenuOverrides::default(),
        }
    }

    /// Selects a built-in platform specification.
    pub fn preset(mut self, preset: PlatformPreset) -> Self {
        self.preset = preset;
        self
    }

    /// Applies host spacing overrides on top of the selected preset.
    pub fn spacing(mut self, spacing: SpacingOverrides) -> Self {
        self.spacing = spacing;
        self
    }

    /// Applies host Card region padding overrides.
    pub fn card(mut self, card: CardOverrides) -> Self {
        self.card = card;
        self
    }

    /// Applies host Dialog region padding overrides.
    pub fn dialog(mut self, dialog: DialogOverrides) -> Self {
        self.dialog = dialog;
        self
    }

    /// Applies host menu geometry overrides.
    pub fn menu(mut self, menu: MenuOverrides) -> Self {
        self.menu = menu;
        self
    }

    /// Resolves spacing roles from the platform preset and host overrides.
    pub fn spacing_tokens(&self) -> SpacingTokens {
        let base = self.preset.spacing();
        let value = |override_value: Option<f32>, fallback: f32| {
            override_value
                .filter(|value| value.is_finite() && *value >= 0.)
                .unwrap_or(fallback)
        };
        SpacingTokens {
            tiny: value(self.spacing.tiny, base.tiny),
            small: value(self.spacing.small, base.small),
            default: value(self.spacing.default, base.default),
            large: value(self.spacing.large, base.large),
            row_gutter_x: value(self.spacing.row_gutter_x, base.row_gutter_x),
            row_gutter_y: value(self.spacing.row_gutter_y, base.row_gutter_y),
            region_padding: value(self.spacing.region_padding, base.region_padding),
        }
    }

    /// Resolves corner roles from the platform preset and the existing
    /// [`CornerRadii`] host override.
    pub fn radii(&self) -> RadiusTokens {
        let base = self.preset.radii();
        RadiusTokens {
            small_control: self
                .corner_radii
                .for_control(true)
                .unwrap_or(base.small_control),
            control: self.corner_radii.for_control(false).unwrap_or(base.control),
            multiline: self.corner_radii.panel().unwrap_or(base.multiline),
            panel: self.corner_radii.panel().unwrap_or(base.panel),
            table: self.corner_radii.panel().unwrap_or(base.table),
            menu: self.corner_radii.menu().unwrap_or(base.menu),
            sheet: base.sheet,
            window: base.window,
            round: base.round,
        }
    }

    /// Resolves Card region padding without ever adding padding to the root.
    pub fn card_tokens(&self) -> CardTokens {
        let base = self.preset.card();
        let value = |override_value: Option<f32>, fallback: f32| {
            override_value
                .filter(|value| value.is_finite() && *value >= 0.)
                .unwrap_or(fallback)
        };
        CardTokens {
            header_padding_x: value(self.card.header_padding_x, base.header_padding_x),
            header_padding_y: value(self.card.header_padding_y, base.header_padding_y),
            body_padding_x: value(self.card.body_padding_x, base.body_padding_x),
            body_padding_y: value(self.card.body_padding_y, base.body_padding_y),
            footer_padding_x: value(self.card.footer_padding_x, base.footer_padding_x),
            footer_padding_y: value(self.card.footer_padding_y, base.footer_padding_y),
            radius: self.radii().panel,
        }
    }

    /// Resolves Dialog region padding without ever adding padding to the panel.
    pub fn dialog_tokens(&self) -> DialogTokens {
        let base = self.preset.dialog();
        let value = |override_value: Option<f32>, fallback: f32| {
            override_value
                .filter(|value| value.is_finite() && *value >= 0.)
                .unwrap_or(fallback)
        };
        DialogTokens {
            header_padding_x: value(self.dialog.header_padding_x, base.header_padding_x),
            header_padding_y: value(self.dialog.header_padding_y, base.header_padding_y),
            body_padding_x: value(self.dialog.body_padding_x, base.body_padding_x),
            body_padding_y: value(self.dialog.body_padding_y, base.body_padding_y),
            footer_padding_x: value(self.dialog.footer_padding_x, base.footer_padding_x),
            footer_padding_y: value(self.dialog.footer_padding_y, base.footer_padding_y),
            radius: self.radii().panel,
        }
    }

    /// Sets the application-wide corner roles without changing explicit shapes.
    pub fn corner_radii(mut self, radii: CornerRadii) -> Self {
        self.corner_radii = radii;
        self
    }

    /// Sets the application-wide theme. Existing views are refreshed.
    pub fn set(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }

    /// Reads the application theme for components and custom host surfaces.
    /// If none was set, derives the default theme from the system appearance.
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>().cloned().unwrap_or_else(|| Self {
            dark: matches!(
                cx.window_appearance(),
                gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark
            ),
            ..Self::default()
        })
    }

    pub fn resolved_font(&self, cx: &mut App) -> Option<SharedString> {
        if let Some(family) = &self.font_family {
            return Some(family.clone());
        }
        if let Some(default) = cx.try_global::<DefaultFont>()
            && default.preset == self.preset
        {
            return default.family.clone();
        }
        let installed = cx.text_system().all_font_names();
        let family = self
            .preset
            .font_candidates()
            .iter()
            .find(|candidate| {
                installed
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(candidate))
            })
            .map(|family| SharedString::from(*family));
        cx.set_global(DefaultFont {
            preset: self.preset,
            family: family.clone(),
        });
        family
    }

    /// Enables the higher-contrast text/border/focus path.
    pub fn high_contrast(mut self, enabled: bool) -> Self {
        self.high_contrast = enabled;
        self
    }

    /// Overrides the brand/accent role used by active controls.
    pub fn brand_color(mut self, color: impl Into<Hsla>) -> Self {
        self.brand_color = Some(color.into());
        self
    }

    /// Overrides the keyboard-focus ring/outline role.
    pub fn focus_color(mut self, color: impl Into<Hsla>) -> Self {
        self.focus_color = Some(color.into());
        self
    }

    /// Overrides the default surface role.
    pub fn surface_color(mut self, color: impl Into<Hsla>) -> Self {
        self.surface_color = Some(color.into());
        self
    }

    /// Overrides the resting fill used by text fields and neutral buttons.
    pub fn control_color(mut self, color: impl Into<Hsla>) -> Self {
        self.control_color = Some(color.into());
        self
    }

    pub fn success_color(mut self, color: impl Into<Hsla>) -> Self {
        self.success_color = Some(color.into());
        self
    }

    pub fn warning_color(mut self, color: impl Into<Hsla>) -> Self {
        self.warning_color = Some(color.into());
        self
    }

    pub fn danger_color(mut self, color: impl Into<Hsla>) -> Self {
        self.danger_color = Some(color.into());
        self
    }

    pub fn info_color(mut self, color: impl Into<Hsla>) -> Self {
        self.info_color = Some(color.into());
        self
    }

    /// Overrides the disabled text and fill roles.
    pub fn disabled_colors(mut self, text: impl Into<Hsla>, fill: impl Into<Hsla>) -> Self {
        self.disabled_colors = Some((text.into(), fill.into()));
        self
    }

    /// Resolves the library's semantic color roles from defaults, the
    /// high-contrast path, and explicit theme overrides.
    pub fn colors(&self) -> SemanticColors {
        let preset_brand = self.preset.brand(self.dark);
        let brand = self.brand_color.unwrap_or_else(|| {
            rgb(if self.high_contrast {
                mix(preset_brand, 0, 30)
            } else {
                preset_brand
            })
            .into()
        });
        let text_primary = if self.high_contrast {
            rgb(if self.dark { WHITE } else { 0 }).into()
        } else {
            rgb(self.primary_text()).into()
        };
        let text_regular = if self.high_contrast {
            rgb(if self.dark { 0xf2f2f2 } else { 0x1a1a1a }).into()
        } else {
            rgb(self.regular_text()).into()
        };
        let text_secondary = if self.high_contrast {
            rgb(if self.dark { 0xd9d9d9 } else { 0x3d3d3d }).into()
        } else {
            rgb(self.secondary_text()).into()
        };
        let text_placeholder = if self.high_contrast {
            rgb(if self.dark { 0xa6a6a6 } else { 0x595959 }).into()
        } else {
            rgb(self.disabled_text()).into()
        };
        let border = if self.high_contrast {
            rgb(if self.dark { 0xa6a6a6 } else { 0x595959 }).into()
        } else {
            rgb(self.border(false)).into()
        };
        let border_light = if self.high_contrast {
            rgb(if self.dark { 0x8c8c8c } else { 0x767676 }).into()
        } else {
            rgb(self.border_lighter()).into()
        };
        let surface = self
            .surface_color
            .unwrap_or_else(|| rgb(self.background()).into());
        let surface_overlay = rgb(self.overlay_background()).into();
        let surface_muted = rgb(self.fill(Fill::Light)).into();
        let contrasting_ink = |background| {
            let white = rgb(WHITE).into();
            let black = rgb(0).into();
            if SemanticColors::contrast_ratio(white, background)
                >= SemanticColors::contrast_ratio(black, background)
            {
                white
            } else {
                black
            }
        };
        let on_brand = if self.high_contrast {
            contrasting_ink(brand)
        } else {
            rgb(WHITE).into()
        };
        let preferred_focus = self.focus_color.unwrap_or_else(|| {
            rgb(if !self.high_contrast {
                preset_brand
            } else if self.dark {
                0x8cc8ff
            } else {
                0x0057b8
            })
            .into()
        });
        let focus = if self.high_contrast {
            let surfaces = [surface, surface_overlay, surface_muted];
            if surfaces
                .into_iter()
                .all(|bg| SemanticColors::contrast_ratio(preferred_focus, bg) >= 3.)
            {
                preferred_focus
            } else {
                // Pick the fallback with the better worst-case contrast across
                // the theme's surfaces, including a host-supplied base surface.
                let worst = |ink| {
                    surfaces
                        .into_iter()
                        .map(|bg| SemanticColors::contrast_ratio(ink, bg))
                        .fold(f32::INFINITY, f32::min)
                };
                let black = rgb(0).into();
                let white = rgb(WHITE).into();
                if worst(white) > worst(black) {
                    white
                } else {
                    black
                }
            }
        } else {
            preferred_focus
        };
        let (disabled_text, disabled_fill) = self.disabled_colors.unwrap_or_else(|| {
            (
                rgb(self.disabled_text()).into(),
                rgb(self.fill(Fill::Light)).into(),
            )
        });
        let feedback = |override_color: Option<Hsla>, base: u32| {
            override_color.unwrap_or_else(|| {
                rgb(if self.high_contrast {
                    mix(base, 0, 30)
                } else {
                    base
                })
                .into()
            })
        };
        SemanticColors {
            brand,
            on_brand,
            focus,
            surface,
            surface_overlay,
            surface_muted,
            inactive_accent: rgb(self.border(false)).into(),
            inactive_on_accent: text_primary,
            inverse_surface: rgb(if self.dark {
                if self.high_contrast { WHITE } else { 0xe5eaf3 }
            } else if self.high_contrast {
                0
            } else {
                0x303133
            })
            .into(),
            inverse_text: rgb(if self.dark {
                if self.high_contrast { 0 } else { 0x141414 }
            } else {
                WHITE
            })
            .into(),
            text_primary,
            text_regular,
            text_secondary,
            text_placeholder,
            text_disabled: disabled_text,
            disabled_fill,
            border,
            border_light,
            success: feedback(self.success_color, SUCCESS),
            warning: feedback(self.warning_color, WARNING),
            danger: feedback(self.danger_color, DANGER),
            info: feedback(self.info_color, INFO),
            high_contrast: self.high_contrast,
            dark: self.dark,
        }
    }

    pub(crate) fn background(&self) -> u32 {
        if self.dark { DARK_BACKGROUND } else { WHITE }
    }

    pub(crate) fn control_background(&self) -> u32 {
        self.control_color
            .map(SemanticColors::to_u32)
            .unwrap_or_else(|| {
                if self.dark {
                    self.fill(Fill::Light)
                } else {
                    self.background()
                }
            })
    }

    /// Theme Chalk `--el-bg-color-overlay` (not the translucent modal overlay).
    pub(crate) fn overlay_background(&self) -> u32 {
        if self.dark { 0x1d1e1f } else { WHITE }
    }

    /// Theme Chalk `--el-disabled-text-color`, which aliases placeholder text.
    pub(crate) fn disabled_text(&self) -> u32 {
        if self.dark {
            mix(self.background(), DARK_TEXT_BASE, 55)
        } else {
            0xa8abb2
        }
    }

    /// Desktop floating-menu elevation, layered like a native popover instead
    /// of the CSS `--el-box-shadow-light` halo: a hairline edge ring, a tight
    /// contact shadow, and a downward ambient shadow.
    pub(crate) fn overlay_shadow(&self) -> Vec<BoxShadow> {
        let edge = Hsla::from(rgb(if self.dark { WHITE } else { 0 })).opacity(if self.dark {
            0.10
        } else {
            0.06
        });
        let contact = Hsla::from(rgb(0)).opacity(if self.dark { 0.45 } else { 0.10 });
        let ambient = Hsla::from(rgb(0)).opacity(if self.dark { 0.55 } else { 0.16 });
        let layer = |color: Hsla, offset_y: f32, blur: f32, spread: f32| BoxShadow {
            color,
            offset: point(px(0.), px(offset_y)),
            blur_radius: px(blur),
            spread_radius: px(spread),
            inset: false,
        };
        vec![
            layer(edge, 0., 0., 0.5),
            layer(contact, 1., 3., 0.),
            layer(ambient, if self.dark { 12. } else { 10. }, 28., -2.),
        ]
    }

    /// Downward elevation for a top-attached sheet. Unlike the floating-card
    /// stack there is no upward halo: the attached edge is square and only the
    /// free bottom and sides cast a shadow.
    pub(crate) fn sheet_shadow(&self) -> Vec<BoxShadow> {
        let edge = Hsla::from(rgb(if self.dark { WHITE } else { 0 })).opacity(if self.dark {
            0.12
        } else {
            0.08
        });
        let contact = Hsla::from(rgb(0)).opacity(if self.dark { 0.42 } else { 0.10 });
        let ambient = Hsla::from(rgb(0)).opacity(if self.dark { 0.50 } else { 0.14 });
        let layer = |color: Hsla, offset_y: f32, blur: f32, spread: f32| BoxShadow {
            color,
            offset: point(px(0.), px(offset_y)),
            blur_radius: px(blur),
            spread_radius: px(spread),
            inset: false,
        };
        vec![
            layer(edge, 0., 0., 0.5),
            layer(contact, 2., 8., 0.),
            layer(ambient, 10., 28., -4.),
        ]
    }

    /// Theme Chalk `--el-box-shadow-light`, used by Card and other compact
    /// elevated surfaces rather than the stronger floating-menu stack.
    pub(crate) fn shadow_light(&self) -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: Hsla::from(rgb(0)).opacity(if self.dark { 0.72 } else { 0.12 }),
            offset: point(px(0.), px(0.)),
            blur_radius: px(12.),
            spread_radius: px(0.),
            inset: false,
        }]
    }

    /// Theme Chalk `--el-mask-color` and `--el-mask-color-extra-light`.
    pub(crate) fn mask(&self, shade: Mask) -> Hsla {
        let opacity = match shade {
            Mask::Base if self.dark => 0.8,
            Mask::Base => 0.9,
            Mask::ExtraLight => 0.3,
        };
        Hsla::from(rgb(if self.dark { 0 } else { WHITE })).opacity(opacity)
    }

    /// Theme Chalk `--el-overlay-color-lighter`: the default modal scrim.
    pub(crate) fn modal_mask() -> Hsla {
        Hsla::from(rgb(0)).opacity(0.5)
    }

    /// A sheet dims the parent window just enough to separate the transient
    /// task from editable content. The web modal scrim at 50% reads as a page
    /// takeover, not as a window-attached sheet.
    pub(crate) fn sheet_mask(&self) -> Hsla {
        Hsla::from(rgb(0)).opacity(if self.dark { 0.42 } else { 0.16 })
    }

    pub(crate) fn motion_reduced(cx: &App) -> bool {
        cx.reduce_motion() || Self::current(cx).reduced_motion
    }

    pub(crate) fn regular_text(&self) -> u32 {
        if self.dark {
            mix(self.background(), DARK_TEXT_BASE, 85)
        } else {
            0x606266
        }
    }

    pub(crate) fn secondary_text(&self) -> u32 {
        if self.dark {
            mix(self.background(), DARK_TEXT_BASE, 65)
        } else {
            0x909399
        }
    }

    pub(crate) fn primary_text(&self) -> u32 {
        if self.dark {
            mix(self.background(), DARK_TEXT_BASE, 95)
        } else {
            0x303133
        }
    }

    pub(crate) fn border(&self, light: bool) -> u32 {
        if self.dark {
            mix(self.background(), 0xf5f8ff, if light { 20 } else { 25 })
        } else if light {
            0xe4e7ed
        } else {
            0xdcdfe6
        }
    }
    /// `--el-border-color-lighter`, used by Table dividers.
    pub(crate) fn border_lighter(&self) -> u32 {
        if self.dark {
            mix(self.background(), 0xf5f8ff, 15)
        } else {
            0xebeef5
        }
    }

    pub(crate) fn fill(&self, shade: Fill) -> u32 {
        if self.dark {
            mix(
                self.background(),
                0xfafcff,
                match shade {
                    Fill::Light => 8,
                    Fill::Lighter => 4,
                    Fill::ExtraLight => 6,
                    Fill::Base => 12,
                    Fill::Dark => 16,
                },
            )
        } else {
            match shade {
                Fill::Light => 0xf5f7fa,
                Fill::Lighter => 0xfafafa,
                Fill::ExtraLight => 0xfafcff,
                Fill::Base => 0xf0f2f5,
                Fill::Dark => 0xebedf0,
            }
        }
    }

    pub(crate) fn tint(&self, base: u32, level: u32) -> u32 {
        mix(base, self.background(), level * 10)
    }

    /// Picks the higher-contrast white/black foreground for an arbitrary accent.
    pub(crate) fn contrast_text(base: u32) -> u32 {
        let r = (base >> 16) & 0xff;
        let g = (base >> 8) & 0xff;
        let b = base & 0xff;
        if 299 * r + 587 * g + 114 * b < 128_000 {
            WHITE
        } else {
            0
        }
    }

    pub(crate) fn shade(&self, base: u32) -> u32 {
        mix(base, if self.dark { WHITE } else { 0 }, 20)
    }
}

struct DefaultFont {
    preset: PlatformPreset,
    family: Option<SharedString>,
}
impl Global for DefaultFont {}

pub(crate) enum Mask {
    Base,
    ExtraLight,
}

pub(crate) enum Fill {
    Light,
    Lighter,
    /// `--el-fill-color-extra-light` (#fafcff), used by checked disabled inputs.
    ExtraLight,
    Base,
    Dark,
}

pub(crate) const WHITE: u32 = 0xffffff;
#[allow(dead_code)]
pub(crate) const PRIMARY: u32 = 0x409eff;
pub(crate) const SUCCESS: u32 = 0x67c23a;
pub(crate) const WARNING: u32 = 0xe6a23c;
pub(crate) const DANGER: u32 = 0xf56c6c;
pub(crate) const INFO: u32 = 0x909399;
pub(crate) const DARK_BACKGROUND: u32 = 0x141414;
const DARK_TEXT_BASE: u32 = 0xf0f5ff;

/// Shared Theme Chalk defaults. Component-specific recipes still follow
/// their own maps rather than equating every `small` preset.
pub mod tokens {
    /// Desktop control heights. Apple's desktop guidance uses a 28 pt default
    /// control with a 20 pt minimum; KDE Breeze tool buttons and inputs sit at
    /// 28 px as well.
    pub mod control_height {
        pub const SMALL: f32 = 24.;
        pub const DEFAULT: f32 = 32.;
        pub const LARGE: f32 = 40.;
    }

    /// Element Plus Space `SIZE_MAP` with an extra 4 px desktop "tiny" step.
    pub mod spacing {
        pub const TINY: f32 = 4.;
        pub const SMALL: f32 = 8.;
        pub const DEFAULT: f32 = 12.;
        pub const LARGE: f32 = 16.;
    }

    /// Shared fallback radii on the desktop 4 px grid. Platform presets
    /// override these through resolved theme tokens.
    pub mod radius {
        pub const SMALL: f32 = 4.;
        pub const BASE: f32 = 4.;
        /// Bottom corners of a top-attached sheet. The top edge stays square
        /// because it meets the window chrome.
        pub const SHEET: f32 = 12.;
        /// Client-decorated window corner radius, shared by the window surface
        /// and its titlebar.
        pub const WINDOW: f32 = 10.;
        /// Upstream `round`; used by Button. There is no global `large` key.
        pub const ROUND: f32 = 20.;

        /// Fully rounds the ends using the shorter outer edge; equivalent to
        /// the oversized CSS radius used by components such as rounded Tag.
        pub fn capsule(width: f32, height: f32) -> f32 {
            width.min(height).max(0.) / 2.
        }
    }

    /// Theme Chalk `$border-width`.
    pub const BORDER_WIDTH: f32 = 1.;

    /// Theme Chalk `--el-font-weight-primary` (500).
    pub const FONT_WEIGHT_PRIMARY: gpui::FontWeight = gpui::FontWeight::MEDIUM;

    /// Desktop type scale. macOS body text is 13 pt and KDE's default font is
    /// a 10 pt face (~13 px), so `BASE` is the regular UI size.
    pub mod font_size {
        pub const EXTRA_SMALL: f32 = 11.;
        pub const SMALL: f32 = 12.;
        pub const BASE: f32 = 13.;
        pub const MEDIUM: f32 = 15.;
        pub const LARGE: f32 = 17.;
        pub const EXTRA_LARGE: f32 = 20.;
    }

    /// Sheet chrome. Native sheets use a compact title row and a dedicated
    /// action bar instead of the web dialog's title/body/footer stack inside
    /// one padded card.
    pub mod sheet {
        pub const TITLE_HEIGHT: f32 = 44.;
        pub const PADDING_X: f32 = 20.;
        pub const BODY_PADDING_Y: f32 = 16.;
        pub const FOOTER_PADDING_Y: f32 = 12.;
        pub const DEFAULT_WIDTH: f32 = 560.;
    }

    /// Custom titlebar metrics. Windows and KDE window buttons are 35–46 px
    /// wide; this keeps a compact 40 px bar with 35 px controls.
    pub mod titlebar {
        pub const HEIGHT: f32 = 40.;
        pub const CONTROL_WIDTH: f32 = 35.;
        /// Gap from slot content to the window edge or adjacent controls.
        pub const PADDING_X: f32 = 16.;
        /// Fallback right edge of the native macOS traffic-light group.
        pub const MACOS_CONTROLS_INSET: f32 = 80.;
    }
}

/// Native order within GPUI deferred drawing, not the CSS `z-index` scale.
/// Local overlays such as Loading remain in their own element tree.
pub(crate) fn popup_priority(depth: usize) -> usize {
    const POPPER: usize = 10;
    POPPER + depth.min(100)
}

// Theme Chalk mixes opaque sRGB channels, rounded once at the end.
pub(crate) fn mix(base: u32, target: u32, weight: u32) -> u32 {
    let channel = |shift: u32| {
        ((((base >> shift) & 0xff_u32) * (100 - weight)
            + ((target >> shift) & 0xff_u32) * weight
            + 50)
            / 100)
            << shift
    };
    channel(16) | channel(8) | channel(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn current_exposes_the_configured_theme_to_the_host(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            Theme::dark().brand_color(rgb(0x123456)).set(cx);
            let theme = Theme::current(cx);
            assert!(theme.dark);
            assert_eq!(theme.colors().brand, rgb(0x123456).into());
        });
    }

    #[test]
    fn corner_roles_preserve_defaults_and_reject_invalid_overrides() {
        for theme in [Theme::light(), Theme::dark()] {
            assert_eq!(theme.corner_radii, CornerRadii::default());
            let window_radius = theme.window_radius;
            let theme = theme.corner_radii(CornerRadii {
                small_control: Some(4.),
                control: Some(8.),
                panel: Some(16.),
                menu: Some(0.),
            });
            assert_eq!(theme.corner_radii.for_control(true), Some(4.));
            assert_eq!(theme.corner_radii.for_control(false), Some(8.));
            assert_eq!(theme.corner_radii.panel(), Some(16.));
            assert_eq!(theme.corner_radii.menu(), Some(0.));
            assert_eq!(theme.window_radius, window_radius);
        }
        let invalid = CornerRadii {
            small_control: Some(-1.),
            control: Some(f32::INFINITY),
            menu: Some(f32::NAN),
            ..CornerRadii::default()
        };
        assert_eq!(invalid.for_control(true), None);
        assert_eq!(invalid.for_control(false), None);
        assert_eq!(invalid.menu(), None);
    }

    #[test]
    fn semantic_roles_cover_defaults_high_contrast_and_overrides() {
        let light = Theme::light().preset(PlatformPreset::LinuxKde).colors();
        assert_eq!(light.brand, rgb(0x3daee9).into());
        assert_eq!(light.surface, rgb(WHITE).into());
        assert!(!light.high_contrast);
        // The upstream white-on-primary pair is below 3:1; that is the
        // documented baseline deviation the high-contrast path must fix.
        let baseline = SemanticColors::contrast_ratio(light.on_brand, light.brand);
        assert!(baseline < 3.0, "baseline contrast {baseline}");
        assert!(
            SemanticColors::contrast_ratio(light.inactive_on_accent, light.inactive_accent) >= 4.5,
            "inactive accent contrast"
        );

        let high = Theme::light().high_contrast(true).colors();
        assert!(high.high_contrast);
        assert!(
            SemanticColors::contrast_ratio(high.on_brand, high.brand) >= 4.5,
            "brand contrast"
        );
        assert!(
            SemanticColors::contrast_ratio(high.text_primary, high.surface) >= 7.0,
            "text contrast"
        );
        assert!(high.border != high.surface);

        let overridden = Theme::light()
            .brand_color(rgb(0x123456))
            .focus_color(rgb(0x654321))
            .surface_color(rgb(0xfafafa))
            .disabled_colors(rgb(0x888888), rgb(0xeeeeee))
            .colors();
        assert_eq!(overridden.brand, rgb(0x123456).into());
        assert_eq!(overridden.focus, rgb(0x654321).into());
        assert_eq!(overridden.surface, rgb(0xfafafa).into());
        assert_eq!(overridden.text_disabled, rgb(0x888888).into());
        assert_eq!(overridden.disabled_fill, rgb(0xeeeeee).into());

        let dark = Theme::dark().high_contrast(true).colors();
        assert!(dark.dark && dark.high_contrast);
        assert!(
            SemanticColors::contrast_ratio(dark.text_primary, dark.surface) >= 7.0,
            "dark text contrast"
        );

        for colors in [
            Theme::light().colors(),
            Theme::light().high_contrast(true).colors(),
            Theme::dark().colors(),
            Theme::dark().high_contrast(true).colors(),
        ] {
            assert!(
                SemanticColors::contrast_ratio(colors.inverse_text, colors.inverse_surface) >= 7.0,
                "inverse hint contrast"
            );
        }
    }

    #[test]
    fn high_contrast_focus_and_selected_foreground_survive_low_contrast_overrides() {
        for theme in [Theme::light(), Theme::dark()] {
            for theme in [
                theme.clone().high_contrast(true),
                theme
                    .high_contrast(true)
                    .brand_color(rgb(0xffeeaa))
                    .focus_color(rgb(0x777777)),
            ] {
                let colors = theme.colors();
                assert!(SemanticColors::contrast_ratio(colors.on_brand, colors.brand) >= 4.5);
                for bg in [colors.surface, colors.surface_overlay, colors.surface_muted] {
                    assert!(SemanticColors::contrast_ratio(colors.focus, bg) >= 3.);
                }
            }
        }
    }

    #[test]
    fn shared_layer_styles_match_theme_chalk() {
        let light = Theme::light();
        let dark = Theme::dark();
        assert_eq!(light.overlay_background(), 0xffffff);
        assert_eq!(dark.overlay_background(), 0x1d1e1f);
        assert_eq!(light.disabled_text(), 0xa8abb2);
        assert_eq!(dark.disabled_text(), 0x8d9095);
        for theme in [light, dark] {
            let shadow = theme.overlay_shadow();
            assert_eq!(shadow.len(), 3);
            // Hairline ring, contact layer, downward ambient layer.
            assert_eq!(shadow[0].spread_radius, px(0.5));
            assert_eq!(shadow[0].blur_radius, px(0.));
            assert_eq!(shadow[1].offset.y, px(1.));
            assert!(shadow[2].offset.y >= px(10.));
            assert_eq!(shadow[2].blur_radius, px(28.));
            assert_eq!(shadow.iter().filter(|s| s.inset).count(), 0);
            assert_eq!(theme.mask(Mask::ExtraLight).a, 0.3);
            let card_shadow = theme.shadow_light();
            assert_eq!(card_shadow.len(), 1);
            assert_eq!(card_shadow[0].blur_radius, px(12.));
            assert_eq!(card_shadow[0].offset, point(px(0.), px(0.)));
            assert!(!card_shadow[0].inset);
        }
        assert!(popup_priority(1) > popup_priority(0));
    }
    #[test]
    fn platform_presets_expose_grid_spacing_and_platform_radii() {
        for preset in [
            PlatformPreset::MacOs,
            PlatformPreset::Windows,
            PlatformPreset::LinuxKde,
            PlatformPreset::LinuxGnome,
        ] {
            let theme = Theme::light().preset(preset);
            assert_eq!(theme.spacing_tokens().tiny, 4.);
            assert_eq!(theme.spacing_tokens().small, 8.);
            assert_eq!(theme.spacing_tokens().default, 12.);
            assert_eq!(theme.spacing_tokens().large, 16.);
            assert_eq!(theme.spacing_tokens().row_gutter_x, 12.);
            assert_eq!(theme.spacing_tokens().row_gutter_y, 12.);
            assert_eq!(theme.card_tokens().body_padding_x, 16.);
            assert_eq!(theme.card_tokens().header_padding_y, 8.);
            assert_eq!(theme.dialog_tokens().body_padding_y, 16.);
            assert_eq!(theme.card_tokens().radius, theme.radii().panel);
            assert_eq!(theme.dialog_tokens().radius, theme.radii().panel);
            assert_eq!(theme.colors().brand, rgb(preset.brand(false)).into());
        }
        let mac = Theme::light().preset(PlatformPreset::MacOs);
        assert_eq!(mac.radii().control, 8.);
        assert_eq!(mac.radii().panel, 16.);
        assert_eq!(mac.radii().menu, 12.);
        assert_eq!(mac.radii().control, 8.);
        assert_eq!(mac.radii().multiline, 12.);
        assert_eq!(mac.radii().table, 12.);
        let windows = Theme::light().preset(PlatformPreset::Windows);
        assert_eq!(windows.radii().control, 4.);
        assert_eq!(windows.radii().panel, 8.);
        assert_eq!(windows.radii().menu, 8.);
        let gnome = Theme::light().preset(PlatformPreset::LinuxGnome);
        assert_eq!(gnome.radii().control, 6.);
        assert_eq!(gnome.radii().panel, 12.);
        assert_eq!(gnome.radii().menu, 12.);
    }

    #[test]
    fn platform_presets_accept_brand_spacing_radius_and_component_overrides() {
        let theme = Theme::light()
            .preset(PlatformPreset::MacOs)
            .brand_color(rgb(0x123456))
            .spacing(SpacingOverrides {
                tiny: Some(6.),
                row_gutter_y: Some(8.),
                ..Default::default()
            })
            .card(CardOverrides {
                body_padding_x: Some(20.),
                ..Default::default()
            })
            .dialog(DialogOverrides {
                footer_padding_y: Some(16.),
                ..Default::default()
            })
            .corner_radii(CornerRadii {
                control: Some(10.),
                ..Default::default()
            });
        assert_eq!(theme.colors().brand, rgb(0x123456).into());
        assert_eq!(theme.spacing_tokens().tiny, 6.);
        assert_eq!(theme.spacing_tokens().small, 8.);
        assert_eq!(theme.spacing_tokens().row_gutter_y, 8.);
        assert_eq!(theme.card_tokens().body_padding_x, 20.);
        assert_eq!(theme.dialog_tokens().footer_padding_y, 16.);
        assert_eq!(theme.radii().control, 10.);
        assert_eq!(theme.radii().panel, 16.);
    }
}

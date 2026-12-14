use std::{
    borrow::Cow,
    collections::BTreeMap,
    fmt::Write,
    hash::{DefaultHasher, Hash, Hasher},
    sync::{Arc, Mutex, OnceLock},
};

use gpui::{
    App, FontWeight, Global, Hsla, IntoElement, RenderOnce, SharedString, Window, div, prelude::*,
    px, svg,
};
use ttf_parser::OutlineBuilder;

#[cfg(feature = "icons-element-plus")]
include!(concat!(env!("OUT_DIR"), "/element_plus_icons.rs"));
#[cfg(not(feature = "icons-element-plus"))]
static ELEMENT_PLUS: &[(&str, &[u8])] = &[];

include!("icons/phosphor.rs");

fn component_icon(name: &str) -> Option<&'static [u8]> {
    COMPONENT_ICONS
        .binary_search_by_key(&name, |(key, _)| *key)
        .ok()
        .and_then(|i| COMPONENT_ICONS.get(i))
        .map(|(_, bytes)| *bytes)
}

type CustomCatalog = BTreeMap<&'static str, &'static [u8]>;
static CUSTOM_ICONS: OnceLock<CustomCatalog> = OnceLock::new();

struct FontPack {
    family: SharedString,
    glyphs: BTreeMap<&'static str, char>,
}
static CUSTOM_FONT: OnceLock<FontPack> = OnceLock::new();

static REGISTERED_FONTS: OnceLock<Mutex<BTreeMap<String, &'static [u8]>>> = OnceLock::new();
type GlyphSvgCache = BTreeMap<(String, char), Arc<[u8]>>;
static GLYPH_SVGS: OnceLock<Mutex<GlyphSvgCache>> = OnceLock::new();

fn element_plus(name: &str) -> Option<&'static [u8]> {
    ELEMENT_PLUS
        .binary_search_by_key(&name, |(key, _)| *key)
        .ok()
        .and_then(|i| ELEMENT_PLUS.get(i))
        .map(|(_, bytes)| *bytes)
}

/// Registers one application-supplied icon catalog for [`IconPack::Custom`].
///
/// The catalog is static data, so callers can point it at `include_bytes!`
/// entries from a generated bundle. Registration succeeds once per process;
/// empty names/data and duplicate names are rejected.
pub fn register_icon_pack(icons: &'static [(&'static str, &'static [u8])]) -> crate::Result<()> {
    let mut catalog = CustomCatalog::new();
    for &(name, svg) in icons {
        if name.is_empty() || svg.is_empty() {
            return Err(crate::Error::icon_pack(
                "icon names and SVG data must not be empty",
            ));
        }
        if catalog.insert(name, svg).is_some() {
            return Err(crate::Error::icon_pack(format!(
                "duplicate icon name: {name}"
            )));
        }
    }
    CUSTOM_ICONS
        .set(catalog)
        .map_err(|_| crate::Error::icon_pack("a custom icon pack is already registered"))
}

/// Registers names for an application-supplied icon font for
/// [`IconPack::CustomFont`].
///
/// `family` must match the font's internal family name, and the font must
/// already be installed or registered with [`register_icon_font`] (or the
/// `fonts` argument of [`crate::init`]). Names are normalized like SVG names,
/// so register kebab-case names such as `app-icon`. Registration succeeds once
/// per process; empty names, duplicate names, and an empty family are rejected.
pub fn register_icon_font_pack(
    family: impl Into<SharedString>,
    icons: &'static [(&'static str, char)],
) -> crate::Result<()> {
    let family = family.into();
    if family.is_empty() {
        return Err(crate::Error::icon_pack(
            "the icon font family must not be empty",
        ));
    }
    if icons.is_empty() {
        return Err(crate::Error::icon_pack(
            "the icon font pack must contain at least one icon",
        ));
    }
    let mut glyphs = BTreeMap::new();
    for &(name, glyph) in icons {
        if name.is_empty() {
            return Err(crate::Error::icon_pack("icon names must not be empty"));
        }
        if glyph == '\0' {
            return Err(crate::Error::icon_pack(format!(
                "icon {name} has an empty glyph"
            )));
        }
        if glyphs.insert(name, glyph).is_some() {
            return Err(crate::Error::icon_pack(format!(
                "duplicate icon name: {name}"
            )));
        }
    }
    CUSTOM_FONT
        .set(FontPack { family, glyphs })
        .map_err(|_| crate::Error::icon_pack("a custom icon font pack is already registered"))
}

/// Creates a named icon using the application-wide pack. Accepts Element Plus
/// component names (`ArrowDown`) and upstream kebab-case names (`arrow-down`).
pub fn el_icon(name: impl Into<SharedString>) -> Icon {
    Icon::named(name)
}

/// Creates a named icon from the bundled component pack only, ignoring the
/// application-wide pack preference. gpui-el's own components use this for
/// their built-in glyphs so their look is identical with and without the
/// `icons-element-plus` feature and regardless of any registered application
/// pack; applications use [`el_icon`] for pack-driven resolution.
pub(crate) fn el_component_icon(name: impl Into<SharedString>) -> Icon {
    Icon::with_source(Source::Component(normalized_name(name.into())))
}

fn normalized_name(name: SharedString) -> SharedString {
    if !name.bytes().any(|c| c.is_ascii_uppercase()) {
        return name;
    }
    let mut key = String::with_capacity(name.len());
    let chars: Vec<_> = name.chars().collect();
    let mut previous = None;
    for (i, &c) in chars.iter().enumerate() {
        let boundary = previous.is_some_and(|p: char| {
            p.is_ascii_lowercase()
                || p.is_ascii_digit()
                || (p.is_ascii_uppercase()
                    && chars.get(i + 1).is_some_and(char::is_ascii_lowercase))
        });
        if c.is_ascii_uppercase() && boundary {
            key.push('-');
        }
        key.push(c.to_ascii_lowercase());
        previous = Some(c);
    }
    key.into()
}

/// Default source for [`el_icon`]. The preference is scoped to the GPUI application.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum IconPack {
    /// Bundled Element Plus icons, available with the `icons-element-plus` feature.
    #[default]
    ElementPlus,
    /// Icons registered by the application with [`register_icon_pack`].
    Custom,
    /// Named glyphs registered by the application with
    /// [`register_icon_font_pack`] and rendered from an icon font.
    CustomFont,
}

impl Global for IconPack {}

impl IconPack {
    /// Sets the application-wide preference and refreshes existing windows.
    /// Bundled SVG packs need no registration; [`Self::Custom`] and
    /// [`Self::CustomFont`] need the matching registration first.
    pub fn set(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }

    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }

    /// All names in this pack, sorted alphabetically. Element Plus names are
    /// empty when the `icons-element-plus` feature is disabled; custom pack
    /// names are empty until the matching registration succeeds.
    pub fn names(self) -> Box<dyn Iterator<Item = &'static str>> {
        match self {
            Self::ElementPlus => Box::new(ELEMENT_PLUS.iter().map(|(name, _)| *name)),
            Self::Custom => Box::new(
                CUSTOM_ICONS
                    .get()
                    .into_iter()
                    .flat_map(|icons| icons.keys().copied()),
            ),
            Self::CustomFont => Box::new(
                CUSTOM_FONT
                    .get()
                    .into_iter()
                    .flat_map(|pack| pack.glyphs.keys().copied()),
            ),
        }
    }

    /// Packs in this crate carry no category metadata.
    pub fn category(self, _name: &str) -> Option<&'static str> {
        None
    }
}

/// Registers an application-supplied icon font once during GPUI startup.
/// The family passed to [`Icon::from_font`] must match the font's internal
/// name. Use [`register_icon_font_pack`] to make the same font addressable by
/// name through [`el_icon`] and [`IconPack::CustomFont`]. A rejected font is
/// reported as [`crate::Error::Font`].
pub fn register_icon_font(cx: &App, bytes: &'static [u8]) -> crate::Result<()> {
    cx.text_system()
        .add_fonts(vec![Cow::Borrowed(bytes)])
        .map_err(crate::Error::font)?;
    remember_icon_font(bytes);
    Ok(())
}

fn registered_fonts() -> &'static Mutex<BTreeMap<String, &'static [u8]>> {
    REGISTERED_FONTS.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn remember_icon_font(bytes: &'static [u8]) {
    let Ok(face) = ttf_parser::Face::parse(bytes, 0) else {
        return;
    };
    // Family, typographic family, and WWS family names are all valid ways to
    // address a font in GPUI. Keep the bytes so transformed glyphs can use
    // outlines even though GPUI's SVG renderer has a separate font database.
    let names: Vec<_> = face
        .names()
        .into_iter()
        .filter(|name| matches!(name.name_id, 1 | 16 | 21))
        .filter_map(|name| name.to_string())
        .collect();
    if names.is_empty() {
        return;
    }
    let mut fonts = registered_fonts()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for name in names {
        fonts.insert(name, bytes);
    }
}

/// Keeps startup fonts available to the transformed-glyph SVG renderer.
pub(crate) fn remember_fonts(fonts: &[&'static [u8]]) {
    for &bytes in fonts {
        remember_icon_font(bytes);
    }
}

fn registered_font_bytes(family: &str) -> Option<&'static [u8]> {
    registered_fonts()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(family)
        .copied()
}

#[derive(Clone)]
enum Source {
    Glyph(char, Option<SharedString>),
    Named(SharedString, Option<IconPack>),
    /// A name resolved from the bundled component pack only, ignoring the
    /// application-wide pack preference. Library components use this variant
    /// so their built-in glyphs never change with the `icons-element-plus`
    /// feature or a registered application pack.
    Component(SharedString),
    Svg(&'static [u8]),
}

/// A native SVG or text glyph that inherits its size and color by default.
/// A button containing only an icon should also have an accessibility label.
#[derive(Clone, IntoElement)]
#[must_use]
pub struct Icon {
    source: Source,
    size: Option<f32>,
    color: Option<Hsla>,
    spin: Option<crate::LoadingMotion>,
    spin_speed: Option<crate::MotionSpeed>,
    rotate: f32,
}

impl Icon {
    fn with_source(source: Source) -> Self {
        Self {
            source,
            size: None,
            color: None,
            spin: None,
            spin_speed: None,
            rotate: 0.,
        }
    }

    /// Creates a glyph from the inherited font and its platform fallbacks.
    pub fn new(glyph: char) -> Self {
        Self::with_source(Source::Glyph(glyph, None))
    }

    /// Creates a glyph using a registered or installed icon font.
    pub fn from_font(family: impl Into<SharedString>, glyph: char) -> Self {
        Self::with_source(Source::Glyph(glyph, Some(family.into())))
    }

    /// Resolves a kebab-case name through the application-wide pack
    /// preference, falling back to the bundled component icons and then to
    /// Element Plus for names outside the bundle. An unknown name reserves
    /// space without drawing a glyph. Library components that need a stable
    /// built-in glyph use [`el_component_icon`] instead.
    pub fn named(name: impl Into<SharedString>) -> Self {
        Self::with_source(Source::Named(normalized_name(name.into()), None))
    }

    /// Uses an upstream name in the specified pack, ignoring the app preference.
    pub fn from_pack(pack: IconPack, name: impl Into<SharedString>) -> Self {
        Self::with_source(Source::Named(normalized_name(name.into()), Some(pack)))
    }

    /// Uses embedded SVG bytes without installing an application asset source.
    pub fn from_svg(bytes: &'static [u8]) -> Self {
        Self::with_source(Source::Svg(bytes))
    }

    /// Applies the size and color unless the icon already chose its own, so
    /// embedding components can keep their defaults without overriding
    /// explicit choices.
    pub(crate) fn fallback(mut self, size: f32, color: gpui::Hsla) -> Self {
        if self.size.is_none() {
            self.size = Some(size);
        }
        if self.color.is_none() {
            self.color = Some(color);
        }
        self
    }

    /// Overrides the glyph size in logical pixels; invalid values restore inheritance.
    pub fn size(mut self, logical_px: f32) -> Self {
        self.size = (logical_px.is_finite() && logical_px > 0.).then_some(logical_px);
        self
    }

    /// Rotates SVG and font glyph icons around their center. Font glyphs are
    /// rasterized through SVG so GPUI can transform them. Honors reduced-motion
    /// settings.
    pub fn spin(mut self, motion: crate::LoadingMotion) -> Self {
        self.spin = Some(motion);
        self
    }

    /// Overrides the theme's [`MotionSpeed`](crate::MotionSpeed) for [`Self::spin`].
    pub fn spin_speed(mut self, speed: crate::MotionSpeed) -> Self {
        self.spin_speed = Some(speed);
        self
    }

    /// Rotates an SVG or font glyph clockwise around its center, in radians.
    /// Callers animate this by re-rendering with a new angle, as the menu
    /// chevron does.
    pub fn rotate(mut self, radians: f32) -> Self {
        self.rotate = if radians.is_finite() { radians } else { 0. };
        self
    }

    pub(crate) fn with_default_size(mut self, size: f32) -> Self {
        self.size.get_or_insert(size);
        self
    }

    /// Overrides only the glyph's foreground color.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}

fn resolve_named(name: &str, explicit: Option<IconPack>, cx: &App) -> Option<Source> {
    let pack = explicit.unwrap_or_else(|| IconPack::current(cx));
    // The bundled Phosphor component icons are the always-available floor:
    // apps that prefer Element Plus keep its look when the feature is on, and
    // custom packs fall back to the bundle instead of depending on it.
    let source = match pack {
        IconPack::ElementPlus => element_plus(name)
            .or_else(|| component_icon(name))
            .map(Source::Svg),
        IconPack::Custom => CUSTOM_ICONS
            .get()
            .and_then(|icons| icons.get(name).copied())
            .or_else(|| component_icon(name))
            .map(Source::Svg),
        IconPack::CustomFont => CUSTOM_FONT.get().and_then(|pack| {
            pack.glyphs
                .get(name)
                .copied()
                .map(|glyph| Source::Glyph(glyph, Some(pack.family.clone())))
                .or_else(|| component_icon(name).map(Source::Svg))
        }),
    };
    if source.is_some() {
        return source;
    }
    // Names outside the component catalog still fall back to Element Plus
    // when the bundled set is available.
    if explicit.is_none() && pack != IconPack::ElementPlus {
        return element_plus(name).map(Source::Svg);
    }
    None
}

#[derive(Default)]
struct SvgPathBuilder {
    path: String,
}

impl OutlineBuilder for SvgPathBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.path, "M {x} {y} ");
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.path, "L {x} {y} ");
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let _ = write!(self.path, "Q {x1} {y1} {x} {y} ");
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let _ = write!(self.path, "C {x1} {y1} {x2} {y2} {x} {y} ");
    }

    fn close(&mut self) {
        self.path.push_str("Z ");
    }
}

fn glyph_path_svg(bytes: &[u8], glyph: char) -> Option<Vec<u8>> {
    let face = ttf_parser::Face::parse(bytes, 0).ok()?;
    let glyph_id = face.glyph_index(glyph)?;
    let mut builder = SvgPathBuilder::default();
    let bbox = face.outline_glyph(glyph_id, &mut builder)?;
    let x_min = bbox.x_min as f32;
    let x_max = bbox.x_max as f32;
    let y_min = bbox.y_min as f32;
    let y_max = bbox.y_max as f32;
    let width = x_max - x_min;
    let height = y_max - y_min;
    if !width.is_finite() || !height.is_finite() || width <= 0. || height <= 0. {
        return None;
    }
    let scale = 100. / width.max(height);
    let x = (100. - width * scale) / 2.;
    let y = (100. - height * scale) / 2.;
    Some(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100" viewBox="0 0 100 100"><path d="{}" transform="translate({x} {y}) scale({scale} {}) translate({} {})"/></svg>"#,
            builder.path, -scale, -x_min, -y_max
        )
        .into_bytes(),
    )
}

fn xml_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

fn svg_font_family(family: &str) -> &str {
    match family {
        ".SystemUIFont" => "sans-serif",
        ".ZedSans" | "Zed Plex Sans" => "IBM Plex Sans",
        ".ZedMono" | "Zed Plex Mono" => "Lilex",
        _ => family,
    }
}

fn glyph_text_svg(glyph: char, family: &str) -> Vec<u8> {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100" viewBox="0 0 100 100"><text x="50" y="50" text-anchor="middle" dominant-baseline="central" font-family="{}" font-size="100">{}</text></svg>"#,
        xml_escape(svg_font_family(family)),
        xml_escape(&glyph.to_string())
    )
    .into_bytes()
}

fn transformed_glyph_svg(glyph: char, family: &str) -> Arc<[u8]> {
    let key = (family.to_owned(), glyph);
    let cache = GLYPH_SVGS.get_or_init(|| Mutex::new(BTreeMap::new()));
    if let Some(svg) = cache
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&key)
    {
        return Arc::clone(svg);
    }
    let svg = Arc::from(
        registered_font_bytes(family)
            .and_then(|bytes| glyph_path_svg(bytes, glyph))
            .unwrap_or_else(|| glyph_text_svg(glyph, family)),
    );
    cache
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(key, Arc::clone(&svg));
    svg
}

fn spinning_svg<D>(
    data: D,
    size: gpui::Pixels,
    color: Hsla,
    motion: crate::LoadingMotion,
    speed: crate::MotionSpeed,
) -> gpui::AnyElement
where
    D: AsRef<[u8]> + 'static,
{
    let mut hasher = DefaultHasher::new();
    data.as_ref().hash(&mut hasher);
    let key = SharedString::from(format!("__binary_svg__{}", hasher.finish()));
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| {
            if !bounds.intersects(&window.content_mask().bounds) {
                return;
            }
            let elapsed = crate::motion::animation_time(window, cx);
            let angle = std::f32::consts::TAU * motion.phase(elapsed, speed);
            let center = bounds.center();
            let scale = window.scale_factor();
            let matrix = gpui::TransformationMatrix::unit()
                .translate(center.scale(scale))
                .rotate(gpui::radians(angle))
                .translate(center.scale(-scale));
            let _ = window.paint_svg(bounds, key, Some(data.as_ref()), matrix, color, cx);
        },
    )
    .size(size)
    .flex_none()
    .into_any_element()
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inherited = window.text_style();
        let size = px(self
            .size
            .unwrap_or_else(|| f32::from(inherited.font_size.to_pixels(window.rem_size()))));
        let color = self.color.unwrap_or(inherited.color);
        let source = match self.source {
            Source::Named(name, pack) => resolve_named(&name, pack, cx),
            Source::Component(name) => component_icon(&name).map(Source::Svg),
            source => Some(source),
        };
        match source {
            Some(Source::Svg(bytes)) if self.spin.is_some() => {
                let motion = self.spin.unwrap_or_default();
                let speed = self
                    .spin_speed
                    .unwrap_or_else(|| crate::Theme::current(cx).motion_speed);
                spinning_svg(bytes, size, color, motion, speed)
            }
            Some(Source::Svg(bytes)) => svg()
                .data(bytes)
                .size(size)
                .flex_none()
                .text_color(color)
                .with_transformation(
                    gpui::Transformation::default().with_rotation(gpui::radians(self.rotate)),
                )
                .into_any_element(),
            Some(Source::Glyph(glyph, family)) => {
                let family_name = family.as_deref().unwrap_or(inherited.font_family.as_str());
                if self.spin.is_some() || self.rotate != 0. {
                    let data = transformed_glyph_svg(glyph, family_name);
                    if let Some(motion) = self.spin {
                        let speed = self
                            .spin_speed
                            .unwrap_or_else(|| crate::Theme::current(cx).motion_speed);
                        spinning_svg(data, size, color, motion, speed)
                    } else {
                        svg()
                            .data(data.as_ref())
                            .size(size)
                            .flex_none()
                            .text_color(color)
                            .with_transformation(
                                gpui::Transformation::default()
                                    .with_rotation(gpui::radians(self.rotate)),
                            )
                            .into_any_element()
                    }
                } else {
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .min_w(size)
                        .min_h(size)
                        .text_size(size)
                        .line_height(size)
                        .text_color(color)
                        .when_some(family, |el, family| {
                            el.font_family(family).font_weight(FontWeight::NORMAL)
                        })
                        .child(glyph.to_string())
                        .into_any_element()
                }
            }
            _ => div().size(size).flex_none().into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn app_preference_updates_named_icons_but_not_explicit_packs(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            assert_eq!(IconPack::current(cx), IconPack::ElementPlus);
            #[cfg(feature = "icons-element-plus")]
            {
                let is_svg = |actual, expected| {
                    matches!(actual, Some(Source::Svg(bytes)) if Some(bytes) == expected)
                };
                assert!(is_svg(
                    resolve_named("plus", None, cx),
                    element_plus("plus")
                ));
                assert!(is_svg(
                    resolve_named("close", Some(IconPack::ElementPlus), cx),
                    element_plus("close")
                ));
            }
            assert!(resolve_named("not-an-icon", None, cx).is_none());
            // Component icons resolve even without the icons-element-plus feature.
            assert!(matches!(resolve_named("plus", None, cx), Some(Source::Svg(_))));
            assert!(matches!(resolve_named("close", None, cx), Some(Source::Svg(_))));
        });
    }

    #[test]
    fn component_icons_resolve_without_element_plus() {
        assert!(!COMPONENT_ICONS.is_empty());
        let keys: Vec<&str> = COMPONENT_ICONS.iter().map(|(key, _)| *key).collect();
        let mut sorted = keys.clone();
        sorted.sort_unstable();
        assert_eq!(
            keys, sorted,
            "COMPONENT_ICONS must stay sorted for binary search"
        );
        for (key, bytes) in COMPONENT_ICONS {
            assert!(!bytes.is_empty(), "{key} bundles empty SVG data");
            assert_eq!(
                component_icon(key),
                Some(*bytes),
                "{key} cannot be resolved"
            );
            assert!(
                String::from_utf8_lossy(bytes).contains("<svg"),
                "{key} is not an SVG"
            );
        }
        assert!(component_icon("not-an-icon").is_none());
    }

    #[test]
    fn component_icons_ignore_the_pack_preference() {
        let icon = el_component_icon("ArrowDown");
        assert!(matches!(
            &icon.source,
            Source::Component(name) if name.as_ref() == "arrow-down"
        ));
        // The bundled glyph stays the Phosphor chevron even when the Element
        // Plus catalog would also answer the name.
        assert!(component_icon("arrow-down").is_some());
        #[cfg(feature = "icons-element-plus")]
        assert_ne!(component_icon("arrow-down"), element_plus("arrow-down"));
    }

    #[test]
    fn custom_pack_registers_and_resolves() {
        static CUSTOM: &[u8] =
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M0 0h24v24H0z"/></svg>"#;
        static PACK: &[(&str, &[u8])] = &[("app-icon", CUSTOM)];
        register_icon_pack(PACK).unwrap();
        assert_eq!(
            CUSTOM_ICONS
                .get()
                .and_then(|icons| icons.get("app-icon").copied()),
            Some(CUSTOM)
        );
        assert_eq!(IconPack::Custom.names().count(), 1);
        assert!(register_icon_pack(PACK).is_err());
    }

    #[gpui::test]
    fn font_pack_registers_and_resolves(cx: &mut gpui::TestAppContext) {
        static ICONS: &[(&str, char)] = &[("chat", '\u{e001}')];
        assert!(register_icon_font_pack("", ICONS).is_err());
        assert!(register_icon_font_pack("Example Icons", &[]).is_err());
        assert!(register_icon_font_pack("Example Icons", &[("", 'a')]).is_err());
        assert!(register_icon_font_pack("Example Icons", &[("chat", '\0')]).is_err());
        assert!(register_icon_font_pack("Example Icons", &[("chat", 'a'), ("chat", 'b')]).is_err());
        register_icon_font_pack("Example Icons", ICONS).unwrap();
        assert!(register_icon_font_pack("Other", ICONS).is_err());
        assert_eq!(IconPack::CustomFont.names().collect::<Vec<_>>(), ["chat"]);
        cx.update(|cx| {
            IconPack::CustomFont.set(cx);
            assert!(matches!(
                resolve_named("chat", None, cx),
                Some(Source::Glyph('\u{e001}', Some(family)))
                    if family.as_ref() == "Example Icons"
            ));
            #[cfg(feature = "icons-element-plus")]
            assert!(matches!(
                resolve_named("plus", None, cx),
                Some(Source::Svg(_))
            ));
            assert!(resolve_named("missing", Some(IconPack::CustomFont), cx).is_none());
        });
    }

    #[cfg(feature = "icons-element-plus")]
    #[test]
    fn embedded_element_plus_catalog_is_available() {
        assert_eq!(IconPack::ElementPlus.names().count(), 293);
        for name in IconPack::ElementPlus.names() {
            assert!(
                element_plus(name).is_some(),
                "SVG index cannot resolve {name}"
            );
        }
        for name in [
            "plus",
            "close",
            "search",
            "setting",
            "document-copy",
            "arrow-up",
            "arrow-down",
        ] {
            assert!(element_plus(name).is_some());
        }
    }

    #[test]
    fn explicit_size_and_color_are_independent_of_the_font() {
        let icon = Icon::from_font("Example Icons", '\u{e001}')
            .size(18.)
            .color(gpui::rgb(0x409eff));
        assert!(
            matches!(&icon.source, Source::Glyph('\u{e001}', Some(family)) if family.as_ref() == "Example Icons")
        );
        assert_eq!(icon.size, Some(18.));
        let icon = icon.size(f32::NAN);
        assert!(icon.size.is_none());
        assert!(icon.color.is_some());
    }

    #[test]
    fn glyph_text_svg_escapes_xml_and_maps_virtual_fonts() {
        let svg = String::from_utf8(glyph_text_svg('☯', ".SystemUIFont")).unwrap();
        assert!(svg.contains("font-family=\"sans-serif\""));
        assert!(svg.contains(">☯</text>"));

        let svg = String::from_utf8(glyph_text_svg('<', "A\"&<")).unwrap();
        assert!(svg.contains("font-family=\"A&quot;&amp;&lt;\""));
        assert!(svg.contains(">&lt;</text>"));
    }
}

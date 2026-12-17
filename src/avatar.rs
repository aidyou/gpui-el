//! Element Plus Avatar and AvatarGroup.
//!
//! Avatar follows the upstream 24/40/56 px size presets, circle/square shapes,
//! image/icon/character content, and image-error fallback. The native image
//! source is [`gpui::ImageSource`]; web-only `srcset` is not mapped. Resource
//! and custom image loaders report `onerror` once per source, while GPUI's
//! image fallback remains responsible for drawing the replacement.

use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    rc::Rc,
    sync::Arc,
};

use gpui::{
    AnyElement, App, ElementId, Entity, FontWeight, Hsla, ImageCacheError, ImageSource,
    ImgResourceLoader, IntoElement, ObjectFit, RenderOnce, SharedString, Window, div, img,
    prelude::*, px, rgb,
};

use crate::{Icon, Locale, PopupPlacement, Theme, TooltipEffect, el_tooltip, tokens};

/// Avatar outer size. Numeric sizes use [`Avatar::diameter`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AvatarSize {
    Small,
    #[default]
    Default,
    Large,
}

impl AvatarSize {
    fn pixels(self) -> f32 {
        match self {
            Self::Small => 24.,
            Self::Default => 40.,
            Self::Large => 56.,
        }
    }
}

/// Avatar clipping shape.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AvatarShape {
    #[default]
    Circle,
    Square,
}

/// Image object-fit behavior.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AvatarFit {
    Fill,
    Contain,
    #[default]
    Cover,
    None,
    ScaleDown,
}

impl From<AvatarFit> for ObjectFit {
    fn from(value: AvatarFit) -> Self {
        match value {
            AvatarFit::Fill => Self::Fill,
            AvatarFit::Contain => Self::Contain,
            AvatarFit::Cover => Self::Cover,
            AvatarFit::None => Self::None,
            AvatarFit::ScaleDown => Self::ScaleDown,
        }
    }
}

type ErrorHandler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Default)]
struct AvatarState {
    source_key: Option<u64>,
    failed: bool,
}

/// Creates an Avatar with a stable call-site ID.
#[track_caller]
pub fn el_avatar() -> Avatar {
    Avatar::new()
}

/// An Element Plus avatar.
///
/// Native differences: `srcset` is not mapped because GPUI accepts one
/// [`ImageSource`]. `onerror` is emitted once for resource, custom, and clipboard
/// image loaders; pre-decoded render images do not have a load failure path.
#[derive(IntoElement)]
#[must_use]
pub struct Avatar {
    id: ElementId,
    size: Option<AvatarSize>,
    diameter: Option<f32>,
    shape: Option<AvatarShape>,
    fit: AvatarFit,
    src: Option<ImageSource>,
    alt: Option<SharedString>,
    icon: Option<Icon>,
    label: Option<SharedString>,
    text: Option<SharedString>,
    content: Option<AnyElement>,
    fallback: Option<AnyElement>,
    background: Option<Hsla>,
    foreground: Option<Hsla>,
    onerror: Option<ErrorHandler>,
}

impl Default for Avatar {
    fn default() -> Self {
        Self::new()
    }
}

impl Avatar {
    /// Creates a default avatar with a stable call-site ID.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            size: None,
            diameter: None,
            shape: None,
            fit: AvatarFit::Cover,
            src: None,
            alt: None,
            icon: None,
            label: None,
            text: None,
            content: None,
            fallback: None,
            background: None,
            foreground: None,
            onerror: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = Some(size);
        self.diameter = None;
        self
    }

    /// Sets a numeric outer diameter in logical pixels.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = Some(diameter.max(1.));
        self.size = None;
        self
    }

    pub fn small(self) -> Self {
        self.size(AvatarSize::Small)
    }

    pub fn large(self) -> Self {
        self.size(AvatarSize::Large)
    }

    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = Some(shape);
        self
    }

    pub fn circle(self) -> Self {
        self.shape(AvatarShape::Circle)
    }

    pub fn square(self) -> Self {
        self.shape(AvatarShape::Square)
    }

    pub fn fit(mut self, fit: AvatarFit) -> Self {
        self.fit = fit;
        self
    }

    /// Sets the native image source. Paths, embedded resources, URIs,
    /// pre-decoded images, and custom loaders are accepted.
    pub fn src(mut self, source: impl Into<ImageSource>) -> Self {
        self.src = Some(source.into());
        self
    }

    /// Sets the image alternative text and default accessible name.
    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = Some(alt.into());
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.alt = Some(label.into());
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self.label = None;
        self.text = None;
        self.content = None;
        self
    }

    /// Sets character content, replacing any custom content.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self.text = None;
        self.content = None;
        self
    }

    /// Creates a generated character avatar from a name or arbitrary string.
    /// CJK text uses its first character; other text uses the first two ASCII
    /// letters, uppercased. The background color is derived stably from the
    /// generated characters.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self.icon = None;
        self.label = None;
        self.content = None;
        self
    }

    /// Replaces character content with custom GPUI content.
    /// Overrides the avatar surface, including the image backdrop.
    pub fn background_color(mut self, color: impl Into<Hsla>) -> Self {
        self.background = Some(color.into());
        self
    }

    /// Overrides the fallback text/icon color; defaults to a contrast color
    /// derived from the surface.
    pub fn text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.foreground = Some(color.into());
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self.label = None;
        self.text = None;
        self
    }

    /// Replaces the normal image-error fallback. Without this setter, the
    /// avatar falls back to its icon, character content, or custom content.
    pub fn fallback(mut self, fallback: impl IntoElement) -> Self {
        self.fallback = Some(fallback.into_any_element());
        self
    }

    /// Reports an image load failure once for the current source.
    pub fn onerror(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onerror = Some(Rc::new(handler));
        self
    }

    fn pixels(&self) -> f32 {
        self.diameter
            .unwrap_or_else(|| self.size.unwrap_or_default().pixels())
    }

    fn resolved_shape(&self) -> AvatarShape {
        self.shape.unwrap_or_default()
    }

    fn accessible_name(&self, locale: Locale) -> SharedString {
        self.alt
            .clone()
            .or_else(|| self.text.clone())
            .or_else(|| self.label.clone())
            .unwrap_or_else(|| locale.avatar_label().into())
    }

    fn fallback_content(&mut self, foreground: gpui::Hsla) -> AnyElement {
        if let Some(fallback) = self.fallback.take() {
            return fallback;
        }
        if let Some(icon) = self.icon.clone() {
            return div()
                .flex()
                .items_center()
                .justify_center()
                .text_color(foreground)
                .child(icon.size(18.))
                .into_any_element();
        }
        if let Some(content) = self.content.take() {
            return content;
        }
        div()
            .flex()
            .items_center()
            .justify_center()
            .text_color(foreground)
            .when_some(self.text.clone(), |el, text| {
                el.child(avatar_initials(&text))
            })
            .when_some(self.label.clone(), |el, label| el.child(label))
            .into_any_element()
    }
}

impl RenderOnce for Avatar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let colors = theme.colors();
        let diameter = self.pixels();
        let shape = self.resolved_shape();
        let radius = match shape {
            AvatarShape::Circle => diameter / 2.,
            AvatarShape::Square => theme.radii().control,
        };
        let accessible_name = self.accessible_name(locale);
        let initials = self.text.as_ref().map(|text| avatar_initials(text));
        let avatar_color = initials
            .as_ref()
            .map(|initials| auto_avatar_color(initials, &theme));
        let background: gpui::Hsla = self.background.unwrap_or_else(|| {
            avatar_color
                .map(|color| rgb(color).into())
                .unwrap_or(colors.text_disabled)
        });
        let foreground: gpui::Hsla = self.foreground.unwrap_or_else(|| {
            avatar_color
                .map(|color| rgb(avatar_foreground(color)).into())
                .unwrap_or(colors.on_brand)
        });
        let fallback = self.fallback_content(foreground);
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "avatar".into())
            .role(gpui::Role::Image)
            .aria_label(accessible_name)
            .flex_none()
            .w(px(diameter))
            .h(px(diameter))
            .rounded(px(radius))
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .text_size(px(if initials.is_some() {
                diameter * 0.42
            } else {
                tokens::font_size::BASE
            }))
            .when(initials.is_some(), |el| el.font_weight(FontWeight::BOLD))
            .text_color(foreground)
            .bg(background);

        if let Some(source) = self.src {
            let source_key = image_source_key(&source);
            let state = window.use_keyed_state(self.id.clone(), cx, |_, _| AvatarState::default());
            if state.read(cx).source_key != Some(source_key) {
                state.update(cx, |state, _| {
                    state.source_key = Some(source_key);
                    state.failed = false;
                });
            }
            let observed = observe_image(source, state.clone(), self.onerror);
            if state.read(cx).failed {
                root = root.child(fallback);
            } else {
                root = root.child(
                    img(observed)
                        .id((self.id.clone(), "image"))
                        .w_full()
                        .h_full()
                        .object_fit(self.fit.into()),
                );
            }
        } else {
            root = root.child(fallback);
        }
        root
    }
}

fn avatar_initials(text: &str) -> SharedString {
    let trimmed = text.trim();
    let Some(first) = trimmed.chars().next() else {
        return SharedString::default();
    };
    if is_cjk(first) {
        return first.to_string().into();
    }
    let mut letters = String::new();
    for character in trimmed
        .chars()
        .filter(|character| character.is_ascii_alphabetic())
    {
        letters.push(character.to_ascii_uppercase());
        if letters.len() == 2 {
            break;
        }
    }
    if letters.is_empty() {
        trimmed.chars().take(2).collect::<String>().into()
    } else {
        letters.into()
    }
}

fn is_cjk(character: char) -> bool {
    matches!(
        character as u32,
        0x3400..=0x4dbf
            | 0x4e00..=0x9fff
            | 0xf900..=0xfaff
            | 0x3040..=0x30ff
            | 0xac00..=0xd7af
    )
}

fn stable_hash(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

fn auto_avatar_color(initials: &SharedString, theme: &Theme) -> u32 {
    let colors = theme.colors();
    let palette = [
        colors.brand_u32(),
        colors.success_u32(),
        colors.info_u32(),
        colors.danger_u32(),
        colors.warning_u32(),
    ];
    let hash = stable_hash(initials.as_ref());
    let base = palette
        .get((hash as usize) % palette.len())
        .copied()
        .unwrap_or(colors.brand_u32());
    let adjust = ((hash % 21) as f32 - 10.) / 100.;
    let channel = |value: u32| (value as f32 * (1. + adjust)).round().clamp(0., 255.) as u32;
    (channel((base >> 16) & 0xff) << 16) | (channel((base >> 8) & 0xff) << 8) | channel(base & 0xff)
}

fn avatar_foreground(background: u32) -> u32 {
    let red = (background >> 16) & 0xff;
    let green = (background >> 8) & 0xff;
    let blue = background & 0xff;
    let luminance = (0.299 * red as f32 + 0.587 * green as f32 + 0.114 * blue as f32) / 255.;
    if luminance > 0.55 { 0x1f2329 } else { 0xffffff }
}

fn image_source_key(source: &ImageSource) -> u64 {
    let mut hasher = DefaultHasher::new();
    match source {
        ImageSource::Resource(resource) => {
            0_u8.hash(&mut hasher);
            resource.hash(&mut hasher);
        }
        ImageSource::Render(image) => {
            1_u8.hash(&mut hasher);
            (Arc::as_ptr(image) as usize).hash(&mut hasher);
        }
        ImageSource::Image(image) => {
            2_u8.hash(&mut hasher);
            (Arc::as_ptr(image) as usize).hash(&mut hasher);
        }
        ImageSource::Custom(loader) => {
            3_u8.hash(&mut hasher);
            (Arc::as_ptr(loader) as *const () as usize).hash(&mut hasher);
        }
    }
    hasher.finish()
}

// GPUI's ImageSource::Custom stores its loader in Arc even though window and
// view state are intentionally single-threaded here.
#[allow(clippy::arc_with_non_send_sync)]
fn observe_image(
    source: ImageSource,
    state: Entity<AvatarState>,
    onerror: Option<ErrorHandler>,
) -> ImageSource {
    match source {
        ImageSource::Resource(resource) => ImageSource::Custom(Arc::new(move |window, cx| {
            let result = window.use_asset::<ImgResourceLoader>(&resource, cx);
            report_image_result(&result, &state, onerror.as_ref(), window, cx);
            result
        })),
        ImageSource::Custom(loader) => ImageSource::Custom(Arc::new(move |window, cx| {
            let result = loader(window, cx);
            report_image_result(&result, &state, onerror.as_ref(), window, cx);
            result
        })),
        ImageSource::Render(image) => ImageSource::Render(image),
        ImageSource::Image(image) => ImageSource::Custom(Arc::new(move |window, cx| {
            let result = Some(
                image
                    .to_image_data(cx.svg_renderer())
                    .map_err(ImageCacheError::from),
            );
            report_image_result(&result, &state, onerror.as_ref(), window, cx);
            result
        })),
    }
}

fn report_image_result(
    result: &Option<Result<Arc<gpui::RenderImage>, ImageCacheError>>,
    state: &Entity<AvatarState>,
    onerror: Option<&ErrorHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    if !matches!(result, Some(Err(_))) {
        return;
    }
    let first_failure = state.update(cx, |state, _| {
        if state.failed {
            false
        } else {
            state.failed = true;
            true
        }
    });
    if first_failure {
        if let Some(handler) = onerror {
            handler(window, cx);
        }
        window.refresh();
    }
}

/// Creates an overlapping avatar group.
#[track_caller]
pub fn el_avatar_group() -> AvatarGroup {
    AvatarGroup::new()
}

/// An Element Plus avatar group with optional collapse indicator.
#[derive(IntoElement)]
#[must_use]
pub struct AvatarGroup {
    id: ElementId,
    avatars: Vec<Avatar>,
    size: Option<AvatarSize>,
    shape: Option<AvatarShape>,
    collapse: bool,
    max_collapse: usize,
    collapse_tooltip: bool,
    tooltip_effect: TooltipEffect,
    tooltip_placement: PopupPlacement,
}

impl Default for AvatarGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl AvatarGroup {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            avatars: Vec::new(),
            size: None,
            shape: None,
            collapse: false,
            max_collapse: 1,
            collapse_tooltip: false,
            tooltip_effect: TooltipEffect::Light,
            tooltip_placement: PopupPlacement::Top,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn avatar(mut self, avatar: Avatar) -> Self {
        self.avatars.push(avatar);
        self
    }

    pub fn avatars(mut self, avatars: impl IntoIterator<Item = Avatar>) -> Self {
        self.avatars.extend(avatars);
        self
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = Some(shape);
        self
    }

    pub fn collapse(mut self, collapse: bool) -> Self {
        self.collapse = collapse;
        self
    }

    pub fn max_collapse(mut self, max: usize) -> Self {
        self.max_collapse = max.max(1);
        self
    }

    pub fn collapse_tooltip(mut self, show: bool) -> Self {
        self.collapse_tooltip = show;
        self
    }

    pub fn tooltip_effect(mut self, effect: TooltipEffect) -> Self {
        self.tooltip_effect = effect;
        self
    }

    pub fn tooltip_placement(mut self, placement: PopupPlacement) -> Self {
        self.tooltip_placement = placement;
        self
    }

    fn apply_defaults(&mut self) {
        for avatar in &mut self.avatars {
            if avatar.size.is_none() && avatar.diameter.is_none() {
                avatar.size = self.size;
            }
            if avatar.shape.is_none() {
                avatar.shape = self.shape;
            }
        }
    }

    #[cfg(test)]
    fn visible_count(&self) -> usize {
        if self.collapse && self.avatars.len() > self.max_collapse {
            self.max_collapse + 1
        } else {
            self.avatars.len()
        }
    }
}

impl RenderOnce for AvatarGroup {
    fn render(mut self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.apply_defaults();
        let locale = Locale::current(cx);
        let total = self.avatars.len();
        let visible = if self.collapse {
            self.max_collapse.min(total)
        } else {
            total
        };
        let hidden = total.saturating_sub(visible);
        let mut avatars = self.avatars.into_iter();
        let mut children: Vec<AnyElement> = avatars
            .by_ref()
            .take(visible)
            .enumerate()
            .map(|(index, avatar)| {
                if index == 0 {
                    avatar.into_any_element()
                } else {
                    div().ml(px(-8.)).child(avatar).into_any_element()
                }
            })
            .collect();
        let hidden_avatars = if self.collapse_tooltip {
            avatars.collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        if hidden > 0 {
            let size = self.size.unwrap_or_default();
            let shape = self.shape.unwrap_or_default();
            let mut label = locale.avatar_collapsed(hidden);
            if self.collapse_tooltip {
                let names = hidden_avatars
                    .iter()
                    .map(|avatar| avatar.accessible_name(locale).to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                if !names.is_empty() {
                    label = format!("{label}: {names}");
                }
            }
            let indicator = Avatar::new()
                .id((self.id.clone(), "collapse"))
                .size(size)
                .shape(shape)
                .label(format!("+{hidden}"))
                .accessibility_label(label);
            let indicator = if self.collapse_tooltip {
                let content = div().flex().gap(px(8.)).children(
                    hidden_avatars
                        .into_iter()
                        .map(IntoElement::into_any_element),
                );
                el_tooltip()
                    .id((self.id.clone(), "collapse-tooltip"))
                    .child(indicator)
                    .content(content)
                    .effect(self.tooltip_effect)
                    .placement(self.tooltip_placement)
                    .into_any_element()
            } else {
                indicator.into_any_element()
            };
            children.push(div().ml(px(-8.)).child(indicator).into_any_element());
        }

        div()
            .id(self.id)
            .role(gpui::Role::Group)
            .aria_label(locale.avatar_group_label())
            .flex()
            .items_center()
            .children(children)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn surface_and_text_overrides_are_opt_in() {
        let default = super::el_avatar();
        assert!(default.background.is_none());
        assert!(default.foreground.is_none());

        let custom = super::el_avatar()
            .background_color(gpui::blue())
            .text_color(gpui::white());
        assert!(custom.background.is_some());
        assert!(custom.foreground.is_some());
    }

    use super::*;
    use std::cell::Cell;

    #[test]
    fn defaults_and_presets_match_theme_chalk() {
        let avatar = el_avatar();
        assert_eq!(avatar.pixels(), 40.);
        assert_eq!(avatar.resolved_shape(), AvatarShape::Circle);
        assert_eq!(avatar.fit, AvatarFit::Cover);
        assert_eq!(AvatarSize::Small.pixels(), 24.);
        assert_eq!(AvatarSize::Large.pixels(), 56.);
        assert_eq!(el_avatar().diameter(72.).pixels(), 72.);
        assert_eq!(el_avatar().diameter(0.).pixels(), 1.);
    }

    #[test]
    fn fluent_dimensions_do_not_reset_each_other() {
        let avatar = el_avatar()
            .label("AB")
            .large()
            .square()
            .fit(AvatarFit::Contain);
        assert_eq!(avatar.pixels(), 56.);
        assert_eq!(avatar.resolved_shape(), AvatarShape::Square);
        assert_eq!(avatar.fit, AvatarFit::Contain);
        assert_eq!(avatar.label.as_deref(), Some("AB"));
        let avatar = avatar.diameter(48.).circle();
        assert_eq!(avatar.pixels(), 48.);
        assert_eq!(avatar.resolved_shape(), AvatarShape::Circle);
    }

    #[test]
    fn accessible_name_prefers_alt_then_label_then_locale() {
        assert_eq!(
            el_avatar()
                .alt("Portrait")
                .label("AB")
                .accessible_name(Locale::English),
            "Portrait"
        );
        assert_eq!(
            el_avatar().label("AB").accessible_name(Locale::English),
            "AB"
        );
        assert_eq!(
            el_avatar().accessible_name(Locale::English),
            Locale::English.avatar_label()
        );
    }

    #[test]
    fn text_initials_follow_cjk_and_ascii_rules() {
        assert_eq!(avatar_initials("  Alice  ").as_ref(), "AL");
        assert_eq!(avatar_initials("a b").as_ref(), "AB");
        assert_eq!(avatar_initials("张三").as_ref(), "张");
        assert_eq!(avatar_initials("東京").as_ref(), "東");
        assert_eq!(avatar_initials("123").as_ref(), "12");
        assert_eq!(avatar_initials("   ").as_ref(), "");
        assert_eq!(
            el_avatar().text("Alice").accessible_name(Locale::English),
            "Alice"
        );
    }

    #[test]
    fn generated_avatar_color_is_stable_and_has_contrast() {
        let theme = Theme::light();
        let first = auto_avatar_color(&SharedString::from("AL"), &theme);
        let second = auto_avatar_color(&SharedString::from("AL"), &theme);
        assert_eq!(first, second);
        assert_eq!(first & 0xff00_0000, 0);
        assert!(matches!(avatar_foreground(first), 0xffffff | 0x1f2329));
    }

    #[test]
    fn group_defaults_do_not_override_explicit_avatar_values() {
        let mut group = el_avatar_group()
            .size(AvatarSize::Large)
            .shape(AvatarShape::Square)
            .avatars([
                el_avatar().label("inherited"),
                el_avatar().small().circle().label("explicit"),
            ]);
        group.apply_defaults();
        assert_eq!(group.avatars[0].size, Some(AvatarSize::Large));
        assert_eq!(group.avatars[0].shape, Some(AvatarShape::Square));
        assert_eq!(group.avatars[1].size, Some(AvatarSize::Small));
        assert_eq!(group.avatars[1].shape, Some(AvatarShape::Circle));
    }

    #[test]
    fn group_collapse_count_includes_the_indicator() {
        let group = el_avatar_group()
            .collapse(true)
            .max_collapse(2)
            .avatars((0..5).map(|index| el_avatar().label(format!("{index}"))));
        assert_eq!(group.visible_count(), 3);
        assert_eq!(group.avatars.len().saturating_sub(group.max_collapse), 3);
        assert_eq!(
            el_avatar_group()
                .collapse(false)
                .avatars([el_avatar(), el_avatar()])
                .visible_count(),
            2
        );
    }

    #[test]
    fn source_identity_changes_with_resource_and_loader() {
        let first = ImageSource::from("avatar-one.png");
        let second = ImageSource::from("avatar-two.png");
        assert_ne!(image_source_key(&first), image_source_key(&second));
        let loader = Arc::new(|_: &mut Window, _: &mut App| {
            Some(Err(ImageCacheError::Asset("missing".into())))
        });
        let source = ImageSource::Custom(loader.clone());
        assert_eq!(image_source_key(&source), image_source_key(&source));
        assert_ne!(
            image_source_key(&source),
            image_source_key(&ImageSource::Custom(Arc::new(
                |_: &mut Window, _: &mut App| None
            )))
        );
    }

    struct Harness {
        source: ImageSource,
        errors: Rc<Cell<usize>>,
    }

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            let errors = self.errors.clone();
            div().size_full().child(
                el_avatar()
                    .id("avatar-error")
                    .src(self.source.clone())
                    .label("Fallback")
                    .onerror(move |_, _| errors.set(errors.get() + 1)),
            )
        }
    }

    #[gpui::test]
    fn image_error_draws_fallback_and_reports_once(cx: &mut gpui::TestAppContext) {
        let errors = Rc::new(Cell::new(0));
        let source = ImageSource::Custom(Arc::new(|_: &mut Window, _: &mut App| {
            Some(Err(ImageCacheError::Asset("missing".into())))
        }));
        let (_, view) = cx.add_window_view({
            let errors = errors.clone();
            move |_, _| Harness {
                source: source.clone(),
                errors,
            }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        assert_eq!(errors.get(), 1);
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        assert_eq!(errors.get(), 1);
    }
}

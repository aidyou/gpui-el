//! Element Plus Badge.
//!
//! A small numeric, textual, or dot marker attached to arbitrary GPUI content.
//! The default geometry follows Theme Chalk: 18 px height, 6 px horizontal
//! padding, 10 px radius, and an 8 px dot. Colors resolve from the shared
//! semantic theme roles before an optional instance override.

use gpui::{
    AnyElement, App, ElementId, Hsla, IntoElement, RenderOnce, SharedString, Window, div,
    prelude::*, px, rgb,
};

use crate::{Locale, TagType, Theme, tokens};

/// Badge semantic type. This aliases the shared tag color roles so both
/// components consume exactly the same brand/feedback colors.
pub type BadgeType = TagType;

/// Numeric or textual badge value.
#[derive(Clone, Debug, PartialEq)]
pub enum BadgeValue {
    Number(f64),
    Text(SharedString),
}

impl From<usize> for BadgeValue {
    fn from(value: usize) -> Self {
        Self::Number(value as f64)
    }
}

impl From<u32> for BadgeValue {
    fn from(value: u32) -> Self {
        Self::Number(f64::from(value))
    }
}

impl From<i32> for BadgeValue {
    fn from(value: i32) -> Self {
        Self::Number(f64::from(value))
    }
}

impl From<f64> for BadgeValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<&str> for BadgeValue {
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<String> for BadgeValue {
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<SharedString> for BadgeValue {
    fn from(value: SharedString) -> Self {
        Self::Text(value)
    }
}

/// Creates a Badge with a stable call-site ID.
#[track_caller]
pub fn el_badge() -> Badge {
    Badge::new()
}

/// An Element Plus badge wrapper.
#[derive(IntoElement)]
#[must_use]
pub struct Badge {
    id: ElementId,
    child: Option<AnyElement>,
    value: Option<BadgeValue>,
    content: Option<AnyElement>,
    max: f64,
    dot: bool,
    hidden: bool,
    kind: BadgeType,
    show_zero: bool,
    color: Option<Hsla>,
    /// The separating ring; defaults to the host surface instead of the fill,
    /// so the marker keeps an outline over avatars and cards.
    ring_color: Option<Hsla>,
    offset: (f32, f32),
    inset: bool,
}

impl Default for Badge {
    fn default() -> Self {
        Self::new()
    }
}

impl Badge {
    /// Creates an empty badge wrapper.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            child: None,
            value: None,
            content: None,
            max: 99.,
            dot: false,
            hidden: false,
            kind: BadgeType::Danger,
            show_zero: true,
            color: None,
            ring_color: None,
            offset: (0., 0.),
            inset: false,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the content wrapped by the badge. Without a child, the badge is
    /// rendered inline rather than absolutely positioned.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }

    pub fn value(mut self, value: impl Into<BadgeValue>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Custom badge content. It takes precedence over the formatted value.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    pub fn kind(mut self, kind: BadgeType) -> Self {
        self.kind = kind;
        self
    }

    pub fn primary(self) -> Self {
        self.kind(BadgeType::Primary)
    }

    pub fn success(self) -> Self {
        self.kind(BadgeType::Success)
    }

    pub fn info(self) -> Self {
        self.kind(BadgeType::Info)
    }

    pub fn warning(self) -> Self {
        self.kind(BadgeType::Warning)
    }

    pub fn danger(self) -> Self {
        self.kind(BadgeType::Danger)
    }

    pub fn show_zero(mut self, show: bool) -> Self {
        self.show_zero = show;
        self
    }

    /// Overrides the badge background while preserving the semantic text
    /// foreground and border.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Overrides the separating ring for a badge on a non-default surface.
    /// The default is the host surface color, not the badge fill, so the marker
    /// stays outlined over avatars and images.
    pub fn ring_color(mut self, color: impl Into<Hsla>) -> Self {
        self.ring_color = Some(color.into());
        self
    }

    /// Keeps the top and right edges of an attached badge inside its anchor.
    /// Use for badges next to clipping boundaries; the default allows overlap.
    pub fn inset(mut self, inset: bool) -> Self {
        self.inset = inset;
        self
    }

    /// Offsets the marker from its default top-right position. Positive x
    /// moves right and positive y moves down, matching the upstream tuple.
    pub fn offset(mut self, x: f32, y: f32) -> Self {
        self.offset = (x, y);
        self
    }

    fn display_content(&self) -> Option<SharedString> {
        if self.dot {
            return None;
        }
        match &self.value {
            Some(BadgeValue::Number(value)) => {
                if *value == 0. && !self.show_zero {
                    return None;
                }
                Some(SharedString::from(if self.max < *value {
                    format!("{}+", self.max)
                } else {
                    format!("{value}")
                }))
            }
            Some(BadgeValue::Text(value)) if !value.is_empty() => Some(value.clone()),
            Some(BadgeValue::Text(_)) | None => None,
        }
    }

    fn visible(&self) -> bool {
        !self.hidden && (self.dot || self.content.is_some() || self.display_content().is_some())
    }

    fn accessible_name(&self, locale: Locale) -> SharedString {
        match self.display_content() {
            Some(value) => locale.badge_value(value.as_ref()).into(),
            None => locale.badge_label().into(),
        }
    }

    fn background(&self, theme: &Theme) -> Hsla {
        if let Some(color) = self.color {
            return color;
        }
        let colors = theme.colors();
        match self.kind {
            BadgeType::Primary => colors.brand,
            BadgeType::Success => colors.success,
            BadgeType::Info => colors.info,
            BadgeType::Warning => colors.warning,
            BadgeType::Danger => colors.danger,
        }
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let colors = theme.colors();
        let visible = self.visible();
        let accessible_name = self.accessible_name(locale);
        let display_content = self.display_content();
        let background = self.background(&theme);
        let ring = self
            .ring_color
            .unwrap_or_else(|| rgb(theme.background()).into());
        let fixed = self.child.is_some();
        let mut root = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center();

        if let Some(child) = self.child {
            root = root.child(child);
        }
        if !visible {
            return root;
        }

        let (width, height, radius, top, right) = if self.dot {
            (8., 8., 4., -4. + self.offset.1, -4. - self.offset.0)
        } else {
            (18., 18., 10., -9. + self.offset.1, -9. - self.offset.0)
        };
        let mut content = div()
            .id((self.id.clone(), "content"))
            .debug_selector(|| "badge-content".into())
            .role(gpui::Role::Label)
            .aria_label(accessible_name)
            .flex_none()
            .h(px(height))
            .min_w(px(width))
            .px(px(if self.dot { 0. } else { 6. }))
            .rounded(px(radius))
            .border_1()
            .border_color(ring)
            .bg(background)
            .text_color(colors.on_brand)
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .text_size(px(tokens::font_size::SMALL))
            .line_height(px(16.))
            .flex()
            .items_center()
            .justify_center()
            .whitespace_nowrap();
        if fixed {
            let (top, right) = if self.inset {
                (top.max(0.), right.max(0.))
            } else {
                (top, right)
            };
            content = content.absolute().top(px(top)).right(px(right));
        }
        if let Some(custom) = self.content {
            content = content.child(custom);
        } else if let Some(value) = display_content {
            content = content.child(value);
        }
        root = root.child(content);
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::rgb;

    #[test]
    fn the_separating_ring_is_independent_of_the_fill() {
        let fill = rgb(0xff4949);
        let surface = rgb(0xffffff);
        let badge = el_badge().value(3_usize).color(fill).ring_color(surface);
        assert_eq!(badge.color, Some(fill.into()));
        assert_eq!(badge.ring_color, Some(surface.into()));
        assert_ne!(badge.color, badge.ring_color);
    }

    #[test]
    fn numeric_content_applies_max_and_zero_rules() {
        assert_eq!(
            el_badge().value(5_usize).display_content().as_deref(),
            Some("5")
        );
        assert_eq!(
            el_badge()
                .value(120_u32)
                .max(99.)
                .display_content()
                .as_deref(),
            Some("99+")
        );
        assert_eq!(
            el_badge().value(0_i32).display_content().as_deref(),
            Some("0")
        );
        assert_eq!(
            el_badge().value(0_i32).show_zero(false).display_content(),
            None
        );
        assert_eq!(
            el_badge().value("New").display_content().as_deref(),
            Some("New")
        );
        assert_eq!(el_badge().value("").display_content(), None);
    }

    #[test]
    fn dot_hidden_and_custom_content_control_visibility() {
        assert!(!el_badge().visible());
        assert!(el_badge().dot(true).visible());
        assert!(!el_badge().dot(true).hidden(true).visible());
        assert!(el_badge().content(div().child("!")).visible());
        assert!(!el_badge().value(3).hidden(true).visible());
    }

    #[test]
    fn semantic_colors_and_instance_override_are_separate() {
        let theme = Theme::light();
        assert_eq!(el_badge().background(&theme), theme.colors().danger);
        assert_eq!(
            el_badge().success().background(&theme),
            theme.colors().success
        );
        assert_eq!(
            el_badge().primary().background(&theme),
            theme.colors().brand
        );
        let custom = rgb(0x626aef).into();
        assert_eq!(
            el_badge().warning().color(custom).background(&theme),
            custom
        );
    }

    #[test]
    fn fluent_settings_preserve_independent_dimensions() {
        let badge = el_badge()
            .value(7)
            .max(5.)
            .primary()
            .dot(false)
            .show_zero(false)
            .offset(4., -2.)
            .color(rgb(0x123456));
        assert_eq!(badge.kind, BadgeType::Primary);
        assert_eq!(badge.max, 5.);
        assert!(!badge.dot);
        assert!(!badge.show_zero);
        assert_eq!(badge.offset, (4., -2.));
        assert_eq!(badge.display_content().as_deref(), Some("5+"));
    }

    struct Harness;

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().flex().items_start().p(px(20.)).child(
                el_badge()
                    .id("badge-test")
                    .value(120_u32)
                    .child(div().size(px(40.)).bg(rgb(0xf0f2f5))),
            )
        }
    }

    #[gpui::test]
    fn inset_keeps_marker_inside_clipping_top_right_corner(cx: &mut gpui::TestAppContext) {
        struct Probe;
        impl gpui::Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().flex().items_start().child(
                    div()
                        .id("clip")
                        .debug_selector(|| "badge-clip".into())
                        .size(px(40.))
                        .overflow_hidden()
                        .child(el_badge().dot(true).inset(true).child(div().size(px(40.)))),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Probe);
        view.update(|window, cx| window.draw(cx).clear(cx));
        let clip = view.debug_bounds("badge-clip").unwrap();
        let badge = view.debug_bounds("badge-content").unwrap();
        assert_eq!(badge.top(), clip.top());
        assert_eq!(badge.right(), clip.right());
    }

    #[gpui::test]
    fn attached_badge_renders_with_upstream_size(cx: &mut gpui::TestAppContext) {
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        let bounds = view
            .debug_bounds("badge-content")
            .expect("badge content bounds");
        assert_eq!(bounds.size.height, px(18.));
        assert!(bounds.size.width >= px(18.));
    }
}

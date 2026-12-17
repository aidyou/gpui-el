//! Element Plus Card.
//!
//! A flexible surface with optional header and footer, a scrolling body, and
//! always/hover/never shadow modes. Geometry and colors follow Theme Chalk and
//! the shared semantic theme roles. When the body is height-limited, it owns
//! vertical scrolling; an ordinary card leaves scrolling to its container.

use gpui::{
    AnyElement, App, ElementId, Hsla, IntoElement, RenderOnce, SharedString, Window, div,
    prelude::*, px,
};

use crate::{Locale, Theme, tokens};

/// When the Card shadow is visible.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CardShadow {
    #[default]
    Always,
    /// A passive card does not react to hover. Use `Always` for a static shadow.
    Hover,
    Never,
}

/// Creates a Card with a stable call-site ID.
#[track_caller]
pub fn el_card() -> Card {
    Card::new()
}

/// An Element Plus card container.
#[derive(IntoElement)]
#[must_use]
pub struct Card {
    scrollbar_always: bool,
    id: ElementId,
    header_label: Option<SharedString>,
    header: Option<AnyElement>,
    body: Option<AnyElement>,
    footer_label: Option<SharedString>,
    footer: Option<AnyElement>,
    padding: Option<f32>,
    body_max_height: Option<f32>,
    header_divider: bool,
    shadow: CardShadow,
    background: Option<Hsla>,
    border: Option<Hsla>,
    hover_border: Option<Hsla>,
    radius: Option<f32>,
    accessibility_label: Option<SharedString>,
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl Card {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    /// Creates a default card with a stable call-site ID.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            header_label: None,
            header: None,
            body: None,
            footer_label: None,
            footer: None,
            // Resolve the 16 LP desktop padding from the active platform
            // theme; an explicit `.padding()` overrides the region insets.
            padding: None,
            body_max_height: None,
            header_divider: true,
            shadow: CardShadow::Always,
            background: None,
            border: None,
            hover_border: None,
            radius: None,
            accessibility_label: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets a text header, replacing any custom header.
    pub fn header_label(mut self, label: impl Into<SharedString>) -> Self {
        self.header_label = Some(label.into());
        self.header = None;
        self
    }

    /// Sets custom header content, replacing the text header.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self.header_label = None;
        self
    }

    /// Sets the card body. The body region is always rendered.
    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body = Some(body.into_any_element());
        self
    }

    /// Shows or hides the divider under the header.
    ///
    /// A card whose body collapses (a disclosure list, for example) should pass
    /// its expanded state here: a divider that outlives the body draws a
    /// straight line across the card's rounded bottom edge.
    pub fn header_divider(mut self, show: bool) -> Self {
        self.header_divider = show;
        self
    }

    /// Sets a text footer, replacing any custom footer.
    pub fn footer_label(mut self, label: impl Into<SharedString>) -> Self {
        self.footer_label = Some(label.into());
        self.footer = None;
        self
    }

    /// Sets custom footer content, replacing the text footer.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self.footer_label = None;
        self
    }

    /// Sets the body and horizontal header/footer padding in logical pixels.
    /// Header and footer also keep a compact 8 LP vertical inset and a 40 LP
    /// minimum height, so action rows stay denser than the body.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = (padding.is_finite() && padding >= 0.).then_some(padding);
        self
    }

    /// Caps the body height and enables internal vertical scrolling.
    pub fn body_max_height(mut self, height: f32) -> Self {
        self.body_max_height = Some(height.max(0.));
        self
    }

    /// Overrides the card surface. Hosts that group cards on an elevated page
    /// use a fill step rather than the default white surface.
    pub fn background_color(mut self, color: impl Into<Hsla>) -> Self {
        self.background = Some(color.into());
        self
    }

    /// Overrides the card border and its header/footer dividers.
    pub fn border_color(mut self, color: impl Into<Hsla>) -> Self {
        self.border = Some(color.into());
        self
    }

    /// Outlines the whole card in `color` while the pointer is over it.
    ///
    /// The border width stays 1 px, so hover never reflows the card. Use it for
    /// cards that act as one clickable row; the surface itself stays unchanged.
    pub fn hover_border_color(mut self, color: impl Into<Hsla>) -> Self {
        self.hover_border = Some(color.into());
        self
    }

    /// Overrides the card corner radius in logical pixels.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = (radius.is_finite() && radius >= 0.).then_some(radius);
        self
    }

    pub fn shadow(mut self, shadow: CardShadow) -> Self {
        self.shadow = shadow;
        self
    }

    pub fn always_shadow(self) -> Self {
        self.shadow(CardShadow::Always)
    }

    pub fn hover_shadow(self) -> Self {
        self.shadow(CardShadow::Hover)
    }

    pub fn never_shadow(self) -> Self {
        self.shadow(CardShadow::Never)
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    fn accessible_name(&self, locale: Locale) -> SharedString {
        self.accessibility_label
            .clone()
            .or_else(|| self.header_label.clone())
            .unwrap_or_else(|| locale.card_label().into())
    }
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let colors = theme.colors();
        let card_tokens = theme.card_tokens();
        let header_padding_x = self.padding.unwrap_or(card_tokens.header_padding_x);
        let body_padding_x = self.padding.unwrap_or(card_tokens.body_padding_x);
        let body_padding_y = self.padding.unwrap_or(card_tokens.body_padding_y);
        let footer_padding_x = self.padding.unwrap_or(card_tokens.footer_padding_x);
        // Header/footer are regions, not body: a smaller vertical inset keeps a
        // text title and a 32 LP action row from inflating the card.
        let region_vertical = card_tokens.header_padding_y;
        let shadow = theme.shadow_light();
        let border = self.border.unwrap_or(colors.border_light);
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "card".into())
            .role(gpui::Role::Group)
            .aria_label(self.accessible_name(locale))
            .flex()
            .flex_col()
            .rounded(px(self.radius.unwrap_or(card_tokens.radius)))
            .border_1()
            .border_color(border)
            .bg(self.background.unwrap_or(colors.surface))
            .text_color(colors.text_primary)
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .overflow_hidden();
        if let Some(hover) = self.hover_border {
            root = root.hover(move |style| style.border_color(hover));
        }
        match self.shadow {
            CardShadow::Always => root = root.shadow(shadow),
            CardShadow::Hover | CardShadow::Never => {}
        }

        let header_divider = self.header_divider;
        let header_region = move |content: AnyElement| {
            div()
                .debug_selector(|| "card-header".into())
                .px(px(header_padding_x))
                .py(px(region_vertical))
                .min_h(px(40.))
                .flex()
                .items_center()
                .when(header_divider, |region| {
                    region.border_b_1().border_color(border)
                })
                .child(content)
        };
        if let Some(header) = self.header {
            root = root.child(header_region(header));
        } else if let Some(label) = self.header_label {
            root = root.child(header_region(
                div()
                    .text_size(px(tokens::font_size::MEDIUM))
                    .line_height(px(22.))
                    .font_weight(tokens::FONT_WEIGHT_PRIMARY)
                    .child(label)
                    .into_any_element(),
            ));
        }

        let mut body = div().flex_1().px(px(body_padding_x)).py(px(body_padding_y));
        if let Some(content) = self.body {
            body = body.child(content);
        }
        root = if let Some(height) = self.body_max_height {
            root.child(
                crate::el_scrollbar()
                    .id((self.id.clone(), "body"))
                    .viewport_debug("card-body")
                    .axis(gpui::Axis::Vertical)
                    .always(self.scrollbar_always)
                    .max_height(height)
                    .child(body),
            )
        } else {
            root.child(
                body.id((self.id.clone(), "body"))
                    .debug_selector(|| "card-body".into()),
            )
        };

        if let Some(footer) = self.footer {
            root = root.child(
                div()
                    .debug_selector(|| "card-footer".into())
                    .px(px(footer_padding_x))
                    .py(px(card_tokens.footer_padding_y))
                    .min_h(px(40.))
                    .flex()
                    .items_center()
                    .border_t_1()
                    .border_color(border)
                    .child(footer),
            );
        } else if let Some(label) = self.footer_label {
            root = root.child(
                div()
                    .debug_selector(|| "card-footer".into())
                    .px(px(footer_padding_x))
                    .py(px(card_tokens.footer_padding_y))
                    .min_h(px(40.))
                    .flex()
                    .items_center()
                    .border_t_1()
                    .border_color(border)
                    .child(label),
            );
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_theme_chalk() {
        let card = el_card();
        assert!(card.padding.is_none());
        assert_eq!(card.shadow, CardShadow::Always);
        assert!(card.header.is_none());
        assert!(card.body.is_none());
        assert!(card.footer.is_none());
        assert!(card.header_divider);
    }

    #[test]
    fn header_divider_is_opt_out() {
        assert!(el_card().header_divider);
        assert!(!el_card().header_divider(false).header_divider);
    }

    #[test]
    fn hover_border_is_opt_in() {
        assert!(el_card().hover_border.is_none());
        assert!(
            el_card()
                .hover_border_color(gpui::rgb(0x409eff))
                .hover_border
                .is_some()
        );
    }

    #[test]
    fn surface_and_radius_overrides_are_opt_in() {
        let default = el_card();
        assert!(default.background.is_none());
        assert!(default.border.is_none());
        assert!(default.radius.is_none());

        let custom = el_card()
            .background_color(gpui::rgb(0xe7e7e6))
            .border_color(gpui::rgb(0xe2e2e0))
            .radius(8.);
        assert!(custom.background.is_some());
        assert!(custom.border.is_some());
        assert_eq!(custom.radius, Some(8.));
        assert_eq!(el_card().radius(-1.).radius, None);
    }

    #[gpui::test]
    fn header_stays_compact_while_the_body_keeps_its_padding(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(20.)).child(
                    el_card()
                        .id("card-density")
                        .header_label("Title")
                        .body(div().debug_selector(|| "card-content".into()).child("Body")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(600.), px(400.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let card = view.debug_bounds("card").expect("card");
        let header = view.debug_bounds("card-header").expect("card header");
        assert!(
            header.size.height >= px(38.) && header.size.height <= px(44.),
            "a text header is a compact region: {}",
            header.size.height
        );
        let content = view
            .debug_bounds("card-content")
            .expect("card body content");
        assert!(
            content.left() - card.left() >= px(16.),
            "body keeps its horizontal padding"
        );
        assert!(
            content.top() - header.bottom() >= px(16.),
            "body content starts below its own top padding"
        );
    }

    #[test]
    fn custom_regions_replace_text_without_resetting_other_dimensions() {
        let card = el_card()
            .header_label("Title")
            .header(div().child("Custom title"))
            .body(div().child("Body"))
            .footer_label("Footer")
            .footer(div().child("Custom footer"))
            .padding(12.)
            .hover_shadow();
        assert!(card.header.is_some());
        assert!(card.header_label.is_none());
        assert!(card.body.is_some());
        assert!(card.footer.is_some());
        assert!(card.footer_label.is_none());
        assert_eq!(card.padding, Some(12.));
        assert_eq!(card.shadow, CardShadow::Hover);
    }

    #[test]
    fn accessible_name_prefers_explicit_then_header_then_locale() {
        assert_eq!(
            el_card()
                .accessibility_label("Project")
                .header_label("Title")
                .accessible_name(Locale::English),
            "Project"
        );
        assert_eq!(
            el_card()
                .header_label("Title")
                .accessible_name(Locale::English),
            "Title"
        );
        assert_eq!(
            el_card().accessible_name(Locale::English),
            Locale::English.card_label()
        );
    }

    #[test]
    fn shadow_light_matches_upstream_opacity_and_blur() {
        let light = Theme::light().shadow_light();
        let dark = Theme::dark().shadow_light();
        assert_eq!(light.len(), 1);
        assert_eq!(dark.len(), 1);
        assert_eq!(light[0].color.a, 0.12);
        assert_eq!(dark[0].color.a, 0.72);
        assert_eq!(light[0].blur_radius, px(12.));
        assert_eq!(dark[0].blur_radius, px(12.));
    }

    struct Harness;

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().p(px(20.)).child(
                el_card()
                    .id("card-test")
                    .header_label("Project")
                    .body(div().child("Card body"))
                    .footer_label("Actions")
                    .body_max_height(120.),
            )
        }
    }

    #[gpui::test]
    fn only_a_height_limited_body_owns_wheel_scrolling(cx: &mut gpui::TestAppContext) {
        struct ScrollHarness(bool);
        impl gpui::Render for ScrollHarness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .id("outer-scroll")
                    .h(px(240.))
                    .overflow_y_scroll()
                    .child(
                        el_card()
                            .when(self.0, |card| card.body_max_height(100.))
                            .body(
                                div().h(px(500.)).child(
                                    div()
                                        .h(px(24.))
                                        .debug_selector(|| "card-content-start".into()),
                                ),
                            ),
                    )
                    .child(div().h(px(500.)).debug_selector(|| "after-card".into()))
            }
        }
        for limited in [false, true] {
            let (_, view) = cx.add_window_view(move |_, _| ScrollHarness(limited));
            view.update(|window, cx| window.draw(cx).clear(cx));
            let start = view.debug_bounds("card-content-start").unwrap();
            let after = view.debug_bounds("after-card").unwrap();
            for _ in 0..2 {
                view.simulate_event(gpui::ScrollEvent {
                    position: start.center(),
                    delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-600.))),
                    modifiers: Default::default(),
                    touch_phase: gpui::TouchPhase::Moved,
                    source: gpui::ScrollSource::Pointer,
                });
                view.update(|window, cx| window.draw(cx).clear(cx));
            }
            assert!(view.debug_bounds("card-content-start").unwrap().top() < start.top());
            let after_scroll = view.debug_bounds("after-card").unwrap();
            if limited {
                assert_eq!(after_scroll.top(), after.top());
            } else {
                assert!(after_scroll.top() < after.top());
            }
        }
    }

    #[gpui::test]
    fn card_regions_render_with_header_body_and_footer(cx: &mut gpui::TestAppContext) {
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("card").is_some());
        assert!(view.debug_bounds("card-header").is_some());
        assert!(view.debug_bounds("card-body").is_some());
        assert!(view.debug_bounds("card-footer").is_some());
    }
}

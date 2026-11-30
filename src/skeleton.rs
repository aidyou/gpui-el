//! Element Plus Skeleton and SkeletonItem.
//!
//! Loading placeholders use the Theme Chalk fill roles and variant geometry.
//! Animated skeletons move a restrained highlight using a monotonic clock and
//! explicit animation-frame requests; reduced motion or an inactive window
//! keeps the placeholder static.

use std::{rc::Rc, time::Instant};

use gpui::{
    AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
    relative, rgb,
};

use crate::{Locale, Theme, el_icon, tokens};

type Template = Rc<dyn Fn(usize) -> AnyElement>;

#[derive(Default)]
struct SkeletonMotion {
    started: Option<Instant>,
}

/// Skeleton item shape.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SkeletonVariant {
    Circle,
    Rect,
    H1,
    H3,
    #[default]
    Text,
    Caption,
    Paragraph,
    Image,
    Button,
}

/// Creates a Skeleton with a stable call-site ID.
#[track_caller]
pub fn el_skeleton() -> Skeleton {
    Skeleton::new()
}

/// An Element Plus skeleton loading state.
#[derive(IntoElement)]
#[must_use]
pub struct Skeleton {
    id: ElementId,
    loading: bool,
    animated: bool,
    count: usize,
    rows: usize,
    template: Option<Template>,
    content: Option<AnyElement>,
    accessibility_label: Option<SharedString>,
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

impl Skeleton {
    /// Creates a loading skeleton with one three-row template.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            loading: true,
            animated: false,
            count: 1,
            rows: 3,
            template: None,
            content: None,
            accessibility_label: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Sets the number of repeated templates, clamped to 100.
    pub fn count(mut self, count: usize) -> Self {
        self.count = count.min(100);
        self
    }

    /// Sets the default paragraph row count, clamped to 100.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.min(100);
        self
    }

    /// Sets a custom template builder. It is called once per count with a
    /// stable zero-based index.
    pub fn template(mut self, template: impl Fn(usize) -> AnyElement + 'static) -> Self {
        self.template = Some(Rc::new(template));
        self
    }

    /// Sets the real content rendered when loading is false.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    fn accessible_name(&self, locale: Locale) -> SharedString {
        self.accessibility_label
            .clone()
            .unwrap_or_else(|| locale.skeleton_loading().into())
    }

    fn default_template(&self, index: usize) -> AnyElement {
        let mut items = Vec::with_capacity(self.rows + 1);
        items.push(
            SkeletonItem::new()
                .id((self.id.clone(), format!("item-{index}-0")))
                .variant(SkeletonVariant::Paragraph)
                .animated(self.animated)
                .first(true)
                .margin_top(16.),
        );
        for row in 0..self.rows {
            items.push(
                SkeletonItem::new()
                    .id((self.id.clone(), format!("item-{index}-{}", row + 1)))
                    .variant(SkeletonVariant::Paragraph)
                    .animated(self.animated)
                    .last(row + 1 == self.rows && self.rows > 1)
                    .margin_top(16.),
            );
        }
        div().flex().flex_col().children(items).into_any_element()
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = Locale::current(cx);
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "skeleton".into())
            .w_full();
        if !self.loading {
            if let Some(content) = self.content {
                root = root.child(content);
            }
            return root;
        }
        root = root
            .role(gpui::Role::Group)
            .aria_label(self.accessible_name(locale));
        for index in 0..self.count {
            let template = match &self.template {
                Some(template) => template(index),
                None => self.default_template(index),
            };
            root = root.child(template);
        }
        root
    }
}

/// Creates a SkeletonItem with a stable call-site ID.
#[track_caller]
pub fn el_skeleton_item() -> SkeletonItem {
    SkeletonItem::new()
}

/// One Element Plus skeleton placeholder.
#[derive(IntoElement)]
#[must_use]
pub struct SkeletonItem {
    id: ElementId,
    variant: SkeletonVariant,
    animated: bool,
    first: bool,
    last: bool,
    margin_top: Option<f32>,
}

impl Default for SkeletonItem {
    fn default() -> Self {
        Self::new()
    }
}

impl SkeletonItem {
    /// Creates a text skeleton item with a stable call-site ID.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            variant: SkeletonVariant::Text,
            animated: false,
            first: false,
            last: false,
            margin_top: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn variant(mut self, variant: SkeletonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    pub(crate) fn first(mut self, first: bool) -> Self {
        self.first = first;
        self
    }

    pub(crate) fn last(mut self, last: bool) -> Self {
        self.last = last;
        self
    }

    pub fn margin_top(mut self, margin: f32) -> Self {
        self.margin_top = Some(margin.max(0.));
        self
    }

    fn metrics(&self) -> (Option<f32>, f32, f32) {
        match self.variant {
            SkeletonVariant::Circle => (Some(40.), 40., 20.),
            SkeletonVariant::Rect | SkeletonVariant::Paragraph => {
                let width = if self.variant == SkeletonVariant::Paragraph && self.first {
                    Some(0.33)
                } else if self.variant == SkeletonVariant::Paragraph && self.last {
                    Some(0.61)
                } else {
                    None
                };
                (width, 16., tokens::radius::BASE)
            }
            SkeletonVariant::H1 => (None, tokens::font_size::EXTRA_LARGE, tokens::radius::BASE),
            SkeletonVariant::H3 => (None, tokens::font_size::LARGE, tokens::radius::BASE),
            SkeletonVariant::Text => (None, tokens::font_size::SMALL, tokens::radius::BASE),
            SkeletonVariant::Caption => {
                (None, tokens::font_size::EXTRA_SMALL, tokens::radius::BASE)
            }
            SkeletonVariant::Image => (None, 160., 0.),
            SkeletonVariant::Button => (Some(64.), 40., 4.),
        }
    }
}

fn shimmer_left(phase: f32) -> f32 {
    phase * 1.4 - 0.25
}

impl RenderOnce for SkeletonItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let base: gpui::Hsla = rgb(theme.fill(crate::theme::Fill::Base)).into();
        let highlight = rgb(theme.fill(crate::theme::Fill::Dark)).opacity(0.65);
        let (width, height, radius) = self.metrics();
        let animate = self.animated && !Theme::motion_reduced(cx) && window.is_window_active();
        let phase = animate.then(|| {
            let state =
                window.use_keyed_state(self.id.clone(), cx, |_, _| SkeletonMotion::default());
            let started = state.update(cx, |state, _| {
                *state.started.get_or_insert_with(Instant::now)
            });
            window.request_animation_frame();
            (started.elapsed().as_secs_f32() / 1.4).fract()
        });
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "skeleton-item".into())
            .relative()
            .overflow_hidden()
            .h(px(height))
            .rounded(px(radius))
            .bg(base)
            .when_some(width, |el, width| el.w(relative(width)))
            .when(width.is_none(), |el| el.w_full())
            .when_some(self.margin_top, |el, margin| el.mt(px(margin)));
        if let Some(phase) = phase {
            root = root.child(
                div()
                    .absolute()
                    .left(relative(shimmer_left(phase)))
                    .w(relative(0.25))
                    .h_full()
                    .bg(highlight),
            );
        }
        if self.variant == SkeletonVariant::Image {
            root = root
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(theme.secondary_text()))
                .child(el_icon("picture").size(32.));
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn defaults_and_limits_are_bounded() {
        let skeleton = el_skeleton();
        assert!(skeleton.loading);
        assert!(!skeleton.animated);
        assert_eq!(skeleton.count, 1);
        assert_eq!(skeleton.rows, 3);
        assert_eq!(el_skeleton().count(1000).count, 100);
        assert_eq!(el_skeleton().rows(1000).rows, 100);
    }

    #[test]
    fn variant_metrics_match_theme_chalk() {
        let item = |variant| SkeletonItem::new().variant(variant);
        assert_eq!(
            item(SkeletonVariant::Circle).metrics(),
            (Some(40.), 40., 20.)
        );
        assert_eq!(
            item(SkeletonVariant::Button).metrics(),
            (Some(64.), 40., 4.)
        );
        assert_eq!(item(SkeletonVariant::Text).metrics().1, 12.);
        assert_eq!(item(SkeletonVariant::Caption).metrics().1, 11.);
        assert_eq!(item(SkeletonVariant::H1).metrics().1, 20.);
        assert_eq!(item(SkeletonVariant::H3).metrics().1, 17.);
        assert_eq!(item(SkeletonVariant::Image).metrics().1, 160.);
        assert_eq!(
            item(SkeletonVariant::Paragraph).first(true).metrics().0,
            Some(0.33)
        );
        assert_eq!(
            item(SkeletonVariant::Paragraph).last(true).metrics().0,
            Some(0.61)
        );
    }

    #[test]
    fn shimmer_stays_outside_then_crosses_the_placeholder() {
        assert_eq!(shimmer_left(0.), -0.25);
        assert!(shimmer_left(0.5) > 0. && shimmer_left(0.5) < 1.);
        assert!(shimmer_left(1.) > 1.);
    }

    struct Harness {
        calls: Rc<Cell<usize>>,
    }

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            let calls = self.calls.clone();
            div().size_full().p(px(20.)).child(
                el_skeleton()
                    .id("skeleton-test")
                    .count(3)
                    .animated(true)
                    .template(move |_| {
                        calls.set(calls.get() + 1);
                        div().h(px(16.)).bg(rgb(0xf0f2f5)).into_any_element()
                    }),
            )
        }
    }

    #[gpui::test]
    fn custom_template_runs_once_per_count_with_reduced_motion(cx: &mut gpui::TestAppContext) {
        let calls = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view({
            let calls = calls.clone();
            move |_, cx| {
                cx.set_reduce_motion(true);
                Harness { calls }
            }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        // GPUI may replay a retained view during the same test draw; every
        // replay must still invoke the template exactly once per count.
        assert!(calls.get() >= 3);
        assert_eq!(calls.get() % 3, 0);
        assert!(view.debug_bounds("skeleton").is_some());
    }
}

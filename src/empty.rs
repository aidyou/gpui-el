//! Element Plus Empty.
//!
//! A composable empty state: a native default illustration (or custom image
//! slot), a locale-aware description, and an optional action row.

use gpui::{
    AnyElement, App, ElementId, IntoElement, PathBuilder, RenderOnce, SharedString, Window, canvas,
    div, prelude::*, px, rgb,
};

use crate::{Locale, Theme, tokens};

/// An Element Plus empty state.
#[derive(IntoElement)]
#[must_use]
pub struct Empty {
    id: ElementId,
    description: Option<SharedString>,
    image: Option<AnyElement>,
    image_size: f32,
    action: Option<AnyElement>,
}

/// Creates an empty state with the locale's default description.
#[track_caller]
pub fn el_empty() -> Empty {
    Empty::new()
}

impl Empty {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            description: None,
            image: None,
            image_size: 64.,
            action: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Replaces the default description.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Supplies an illustration or icon above the description.
    pub fn image(mut self, image: impl IntoElement) -> Self {
        self.image = Some(image.into_any_element());
        self
    }

    /// The image slot's square size; 64 logical pixels by default.
    pub fn image_size(mut self, size: f32) -> Self {
        self.image_size = size.max(0.);
        self
    }

    /// Adds a row below the description (typically a button).
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl Default for Empty {
    fn default() -> Self {
        Self::new()
    }
}

fn default_illustration(theme: &Theme) -> AnyElement {
    let fill = rgb(theme.fill(crate::theme::Fill::Lighter));
    let side = rgb(theme.fill(crate::theme::Fill::Light));
    let top = rgb(theme.tint(theme.colors().brand_u32(), 9));
    let line = rgb(theme.secondary_text());
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let origin = bounds.origin;
            let scale = f32::from(bounds.size.width) / 64.;
            let point = |x: f32, y: f32| origin + gpui::point(px(x * scale), px(y * scale));
            let mut shadow = PathBuilder::fill();
            shadow.move_to(point(8., 58.));
            shadow.line_to(point(56., 58.));
            shadow.line_to(point(50., 64.));
            shadow.line_to(point(14., 64.));
            shadow.close();
            if let Ok(path) = shadow.build() {
                window.paint_path(path, fill);
            }
            let mut box_top = PathBuilder::fill();
            box_top.move_to(point(12., 28.));
            box_top.line_to(point(34., 18.));
            box_top.line_to(point(56., 28.));
            box_top.line_to(point(34., 38.));
            box_top.close();
            if let Ok(path) = box_top.build() {
                window.paint_path(path, top);
            }
            let mut box_front = PathBuilder::fill();
            box_front.move_to(point(12., 28.));
            box_front.line_to(point(34., 38.));
            box_front.line_to(point(34., 62.));
            box_front.line_to(point(12., 52.));
            box_front.close();
            if let Ok(path) = box_front.build() {
                window.paint_path(path, fill);
            }
            let mut box_side = PathBuilder::fill();
            box_side.move_to(point(34., 38.));
            box_side.line_to(point(56., 28.));
            box_side.line_to(point(56., 52.));
            box_side.line_to(point(34., 62.));
            box_side.close();
            if let Ok(path) = box_side.build() {
                window.paint_path(path, side);
            }
            let mut seam = PathBuilder::stroke(px(1.5 * scale));
            seam.move_to(point(23., 33.));
            seam.line_to(point(23., 57.));
            if let Ok(path) = seam.build() {
                window.paint_path(path, line);
            }
        },
    )
    .size_full()
    .into_any_element()
}

impl RenderOnce for Empty {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let description = self
            .description
            .unwrap_or_else(|| locale.empty_description().into());
        div()
            .id(self.id)
            .debug_selector(|| "empty".into())
            .role(gpui::Role::Group)
            .aria_label(description.clone())
            .w_full()
            .py(px(40.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .child(
                div()
                    .debug_selector(|| "empty-illustration".into())
                    .w(px(self.image_size))
                    .h(px(self.image_size))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(rgb(theme.secondary_text()))
                    .child(self.image.unwrap_or_else(|| default_illustration(&theme))),
            )
            .child(
                div()
                    .text_size(px(tokens::font_size::BASE))
                    .line_height(px(20.))
                    .text_color(rgb(theme.secondary_text()))
                    .child(description),
            )
            .when_some(self.action, |el, action| el.child(action))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn default_illustration_renders_with_accessible_description(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(el_empty().id("empty-test"))
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("empty").is_some());
        assert!(view.debug_bounds("empty-illustration").is_some());
    }

    #[test]
    fn image_and_action_are_optional() {
        let empty = el_empty().image_size(32.);
        assert!(empty.image.is_none());
        assert!(empty.action.is_none());
        assert_eq!(empty.image_size, 32.);
        let empty = el_empty().description("Nothing yet");
        assert_eq!(empty.description.as_deref(), Some("Nothing yet"));
    }
}

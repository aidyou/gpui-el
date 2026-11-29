//! Element Plus Empty.
//!
//! A composable empty state: an optional image slot, a description, and an
//! optional action row. The default description comes from the library locale
//! ("No data" / "暂无数据"); there is no bundled illustration, so hosts supply
//! an image when their product needs one.

use gpui::{
    AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
    rgb,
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

impl RenderOnce for Empty {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let description = self
            .description
            .unwrap_or_else(|| locale.empty_description().into());
        div()
            .id(self.id)
            .role(gpui::Role::Group)
            .w_full()
            .py(px(40.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .when_some(self.image, |el, image| {
                el.child(
                    div()
                        .w(px(self.image_size))
                        .h(px(self.image_size))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(rgb(theme.secondary_text()))
                        .child(image),
                )
            })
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

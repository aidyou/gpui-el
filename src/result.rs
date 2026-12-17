//! Element Plus Result.
//!
//! A centered feedback surface for success, warning, error, info, or primary
//! outcomes, with optional title, subtitle, custom icon, and extra actions.
//! The public type is named [`ResultView`] to avoid colliding with
//! [`gpui_el::Result`], the library's error-return alias.

use gpui::{
    AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
    rgb,
};

use crate::{FeedbackType, Locale, Theme, el_component_icon, tokens};

/// Result semantic type, shared with Alert, Message, and Notification.
pub type ResultType = FeedbackType;

/// Creates a Result with a stable call-site ID.
#[track_caller]
pub fn el_result() -> ResultView {
    ResultView::new()
}

/// An Element Plus result feedback surface.
#[derive(IntoElement)]
#[must_use]
pub struct ResultView {
    id: ElementId,
    kind: ResultType,
    title: Option<SharedString>,
    title_content: Option<AnyElement>,
    subtitle: Option<SharedString>,
    subtitle_content: Option<AnyElement>,
    icon: Option<AnyElement>,
    extra: Option<AnyElement>,
    accessibility_label: Option<SharedString>,
}

impl Default for ResultView {
    fn default() -> Self {
        Self::new()
    }
}

impl ResultView {
    /// Creates an info result with a stable call-site ID.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            kind: ResultType::Info,
            title: None,
            title_content: None,
            subtitle: None,
            subtitle_content: None,
            icon: None,
            extra: None,
            accessibility_label: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn kind(mut self, kind: ResultType) -> Self {
        self.kind = kind;
        self
    }

    pub fn primary(self) -> Self {
        self.kind(ResultType::Primary)
    }

    pub fn success(self) -> Self {
        self.kind(ResultType::Success)
    }

    pub fn warning(self) -> Self {
        self.kind(ResultType::Warning)
    }

    pub fn error(self) -> Self {
        self.kind(ResultType::Error)
    }

    pub fn info(self) -> Self {
        self.kind(ResultType::Info)
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self.title_content = None;
        self
    }

    pub fn title_content(mut self, title: impl IntoElement) -> Self {
        self.title_content = Some(title.into_any_element());
        self.title = None;
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self.subtitle_content = None;
        self
    }

    pub fn subtitle_content(mut self, subtitle: impl IntoElement) -> Self {
        self.subtitle_content = Some(subtitle.into_any_element());
        self.subtitle = None;
        self
    }

    /// Replaces the default semantic icon.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Adds actions or other content below the subtitle.
    pub fn extra(mut self, extra: impl IntoElement) -> Self {
        self.extra = Some(extra.into_any_element());
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    fn accessible_name(&self, locale: Locale) -> SharedString {
        self.accessibility_label
            .clone()
            .or_else(|| self.title.clone())
            .or_else(|| self.subtitle.clone())
            .unwrap_or_else(|| locale.result_label().into())
    }

    fn icon_name(&self) -> &'static str {
        match self.kind {
            ResultType::Primary | ResultType::Info => "info-filled",
            ResultType::Success => "success-filled",
            ResultType::Warning => "warning-filled",
            ResultType::Error => "circle-close-filled",
        }
    }
}

impl RenderOnce for ResultView {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let colors = theme.colors();
        let icon_color: gpui::Hsla = rgb(self.kind.color(&theme)).into();
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "result".into())
            .role(gpui::Role::Status)
            .aria_label(self.accessible_name(locale))
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_center()
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .px(px(30.))
            .py(px(40.));
        if let Some(icon) = self.icon {
            root = root.child(div().text_color(icon_color).child(icon));
        } else {
            root = root.child(
                div()
                    .text_color(icon_color)
                    .child(el_component_icon(self.icon_name()).size(64.)),
            );
        }
        if let Some(title) = self.title_content {
            root = root.child(
                div()
                    .mt(px(20.))
                    .text_size(px(tokens::font_size::EXTRA_LARGE))
                    .line_height(px(26.))
                    .text_color(colors.text_primary)
                    .child(title),
            );
        } else if let Some(title) = self.title {
            root = root.child(
                div()
                    .mt(px(20.))
                    .text_size(px(tokens::font_size::EXTRA_LARGE))
                    .line_height(px(26.))
                    .text_color(colors.text_primary)
                    .child(title),
            );
        }
        if let Some(subtitle) = self.subtitle_content {
            root = root.child(
                div()
                    .mt(px(10.))
                    .text_size(px(tokens::font_size::BASE))
                    .line_height(px(17.))
                    .text_color(colors.text_regular)
                    .child(subtitle),
            );
        } else if let Some(subtitle) = self.subtitle {
            root = root.child(
                div()
                    .mt(px(10.))
                    .text_size(px(tokens::font_size::BASE))
                    .line_height(px(17.))
                    .text_color(colors.text_regular)
                    .child(subtitle),
            );
        }
        if let Some(extra) = self.extra {
            root = root.child(div().mt(px(30.)).child(extra));
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_fluent_dimensions_are_independent() {
        let result = el_result();
        assert_eq!(result.kind, ResultType::Info);
        assert!(result.title.is_none());
        assert!(result.subtitle.is_none());
        let result = result
            .success()
            .title("Done")
            .subtitle("Saved")
            .extra(div().child("Actions"));
        assert_eq!(result.kind, ResultType::Success);
        assert_eq!(result.title.as_deref(), Some("Done"));
        assert_eq!(result.subtitle.as_deref(), Some("Saved"));
        assert!(result.extra.is_some());
    }

    #[test]
    fn icon_mapping_and_colors_follow_feedback_semantics() {
        assert_eq!(el_result().info().icon_name(), "info-filled");
        assert_eq!(el_result().primary().icon_name(), "info-filled");
        assert_eq!(el_result().success().icon_name(), "success-filled");
        assert_eq!(el_result().warning().icon_name(), "warning-filled");
        assert_eq!(el_result().error().icon_name(), "circle-close-filled");
        let theme = Theme::light();
        assert_eq!(ResultType::Success.color(&theme), 0x67c23a);
        assert_eq!(ResultType::Error.color(&theme), 0xf56c6c);
    }

    #[test]
    fn accessible_name_prefers_explicit_then_title_then_subtitle() {
        assert_eq!(
            el_result()
                .accessibility_label("Outcome")
                .title("Title")
                .subtitle("Subtitle")
                .accessible_name(Locale::English),
            "Outcome"
        );
        assert_eq!(
            el_result().title("Title").accessible_name(Locale::English),
            "Title"
        );
        assert_eq!(
            el_result()
                .subtitle("Subtitle")
                .accessible_name(Locale::English),
            "Subtitle"
        );
        assert_eq!(
            el_result().accessible_name(Locale::English),
            Locale::English.result_label()
        );
    }

    struct Harness;

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().child(
                el_result()
                    .id("result-test")
                    .success()
                    .title("Completed")
                    .subtitle("Your changes were saved.")
                    .extra(div().child("Actions")),
            )
        }
    }

    #[gpui::test]
    fn result_renders_icon_title_subtitle_and_extra(cx: &mut gpui::TestAppContext) {
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("result").is_some());
    }
}

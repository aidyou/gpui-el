//! Element Plus MessageBox equivalent built from the native Dialog.
//!
//! The host owns the `open` flag and updates it from `onconfirm`/`oncancel` or
//! `onclose`. Background clicks and Escape report cancellation through
//! `onclose`; confirmation and cancellation buttons stop at the message box.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
    rgb,
};

use crate::{Locale, Theme, el_button, el_dialog, el_icon};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Message box severity, controlling the leading icon and accent color.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MessageBoxKind {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl MessageBoxKind {
    fn icon(self) -> &'static str {
        match self {
            Self::Info => "info-filled",
            Self::Success => "success-filled",
            Self::Warning => "warning-filled",
            Self::Error => "circle-close-filled",
        }
    }
}

/// Creates a controlled confirmation message box.
#[track_caller]
pub fn el_message_box() -> MessageBox {
    MessageBox::default()
}

/// A native confirmation surface composed from [`crate::Dialog`].
#[derive(IntoElement)]
#[must_use]
pub struct MessageBox {
    id: ElementId,
    open: bool,
    title: Option<SharedString>,
    message: SharedString,
    kind: MessageBoxKind,
    confirm_text: Option<SharedString>,
    cancel_text: Option<SharedString>,
    show_cancel: bool,
    dedicated_footer: Option<AnyElement>,
    onconfirm: Option<Handler>,
    oncancel: Option<Handler>,
    onclose: Option<Handler>,
}

impl Default for MessageBox {
    fn default() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            open: false,
            title: None,
            message: SharedString::default(),
            kind: MessageBoxKind::Info,
            confirm_text: None,
            cancel_text: None,
            show_cancel: true,
            dedicated_footer: None,
            onconfirm: None,
            oncancel: None,
            onclose: None,
        }
    }
}

impl MessageBox {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = message.into();
        self
    }

    pub fn kind(mut self, kind: MessageBoxKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn confirm_text(mut self, text: impl Into<SharedString>) -> Self {
        self.confirm_text = Some(text.into());
        self
    }

    pub fn cancel_text(mut self, text: impl Into<SharedString>) -> Self {
        self.cancel_text = Some(text.into());
        self
    }

    pub fn show_cancel(mut self, show: bool) -> Self {
        self.show_cancel = show;
        self
    }

    /// Replaces the built-in confirm/cancel row.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.dedicated_footer = Some(footer.into_any_element());
        self
    }

    pub fn onconfirm(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onconfirm = Some(Rc::new(handler));
        self
    }

    pub fn oncancel(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.oncancel = Some(Rc::new(handler));
        self
    }

    /// Reports backdrop/Escape dismissal. The host decides whether to close.
    pub fn onclose(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onclose = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for MessageBox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.colors();
        let locale = Locale::current(cx);
        let accent = match self.kind {
            MessageBoxKind::Info => colors.info,
            MessageBoxKind::Success => colors.success,
            MessageBoxKind::Warning => colors.warning,
            MessageBoxKind::Error => colors.danger,
        };
        let content = div()
            .flex()
            .items_start()
            .gap(px(10.))
            .min_w_0()
            .child(el_icon(self.kind.icon()).size(20.).color(accent))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .line_height(px(22.))
                    .text_color(rgb(theme.regular_text()))
                    .child(self.message),
            );
        let footer = self.dedicated_footer.unwrap_or_else(|| {
            let confirm = self
                .confirm_text
                .unwrap_or_else(|| locale.popconfirm_confirm().into());
            let cancel = self
                .cancel_text
                .unwrap_or_else(|| locale.popconfirm_cancel().into());
            let onconfirm = self.onconfirm;
            let oncancel = self.oncancel;
            let mut row = div().flex().justify_end().gap(px(8.)).child(
                el_button()
                    .id(ElementId::NamedChild(
                        std::sync::Arc::new(self.id.clone()),
                        "confirm".into(),
                    ))
                    .primary()
                    .label(confirm)
                    .onclick(move |_, window, cx| {
                        if let Some(handler) = &onconfirm {
                            handler(window, cx);
                        }
                        cx.stop_propagation();
                    }),
            );
            if self.show_cancel {
                row = row.child(
                    el_button()
                        .id(ElementId::NamedChild(
                            std::sync::Arc::new(self.id.clone()),
                            "cancel".into(),
                        ))
                        .label(cancel)
                        .onclick(move |_, window, cx| {
                            if let Some(handler) = &oncancel {
                                handler(window, cx);
                            }
                            cx.stop_propagation();
                        }),
                );
            }
            row.into_any_element()
        });
        let close = self.onclose;
        el_dialog()
            .id(self.id.clone())
            .open(self.open)
            .width(420.)
            .show_close(false)
            .title(
                self.title
                    .unwrap_or_else(|| locale.popconfirm_confirm().into()),
            )
            .child(content)
            .footer(footer)
            .onclose(move |window, cx| {
                if let Some(handler) = &close {
                    handler(window, cx);
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_box_defaults_and_overrides_are_independent() {
        let message = el_message_box()
            .open(true)
            .kind(MessageBoxKind::Warning)
            .message("Continue?")
            .confirm_text("Go")
            .show_cancel(false);
        assert!(message.open);
        assert_eq!(message.kind, MessageBoxKind::Warning);
        assert_eq!(message.confirm_text.as_deref(), Some("Go"));
        assert!(!message.show_cancel);
    }
}

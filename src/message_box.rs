//! Element Plus MessageBox equivalent built from the native Dialog.
//!
//! The host owns the `open` flag and updates it from `onconfirm`/`oncancel` or
//! `onclose`. Background clicks and Escape report cancellation through
//! `onclose`; confirmation and cancellation buttons stop at the message box.

use std::{rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, Context, ElementId, FocusHandle, IntoElement, RenderOnce, SharedString,
    Window, WindowHandle, div, prelude::*, px, rgb,
};

use crate::{
    DialogWindowState, DialogWindowView, Locale, Result, SelectableTextWrap, Theme, el_button,
    el_component_icon, el_dialog, el_dialog_window, el_selectable_text,
};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Focus handles for the built-in action row. They are created as keyed state
/// so the confirm button can receive initial focus and the dialog can restore
/// focus predictably after closing.
struct MessageBoxFocus {
    confirm: FocusHandle,
    cancel: FocusHandle,
}

impl MessageBoxFocus {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            confirm: cx.focus_handle().tab_stop(true),
            cancel: cx.focus_handle().tab_stop(true),
        }
    }
}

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
    busy: bool,
    danger: bool,
    align_center: bool,
    reserved_right: f32,
    background: Option<gpui::Hsla>,
    radius: Option<f32>,
    inset: Option<f32>,
    chrome_inset: Option<f32>,
    backdrop_radius: Option<f32>,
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
            busy: false,
            danger: false,
            align_center: true,
            reserved_right: 0.,
            background: None,
            radius: None,
            inset: None,
            chrome_inset: None,
            backdrop_radius: None,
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

    /// Disables inline actions and dismissal while an operation is running.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Marks the built-in inline confirmation action as destructive.
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// Defaults to a vertically centered floating dialog; pass `false` for a top sheet.
    /// The centered title and message share a left edge (no leading icon);
    /// native windows are unaffected.
    pub fn align_center(mut self, align: bool) -> Self {
        self.align_center = align;
        self
    }

    /// Excludes a docked right-hand region from inline dialog placement.
    pub fn reserved_right(mut self, width: f32) -> Self {
        self.reserved_right = width.max(0.);
        self
    }

    /// Overrides the inline dialog surface color.
    pub fn background(mut self, color: impl Into<gpui::Hsla>) -> Self {
        self.background = Some(color.into());
        self
    }

    /// Overrides the inline floating dialog's corner radius.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.));
        self
    }

    /// Sets the host window shadow/client gutter forwarded to Dialog.
    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = Some(inset.max(0.));
        self
    }

    /// Reserves host-drawn chrome above the sheet.
    pub fn chrome_inset(mut self, inset: f32) -> Self {
        self.chrome_inset = Some(inset.max(0.));
        self
    }

    /// Rounds the backdrop to match a rounded host window surface.
    pub fn backdrop_radius(mut self, radius: f32) -> Self {
        self.backdrop_radius = Some(radius.max(0.));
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

    /// Opens this message box as a native [`DialogWindow`](crate::DialogWindow).
    ///
    /// The native presentation uses the platform dialog window (a sheet on
    /// macOS), the built-in Cancel/Confirm row, and the shared
    /// [`DialogWindowState`](crate::DialogWindowState) entity for its result.
    /// Escape reports through `onclose`; a custom `footer` is ignored because
    /// the native prototype owns its action row.
    pub fn open_window(
        self,
        cx: &mut App,
        parent: &Window,
    ) -> gpui::Task<Result<WindowHandle<DialogWindowView>>> {
        let locale = Locale::current(cx);
        let title = self
            .title
            .unwrap_or_else(|| locale.popconfirm_confirm().into());
        let confirm_text = self
            .confirm_text
            .unwrap_or_else(|| locale.popconfirm_confirm().into());
        let cancel_text = self
            .cancel_text
            .unwrap_or_else(|| locale.popconfirm_cancel().into());
        let state = cx.new(|_| DialogWindowState::default());
        let onconfirm = self.onconfirm;
        let oncancel = self.oncancel;
        let onclose = self.onclose;
        el_dialog_window(state)
            .title(title)
            .message(self.message)
            .confirm_text(confirm_text)
            .cancel_text(cancel_text)
            .show_cancel(self.show_cancel)
            .onconfirm(move |window, cx| {
                if let Some(handler) = &onconfirm {
                    handler(window, cx);
                }
            })
            .oncancel(move |window, cx| {
                if let Some(handler) = &oncancel {
                    handler(window, cx);
                }
            })
            .ondismiss(move |window, cx| {
                if let Some(handler) = &onclose {
                    handler(window, cx);
                }
            })
            .open(cx, parent)
    }
}

impl RenderOnce for MessageBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.colors();
        let locale = Locale::current(cx);
        let focus = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(self.id.clone()), "focus".into()),
            cx,
            MessageBoxFocus::new,
        );
        let (confirm_focus, cancel_focus) = {
            let focus = focus.read(cx);
            (focus.confirm.clone(), focus.cancel.clone())
        };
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
            .when(!self.align_center, |row| {
                row.child(el_component_icon(self.kind.icon()).size(20.).color(accent))
            })
            .child(
                div()
                    .debug_selector(|| "message-box-message".into())
                    .flex_1()
                    .min_w_0()
                    .line_height(px(22.))
                    .text_color(rgb(theme.regular_text()))
                    .child(
                        el_selectable_text(self.message)
                            .id(ElementId::NamedChild(
                                Arc::new(self.id.clone()),
                                "message".into(),
                            ))
                            .wrap(SelectableTextWrap::Wrap)
                            .text_size(crate::theme::tokens::font_size::BASE)
                            .line_height(22.)
                            .color(rgb(theme.regular_text())),
                    ),
            );
        let busy = self.busy;
        let danger = self.danger;
        let confirm_action = self.onconfirm.filter(|_| !busy);
        let cancel_action = self.oncancel;
        let footer_confirm = confirm_action.clone();
        let footer_cancel = cancel_action;
        let footer_confirm_focus = confirm_focus.clone();
        let confirm_id = ElementId::NamedChild(Arc::new(self.id.clone()), "confirm".into());
        let cancel_id = ElementId::NamedChild(Arc::new(self.id.clone()), "cancel".into());
        let show_cancel = self.show_cancel;
        let confirm_text = self
            .confirm_text
            .unwrap_or_else(|| locale.popconfirm_confirm().into());
        let cancel_text = self
            .cancel_text
            .unwrap_or_else(|| locale.popconfirm_cancel().into());
        let footer = self.dedicated_footer.unwrap_or_else(move || {
            let mut row = div()
                .flex()
                .justify_end()
                .gap(px(8.))
                .debug_selector(|| "message-box-actions".into());
            // Desktop action order: secondary/cancel on the left, the
            // default action on the right. The default action receives
            // initial focus, so Enter confirms unless the user tabs away.
            if show_cancel {
                row = row.child(
                    el_button()
                        .id(cancel_id)
                        .focus_handle(cancel_focus)
                        .label(cancel_text)
                        .disabled(busy)
                        .onclick(move |_, window, cx| {
                            if let Some(handler) = &footer_cancel {
                                handler(window, cx);
                            }
                            cx.stop_propagation();
                        }),
                );
            }
            row.child(
                el_button()
                    .id(confirm_id)
                    .focus_handle(footer_confirm_focus.clone())
                    .primary()
                    .when(danger, |button| button.danger())
                    .loading(busy)
                    .label(confirm_text)
                    .onclick(move |_, window, cx| {
                        if let Some(handler) = &footer_confirm {
                            handler(window, cx);
                        }
                        cx.stop_propagation();
                    }),
            )
            .into_any_element()
        });
        let close = self.onclose;
        let title = self
            .title
            .unwrap_or_else(|| locale.popconfirm_confirm().into());
        // Floating Dialog supplies the title/body and 16px footer gaps.
        let dialog = el_dialog()
            .id(self.id.clone())
            .open(self.open)
            .when(self.align_center, |dialog| {
                dialog.floating().align_center(true).border(true).header(
                    div()
                        .debug_selector(|| "message-box-title".into())
                        .text_size(px(crate::theme::tokens::font_size::BASE))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .truncate()
                        .child(title.clone()),
                )
            })
            .when(!self.align_center, |dialog| dialog.sheet())
            .reserved_right(self.reserved_right)
            .when_some(self.background, |dialog, color| dialog.background(color))
            .when_some(self.radius, |dialog, radius| dialog.radius(radius))
            .title_divider(false)
            .width(420.)
            .show_close(false)
            .close_on_press_escape(!busy)
            .close_on_click_modal(!busy)
            .initial_focus(confirm_focus)
            .title(title)
            .child(content)
            .footer(footer)
            .onconfirm(move |window, cx| {
                if let Some(handler) = &confirm_action {
                    handler(window, cx);
                }
            });
        let dialog = match self.inset {
            Some(inset) => dialog.inset(inset),
            None => dialog,
        };
        let dialog = match self.chrome_inset {
            Some(inset) => dialog.chrome_inset(inset),
            None => dialog,
        };
        let dialog = match self.backdrop_radius {
            Some(radius) => dialog.backdrop_radius(radius),
            None => dialog,
        };
        dialog.onclose(move |window, cx| {
            if let Some(handler) = &close {
                handler(window, cx);
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn message_box_defaults_and_overrides_are_independent() {
        let message = el_message_box()
            .open(true)
            .kind(MessageBoxKind::Warning)
            .message("Continue?")
            .confirm_text("Go")
            .show_cancel(false);
        assert!(message.align_center);
        assert!(!el_message_box().align_center(false).align_center);
        assert!(message.open);
        assert_eq!(message.kind, MessageBoxKind::Warning);
        assert_eq!(message.confirm_text.as_deref(), Some("Go"));
        assert!(!message.show_cancel);
    }

    #[gpui::test]
    fn centered_box_aligns_message_and_reserves_exact_gaps(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_message_box()
                        .id("centered-box")
                        .open(true)
                        .reserved_right(160.)
                        .title("Delete file")
                        .message("This cannot be undone."),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(480.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let panel = view.debug_bounds("dialog-panel").unwrap();
        let title = view.debug_bounds("dialog-title").unwrap();
        let message = view.debug_bounds("message-box-message").unwrap();
        let footer = view.debug_bounds("dialog-footer").unwrap();
        assert_eq!(panel.center(), gpui::point(px(320.), px(240.)));
        assert_eq!(
            message.left(),
            view.debug_bounds("message-box-title").unwrap().left()
        );
        assert_eq!(message.top() - title.bottom(), px(16.));
        let actions = view.debug_bounds("message-box-actions").unwrap();
        assert_eq!(actions.top() - message.bottom(), px(28.));
        assert!(footer.bottom() <= panel.bottom());
    }

    #[gpui::test]
    fn confirm_is_the_initial_focus_and_cancel_and_close_stay_keyboard_reachable(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Harness {
            open: bool,
            confirms: Rc<Cell<usize>>,
            cancels: Rc<Cell<usize>>,
            closes: Rc<Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let confirms = self.confirms.clone();
                let cancels = self.cancels.clone();
                let closes = self.closes.clone();
                div().size_full().child(
                    el_message_box()
                        .id("keyboard-message-box")
                        .open(self.open)
                        .title("Delete file")
                        .message(format!(
                            "{} {}",
                            "此操作无法撤销。".repeat(40),
                            "X".repeat(210)
                        ))
                        .onconfirm(move |_, _| confirms.set(confirms.get() + 1))
                        .oncancel(move |_, _| cancels.set(cancels.get() + 1))
                        .onclose(move |_, _| closes.set(closes.get() + 1)),
                )
            }
        }
        let confirms = Rc::new(Cell::new(0));
        let cancels = Rc::new(Cell::new(0));
        let closes = Rc::new(Cell::new(0));
        let (_host, view) = cx.add_window_view(|_, _| Harness {
            open: true,
            confirms: confirms.clone(),
            cancels: cancels.clone(),
            closes: closes.clone(),
        });
        let draw = |view: &mut gpui::VisualTestContext| {
            view.update(|window, cx| window.draw(cx).clear(cx))
        };
        let press = |view: &mut gpui::VisualTestContext, key: &str| {
            let keystroke = view.update(|_, cx| {
                gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap()
            });
            view.simulate_event(gpui::KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            });
            view.simulate_event(gpui::KeyUpEvent { keystroke });
        };
        view.simulate_resize(gpui::size(px(260.), px(210.)));
        draw(view);
        let body = view.debug_bounds("dialog-body").unwrap();
        let footer = view.debug_bounds("dialog-footer").unwrap();
        assert!(body.size.height > px(0.) && body.bottom() <= footer.top());
        assert!(footer.bottom() <= px(210.));
        press(view, "enter");
        assert_eq!(confirms.get(), 1, "Enter activates the default action");
        view.simulate_keystrokes("shift-tab");
        press(view, "enter");
        assert_eq!(cancels.get(), 1, "Shift+Tab reaches Cancel");
        press(view, "escape");
        assert_eq!(closes.get(), 1, "Escape dismisses through onclose");
        assert_eq!(confirms.get(), 1, "no duplicate confirm on close");
    }
}

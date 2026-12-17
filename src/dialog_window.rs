//! Native dialog windows.
//!
//! [`DialogWindow`] is the window-level counterpart to [`crate::Dialog`].
//! Instead of painting a modal overlay inside the parent view, it asks the
//! platform for a real dialog window (`WindowKind::Dialog`):
//!
//! - macOS attaches it to the active window as a sheet.
//! - Windows creates an owned popup dialog and disables the owner.
//! - X11 and Wayland mark the toplevel transient and modal to its parent.
//!
//! The operating system therefore owns the modality, focus handoff, and
//! parent dimming; the application does not paint a scrim or cover the parent
//! titlebar. This prototype keeps the existing [`crate::Dialog`] overlay intact
//! so hosts can compare both presentations.
//!
//! Data crosses the window boundary through GPUI entities, not serialization.
//! The caller creates a [`DialogWindowState`], passes it to
//! [`el_dialog_window`], and can read the resolved result after the window
//! closes. The view also accepts the same `onconfirm`/`oncancel` callbacks used
//! by message boxes, so a parent entity can update its own state directly.
//!
//! Keyboard: Escape cancels, `Cmd+Enter`/`Ctrl+Enter` confirms, and the
//! confirm action receives initial focus. Plain Enter/Space activate the
//! focused button through GPUI's native button semantics.

use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Context, ElementId, Entity, FocusHandle, IntoElement, Pixels, Render,
    ScrollHandle, SharedString, Size, TitlebarOptions, Window, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowHandle, WindowKind, WindowOptions, canvas, div, point,
    prelude::*, px, rgb, size,
};

use crate::{
    Error, Locale, Result, SelectableTextWrap, Theme, el_button, el_component_icon,
    el_selectable_text, el_titlebar, el_window_frame, tokens,
};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type Body = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type Footer = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// The result reported by a [`DialogWindow`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DialogWindowResult {
    /// The window is still open.
    #[default]
    Pending,
    /// The user activated the primary action or `Cmd/Ctrl+Enter`.
    Confirmed,
    /// The user activated Cancel or pressed Escape.
    Cancelled,
}

/// State shared by the parent view and a native dialog window.
#[derive(Debug, Default)]
pub struct DialogWindowState {
    /// Resolved outcome; the dialog sets this before the window closes.
    pub result: DialogWindowResult,
}

/// Creates a native dialog window with shared state.
#[track_caller]
pub fn el_dialog_window(state: Entity<DialogWindowState>) -> DialogWindow {
    DialogWindow::new(state)
}

/// A controlled native dialog window.
///
/// The host owns the window lifecycle by calling [`Self::open`]. The window
/// closes itself after Confirm, Cancel, or Escape; the host can still close it
/// early through the returned [`WindowHandle`].
pub struct DialogWindow {
    scrollbar_always: bool,
    state: Entity<DialogWindowState>,
    title: Option<SharedString>,
    message: SharedString,
    body: Option<Body>,
    footer: Option<Footer>,
    footer_separator: bool,
    confirm_text: Option<SharedString>,
    cancel_text: Option<SharedString>,
    show_cancel: bool,
    auto_close: bool,
    dismissible: bool,
    custom_titlebar: bool,
    titlebar_separator: Option<bool>,
    modal: bool,
    width: f32,
    height: f32,
    fit_content: bool,
    onconfirm: Option<Handler>,
    oncancel: Option<Handler>,
    ondismiss: Option<Handler>,
}

impl DialogWindow {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);

    pub fn new(state: Entity<DialogWindowState>) -> Self {
        Self {
            scrollbar_always: false,
            state,
            title: None,
            message: SharedString::default(),
            body: None,
            footer: None,
            footer_separator: true,
            confirm_text: None,
            cancel_text: None,
            show_cancel: true,
            auto_close: true,
            dismissible: true,
            custom_titlebar: true,
            titlebar_separator: None,
            modal: true,
            width: 460.,
            height: 220.,
            fit_content: false,
            onconfirm: None,
            oncancel: None,
            ondismiss: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = message.into();
        self
    }

    /// Renders custom content instead of the text message, keeping the dialog's
    /// scrollable body and standard actions. With `.modal(true)`, macOS uses the
    /// active window's native sheet path; other platforms use their dialog window.
    pub fn body<E: IntoElement>(
        mut self,
        render: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.body = Some(Rc::new(move |window, cx| {
            render(window, cx).into_any_element()
        }));
        self
    }

    /// Replaces the standard Cancel/Confirm row with host-rendered content.
    /// The footer keeps the sheet padding and background.
    pub fn footer<E: IntoElement>(
        mut self,
        render: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.footer = Some(Rc::new(move |window, cx| {
            render(window, cx).into_any_element()
        }));
        self
    }

    /// Shows the divider above the footer actions. Enabled by default for
    /// both standard and custom footers.
    pub fn footer_separator(mut self, enabled: bool) -> Self {
        self.footer_separator = enabled;
        self
    }

    /// Whether a confirm/cancel/dismiss also resolves the state and closes the
    /// window. Set `false` for asynchronous actions that keep the dialog open
    /// while the host shows progress, errors or retry controls.
    pub fn auto_close(mut self, auto_close: bool) -> Self {
        self.auto_close = auto_close;
        self
    }

    /// Whether Escape and the titlebar close control request dismissal.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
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

    /// Chooses whether the dialog window draws [`crate::TitleBar`] itself.
    ///
    /// Defaults to `true`: the window uses a transparent platform titlebar and
    /// renders the custom bar without window controls. Set it to `false` to
    /// use the platform-provided titlebar instead.
    pub fn titlebar(mut self, custom: bool) -> Self {
        self.custom_titlebar = custom;
        self
    }

    /// Overrides the divider below the custom titlebar without changing the
    /// frame or footer. By default, the titlebar follows its platform style.
    pub fn titlebar_separator(mut self, enabled: bool) -> Self {
        self.titlebar_separator = Some(enabled);
        self
    }

    /// Chooses window-modal behavior.
    ///
    /// `true` (default) uses `WindowKind::Dialog`: macOS attaches a sheet,
    /// Windows disables the owner, and X11/Wayland mark the window modal.
    /// `false` uses `WindowKind::Floating`, so the parent remains interactive
    /// while the dialog is open.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Sets the requested window content size in logical pixels.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// Fits the window height to the laid-out contents at the requested width.
    /// The requested height is used until the first layout. Content taller than
    /// the available work area scrolls while the title and actions stay visible.
    /// Off by default; intended for bodies with an intrinsic height.
    pub fn fit_content(mut self, fit: bool) -> Self {
        self.fit_content = fit;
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

    /// Runs when Escape or the platform dismisses the window. Falls back to
    /// [`Self::oncancel`] when unset.
    pub fn ondismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.ondismiss = Some(Rc::new(handler));
        self
    }

    /// Opens the dialog window and returns a task that resolves to its handle.
    ///
    /// Call this while the parent window is active: the platform uses the
    /// active window as the dialog's parent. The requested size is centered on
    /// the parent bounds; macOS replaces the placement with an attached sheet.
    /// Await the task to get the handle, or detach it to let creation finish
    /// without the handle. Dropping a pending task cancels creation.
    pub fn open(
        self,
        cx: &mut App,
        parent: &Window,
    ) -> gpui::Task<Result<WindowHandle<DialogWindowView>>> {
        let width = positive(self.width, 460.);
        let height = positive(self.height, 220.);
        let dialog_size = size(px(width), px(height));
        let parent_bounds = parent.bounds();
        let center = parent_bounds.center();
        let origin = point(
            center.x - dialog_size.width * 0.5,
            center.y - dialog_size.height * 0.5,
        );
        let title = self
            .title
            .clone()
            .unwrap_or_else(|| Locale::current(cx).popconfirm_confirm().into());
        let custom_titlebar = self.custom_titlebar;
        let modal = self.modal;
        // macOS sheets are not movable; modeless windows and modal windows on
        // the other platforms can be dragged by their custom titlebar.
        let movable = !cfg!(target_os = "macos") || !modal;
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(origin, dialog_size))),
            titlebar: if custom_titlebar {
                None
            } else {
                Some(TitlebarOptions {
                    title: Some(title.clone()),
                    appears_transparent: false,
                    traffic_light_position: None,
                })
            },
            kind: if modal {
                WindowKind::Dialog
            } else {
                WindowKind::Floating
            },
            focus: true,
            show: true,
            is_movable: movable,
            is_resizable: false,
            is_minimizable: false,
            window_background: if cfg!(target_os = "linux") {
                WindowBackgroundAppearance::Transparent
            } else {
                WindowBackgroundAppearance::Opaque
            },
            window_decorations: if custom_titlebar {
                Some(WindowDecorations::Client)
            } else {
                None
            },
            app_id: Some("gpui-el-dialog".into()),
            ..Default::default()
        };
        let open = cx.open_window(options, move |_, cx| {
            cx.new(|cx| DialogWindowView::new(self, title, movable, cx))
        });
        cx.spawn(async move |_| open.await.map_err(Error::window))
    }
}

fn positive(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.max(160.)
    } else {
        fallback
    }
}

#[derive(Clone, Default)]
struct FitHeight {
    scroll: ScrollHandle,
    last_request: Rc<Cell<Option<Size<Pixels>>>>,
}

impl FitHeight {
    fn probe(self) -> impl IntoElement {
        canvas(
            |bounds, _, _| bounds.size.height,
            move |_, body_height, window, cx| {
                let viewport = window.viewport_size();
                let body_viewport = self.scroll.bounds().size;
                if body_viewport.width <= px(0.) {
                    return;
                }
                let center = window.bounds().center();
                let max_height = cx
                    .displays()
                    .into_iter()
                    .find(|display| display.bounds().contains(&center))
                    .or_else(|| cx.primary_display())
                    .map(|display| display.visible_bounds().size.height);
                // The difference includes the live title/footer sizes and any
                // client-side frame. The probe is inside the scroll viewport,
                // so it measures the full body even while it is clipped.
                let height = fitted_height(
                    viewport.height,
                    body_viewport.height,
                    body_height,
                    max_height,
                );
                let target = size(viewport.width, height);
                if (height - viewport.height).abs() < px(1.) {
                    self.last_request.set(None);
                } else if self.last_request.replace(Some(target)) != Some(target) {
                    // Do not restart platform layout from inside GPUI painting.
                    window.on_next_frame(move |window, _| window.resize(target));
                    window.request_animation_frame();
                }
            },
        )
        .absolute()
        .inset_0()
    }
}

fn fitted_height(
    viewport: Pixels,
    body_viewport: Pixels,
    body: Pixels,
    max_height: Option<Pixels>,
) -> Pixels {
    let natural = px(f32::from((viewport - body_viewport).max(px(0.)) + body).ceil());
    max_height
        .map_or(natural, |limit| natural.min(limit))
        .max(px(1.))
}

/// The root view rendered inside a native [`DialogWindow`].
pub struct DialogWindowView {
    scrollbar_always: bool,
    state: Entity<DialogWindowState>,
    title: SharedString,
    message: SharedString,
    body: Option<Body>,
    footer: Option<Footer>,
    footer_separator: bool,
    confirm_text: SharedString,
    cancel_text: SharedString,
    show_cancel: bool,
    auto_close: bool,
    dismissible: bool,
    custom_titlebar: bool,
    titlebar_separator: Option<bool>,
    fit_height: Option<FitHeight>,
    movable: bool,
    onconfirm: Option<Handler>,
    oncancel: Option<Handler>,
    ondismiss: Option<Handler>,
    confirm_focus: FocusHandle,
    cancel_focus: FocusHandle,
    focus_pending: bool,
}

impl DialogWindowView {
    fn new(
        window: DialogWindow,
        title: SharedString,
        movable: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let locale = Locale::current(cx);
        Self {
            scrollbar_always: window.scrollbar_always,
            state: window.state,
            title,
            message: window.message,
            body: window.body,
            footer: window.footer,
            footer_separator: window.footer_separator,
            confirm_text: window
                .confirm_text
                .unwrap_or_else(|| locale.popconfirm_confirm().into()),
            cancel_text: window
                .cancel_text
                .unwrap_or_else(|| locale.popconfirm_cancel().into()),
            show_cancel: window.show_cancel,
            auto_close: window.auto_close,
            dismissible: window.dismissible,
            custom_titlebar: window.custom_titlebar,
            titlebar_separator: window.titlebar_separator,
            fit_height: window.fit_content.then(FitHeight::default),
            movable,
            onconfirm: window.onconfirm,
            oncancel: window.oncancel,
            ondismiss: window.ondismiss,
            confirm_focus: cx.focus_handle().tab_stop(true),
            cancel_focus: cx.focus_handle().tab_stop(true),
            focus_pending: true,
        }
    }

    fn finish(
        &mut self,
        result: DialogWindowResult,
        cause: FinishCause,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.state.read(cx).result != DialogWindowResult::Pending {
            return;
        }
        if matches!(cause, FinishCause::Dismiss) && !self.dismissible {
            return;
        }
        let handler = match cause {
            FinishCause::Confirm => self.onconfirm.clone(),
            FinishCause::Cancel => self.oncancel.clone(),
            FinishCause::Dismiss => self.ondismiss.clone().or_else(|| self.oncancel.clone()),
        };
        if !self.auto_close {
            // The host owns the follow-up: it may run async cleanup, show an
            // error, or close the window explicitly.
            if let Some(handler) = handler {
                handler(window, cx);
            }
            return;
        }
        self.state.update(cx, |state, _| state.result = result);
        if let Some(handler) = handler {
            handler(window, cx);
        }
        window.remove_window();
    }
}

#[derive(Clone, Copy)]
enum FinishCause {
    Confirm,
    Cancel,
    Dismiss,
}

impl Render for DialogWindowView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        if self.focus_pending {
            self.focus_pending = false;
            if self.footer.is_none() {
                let focus = self.confirm_focus.clone();
                window.defer(cx, move |window, cx| focus.focus(window, cx));
            }
        }
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let title = self.title.clone();
        let body = self.body.as_ref().map_or_else(
            || {
                el_selectable_text(self.message.clone())
                    .id("dialog-window-message")
                    .wrap(SelectableTextWrap::Wrap)
                    .text_size(tokens::font_size::BASE)
                    .line_height(20.)
                    .color(rgb(theme.regular_text()))
                    .into_any_element()
            },
            |render| render(window, cx),
        );
        let custom_footer = self.footer.as_ref().map(|render| render(window, cx));
        let confirm_text = self.confirm_text.clone();
        let cancel_text = self.cancel_text.clone();
        let show_cancel = self.show_cancel;
        let confirm_focus = self.confirm_focus.clone();
        let cancel_focus = self.cancel_focus.clone();
        let border = rgb(theme.border_lighter());
        let regular_text = rgb(theme.regular_text());
        let key_view = view.clone();
        let confirm_view = view.clone();
        let close_view = view.clone();
        let cancel_view = view;
        let dialog = div()
            .id("dialog-window-root")
            .size_full()
            .flex()
            .flex_col()
            .tab_group()
            .role(gpui::Role::Dialog)
            .aria_label(title.clone())
            .bg(rgb(theme.overlay_background()))
            .text_color(rgb(theme.primary_text()))
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .on_key_down(move |event, window, cx| {
                let modified_enter = event.keystroke.key == "enter"
                    && (event.keystroke.modifiers.platform || event.keystroke.modifiers.control)
                    && !event.keystroke.modifiers.alt
                    && !event.keystroke.modifiers.shift;
                if event.keystroke.key == "escape" {
                    key_view.update(cx, |view, cx| {
                        view.finish(
                            DialogWindowResult::Cancelled,
                            FinishCause::Dismiss,
                            window,
                            cx,
                        )
                    });
                    window.prevent_default();
                    cx.stop_propagation();
                } else if modified_enter {
                    key_view.update(cx, |view, cx| {
                        view.finish(
                            DialogWindowResult::Confirmed,
                            FinishCause::Confirm,
                            window,
                            cx,
                        )
                    });
                    window.prevent_default();
                    cx.stop_propagation();
                }
            })
            .when(self.custom_titlebar, |el| {
                el.child(
                    el_titlebar()
                        .id("dialog-window-titlebar")
                        .show_controls(false)
                        .when_some(self.titlebar_separator, |bar, enabled| {
                            bar.separator(enabled)
                        })
                        .background(rgb(theme.overlay_background()).into())
                        .draggable(self.movable)
                        .window_radius(0)
                        .height(tokens::sheet::TITLE_HEIGHT)
                        .left(
                            div()
                                .truncate()
                                .text_size(px(tokens::font_size::MEDIUM))
                                .line_height(px(20.))
                                .font_weight(tokens::FONT_WEIGHT_PRIMARY)
                                .child(title),
                        )
                        .right(
                            div().pr(px(tokens::spacing::SMALL)).child(
                                el_button()
                                    .id(ElementId::Name("dialog-window-close".into()))
                                    .text()
                                    .circle()
                                    .font_size(14.)
                                    .icon(el_component_icon("Close").size(14.))
                                    .accessibility_label(locale.tag_close())
                                    .onclick(move |_, window, cx| {
                                        close_view.update(cx, |view, cx| {
                                            view.finish(
                                                DialogWindowResult::Cancelled,
                                                FinishCause::Dismiss,
                                                window,
                                                cx,
                                            )
                                        });
                                    }),
                            ),
                        ),
                )
            })
            .child(
                crate::el_scrollbar()
                    .id("dialog-window-body")
                    .always(self.scrollbar_always)
                    .flex()
                    .when_some(self.fit_height.as_ref(), |scrollbar, fit| {
                        scrollbar
                            .axis(gpui::Axis::Vertical)
                            .handle(fit.scroll.clone())
                    })
                    .child(
                        div()
                            .relative()
                            .px(px(tokens::sheet::PADDING_X))
                            .py(px(tokens::sheet::BODY_PADDING_Y))
                            .text_size(px(tokens::font_size::BASE))
                            .line_height(px(20.))
                            .text_color(regular_text)
                            .whitespace_normal()
                            .child(body)
                            .when_some(self.fit_height.clone(), |body, fit| {
                                body.child(fit.probe())
                            }),
                    ),
            )
            .child(if let Some(custom) = custom_footer {
                div()
                    .id("dialog-window-footer")
                    .flex_none()
                    .flex()
                    .items_center()
                    .px(px(tokens::sheet::PADDING_X))
                    .py(px(tokens::sheet::FOOTER_PADDING_Y))
                    .when(self.footer_separator, |el| {
                        el.border_t_1().border_color(border)
                    })
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_end()
                            .child(custom),
                    )
            } else {
                div()
                    .id("dialog-window-footer")
                    .flex()
                    .flex_none()
                    .justify_end()
                    .gap(px(tokens::spacing::SMALL))
                    .px(px(tokens::sheet::PADDING_X))
                    .py(px(tokens::sheet::FOOTER_PADDING_Y))
                    .when(self.footer_separator, |el| {
                        el.border_t_1().border_color(border)
                    })
                    .when(show_cancel, |el| {
                        el.child(
                            el_button()
                                .id(ElementId::Name("dialog-window-cancel".into()))
                                .focus_handle(cancel_focus)
                                .label(cancel_text)
                                .onclick(move |_, window, cx| {
                                    cancel_view.update(cx, |view, cx| {
                                        view.finish(
                                            DialogWindowResult::Cancelled,
                                            FinishCause::Cancel,
                                            window,
                                            cx,
                                        )
                                    });
                                }),
                        )
                    })
                    .child(
                        el_button()
                            .id(ElementId::Name("dialog-window-confirm".into()))
                            .focus_handle(confirm_focus)
                            .primary()
                            .label(confirm_text)
                            .onclick(move |_, window, cx| {
                                confirm_view.update(cx, |view, cx| {
                                    view.finish(
                                        DialogWindowResult::Confirmed,
                                        FinishCause::Confirm,
                                        window,
                                        cx,
                                    )
                                });
                            }),
                    )
            });
        el_window_frame().child(dialog)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[gpui::test]
    fn builder_and_result_defaults_are_explicit(cx: &mut gpui::TestAppContext) {
        let state = cx.update(|cx| cx.new(|_| DialogWindowState::default()));
        assert_eq!(
            state.read_with(cx, |state, _| state.result),
            DialogWindowResult::Pending
        );
        let builder = el_dialog_window(state)
            .title("Delete")
            .message("Body")
            .size(f32::NAN, -10.);
        assert_eq!(builder.title.as_deref(), Some("Delete"));
        assert_eq!(builder.message.as_ref(), "Body");
        assert!(builder.custom_titlebar);
        assert_eq!(builder.titlebar_separator, None);
        assert!(builder.footer_separator);
        assert!(!builder.fit_content);
        assert!(builder.modal);
        assert!(builder.auto_close);
        assert!(builder.dismissible);
        assert!(builder.footer.is_none());
        assert_eq!(positive(builder.width, 460.), 460.);
        assert_eq!(positive(builder.height, 220.), 160.);
        let builder = builder.titlebar(false);
        assert!(!builder.custom_titlebar);
        let builder = builder
            .auto_close(false)
            .dismissible(false)
            .footer(|_, _| div().child("custom"));
        assert!(!builder.auto_close);
        assert!(!builder.dismissible);
        assert!(builder.footer.is_some());
    }

    struct Harness {
        view: Entity<DialogWindowView>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.view.clone())
        }
    }

    #[gpui::test]
    fn fit_content_requests_the_laid_out_body_height(cx: &mut gpui::TestAppContext) {
        let state = cx.update(|cx| cx.new(|_| DialogWindowState::default()));
        let fit = FitHeight::default();
        let fit_for_view = fit.clone();
        let body_height = Rc::new(Cell::new(px(64.)));
        let height_for_view = body_height.clone();
        let (host, view) = cx.add_window_view(move |_, cx| {
            let dialog = el_dialog_window(state)
                .fit_content(true)
                .titlebar_separator(false)
                .body(move |_, _| div().h(height_for_view.get()));
            let view = cx.new(|cx| {
                let mut view = DialogWindowView::new(dialog, "Native dialog".into(), true, cx);
                view.fit_height = Some(fit_for_view);
                view
            });
            Harness { view }
        });
        let viewport = view.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.viewport_size()
        });
        let short = fit
            .last_request
            .get()
            .expect("short body should shrink the window");
        assert_eq!(short.width, viewport.width);
        assert!(short.height < viewport.height);

        body_height.set(px(144.));
        view.update(|window, cx| {
            let dialog = host.read(cx).view.clone();
            dialog.update(cx, |_, cx| cx.notify());
            window.draw(cx).clear(cx);
        });
        let tall = fit
            .last_request
            .get()
            .expect("longer body needs a taller window");
        assert_eq!(tall.height - short.height, px(80.));
    }

    #[test]
    fn content_height_is_bounded_by_the_work_area() {
        assert_eq!(
            fitted_height(px(300.), px(200.), px(500.), Some(px(420.))),
            px(420.)
        );
        assert_eq!(fitted_height(px(300.), px(200.), px(60.5), None), px(161.));
    }

    fn with_dialog(
        cx: &mut gpui::TestAppContext,
        f: impl FnOnce(
            &mut gpui::VisualTestContext,
            Rc<Cell<usize>>,
            Rc<Cell<usize>>,
            Rc<Cell<Option<DialogWindowResult>>>,
        ),
    ) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        let state = cx.update(|cx| cx.new(|_| DialogWindowState::default()));
        let confirms = Rc::new(Cell::new(0));
        let cancels = Rc::new(Cell::new(0));
        let observed = Rc::new(Cell::new(None));
        let state_for_view = state.clone();
        let state_for_confirm = state.clone();
        let state_for_cancel = state.clone();
        let confirms_for_view = confirms.clone();
        let cancels_for_view = cancels.clone();
        let observed_for_confirm = observed.clone();
        let observed_for_cancel = observed.clone();
        let (_host, view) = cx.add_window_view(move |_, cx| {
            let dialog = el_dialog_window(state_for_view)
                .title("Native dialog")
                .message("Shared entity state")
                .body(|_, _| {
                    div()
                        .id("custom-sheet-body")
                        .debug_selector(|| "custom-sheet-body".into())
                        .child("Custom body")
                })
                .onconfirm(move |_, cx| {
                    confirms_for_view.set(confirms_for_view.get() + 1);
                    observed_for_confirm.set(Some(state_for_confirm.read(cx).result));
                })
                .oncancel(move |_, cx| {
                    cancels_for_view.set(cancels_for_view.get() + 1);
                    observed_for_cancel.set(Some(state_for_cancel.read(cx).result));
                });
            let dialog_view =
                cx.new(|cx| DialogWindowView::new(dialog, "Native dialog".into(), true, cx));
            Harness { view: dialog_view }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("custom-sheet-body").is_some());
        f(view, confirms, cancels, observed);
    }

    /// Delivers only the key-down event. The dialog resolves on key-down and
    /// removes its window, so a synthetic key-up would target a dead window.
    fn press(view: &mut gpui::VisualTestContext, key: &str) {
        let keystroke = view
            .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
        view.simulate_event(gpui::KeyDownEvent {
            keystroke,
            is_held: false,
            prefer_character_input: false,
        });
    }

    #[gpui::test]
    fn modified_enter_confirms_shared_state(cx: &mut gpui::TestAppContext) {
        with_dialog(cx, |view, confirms, _cancels, observed| {
            press(view, "ctrl-enter");
            assert_eq!(observed.get(), Some(DialogWindowResult::Confirmed));
            assert_eq!(confirms.get(), 1);
        });
    }

    #[gpui::test]
    fn escape_cancels_shared_state(cx: &mut gpui::TestAppContext) {
        with_dialog(cx, |view, _confirms, cancels, observed| {
            press(view, "escape");
            assert_eq!(observed.get(), Some(DialogWindowResult::Cancelled));
            assert_eq!(cancels.get(), 1);
        });
    }
}

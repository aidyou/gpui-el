//! Element Plus Popconfirm.
//!
//! Follows `popconfirm.md`, `components/popconfirm/src`, and Theme Chalk
//! `popconfirm.scss`: a click-triggered light popover with a warning icon,
//! title, cancel/confirm actions, and automatic close after either action.
//!
//! Native differences: Enter/Space on a focused trigger opens the popup and
//! moves focus to the confirm action; closing restores the previous focus.
//! The popup content sizes itself between 240 and 320 px unless
//! [`Popconfirm::width`] sets a fixed width, and it opens aligned to the
//! trigger's leading edge like a desktop context confirmation.

use std::{rc::Rc, sync::Arc, time::Duration};

use gpui::{
    AnyElement, App, ElementId, FocusHandle, IntoElement, RenderOnce, SharedString, Window, div,
    prelude::*, px, rgb,
};

use crate::{
    Button, ButtonType, Locale, PopupPlacement, Theme, Tooltip, TooltipEffect, TooltipTrigger,
    el_button, el_component_icon,
};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// An Element Plus popconfirm.
#[derive(IntoElement)]
#[must_use]
pub struct Popconfirm {
    scrollbar_always: bool,
    id: ElementId,
    child: AnyElement,
    title: SharedString,
    confirm_text: Option<SharedString>,
    cancel_text: Option<SharedString>,
    confirm_type: ButtonType,
    cancel_type: ButtonType,
    icon_color: Option<u32>,
    hide_icon: bool,
    width: Option<f32>,
    placement: PopupPlacement,
    effect: TooltipEffect,
    visible: Option<bool>,
    disabled: bool,
    hide_after: Duration,
    accessibility_label: Option<SharedString>,
    onconfirm: Option<Handler>,
    oncancel: Option<Handler>,
}

/// Creates a popconfirm and adds its trigger with [`Popconfirm::child`].
#[track_caller]
pub fn el_popconfirm() -> Popconfirm {
    Popconfirm::new()
}

impl Default for Popconfirm {
    fn default() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            child: div().into_any_element(),
            title: String::new().into(),
            confirm_text: None,
            cancel_text: None,
            confirm_type: ButtonType::Primary,
            cancel_type: ButtonType::Default,
            icon_color: None,
            hide_icon: false,
            width: None,
            // Desktop convention: a contextual confirmation hangs from the
            // trigger's leading edge instead of being centered on it, so a
            // narrow trigger does not sit under the middle of the panel.
            placement: PopupPlacement::BottomStart,
            effect: TooltipEffect::Light,
            visible: None,
            disabled: false,
            hide_after: Duration::from_millis(200),
            accessibility_label: None,
            onconfirm: None,
            oncancel: None,
        }
    }
}

impl Popconfirm {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = child.into_any_element();
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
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

    pub fn confirm_type(mut self, kind: ButtonType) -> Self {
        self.confirm_type = kind;
        self
    }

    pub fn cancel_type(mut self, kind: ButtonType) -> Self {
        self.cancel_type = kind;
        self
    }

    pub fn icon_color(mut self, color: u32) -> Self {
        self.icon_color = Some(color);
        self
    }

    pub fn hide_icon(mut self, hide: bool) -> Self {
        self.hide_icon = hide;
        self
    }

    /// Requests a fixed popup width in logical pixels. The requested width is
    /// at least 150 px, but the popup can shrink to fit the window. Without an
    /// override, it sizes to the content within the desktop width limits.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(150.));
        self
    }

    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn effect(mut self, effect: TooltipEffect) -> Self {
        self.effect = effect;
        self
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = Some(visible);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn hide_after(mut self, delay: Duration) -> Self {
        self.hide_after = delay;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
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
}

struct PopconfirmState {
    open: bool,
    /// Last value seen by `render`, used to run focus entry/restoration only
    /// when the popup actually transitions.
    last_visible: bool,
    /// Focus owner before the popup opened; restored after any close path.
    previous_focus: Option<gpui::WeakFocusHandle>,
    /// Stable handle so keyboard opening can move focus to the safe action.
    confirm_focus: FocusHandle,
}

impl PopconfirmState {
    fn new(cx: &mut gpui::Context<Self>) -> Self {
        Self {
            open: false,
            last_visible: false,
            previous_focus: None,
            confirm_focus: cx.focus_handle(),
        }
    }
}

fn button_with_type(mut button: Button, kind: ButtonType) -> Button {
    button = match kind {
        ButtonType::Default => button.text(),
        ButtonType::Primary => button.primary(),
        ButtonType::Success => button.success(),
        ButtonType::Warning => button.warning(),
        ButtonType::Danger => button.danger(),
        ButtonType::Info => button.info(),
    };
    button
}

impl RenderOnce for Popconfirm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| PopconfirmState::new(cx));
        let open = self.visible.unwrap_or_else(|| state.read(cx).open);
        if self.visible.is_some() && state.read(cx).open != open {
            state.update(cx, |state, _| state.open = open);
        }
        if open != state.read(cx).last_visible {
            if open {
                let previous = window.focused(cx).map(|focus| focus.downgrade());
                let confirm_focus = state.read(cx).confirm_focus.clone();
                state.update(cx, |state, _| {
                    state.last_visible = true;
                    state.previous_focus = previous;
                });
                window.defer(cx, move |window, cx| {
                    if confirm_focus.is_rendered(window) {
                        confirm_focus.focus(window, cx);
                    }
                });
            } else {
                let previous = state.update(cx, |state, _| {
                    state.last_visible = false;
                    state.previous_focus.take()
                });
                if let Some(previous) = previous {
                    window.defer(cx, move |window, cx| {
                        if let Some(previous) = previous.upgrade()
                            && previous.is_rendered(window)
                        {
                            previous.focus(window, cx);
                        }
                    });
                }
            }
        }
        let viewport = window.viewport_size();
        let content_width = (viewport.width - px(32.)).max(px(0.));
        // Keep the confirmation actions outside the scrollable question.
        let question_height = (viewport.height - px(100.)).max(px(20.));
        let confirm_focus = state.read(cx).confirm_focus.clone();
        let locale = Locale::current(cx);
        let confirm_text = self
            .confirm_text
            .clone()
            .unwrap_or_else(|| locale.popconfirm_confirm().into());
        let cancel_text = self
            .cancel_text
            .clone()
            .unwrap_or_else(|| locale.popconfirm_cancel().into());
        let theme = Theme::current(cx);
        let spacing = theme.spacing_tokens();
        let mut main = div().flex().items_start().gap(px(spacing.small));
        if !self.hide_icon {
            let warning = theme.colors().warning;
            main = main.child(
                el_component_icon("question-filled")
                    .size(20.)
                    .color(self.icon_color.map_or(warning, |color| rgb(color).into())),
            );
        }
        main = main.child(
            div()
                .debug_selector(|| "popconfirm-question-text".into())
                .min_w_0()
                .flex_1()
                .line_height(px(22.))
                .text_color(rgb(theme.regular_text()))
                .whitespace_normal()
                .child(self.title),
        );
        let cancel_handler = self.oncancel.clone();
        let confirm_handler = self.onconfirm.clone();
        let content = div()
            .debug_selector(|| "popconfirm-content".into())
            .flex()
            .flex_col()
            // The empty/auto case matches MessageBox's compact dialog width;
            // an explicit width is applied to the popup itself.
            .when(self.width.is_none(), |el| {
                el.min_w(px(240.).min(content_width))
                    .max_w(px(320.).min(content_width))
            })
            .on_key_down({
                let state = state.clone();
                move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        state.update(cx, |state, _| state.open = false);
                        window.refresh();
                        cx.stop_propagation();
                    }
                }
            })
            .child(
                crate::el_scrollbar()
                    .id(ElementId::NamedChild(
                        Arc::new(self.id.clone()),
                        "question".into(),
                    ))
                    .viewport_debug("popconfirm-question")
                    .max_height(f32::from(question_height))
                    .axis(gpui::Axis::Vertical)
                    .keyboard(false)
                    .always(self.scrollbar_always)
                    .child(main),
            )
            .child(
                div()
                    .mt(px(spacing.default))
                    .flex()
                    .flex_wrap()
                    .justify_end()
                    .gap(px(spacing.small))
                    .child(
                        div().debug_selector(|| "popconfirm-cancel".into()).child(
                            button_with_type(
                                el_button()
                                    .id(ElementId::NamedChild(
                                        Arc::new(self.id.clone()),
                                        "cancel".into(),
                                    ))
                                    .label(cancel_text),
                                self.cancel_type,
                            )
                            .onclick({
                                let state = state.clone();
                                move |_, window, cx| {
                                    state.update(cx, |state, _| state.open = false);
                                    if let Some(handler) = cancel_handler.clone() {
                                        handler(window, cx);
                                    }
                                    window.refresh();
                                }
                            }),
                        ),
                    )
                    .child(
                        div().debug_selector(|| "popconfirm-confirm".into()).child(
                            button_with_type(
                                el_button()
                                    .id(ElementId::NamedChild(
                                        Arc::new(self.id.clone()),
                                        "confirm".into(),
                                    ))
                                    .label(confirm_text),
                                self.confirm_type,
                            )
                            .focus_handle(confirm_focus.clone())
                            .onclick({
                                let state = state.clone();
                                move |_, window, cx| {
                                    state.update(cx, |state, _| state.open = false);
                                    if let Some(handler) = confirm_handler.clone() {
                                        handler(window, cx);
                                    }
                                    window.refresh();
                                }
                            }),
                        ),
                    ),
            );
        let mut tooltip = Tooltip::new()
            .multiline_radius()
            .id(self.id)
            .child(self.child)
            .content(content)
            .placement(self.placement)
            .effect(self.effect)
            .trigger(TooltipTrigger::Click)
            .visible(open)
            .disabled(self.disabled)
            .offset(8.)
            .padding(16.)
            // A question is read like Popover body copy, not a 12 LP hint.
            .content_text_size(14.)
            .shadow(true)
            .hide_after(self.hide_after)
            .on_trigger_key_down({
                let state = state.clone();
                let disabled = self.disabled;
                move |event, window, cx| {
                    if disabled || !matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        return;
                    }
                    if state.read(cx).open {
                        return;
                    }
                    state.update(cx, |state, _| state.open = true);
                    window.prevent_default();
                    window.refresh();
                    cx.stop_propagation();
                }
            })
            .onshow({
                let state = state.clone();
                move |app| {
                    state.update(app, |state, cx| {
                        state.open = true;
                        cx.notify();
                    });
                    app.refresh_windows();
                }
            })
            .onhide({
                let state = state.clone();
                move |app| {
                    state.update(app, |state, cx| {
                        state.open = false;
                        cx.notify();
                    });
                    app.refresh_windows();
                }
            });
        if let Some(width) = self.width {
            tooltip = tooltip.width(width);
        }
        if let Some(label) = self.accessibility_label {
            tooltip = tooltip.accessibility_label(label);
        }
        tooltip
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[gpui::test]
    fn click_opens_and_confirm_or_cancel_closes_once(cx: &mut gpui::TestAppContext) {
        struct Harness {
            confirmed: Rc<Cell<usize>>,
            cancelled: Rc<Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let confirmed = self.confirmed.clone();
                let cancelled = self.cancelled.clone();
                div().size_full().child(
                    el_popconfirm()
                        .id("popconfirm")
                        .title("Delete this item?")
                        .child(el_button().id("trigger").label("Delete"))
                        .onconfirm(move |_, _| confirmed.set(confirmed.get() + 1))
                        .oncancel(move |_, _| cancelled.set(cancelled.get() + 1)),
                )
            }
        }
        let confirmed = Rc::new(Cell::new(0));
        let cancelled = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view({
            let confirmed = confirmed.clone();
            let cancelled = cancelled.clone();
            move |_, _| Harness {
                confirmed,
                cancelled,
            }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view
            .debug_bounds("tooltip-root")
            .expect("popconfirm trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("tooltip-popup").is_some());
        let confirm = view
            .debug_bounds("popconfirm-confirm")
            .expect("confirm action");
        view.simulate_click(confirm.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(confirmed.get(), 1);
        assert!(view.debug_bounds("tooltip-popup").is_none());

        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let cancel = view
            .debug_bounds("popconfirm-cancel")
            .expect("cancel action");
        view.simulate_click(cancel.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(cancelled.get(), 1);
        assert!(view.debug_bounds("tooltip-popup").is_none());
    }

    #[gpui::test]
    fn long_confirmation_keeps_actions_inside_a_small_viewport(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().child(
                    el_popconfirm()
                        .id("long-confirm")
                        .visible(true)
                        .title(format!(
                            "{} {}",
                            "请确认此操作。".repeat(40),
                            "X".repeat(210)
                        ))
                        .child(el_button().id("long-trigger").label("Open")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(225.), px(190.)));
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        let question = view.debug_bounds("popconfirm-question").unwrap();
        let text = view.debug_bounds("popconfirm-question-text").unwrap();
        assert!(
            text.size.height > question.size.height,
            "long text should wrap and scroll"
        );
        for selector in ["tooltip-popup", "popconfirm-confirm", "popconfirm-cancel"] {
            let bounds = view.debug_bounds(selector).expect(selector);
            assert!(
                bounds.left() >= px(0.) && bounds.right() <= px(225.),
                "{selector}: {bounds:?}"
            );
            assert!(
                bounds.top() >= px(0.) && bounds.bottom() <= px(190.),
                "{selector}: {bounds:?}"
            );
        }
    }

    #[gpui::test]
    fn desktop_popconfirm_is_a_compact_dialog_under_the_trigger(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(40.)).child(
                    el_popconfirm()
                        .id("desktop-confirm")
                        .visible(true)
                        .title("Delete this item?")
                        .child(el_button().id("desktop-trigger").label("Delete")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        for _ in 0..3 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        let popup = view
            .debug_bounds("tooltip-popup")
            .expect("popconfirm popup");
        let trigger = view
            .debug_bounds("tooltip-root")
            .expect("popconfirm trigger");
        assert!(
            popup.size.width >= px(240.),
            "a confirmation is a compact dialog, not a 180 px strip: {}",
            popup.size.width
        );
        // BottomStart hangs from the trigger's leading edge.
        assert!(
            (popup.left() - trigger.left()).abs() <= px(2.),
            "popup left {} vs trigger left {}",
            popup.left(),
            trigger.left()
        );
        let question = view
            .debug_bounds("popconfirm-question")
            .expect("popconfirm question");
        let text = view
            .debug_bounds("popconfirm-question-text")
            .expect("popconfirm question text");
        assert!(
            text.left() >= popup.left() + px(30.),
            "the 20 px icon plus 10 px gap inset the question"
        );
        let confirm = view
            .debug_bounds("popconfirm-confirm")
            .expect("confirm action");
        assert!(
            confirm.top() >= question.bottom() + px(8.),
            "actions sit below the question with dialog spacing"
        );
    }

    #[gpui::test]
    fn keyboard_opens_focuses_confirm_and_restores_the_trigger(cx: &mut gpui::TestAppContext) {
        struct Harness {
            focus: FocusHandle,
            confirmed: Rc<Cell<usize>>,
            trigger_clicks: Rc<Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let confirmed = self.confirmed.clone();
                let trigger_clicks = self.trigger_clicks.clone();
                div().size_full().child(
                    el_popconfirm()
                        .id("popconfirm-keyboard")
                        .title("Delete this item?")
                        .child(
                            el_button()
                                .id("trigger")
                                .focus_handle(self.focus.clone())
                                .label("Delete")
                                .onclick(move |_, _, _| {
                                    trigger_clicks.set(trigger_clicks.get() + 1);
                                }),
                        )
                        .onconfirm(move |_, _| confirmed.set(confirmed.get() + 1)),
                )
            }
        }

        let confirmed = Rc::new(Cell::new(0));
        let trigger_clicks = Rc::new(Cell::new(0));
        let (host, view) = cx.add_window_view({
            let confirmed = confirmed.clone();
            let trigger_clicks = trigger_clicks.clone();
            move |_, cx| Harness {
                focus: cx.focus_handle().tab_stop(true),
                confirmed,
                trigger_clicks,
            }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));

        let focus = host.read_with(view, |harness, _| harness.focus.clone());
        view.update(|window, cx| focus.focus(window, cx));
        view.update(|window, cx| window.draw(cx).clear(cx));

        let enter = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap()
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: enter.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        assert!(view.debug_bounds("tooltip-popup").is_some());

        view.simulate_event(gpui::KeyUpEvent {
            keystroke: enter.clone(),
        });
        view.run_until_parked();
        assert_eq!(trigger_clicks.get(), 0);
        assert_eq!(confirmed.get(), 0);

        let escape = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os("escape", cx.platform_info().os).unwrap()
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: escape,
            is_held: false,
            prefer_character_input: false,
        });
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        assert!(view.debug_bounds("tooltip-popup").is_none());
        assert!(view.update(|window, _| focus.is_focused(window)));

        view.simulate_event(gpui::KeyDownEvent {
            keystroke: enter.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        assert!(view.debug_bounds("tooltip-popup").is_some());
        assert!(!view.update(|window, _| focus.is_focused(window)));
        view.simulate_event(gpui::KeyUpEvent {
            keystroke: enter.clone(),
        });
        view.run_until_parked();
        assert_eq!(confirmed.get(), 0);
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: enter.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.simulate_event(gpui::KeyUpEvent { keystroke: enter });
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        assert_eq!(confirmed.get(), 1);
        assert_eq!(trigger_clicks.get(), 0);
        assert!(view.debug_bounds("tooltip-popup").is_none());
        assert!(view.update(|window, _| focus.is_focused(window)));
    }
}

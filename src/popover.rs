//! Element Plus Popover.
//!
//! Follows `popover.md`, `components/popover/src`, and Theme Chalk
//! `popover.scss`: a light, titled 150 px popup built on the native Tooltip
//! positioning and interaction model. An optional `max_height` caps rich body
//! content and scrolls overflow inside an internal scrollbar; unset content
//! still stays within the window height.

use std::{rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
    rgb,
};

use crate::{PopupPlacement, Theme, Tooltip, TooltipEffect, TooltipTrigger};

type Handler = Rc<dyn Fn(&mut App)>;

/// Popover body text is 14 LP (`popover.scss`), unlike the 12 LP pure
/// tooltip; the shared popup payload keeps 20 LP line height.
const POPOVER_BODY_TEXT_SIZE: f32 = 14.;

/// An Element Plus popover.
#[derive(IntoElement)]
#[must_use]
pub struct Popover {
    id: ElementId,
    child: AnyElement,
    title: Option<SharedString>,
    content: AnyElement,
    width: Option<f32>,
    max_height: Option<f32>,
    placement: PopupPlacement,
    effect: TooltipEffect,
    trigger: TooltipTrigger,
    visible: Option<bool>,
    disabled: bool,
    offset: f32,
    show_arrow: bool,
    enterable: bool,
    persistent: bool,
    show_after: Duration,
    hide_after: Duration,
    auto_close: Duration,
    accessibility_label: Option<SharedString>,
    onshow: Option<Handler>,
    onhide: Option<Handler>,
}

/// Creates a popover and adds its trigger with [`Popover::child`].
#[track_caller]
pub fn el_popover() -> Popover {
    Popover::new()
}

impl Default for Popover {
    fn default() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            child: div().into_any_element(),
            title: None,
            content: String::new().into_any_element(),
            width: None,
            max_height: None,
            placement: PopupPlacement::Bottom,
            effect: TooltipEffect::Light,
            trigger: TooltipTrigger::Click,
            visible: None,
            disabled: false,
            offset: 0.,
            show_arrow: true,
            enterable: true,
            persistent: false,
            show_after: Duration::from_millis(100),
            hide_after: Duration::from_millis(200),
            auto_close: Duration::ZERO,
            accessibility_label: None,
            onshow: None,
            onhide: None,
        }
    }
}

impl Popover {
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
        self.title = Some(title.into());
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }

    /// Sets a fixed popup width in logical pixels, clamped to 150 px. Without
    /// this call the content sizes itself between 180 and 320 px.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(150.));
        self
    }

    /// Caps the popover content height in logical pixels and enables internal
    /// vertical scrolling with [`crate::Scrollbar`]. Unset leaves the content
    /// unbounded. Non-finite values become zero.
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(if height.is_finite() {
            height.max(0.)
        } else {
            0.
        });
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

    pub fn trigger(mut self, trigger: TooltipTrigger) -> Self {
        self.trigger = trigger;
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

    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset.max(0.);
        self
    }

    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    pub fn enterable(mut self, enterable: bool) -> Self {
        self.enterable = enterable;
        self
    }

    /// Keeps the popover open until its owner dismisses it: outside clicks,
    /// Escape, and the trigger no longer close it.
    pub fn persistent(mut self, persistent: bool) -> Self {
        self.persistent = persistent;
        self
    }

    /// Delay before a hover-triggered popover appears.
    ///
    /// Defaults to 100 ms; use [`Duration::ZERO`] for immediate display.
    pub fn show_after(mut self, delay: Duration) -> Self {
        self.show_after = delay;
        self
    }

    pub fn hide_after(mut self, delay: Duration) -> Self {
        self.hide_after = delay;
        self
    }

    pub fn auto_close(mut self, duration: Duration) -> Self {
        self.auto_close = duration;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn onshow(mut self, handler: impl Fn(&mut App) + 'static) -> Self {
        self.onshow = Some(Rc::new(handler));
        self
    }

    pub fn onhide(mut self, handler: impl Fn(&mut App) + 'static) -> Self {
        self.onhide = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let content_focus = window
            .use_keyed_state((self.id.clone(), "content-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let auto_width = self.width.is_none();
        let viewport = window.viewport_size();
        let has_title = self.title.as_ref().is_some_and(|title| !title.is_empty());
        // Keep the whole popup inside the window: 16 LP window margin, 12 LP
        // padding per side, a hairline border, and one 16 LP title line + 12 LP
        // gap when present.
        let body_viewport_limit =
            (viewport.height - px(16.) - px(26.) - px(if has_title { 28. } else { 0. }))
                .max(px(0.));
        let body_max_height = self
            .max_height
            .map(|height| px(height).min(body_viewport_limit))
            .unwrap_or(body_viewport_limit);
        let mut content = div()
            .flex()
            .flex_col()
            .track_focus(&content_focus)
            .tab_stop(false)
            .when(auto_width, |el| el.min_w(px(180.)).max_w(px(320.)));
        if let Some(title) = self.title.filter(|title| !title.is_empty()) {
            content = content.child(
                div()
                    .debug_selector(|| "popover-title".into())
                    .mb(px(12.))
                    .text_size(px(16.))
                    .line_height(px(16.))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(rgb(theme.primary_text()))
                    .whitespace_nowrap()
                    .truncate()
                    .child(title),
            );
        }
        let body = crate::el_scrollbar()
            .id((self.id.clone(), "content-scrollbar"))
            .viewport_debug("popover-content")
            .axis(gpui::Axis::Vertical)
            .keyboard(false)
            .max_height(f32::from(body_max_height))
            .child(self.content)
            .into_any_element();
        content = content.child(body);
        let mut tooltip = Tooltip::new()
            .multiline_radius()
            .id(self.id)
            .child(self.child)
            .content(content)
            .placement(self.placement)
            .effect(self.effect)
            .trigger(self.trigger)
            .disabled(self.disabled)
            .offset(self.offset)
            .padding(12.)
            .content_text_size(POPOVER_BODY_TEXT_SIZE)
            .show_arrow(self.show_arrow)
            .enterable(self.enterable)
            .persistent(self.persistent)
            .shadow(true)
            .show_after(self.show_after)
            .hide_after(self.hide_after)
            .auto_close(self.auto_close)
            .content_focus(content_focus)
            .open_on_trigger_activation();
        if let Some(width) = self.width {
            tooltip = tooltip.width(width);
        }
        if let Some(visible) = self.visible {
            tooltip = tooltip.visible(visible);
        }
        if let Some(label) = self.accessibility_label {
            tooltip = tooltip.accessibility_label(label);
        }
        if let Some(handler) = self.onshow {
            tooltip = tooltip.onshow(move |cx| handler(cx));
        }
        if let Some(handler) = self.onhide {
            tooltip = tooltip.onhide(move |cx| handler(cx));
        }
        tooltip
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_text_is_larger_than_a_pure_tooltip() {
        assert_eq!(POPOVER_BODY_TEXT_SIZE, 14.);
        assert!(POPOVER_BODY_TEXT_SIZE > Tooltip::default().content_text_size);
    }

    #[test]
    fn hover_delay_defaults_to_100ms_and_remains_configurable() {
        assert_eq!(Popover::default().show_after, Duration::from_millis(100));
        assert_eq!(
            Popover::default().show_after(Duration::ZERO).show_after,
            Duration::ZERO
        );
        assert_eq!(Popover::default().width, None);
        assert_eq!(
            Popover::default().width(120.).width,
            Some(150.),
            "explicit width keeps the 150 px minimum"
        );
    }

    #[test]
    fn max_height_defaults_to_unbounded_and_accepts_a_pixel_cap() {
        assert_eq!(Popover::default().max_height, None);
        assert_eq!(Popover::default().max_height(160.).max_height, Some(160.));
        assert_eq!(Popover::default().max_height(-20.).max_height, Some(0.));
    }

    #[gpui::test]
    fn max_height_wraps_tall_content_in_an_internal_scrollbar(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_popover()
                        .id("popover-max-height")
                        .trigger(TooltipTrigger::Click)
                        .title("Details")
                        .width(240.)
                        .max_height(120.)
                        .content(
                            div()
                                .debug_selector(|| "popover-tall".into())
                                .w_full()
                                .h(px(360.))
                                .child("Tall body"),
                        )
                        .child(crate::el_button().label("Open")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view.debug_bounds("tooltip-root").expect("popover trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("tooltip-popup").expect("popover popup");
        let viewport = view
            .debug_bounds("popover-content")
            .expect("scrollable popover content");
        let tall = view.debug_bounds("popover-tall").expect("tall content");
        assert_eq!(viewport.size.height, px(120.));
        assert!(tall.size.height >= px(360.));
        assert!(popup.size.height < px(360.));
        assert!(tall.right() <= popup.right() + px(1.));

        let before = tall.origin.y;
        view.simulate_event(gpui::ScrollEvent {
            position: viewport.center(),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-80.))),
            modifiers: Default::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let after = view
            .debug_bounds("popover-tall")
            .expect("scrolled tall content");
        assert!(
            after.origin.y < before,
            "the internal scrollbar should scroll tall popover content"
        );
    }

    #[gpui::test]
    fn without_max_height_tall_content_stays_unbounded(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_popover()
                        .id("popover-unbounded")
                        .trigger(TooltipTrigger::Click)
                        .content(div().w_full().h(px(360.)).child("Tall body"))
                        .child(crate::el_button().label("Open")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view.debug_bounds("tooltip-root").expect("popover trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("tooltip-popup").expect("popover popup");
        assert!(popup.size.height >= px(360.));
        let viewport = view
            .debug_bounds("popover-content")
            .expect("scrollable popover content");
        assert_eq!(
            viewport.size.height,
            px(360.),
            "unset max_height should not impose a fixed cap before the window limit"
        );
    }

    #[gpui::test]
    fn popover_height_is_clamped_to_the_window(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_popover()
                        .id("popover-window-cap")
                        .trigger(TooltipTrigger::Click)
                        .content(div().w_full().h(px(360.)).child("Tall body"))
                        .child(crate::el_button().label("Open")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(240.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view.debug_bounds("tooltip-root").expect("popover trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("tooltip-popup").expect("popover popup");
        let viewport = view
            .debug_bounds("popover-content")
            .expect("scrollable popover content");
        assert!(
            popup.size.height <= px(240.),
            "popup {} should not exceed the 240px window height",
            popup.size.height
        );
        assert!(
            viewport.size.height < px(360.),
            "tall content must be clamped inside the window"
        );
    }

    #[gpui::test]
    fn hover_opens_the_titled_popover(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_popover()
                        .id("popover")
                        .show_after(Duration::ZERO)
                        .trigger(TooltipTrigger::Hover)
                        .title("Details")
                        .content("Native popover content")
                        .child(div().w(px(120.)).h(px(40.))),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view.debug_bounds("tooltip-root").expect("popover trigger");
        view.simulate_mouse_move(trigger.center(), None, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("tooltip-popup").is_some());
        assert!(view.debug_bounds("popover-title").is_some());
    }

    #[gpui::test]
    fn opening_gesture_cannot_dismiss_the_click_popover(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_popover()
                        .id("popover-opening-gesture")
                        .trigger(TooltipTrigger::Click)
                        .content(div().id("opening-content").w(px(160.)).h(px(80.)))
                        .child(div().id("opening-trigger").w(px(120.)).h(px(40.))),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view.debug_bounds("tooltip-root").expect("popover trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        // A press that belongs to the same opening gesture, including a
        // duplicate event from a nested trigger, must not immediately close
        // the menu.
        view.simulate_mouse_down(
            gpui::point(px(8.), px(8.)),
            gpui::MouseButton::Left,
            gpui::Modifiers::default(),
        );
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("tooltip-popup").is_some());
    }

    #[gpui::test]
    fn pointer_opened_popover_takes_focus_from_the_composer(cx: &mut gpui::TestAppContext) {
        struct Harness {
            input: gpui::FocusHandle,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .child(
                        div()
                            .id("composer-input")
                            .track_focus(&self.input)
                            .w(px(240.))
                            .h(px(40.)),
                    )
                    .child(
                        el_popover()
                            .id("popover-focus")
                            .trigger(TooltipTrigger::Click)
                            .content(div().id("focus-content").w(px(160.)).h(px(80.)))
                            .child(div().id("focus-trigger").w(px(120.)).h(px(40.))),
                    )
            }
        }
        let (host, view) = cx.add_window_view(|_, cx| Harness {
            input: cx.focus_handle(),
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let input = host.read_with(view, |harness, _| harness.input.clone());
        view.update(|window, cx| {
            input.focus(window, cx);
            window.draw(cx).clear(cx);
        });
        assert!(view.update(|window, _| input.is_focused(window)));

        let trigger = view.debug_bounds("tooltip-root").expect("popover trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            !view.update(|window, _| input.is_focused(window)),
            "the opened popover must take focus from the text input"
        );
    }

    #[gpui::test]
    fn click_popover_stays_open_when_pointer_does_not_enter_content(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_popover()
                        .id("persistent-click-popover")
                        .trigger(TooltipTrigger::Click)
                        .content(div().w(px(160.)).h(px(80.)))
                        .child(div().w(px(120.)).h(px(40.))),
                )
            }
        }
        let executor = cx.executor();
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view.debug_bounds("tooltip-root").expect("popover trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("tooltip-popup").expect("opened popup");
        executor.advance_clock(Duration::from_secs(2));
        view.run_until_parked();
        assert!(view.debug_bounds("tooltip-popup").is_some());
        view.simulate_mouse_move(popup.center(), None, Default::default());
        view.simulate_mouse_move(gpui::point(px(500.), px(500.)), None, Default::default());
        executor.advance_clock(Duration::from_secs(2));
        view.run_until_parked();
        assert!(view.debug_bounds("tooltip-popup").is_some());
    }

    #[gpui::test]
    fn menu_row_can_dismiss_popover_from_click_callback(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    div().id("nested-menu-host").child(
                        el_popover()
                            .id("menu-to-dismiss")
                            .trigger(TooltipTrigger::Click)
                            .content(
                                div()
                                    .id("exit-row")
                                    .debug_selector(|| "exit-row".into())
                                    .w(px(160.))
                                    .h(px(40.))
                                    .on_click(|_, window, cx| {
                                        crate::dismiss_popover("menu-to-dismiss", window, cx);
                                        cx.stop_propagation();
                                    }),
                            )
                            .child(div().w(px(120.)).h(px(40.))),
                    ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view.debug_bounds("tooltip-root").expect("popover trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let row = view.debug_bounds("exit-row").expect("open menu row");
        view.simulate_click(row.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("tooltip-popup").is_none());
        view.update(|window, cx| crate::dismiss_popover("menu-to-dismiss", window, cx));
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("tooltip-popup").is_some());
    }

    #[gpui::test]
    fn rich_popover_content_stays_inside_the_popup_width(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_popover()
                        .id("popover-rich")
                        .trigger(TooltipTrigger::Click)
                        .title("Details")
                        .width(240.)
                        .content(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(8.))
                                .debug_selector(|| "popover-body".into())
                                .child(
                                    "Popovers can contain native controls and structured content.",
                                )
                                .child(crate::el_button().small().label("Action")),
                        )
                        .child(crate::el_button().label("Open")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view.debug_bounds("tooltip-root").expect("popover trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("tooltip-popup").expect("popover popup");
        let body = view.debug_bounds("popover-body").expect("popover body");
        assert!(
            body.size.width <= popup.size.width,
            "body {} is wider than popup {}",
            body.size.width,
            popup.size.width
        );
        assert!(
            body.right() <= popup.right(),
            "body right {} exceeds popup right {}",
            body.right(),
            popup.right()
        );
    }

    #[gpui::test]
    fn fixed_width_above_the_auto_measure_is_kept(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_popover()
                        .id("popover-wide")
                        .trigger(TooltipTrigger::Click)
                        .width(480.)
                        .content(
                            div()
                                .w_full()
                                .debug_selector(|| "wide-body".into())
                                .child("Wide popover"),
                        )
                        .child(crate::el_button().label("Open")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view.debug_bounds("tooltip-root").expect("popover trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("tooltip-popup").expect("popover popup");
        let body = view.debug_bounds("wide-body").expect("popover body");
        assert!(
            popup.size.width >= px(480.),
            "popup {} collapsed below the requested 480px",
            popup.size.width
        );
        assert!(body.right() <= popup.right());
    }

    #[gpui::test]
    fn persistent_popover_ignores_backdrop_and_escape(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_popover()
                        .id("popover-persistent")
                        .trigger(TooltipTrigger::Click)
                        .persistent(true)
                        .content(
                            div()
                                .id("persistent-body")
                                .debug_selector(|| "persistent-body".into())
                                .w(px(220.))
                                .h(px(80.))
                                .child("Keep me open"),
                        )
                        .child(crate::el_button().label("Open")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view.debug_bounds("tooltip-root").expect("popover trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("persistent-body").is_some());

        view.simulate_click(gpui::point(px(700.), px(500.)), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("persistent-body").is_some());

        view.simulate_keystrokes("escape");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("persistent-body").is_some());

        view.update(|window, cx| {
            crate::dismiss_popover("popover-persistent", window, cx);
            window.draw(cx).clear(cx);
        });
        assert!(view.debug_bounds("persistent-body").is_none());
    }

    #[gpui::test]
    fn keyboard_opens_reaches_content_and_restores_the_trigger(cx: &mut gpui::TestAppContext) {
        use std::cell::Cell;

        struct Harness {
            trigger: gpui::FocusHandle,
            clicks: Rc<Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let clicks = self.clicks.clone();
                div().size_full().child(
                    el_popover()
                        .id("popover-keyboard")
                        .show_after(Duration::ZERO)
                        .trigger(TooltipTrigger::Click)
                        .title("Details")
                        .content(
                            crate::el_button()
                                .id("popover-action")
                                .label("Act")
                                .onclick(move |_, _, _| clicks.set(clicks.get() + 1)),
                        )
                        .child(
                            div()
                                .id("popover-trigger")
                                .track_focus(&self.trigger)
                                .focusable()
                                .tab_stop(true)
                                .w(px(160.))
                                .h(px(40.)),
                        ),
                )
            }
        }

        let clicks = Rc::new(Cell::new(0));
        let (host, view) = cx.add_window_view({
            let clicks = clicks.clone();
            move |_, cx| Harness {
                trigger: cx.focus_handle().tab_stop(true),
                clicks,
            }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = host.read_with(view, |harness, _| harness.trigger.clone());
        view.update(|window, cx| {
            trigger.focus(window, cx);
            window.draw(cx).clear(cx);
        });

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

        view.simulate_event(gpui::KeyUpEvent { keystroke: enter });
        view.update(|window, cx| {
            window.focus_next(cx);
            window.draw(cx).clear(cx);
        });
        let enter = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap()
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: enter.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.simulate_event(gpui::KeyUpEvent { keystroke: enter });
        assert_eq!(clicks.get(), 1);

        let escape = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os("escape", cx.platform_info().os).unwrap()
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: escape,
            is_held: false,
            prefer_character_input: false,
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        assert!(view.debug_bounds("tooltip-popup").is_none());
        assert!(view.update(|window, _| trigger.is_focused(window)));
    }
}

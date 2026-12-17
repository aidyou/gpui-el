//! Element Plus Carousel and CarouselItem.
//!
//! A horizontal or vertical slide track with controlled/initial index, loop,
//! autoplay, hover pause, arrows, indicators, and change events. Autoplay and
//! slide interpolation use a monotonic clock with explicit frame requests;
//! reduced motion or an inactive window keeps the current slide static.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
    relative,
};

use crate::{Locale, Theme, el_button, el_component_icon, motion, tokens};

type ChangeHandler = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

/// Carousel display direction.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CarouselDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// When navigation arrows are visible.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CarouselArrow {
    Always,
    #[default]
    Hover,
    Never,
}

/// Indicator placement.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CarouselIndicatorPosition {
    #[default]
    Inside,
    Outside,
    None,
}

/// Indicator activation behavior.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CarouselTrigger {
    Hover,
    #[default]
    Click,
}

struct CarouselState {
    active: usize,
    shown: f32,
    from: f32,
    transition_started: Option<Instant>,
    last_autoplay: Option<Instant>,
    hovered: bool,
    focus: gpui::FocusHandle,
}

impl CarouselState {
    fn new(active: usize, focus: gpui::FocusHandle) -> Self {
        Self {
            active,
            shown: active as f32,
            from: active as f32,
            transition_started: None,
            last_autoplay: None,
            hovered: false,
            focus,
        }
    }

    fn set_active(&mut self, active: usize) {
        if self.active == active {
            return;
        }
        self.from = self.shown;
        self.active = active;
        self.transition_started = Some(Instant::now());
        self.last_autoplay = None;
    }
}

/// Creates a Carousel with a stable call-site ID.
#[track_caller]
pub fn el_carousel() -> Carousel {
    Carousel::new()
}

/// An Element Plus carousel.
#[derive(IntoElement)]
#[must_use]
pub struct Carousel {
    id: ElementId,
    items: Vec<CarouselItem>,
    active: Option<usize>,
    initial_index: usize,
    height: f32,
    direction: CarouselDirection,
    loop_: bool,
    autoplay: bool,
    interval: Duration,
    pause_on_hover: bool,
    arrow: CarouselArrow,
    indicator_position: CarouselIndicatorPosition,
    trigger: CarouselTrigger,
    onchange: Option<ChangeHandler>,
    accessibility_label: Option<SharedString>,
}

impl Default for Carousel {
    fn default() -> Self {
        Self::new()
    }
}

impl Carousel {
    /// Creates a 300 px horizontal carousel with autoplay and looping enabled.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            items: Vec::new(),
            active: None,
            initial_index: 0,
            height: 300.,
            direction: CarouselDirection::Horizontal,
            loop_: true,
            autoplay: true,
            interval: Duration::from_millis(3000),
            pause_on_hover: true,
            arrow: CarouselArrow::Hover,
            indicator_position: CarouselIndicatorPosition::Inside,
            trigger: CarouselTrigger::Hover,
            onchange: None,
            accessibility_label: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn item(mut self, item: CarouselItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = CarouselItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets the controlled active index.
    pub fn active(mut self, active: usize) -> Self {
        self.active = Some(active);
        self
    }

    pub fn initial_index(mut self, index: usize) -> Self {
        self.initial_index = index;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(1.);
        self
    }

    pub fn direction(mut self, direction: CarouselDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn vertical(self) -> Self {
        self.direction(CarouselDirection::Vertical)
    }

    pub fn loop_(mut self, loop_: bool) -> Self {
        self.loop_ = loop_;
        self
    }

    pub fn autoplay(mut self, autoplay: bool) -> Self {
        self.autoplay = autoplay;
        self
    }

    pub fn interval(mut self, interval: Duration) -> Self {
        self.interval = interval;
        self
    }

    pub fn pause_on_hover(mut self, pause: bool) -> Self {
        self.pause_on_hover = pause;
        self
    }

    pub fn arrow(mut self, arrow: CarouselArrow) -> Self {
        self.arrow = arrow;
        self
    }

    pub fn indicator_position(mut self, position: CarouselIndicatorPosition) -> Self {
        self.indicator_position = position;
        self
    }

    pub fn trigger(mut self, trigger: CarouselTrigger) -> Self {
        self.trigger = trigger;
        self
    }

    pub fn onchange(
        mut self,
        handler: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onchange = Some(Rc::new(handler));
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

/// Creates a named CarouselItem with a stable call-site ID.
#[track_caller]
pub fn el_carousel_item(name: impl Into<SharedString>) -> CarouselItem {
    CarouselItem::new(name)
}

/// One carousel slide.
#[must_use]
pub struct CarouselItem {
    id: ElementId,
    name: SharedString,
    label: Option<SharedString>,
    content: AnyElement,
}

impl CarouselItem {
    /// Creates a slide with a stable call-site ID and explicit name.
    #[track_caller]
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            name: name.into(),
            label: None,
            content: div().into_any_element(),
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }
}

fn step_index(current: usize, len: usize, forward: bool, loop_: bool) -> usize {
    if len == 0 {
        return 0;
    }
    let current = current.min(len - 1);
    if forward {
        if current.saturating_add(1) >= len {
            if loop_ { 0 } else { current }
        } else {
            current + 1
        }
    } else if current == 0 {
        if loop_ { len - 1 } else { current }
    } else {
        current - 1
    }
}

impl RenderOnce for Carousel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = Locale::current(cx);
        let theme = Theme::current(cx);
        let colors = theme.colors();
        let len = self.items.len();
        let initial = self.initial_index.min(len.saturating_sub(1));
        let state = window.use_keyed_state(self.id.clone(), cx, move |_, cx| {
            CarouselState::new(initial, cx.focus_handle())
        });
        if let Some(active) = self.active {
            let active = active.min(len.saturating_sub(1));
            if state.read(cx).active != active {
                state.update(cx, |state, _| state.set_active(active));
            }
        }
        let hovered = state.read(cx).hovered;
        let keyboard_focused = state.read(cx).focus.contains_focused(window, cx);
        let reduced = Theme::motion_reduced(cx);
        let mut shown = state.read(cx).shown;
        let mut transitioning = false;
        if let Some(started) = state.read(cx).transition_started {
            let target = state.read(cx).active as f32;
            if reduced {
                shown = target;
                state.update(cx, |state, _| state.transition_started = None);
            } else {
                let progress = (started.elapsed().as_secs_f32() / 0.3).clamp(0., 1.);
                shown = state.read(cx).from
                    + (target - state.read(cx).from) * motion::ease_in_out(progress);
                transitioning = progress < 1.;
                if !transitioning {
                    state.update(cx, |state, _| state.transition_started = None);
                }
            }
        }
        if reduced {
            shown = state.read(cx).active as f32;
        }
        if shown != state.read(cx).shown {
            state.update(cx, |state, _| state.shown = shown);
        }

        let autoplay_active = self.autoplay
            && len > 1
            && !reduced
            && window.is_window_active()
            && !(self.pause_on_hover && hovered)
            && !keyboard_focused;
        if autoplay_active {
            let now = Instant::now();
            let elapsed = state
                .read(cx)
                .last_autoplay
                .map_or(Duration::ZERO, |last| now.duration_since(last));
            if elapsed >= self.interval {
                let previous = state.read(cx).active;
                let next = step_index(previous, len, true, self.loop_);
                state.update(cx, |state, _| state.set_active(next));
                if let Some(handler) = self.onchange.as_ref() {
                    handler(next, previous, window, cx);
                }
            } else if state.read(cx).last_autoplay.is_none() {
                state.update(cx, |state, _| state.last_autoplay = Some(now));
            }
        } else {
            state.update(cx, |state, _| state.last_autoplay = None);
        }
        if transitioning || autoplay_active {
            window.request_animation_frame();
        }

        let label = self
            .accessibility_label
            .clone()
            .unwrap_or_else(|| locale.carousel_label().into());
        let mut root = div()
            .id(self.id.clone())
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .debug_selector(|| "carousel".into())
            .role(gpui::Role::Group)
            .aria_label(label)
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .track_focus(&state.read(cx).focus)
            .tab_stop(true)
            .focusable()
            .on_key_down({
                let state = state.clone();
                let onchange = self.onchange.clone();
                move |event: &gpui::KeyDownEvent, window, cx| {
                    let key = event.keystroke.key.as_str();
                    let forward = matches!(key, "right" | "down");
                    let backward = matches!(key, "left" | "up");
                    let target = if key == "home" {
                        Some(0)
                    } else if key == "end" {
                        Some(len.saturating_sub(1))
                    } else if forward || backward {
                        let current = state.read(cx).active;
                        Some(step_index(current, len, forward, self.loop_))
                    } else {
                        None
                    };
                    let Some(target) = target else {
                        return;
                    };
                    let old = state.read(cx).active;
                    if target == old {
                        return;
                    }
                    state.update(cx, |state, _| state.set_active(target));
                    if let Some(handler) = onchange.as_ref() {
                        handler(target, old, window, cx);
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                    window.refresh();
                }
            });
        let mut viewport = div()
            .id((self.id.clone(), "viewport"))
            .debug_selector(|| "carousel-viewport".into())
            .relative()
            .w_full()
            .h(px(self.height))
            .overflow_hidden()
            .on_hover({
                let state = state.clone();
                move |hovered, window, cx| {
                    state.update(cx, |state, _| {
                        state.hovered = *hovered;
                        state.last_autoplay = None;
                    });
                    window.refresh();
                }
            });
        let mut track = div().absolute();
        match self.direction {
            CarouselDirection::Horizontal => {
                track = track
                    .left(relative(-shown))
                    .w(relative(len.max(1) as f32))
                    .h_full()
                    .flex();
            }
            CarouselDirection::Vertical => {
                track = track
                    .top(relative(-shown))
                    .h(relative(len.max(1) as f32))
                    .w_full()
                    .flex()
                    .flex_col();
            }
        }
        let item_labels: Vec<Option<SharedString>> =
            self.items.iter().map(|item| item.label.clone()).collect();
        for item in self.items {
            let mut slide = div()
                .id(item.id)
                .role(gpui::Role::Group)
                .aria_label(item.name.clone())
                .flex_none()
                .overflow_hidden();
            match self.direction {
                CarouselDirection::Horizontal => {
                    slide = slide.w(relative(1. / len.max(1) as f32)).h_full()
                }
                CarouselDirection::Vertical => {
                    slide = slide.w_full().h(relative(1. / len.max(1) as f32))
                }
            }
            track = track.child(slide.child(item.content));
        }
        viewport = viewport.child(track);

        let show_arrows = self.arrow != CarouselArrow::Never
            && (self.arrow == CarouselArrow::Always || hovered || keyboard_focused)
            && len > 1;
        if show_arrows {
            let active = state.read(cx).active;
            let previous = step_index(active, len, false, self.loop_);
            let next = step_index(active, len, true, self.loop_);
            let state = state.clone();
            let onchange = self.onchange.clone();
            let prev_button = el_button()
                .id("carousel-previous")
                .circle()
                .icon(el_component_icon("arrow-left"))
                .accessibility_label(locale.carousel_previous())
                .disabled(previous == active && !self.loop_)
                .onclick({
                    let state = state.clone();
                    let onchange = onchange.clone();
                    move |_, window, cx| {
                        let old = state.read(cx).active;
                        let target = step_index(old, len, false, self.loop_);
                        if target == old {
                            return;
                        }
                        state.update(cx, |state, _| state.set_active(target));
                        if let Some(handler) = onchange.as_ref() {
                            handler(target, old, window, cx);
                        }
                        window.refresh();
                    }
                });
            let next_button = el_button()
                .id("carousel-next")
                .circle()
                .icon(el_component_icon("arrow-right"))
                .accessibility_label(locale.carousel_next())
                .disabled(next == active && !self.loop_)
                .onclick({
                    let state = state.clone();
                    move |_, window, cx| {
                        let old = state.read(cx).active;
                        let target = step_index(old, len, true, self.loop_);
                        if target == old {
                            return;
                        }
                        state.update(cx, |state, _| state.set_active(target));
                        if let Some(handler) = onchange.as_ref() {
                            handler(target, old, window, cx);
                        }
                        window.refresh();
                    }
                });
            viewport = viewport
                .child(
                    div()
                        .debug_selector(|| "carousel-previous".into())
                        .absolute()
                        .left(px(16.))
                        .top(relative(0.5))
                        .mt(px(-18.))
                        .child(prev_button),
                )
                .child(
                    div()
                        .debug_selector(|| "carousel-next".into())
                        .absolute()
                        .right(px(16.))
                        .top(relative(0.5))
                        .mt(px(-18.))
                        .child(next_button),
                );
        }

        root = root.child(viewport);

        if self.indicator_position != CarouselIndicatorPosition::None && len > 0 {
            let active = state.read(cx).active;
            let mut indicators = div().flex().gap(px(4.));
            if self.indicator_position == CarouselIndicatorPosition::Outside {
                indicators = indicators.relative().mt(px(8.));
            } else {
                indicators = indicators.absolute();
            }
            match self.direction {
                CarouselDirection::Horizontal => {
                    indicators = indicators.when(
                        self.indicator_position == CarouselIndicatorPosition::Inside,
                        |el| el.bottom(px(12.)).left(relative(0.5)).ml(px(-60.)),
                    );
                }
                CarouselDirection::Vertical => {
                    indicators = indicators.flex_col().when(
                        self.indicator_position == CarouselIndicatorPosition::Inside,
                        |el| el.right(px(12.)).top(relative(0.5)).mt(px(-30.)),
                    );
                }
            }
            for (index, label) in item_labels.iter().enumerate() {
                let hover_state = state.clone();
                let hover_onchange = self.onchange.clone();
                let click_state = state.clone();
                let click_onchange = self.onchange.clone();
                let trigger = self.trigger;
                let mut indicator = div()
                    .id((self.id.clone(), format!("indicator-{index}")))
                    .debug_selector(move || format!("carousel-indicator-{index}"))
                    .w(px(30.))
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .role(gpui::Role::Button)
                    .aria_label(
                        label
                            .clone()
                            .unwrap_or_else(|| locale.carousel_indicator(index + 1).into()),
                    )
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |style| style.border_color(colors.focus).border_2())
                    .child(
                        div()
                            .w(px(24.))
                            .h(px(2.))
                            .rounded(px(1.))
                            .bg(if index == active {
                                colors.brand
                            } else {
                                colors.text_secondary
                            })
                            .opacity(if index == active { 1. } else { 0.48 }),
                    )
                    .on_hover(move |hovered, window, cx| {
                        if *hovered && trigger == CarouselTrigger::Hover {
                            let old = hover_state.read(cx).active;
                            if old == index {
                                return;
                            }
                            hover_state.update(cx, |state, _| state.set_active(index));
                            if let Some(handler) = hover_onchange.as_ref() {
                                handler(index, old, window, cx);
                            }
                            window.refresh();
                        }
                    })
                    .on_click(move |_, window, cx| {
                        let old = click_state.read(cx).active;
                        if old == index {
                            return;
                        }
                        click_state.update(cx, |state, _| state.set_active(index));
                        if let Some(handler) = click_onchange.as_ref() {
                            handler(index, old, window, cx);
                        }
                        window.refresh();
                    });
                if let Some(label) = label {
                    indicator = indicator.child(
                        div()
                            .absolute()
                            .bottom(px(6.))
                            .text_size(px(tokens::font_size::SMALL))
                            .text_color(colors.text_primary)
                            .child(label.clone()),
                    );
                }
                indicators = indicators.child(indicator);
            }
            root = root.child(indicators);
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn defaults_and_index_steps_are_bounded() {
        let carousel = el_carousel();
        assert_eq!(carousel.height, 300.);
        assert_eq!(carousel.direction, CarouselDirection::Horizontal);
        assert!(carousel.loop_);
        assert!(carousel.autoplay);
        assert_eq!(carousel.interval, Duration::from_millis(3000));
        assert_eq!(step_index(0, 3, false, true), 2);
        assert_eq!(step_index(2, 3, true, true), 0);
        assert_eq!(step_index(2, 3, true, false), 2);
        assert_eq!(step_index(0, 0, true, true), 0);
    }

    struct Harness {
        changes: Rc<RefCell<Vec<(usize, usize)>>>,
    }

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            let changes = self.changes.clone();
            div().size_full().p(px(20.)).child(
                el_carousel()
                    .id("carousel-test")
                    .height(180.)
                    .autoplay(false)
                    .arrow(CarouselArrow::Always)
                    .item(
                        el_carousel_item("a")
                            .id("carousel-a")
                            .label("A")
                            .content(div().child("First")),
                    )
                    .item(
                        el_carousel_item("b")
                            .id("carousel-b")
                            .label("B")
                            .content(div().child("Second")),
                    )
                    .item(
                        el_carousel_item("c")
                            .id("carousel-c")
                            .label("C")
                            .content(div().child("Third")),
                    )
                    .onchange(move |current, previous, _, _| {
                        changes.borrow_mut().push((current, previous));
                    }),
            )
        }
    }

    #[gpui::test]
    fn arrows_and_indicators_report_single_changes(cx: &mut gpui::TestAppContext) {
        let changes = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                cx.set_reduce_motion(true);
                Harness { changes }
            }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let next = view.debug_bounds("carousel-next").expect("next arrow");
        view.simulate_click(next.center(), gpui::Modifiers::default());
        assert_eq!(*changes.borrow(), vec![(1, 0)]);
        let indicator = view
            .debug_bounds("carousel-indicator-2")
            .expect("third indicator");
        view.simulate_click(indicator.center(), gpui::Modifiers::default());
        assert_eq!(*changes.borrow(), vec![(1, 0), (2, 1)]);
    }
}

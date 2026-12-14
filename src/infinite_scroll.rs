//! Element Plus InfiniteScroll.
//!
//! A native scroll container that requests more data near its bottom edge. It
//! supports disabled/loading/finished states, throttle delay, trigger distance,
//! immediate short-content loading, custom indicators, and wheel propagation
//! isolation. The host owns the data and updates `loading`/`finished`.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, ElementId, Entity, FocusHandle, IntoElement, RenderOnce, ScrollHandle,
    SharedString, Window, canvas, div, prelude::*, px,
};

use crate::{Locale, Theme, tokens};

type LoadHandler = Rc<dyn Fn(&mut Window, &mut App)>;

struct InfiniteScrollState {
    handle: ScrollHandle,
    focus: FocusHandle,
    last_offset: f32,
    last_request: Option<Instant>,
    immediate_checked: bool,
}

/// Creates an InfiniteScroll with a stable call-site ID.
#[track_caller]
pub fn el_infinite_scroll() -> InfiniteScroll {
    InfiniteScroll::new()
}

/// An Element Plus infinite-scroll container.
#[derive(IntoElement)]
#[must_use]
pub struct InfiniteScroll {
    scrollbar_always: bool,
    id: ElementId,
    content: AnyElement,
    height: f32,
    distance: f32,
    delay: Duration,
    disabled: bool,
    immediate: bool,
    finished: bool,
    loading: bool,
    loading_indicator: Option<AnyElement>,
    finished_indicator: Option<AnyElement>,
    onload: Option<LoadHandler>,
    accessibility_label: Option<SharedString>,
}

impl Default for InfiniteScroll {
    fn default() -> Self {
        Self::new()
    }
}

impl InfiniteScroll {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    /// Creates a 320 px scroll container with a 200 ms load throttle.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            content: div().into_any_element(),
            height: 320.,
            distance: 0.,
            delay: Duration::from_millis(200),
            disabled: false,
            immediate: true,
            finished: false,
            loading: false,
            loading_indicator: None,
            finished_indicator: None,
            onload: None,
            accessibility_label: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(1.);
        self
    }

    /// Distance from the bottom edge that triggers loading, in logical pixels.
    pub fn distance(mut self, distance: f32) -> Self {
        self.distance = distance.max(0.);
        self
    }

    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn immediate(mut self, immediate: bool) -> Self {
        self.immediate = immediate;
        self
    }

    pub fn finished(mut self, finished: bool) -> Self {
        self.finished = finished;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn loading_indicator(mut self, indicator: impl IntoElement) -> Self {
        self.loading_indicator = Some(indicator.into_any_element());
        self
    }

    pub fn finished_indicator(mut self, indicator: impl IntoElement) -> Self {
        self.finished_indicator = Some(indicator.into_any_element());
        self
    }

    pub fn onload(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onload = Some(Rc::new(handler));
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

fn near_bottom(offset: f32, max_offset: f32, distance: f32) -> bool {
    max_offset + offset <= distance
}

fn request_load(
    state: &Entity<InfiniteScrollState>,
    onload: Option<&LoadHandler>,
    delay: Duration,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(handler) = onload else {
        return;
    };
    let now = Instant::now();
    let allowed = state.update(cx, |state, _| {
        let allowed = state
            .last_request
            .is_none_or(|last| now.duration_since(last) >= delay);
        if allowed {
            state.last_request = Some(now);
        }
        allowed
    });
    if allowed {
        handler(window, cx);
        window.refresh();
    }
}

impl RenderOnce for InfiniteScroll {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = Locale::current(cx);
        let theme = Theme::current(cx);
        let colors = theme.colors();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| InfiniteScrollState {
            handle: ScrollHandle::new(),
            focus: cx.focus_handle(),
            last_offset: 0.,
            last_request: None,
            immediate_checked: false,
        });
        let immediate = self.immediate;
        let disabled = self.disabled;
        let finished = self.finished;
        let loading = self.loading;
        let label = self
            .accessibility_label
            .clone()
            .unwrap_or_else(|| locale.infinite_scroll_label().into());
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "infinite-scroll".into())
            .role(gpui::Role::Group)
            .aria_label(label)
            .h(px(self.height))
            .overflow_y_scroll()
            .track_scroll(&state.read(cx).handle)
            .track_focus(&state.read(cx).focus)
            .tab_stop(true)
            .focus_visible(move |style| {
                style.shadow(vec![gpui::BoxShadow {
                    color: colors.focus,
                    offset: gpui::point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(2.),
                    inset: true,
                }])
            })
            .on_key_down({
                let state = state.clone();
                let onload = self.onload.clone();
                let delay = self.delay;
                let distance = self.distance;
                move |event, window, cx| {
                    if !state.read(cx).focus.is_focused(window) {
                        return;
                    }
                    let handle = state.read(cx).handle.clone();
                    let previous = handle.offset();
                    let max = handle.max_offset().y;
                    let page = handle.bounds().size.height;
                    let next = match event.keystroke.key.as_str() {
                        "up" => previous.y + px(40.),
                        "down" => previous.y - px(40.),
                        "pageup" => previous.y + page,
                        "pagedown" => previous.y - page,
                        "home" => px(0.),
                        "end" => -max,
                        _ => return,
                    }
                    .clamp(-max, px(0.));
                    handle.set_offset(gpui::point(previous.x, next));
                    state.update(cx, |state, _| state.last_offset = f32::from(next));
                    if !disabled
                        && !finished
                        && !loading
                        && next < previous.y
                        && near_bottom(f32::from(next), f32::from(max), distance)
                    {
                        request_load(&state, onload.as_ref(), delay, window, cx);
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                    window.refresh();
                }
            })
            .on_scroll({
                let state = state.clone();
                let onload = self.onload.clone();
                let delay = self.delay;
                let distance = self.distance;
                move |_, window, cx| {
                    cx.stop_propagation();
                    if disabled || finished || loading {
                        return;
                    }
                    let offset = f32::from(state.read(cx).handle.offset().y);
                    let max_offset = f32::from(state.read(cx).handle.max_offset().y);
                    let previous = state.read(cx).last_offset;
                    state.update(cx, |state, _| state.last_offset = offset);
                    if offset > previous || !near_bottom(offset, max_offset, distance) {
                        return;
                    }
                    request_load(&state, onload.as_ref(), delay, window, cx);
                }
            })
            .child(self.content);
        if self.loading {
            root = root.child(
                div()
                    .min_h(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(tokens::font_size::SMALL))
                    .text_color(colors.text_secondary)
                    .child(
                        self.loading_indicator
                            .unwrap_or_else(|| locale.infinite_scroll_loading().into_any_element()),
                    ),
            );
        } else if self.finished {
            root =
                root.child(
                    div()
                        .min_h(px(40.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(tokens::font_size::SMALL))
                        .text_color(colors.text_secondary)
                        .child(self.finished_indicator.unwrap_or_else(|| {
                            locale.infinite_scroll_finished().into_any_element()
                        })),
                );
        }
        if immediate {
            let check_state = state.clone();
            let onload = self.onload.clone();
            let delay = self.delay;
            root = root.child(
                canvas(
                    move |_, window, cx| {
                        if disabled || finished || loading || check_state.read(cx).immediate_checked
                        {
                            return;
                        }
                        check_state.update(cx, |state, _| state.immediate_checked = true);
                        let max_offset = f32::from(check_state.read(cx).handle.max_offset().y);
                        if max_offset <= 0. {
                            request_load(&check_state, onload.as_ref(), delay, window, cx);
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_0(),
            );
        }
        let onload = self.onload;
        let delay = self.delay;
        let distance = self.distance;
        let handle = state.read(cx).handle.clone();
        crate::el_scrollbar()
            .id((self.id, "chrome"))
            .axis(gpui::Axis::Vertical)
            .always(self.scrollbar_always)
            .onscroll(move |event, window, cx| {
                let offset = -event.scroll_top;
                let previous = state.read(cx).last_offset;
                state.update(cx, |state, _| state.last_offset = offset);
                let max = f32::from(state.read(cx).handle.max_offset().y);
                if !disabled
                    && !finished
                    && !loading
                    && offset < previous
                    && near_bottom(offset, max, distance)
                {
                    request_load(&state, onload.as_ref(), delay, window, cx);
                }
            })
            .decorate(root, handle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn defaults_and_bottom_threshold_are_bounded() {
        let scroll = el_infinite_scroll();
        assert_eq!(scroll.height, 320.);
        assert_eq!(scroll.distance, 0.);
        assert_eq!(scroll.delay, Duration::from_millis(200));
        assert!(scroll.immediate);
        assert!(near_bottom(-90., 100., 10.));
        assert!(!near_bottom(-89., 100., 10.));
        assert_eq!(el_infinite_scroll().height(0.).height, 1.);
        assert_eq!(el_infinite_scroll().distance(-1.).distance, 0.);
    }

    struct Harness {
        loads: Rc<Cell<usize>>,
        disabled: bool,
        loading: bool,
        finished: bool,
    }

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            let loads = self.loads.clone();
            div().size_full().child(
                el_infinite_scroll()
                    .id("infinite-scroll-test")
                    .height(120.)
                    .disabled(self.disabled)
                    .loading(self.loading)
                    .finished(self.finished)
                    .content(div().h(px(40.)).child("Short content"))
                    .onload(move |_, _| loads.set(loads.get() + 1)),
            )
        }
    }

    #[gpui::test]
    fn immediate_short_content_requests_once(cx: &mut gpui::TestAppContext) {
        let loads = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view({
            let loads = loads.clone();
            move |_, _| Harness {
                loads,
                disabled: false,
                loading: false,
                finished: false,
            }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        assert_eq!(loads.get(), 1);
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        assert_eq!(loads.get(), 1);
    }

    #[gpui::test]
    fn keyboard_reaches_the_end_and_requests_more_only_once(cx: &mut gpui::TestAppContext) {
        struct LongList(Rc<Cell<usize>>);
        impl gpui::Render for LongList {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let loads = self.0.clone();
                div().size_full().child(
                    el_infinite_scroll()
                        .height(120.)
                        .immediate(false)
                        .content(
                            div()
                                .w_full()
                                .h(px(600.))
                                .flex_none()
                                .debug_selector(|| "long-content".into()),
                        )
                        .onload(move |_, _| loads.set(loads.get() + 1)),
                )
            }
        }
        let loads = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view(|_, _| LongList(loads.clone()));
        view.update(|window, cx| {
            window.activate_window();
            window.draw(cx).clear(cx);
        });
        view.run_until_parked();
        let viewport = view.debug_bounds("infinite-scroll").unwrap();
        view.simulate_click(viewport.center(), gpui::Modifiers::default());
        view.update(|window, cx| {
            assert!(window.focused(cx).is_some(), "viewport must take focus");
            window.draw(cx).clear(cx);
        });
        let top = view.debug_bounds("long-content").unwrap().top();
        view.simulate_keystrokes("pagedown");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("long-content").unwrap().top() < top);
        assert_eq!(loads.get(), 0);
        view.simulate_keystrokes("end");
        view.simulate_keystrokes("end");
        assert_eq!(loads.get(), 1);
    }

    #[gpui::test]
    fn disabled_loading_and_finished_block_immediate_load(cx: &mut gpui::TestAppContext) {
        for (disabled, loading, finished) in [
            (true, false, false),
            (false, true, false),
            (false, false, true),
        ] {
            let loads = Rc::new(Cell::new(0));
            let (_, view) = cx.add_window_view({
                let loads = loads.clone();
                move |_, _| Harness {
                    loads,
                    disabled,
                    loading,
                    finished,
                }
            });
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
            assert_eq!(loads.get(), 0);
        }
    }
}

//! Element Plus Tour and TourStep.
//!
//! A native guided walkthrough with target bounds, twelve placements, optional
//! mask, keyboard focus trapping, previous/next/finish/close actions, and
//! controlled or internal open/current state. Mount the Tour at the window root
//! so its absolute overlay covers the client area.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, ElementId, FocusHandle, IntoElement, Pixels, Point,
    RenderOnce, SharedString, Size, Window, div, point, prelude::*, px, size,
};

use crate::{
    Locale, PopupPlacement, Theme, dialog::cycle_focus, el_button, el_component_icon, popup, tokens,
};

type Target = Rc<dyn Fn(&Window) -> Option<Bounds<Pixels>>>;
type CloseHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type FinishHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type ChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Tour card color treatment.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TourType {
    #[default]
    Default,
    Primary,
}

struct TourState {
    open: bool,
    current: usize,
    was_open: bool,
    panel: FocusHandle,
    end: FocusHandle,
}

/// Creates a Tour with a stable call-site ID.
#[track_caller]
pub fn el_tour() -> Tour {
    Tour::new()
}

/// An Element Plus guided tour.
#[derive(IntoElement)]
#[must_use]
pub struct Tour {
    id: ElementId,
    steps: Vec<TourStep>,
    open: Option<bool>,
    default_open: bool,
    current: Option<usize>,
    default_current: usize,
    mask: bool,
    show_arrow: bool,
    show_close: bool,
    close_on_press_escape: bool,
    target_area_clickable: bool,
    placement: PopupPlacement,
    gap: f32,
    kind: TourType,
    onclose: Option<CloseHandler>,
    onfinish: Option<FinishHandler>,
    onchange: Option<ChangeHandler>,
    accessibility_label: Option<SharedString>,
}

impl Default for Tour {
    fn default() -> Self {
        Self::new()
    }
}

impl Tour {
    /// Creates a closed tour with a bottom-centered card and mask enabled.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            steps: Vec::new(),
            open: None,
            default_open: false,
            current: None,
            default_current: 0,
            mask: true,
            show_arrow: true,
            show_close: true,
            close_on_press_escape: true,
            target_area_clickable: true,
            placement: PopupPlacement::Bottom,
            gap: 6.,
            kind: TourType::Default,
            onclose: None,
            onfinish: None,
            onchange: None,
            accessibility_label: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn step(mut self, step: TourStep) -> Self {
        self.steps.push(step);
        self
    }

    pub fn steps(mut self, steps: impl IntoIterator<Item = TourStep>) -> Self {
        self.steps.extend(steps);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn current(mut self, current: usize) -> Self {
        self.current = Some(current);
        self
    }

    pub fn default_current(mut self, current: usize) -> Self {
        self.default_current = current;
        self
    }

    pub fn mask(mut self, mask: bool) -> Self {
        self.mask = mask;
        self
    }

    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    pub fn show_close(mut self, show: bool) -> Self {
        self.show_close = show;
        self
    }

    pub fn close_on_press_escape(mut self, close: bool) -> Self {
        self.close_on_press_escape = close;
        self
    }

    pub fn target_area_clickable(mut self, clickable: bool) -> Self {
        self.target_area_clickable = clickable;
        self
    }

    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.);
        self
    }

    pub fn kind(mut self, kind: TourType) -> Self {
        self.kind = kind;
        self
    }

    pub fn primary(self) -> Self {
        self.kind(TourType::Primary)
    }

    pub fn onclose(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.onclose = Some(Rc::new(handler));
        self
    }

    pub fn onfinish(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onfinish = Some(Rc::new(handler));
        self
    }

    pub fn onchange(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.onchange = Some(Rc::new(handler));
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

/// Creates a TourStep with the given title.
#[track_caller]
pub fn el_tour_step(title: impl Into<SharedString>) -> TourStep {
    TourStep::new(title)
}

/// One guided-tour step.
#[must_use]
pub struct TourStep {
    title: SharedString,
    description: Option<SharedString>,
    content: Option<AnyElement>,
    target: Option<Target>,
    placement: Option<PopupPlacement>,
    mask: Option<bool>,
    show_arrow: Option<bool>,
    show_close: Option<bool>,
    kind: Option<TourType>,
}

impl TourStep {
    /// Creates a step with a title and no target (centered card).
    #[track_caller]
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            content: None,
            target: None,
            placement: None,
            mask: None,
            show_arrow: None,
            show_close: None,
            kind: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Sets a native target-bounds provider. The closure is evaluated when the
    /// step is rendered, so moving or resizing targets can be followed.
    pub fn target(mut self, target: impl Fn(&Window) -> Option<Bounds<Pixels>> + 'static) -> Self {
        self.target = Some(Rc::new(target));
        self
    }

    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = Some(placement);
        self
    }

    pub fn mask(mut self, mask: bool) -> Self {
        self.mask = Some(mask);
        self
    }

    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = Some(show);
        self
    }

    pub fn show_close(mut self, show: bool) -> Self {
        self.show_close = Some(show);
        self
    }

    pub fn kind(mut self, kind: TourType) -> Self {
        self.kind = Some(kind);
        self
    }
}

fn mask_regions(
    viewport: Size<Pixels>,
    target: Option<Bounds<Pixels>>,
    gap: f32,
) -> Vec<Bounds<Pixels>> {
    let Some(target) = target else {
        return vec![Bounds::new(Point::default(), viewport)];
    };
    let gap = px(gap);
    let left = (target.left() - gap).max(px(0.));
    let top = (target.top() - gap).max(px(0.));
    let right = (target.right() + gap).min(viewport.width);
    let bottom = (target.bottom() + gap).min(viewport.height);
    vec![
        Bounds::new(point(px(0.), px(0.)), size(viewport.width, top)),
        Bounds::new(
            point(px(0.), bottom),
            size(viewport.width, viewport.height - bottom),
        ),
        Bounds::new(point(px(0.), top), size(left, bottom - top)),
        Bounds::new(
            point(right, top),
            size(viewport.width - right, bottom - top),
        ),
    ]
}

fn blocker(id: ElementId, bounds: Bounds<Pixels>, color: gpui::Hsla) -> impl IntoElement {
    div()
        .id(id)
        .absolute()
        .left(bounds.origin.x)
        .top(bounds.origin.y)
        .w(bounds.size.width)
        .h(bounds.size.height)
        .bg(color)
        .on_click(|_, _, cx| cx.stop_propagation())
}

impl RenderOnce for Tour {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = Locale::current(cx);
        let theme = Theme::current(cx);
        let colors = theme.colors();
        let len = self.steps.len();
        let state = window.use_keyed_state(self.id.clone(), cx, move |_, cx| TourState {
            open: self.default_open,
            current: self.default_current,
            was_open: false,
            panel: cx.focus_handle().tab_index(isize::MIN).tab_stop(false),
            end: cx.focus_handle().tab_index(isize::MAX).tab_stop(true),
        });
        if let Some(open) = self.open {
            state.update(cx, |state, _| state.open = open);
        }
        if let Some(current) = self.current {
            state.update(cx, |state, _| state.current = current);
        }
        state.update(cx, |state, _| {
            state.current = state.current.min(len.saturating_sub(1))
        });
        let open = state.read(cx).open;
        if !open {
            state.update(cx, |state, _| state.was_open = false);
            return div().id(self.id).debug_selector(|| "tour".into());
        }
        if !state.read(cx).was_open {
            state.update(cx, |state, _| state.was_open = true);
            let panel = state.read(cx).panel.clone();
            panel.focus(window, cx);
        }
        let mut steps = self.steps;
        let Some(step) = steps.get_mut(state.read(cx).current) else {
            return div().id(self.id).debug_selector(|| "tour".into());
        };
        let current = state.read(cx).current;
        let viewport = window.viewport_size();
        let target = step.target.as_ref().and_then(|target| target(window));
        let popup_width = px(520.).min(viewport.width - px(16.)).max(px(240.));
        let popup_height = px(220.).min(viewport.height - px(16.)).max(px(160.));
        let popup_size = size(popup_width, popup_height);
        let placement = step.placement.unwrap_or(self.placement);
        let resolved = target.map_or_else(
            || popup::ResolvedPopup {
                placement,
                origin: point(
                    (viewport.width - popup_width) / 2.,
                    (viewport.height - popup_height) / 2.,
                ),
                anchor: popup_width / 2.,
            },
            |target| {
                popup::resolve_placement(placement, &[], target, Some(popup_size), viewport, 12.)
            },
        );
        let kind = step.kind.unwrap_or(self.kind);
        let show_mask = step.mask.unwrap_or(self.mask);
        let show_arrow = step.show_arrow.unwrap_or(self.show_arrow) && target.is_some();
        let show_close = step.show_close.unwrap_or(self.show_close);
        let card_background = if kind == TourType::Primary {
            colors.brand
        } else {
            colors.surface
        };
        let card_text = if kind == TourType::Primary {
            colors.on_brand
        } else {
            colors.text_primary
        };
        let label = self.accessibility_label.clone().unwrap_or_else(|| {
            if step.title.is_empty() {
                locale.tour_label().into()
            } else {
                step.title.clone()
            }
        });
        let close_on_press_escape = self.close_on_press_escape;
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "tour".into())
            .absolute()
            .inset_0();
        if show_mask {
            let mask_color = Theme::modal_mask();
            for (index, region) in mask_regions(viewport, target, self.gap)
                .into_iter()
                .enumerate()
            {
                root = root.child(blocker(
                    (self.id.clone(), format!("mask-{index}")).into(),
                    region,
                    mask_color,
                ));
            }
            if let Some(target) = target
                && !self.target_area_clickable
            {
                root = root.child(blocker(
                    (self.id.clone(), "target-mask").into(),
                    target,
                    mask_color,
                ));
            }
        }

        let state = state.clone();
        let onclose = self.onclose.clone();
        let close = {
            let state = state.clone();
            let onclose = onclose.clone();
            move |window: &mut Window, cx: &mut App| {
                let current = state.read(cx).current;
                state.update(cx, |state, _| state.open = false);
                if let Some(handler) = onclose.as_ref() {
                    handler(current, window, cx);
                }
                window.refresh();
            }
        };
        let mut card = div()
            .id((self.id.clone(), "content"))
            .debug_selector(|| "tour-content".into())
            .absolute()
            .left(resolved.origin.x)
            .top(resolved.origin.y)
            .w(popup_width)
            .max_h(popup_height)
            .p(px(12.))
            .rounded(px(theme.radii().panel))
            .bg(card_background)
            .text_color(card_text)
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .shadow(theme.shadow_light())
            .track_focus(&state.read(cx).panel)
            .tab_group()
            .tab_stop(false)
            .role(gpui::Role::Dialog)
            .aria_label(label)
            .occlude()
            .capture_key_down({
                let panel = state.read(cx).panel.clone();
                let end = state.read(cx).end.clone();
                move |event, window, cx| {
                    if event.keystroke.key == "tab" {
                        cycle_focus(&panel, &end, event.keystroke.modifiers.shift, window, cx);
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                }
            })
            .on_key_down({
                let close = close.clone();
                move |event, window, cx| {
                    if event.keystroke.key == "escape" && close_on_press_escape {
                        close(window, cx);
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                }
            });
        if show_close {
            card = card.child(
                div()
                    .id((self.id.clone(), "close"))
                    .debug_selector(|| "tour-close".into())
                    .absolute()
                    .top_0()
                    .right_0()
                    .size(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(card_text)
                    .focusable()
                    .tab_stop(true)
                    .role(gpui::Role::Button)
                    .aria_label(locale.tag_close())
                    .on_click({
                        let close = close.clone();
                        move |_: &ClickEvent, window, cx| {
                            close(window, cx);
                            cx.stop_propagation();
                        }
                    })
                    .child(el_component_icon("close").size(16.)),
            );
        }
        card = card.child(
            div()
                .pr(if show_close { px(32.) } else { px(0.) })
                .pb(px(12.))
                .text_size(px(tokens::font_size::MEDIUM))
                .font_weight(tokens::FONT_WEIGHT_PRIMARY)
                .child(step.title.clone()),
        );
        if let Some(content) = step.content.take() {
            card = card.child(
                div()
                    .pb(px(12.))
                    .text_size(px(tokens::font_size::BASE))
                    .line_height(px(23.))
                    .child(content),
            );
        } else if let Some(description) = step.description.clone() {
            card = card.child(
                div()
                    .pb(px(12.))
                    .text_size(px(tokens::font_size::BASE))
                    .line_height(px(23.))
                    .child(description),
            );
        }
        let onchange = self.onchange.clone();
        let onfinish = self.onfinish.clone();
        let prev_button = el_button()
            .id("tour-previous")
            .small()
            .label(locale.tour_previous())
            .disabled(current == 0)
            .onclick({
                let state = state.clone();
                let onchange = onchange.clone();
                move |_, window, cx| {
                    let old = state.read(cx).current;
                    if old == 0 {
                        return;
                    }
                    state.update(cx, |state, _| state.current = old - 1);
                    if let Some(handler) = onchange.as_ref() {
                        handler(old - 1, window, cx);
                    }
                    window.refresh();
                }
            });
        let next_button = el_button()
            .id("tour-next")
            .small()
            .primary()
            .label(if current + 1 >= len {
                locale.tour_finish()
            } else {
                locale.tour_next()
            })
            .onclick({
                let state = state.clone();
                let onchange = onchange.clone();
                let onfinish = onfinish.clone();
                move |_, window, cx| {
                    let old = state.read(cx).current;
                    if old + 1 >= len {
                        state.update(cx, |state, _| state.open = false);
                        if let Some(handler) = onfinish.as_ref() {
                            handler(window, cx);
                        }
                    } else {
                        state.update(cx, |state, _| state.current = old + 1);
                        if let Some(handler) = onchange.as_ref() {
                            handler(old + 1, window, cx);
                        }
                    }
                    window.refresh();
                }
            });
        card = card.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(div().flex().gap(px(6.)).children((0..len).map(|index| {
                    div()
                        .w(px(6.))
                        .h(px(6.))
                        .rounded(px(theme.radii().small_control))
                        .bg(if index == current {
                            if kind == TourType::Primary {
                                colors.on_brand
                            } else {
                                colors.brand
                            }
                        } else if kind == TourType::Primary {
                            colors.on_brand.opacity(0.25)
                        } else {
                            colors.info.opacity(0.25)
                        })
                })))
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(
                            div()
                                .debug_selector(|| "tour-previous".into())
                                .child(prev_button),
                        )
                        .child(
                            div()
                                .debug_selector(|| "tour-next".into())
                                .child(next_button),
                        ),
                ),
        );
        card = card.child(
            div()
                .id((self.id.clone(), "focus-end"))
                .absolute()
                .size_0()
                .track_focus(&state.read(cx).end),
        );
        if show_arrow {
            card = card.child(popup::arrow(
                resolved.placement,
                popup_size,
                crate::theme::SemanticColors::to_u32(card_background),
                resolved.anchor,
            ));
        }
        root = root.child(card);
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn mask_regions_leave_the_target_hole() {
        let viewport = size(px(800.), px(600.));
        let target = Bounds::new(point(px(300.), px(200.)), size(px(200.), px(100.)));
        let regions = mask_regions(viewport, Some(target), 6.);
        assert_eq!(regions.len(), 4);
        assert_eq!(regions[0].size.height, px(194.));
        assert_eq!(regions[1].origin.y, px(306.));
        assert_eq!(regions[2].size.width, px(294.));
        assert_eq!(regions[3].origin.x, px(506.));
        assert_eq!(
            mask_regions(viewport, None, 6.),
            vec![Bounds::new(Point::default(), viewport)]
        );
    }

    struct Harness {
        closes: Rc<Cell<usize>>,
        finishes: Rc<Cell<usize>>,
        changes: Rc<Cell<usize>>,
    }

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            let closes = self.closes.clone();
            let finishes = self.finishes.clone();
            let changes = self.changes.clone();
            div().size_full().child(
                el_tour()
                    .id("tour-test")
                    .default_open(true)
                    .mask(false)
                    .step(el_tour_step("First").description("Step one"))
                    .step(el_tour_step("Second").description("Step two"))
                    .onclose(move |_, _, _| closes.set(closes.get() + 1))
                    .onfinish(move |_, _| finishes.set(finishes.get() + 1))
                    .onchange(move |_, _, _| changes.set(changes.get() + 1)),
            )
        }
    }

    #[gpui::test]
    fn next_finish_and_close_events_fire_once(cx: &mut gpui::TestAppContext) {
        let closes = Rc::new(Cell::new(0));
        let finishes = Rc::new(Cell::new(0));
        let changes = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view({
            let closes = closes.clone();
            let finishes = finishes.clone();
            let changes = changes.clone();
            move |_, _| Harness {
                closes,
                finishes,
                changes,
            }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let next = view.debug_bounds("tour-next").expect("next button");
        view.simulate_click(next.center(), gpui::Modifiers::default());
        assert_eq!(changes.get(), 1);
        let finish = view.debug_bounds("tour-next").expect("finish button");
        view.simulate_click(finish.center(), gpui::Modifiers::default());
        assert_eq!(finishes.get(), 1);
        assert_eq!(closes.get(), 0);
    }

    #[gpui::test]
    fn close_button_reports_current_step(cx: &mut gpui::TestAppContext) {
        let closes = Rc::new(Cell::new(0));
        let finishes = Rc::new(Cell::new(0));
        let changes = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view({
            let closes = closes.clone();
            let finishes = finishes.clone();
            let changes = changes.clone();
            move |_, _| Harness {
                closes,
                finishes,
                changes,
            }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let close = view.debug_bounds("tour-close").expect("close button");
        view.simulate_click(close.center(), gpui::Modifiers::default());
        assert_eq!(closes.get(), 1);
        assert_eq!(finishes.get(), 0);
        assert_eq!(changes.get(), 0);
    }
}

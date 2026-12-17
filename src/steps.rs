//! Element Plus Steps.
//!
//! Follows `steps.md`, `steps.vue`, `item.vue`, and Theme Chalk
//! `steps.scss` / `step.scss`: responsive or fixed-width steps, horizontal and
//! vertical directions, centered content, simple mode, status-derived colors,
//! custom icons, descriptions, and connector progress.

use std::{rc::Rc, sync::Arc};

use gpui::{
    App, ElementId, Hsla, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px, rgb,
};

use crate::{Icon, Theme, el_component_icon};

/// Step completion state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StepStatus {
    Wait,
    Process,
    Finish,
    Error,
    Success,
}

impl StepStatus {
    fn fills_connector(self) -> bool {
        !matches!(self, Self::Wait | Self::Process)
    }
}

/// Steps layout direction.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StepsDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// One step.
#[derive(Clone)]
pub struct StepItem {
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<Icon>,
    status: Option<StepStatus>,
}

impl StepItem {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            icon: None,
            status: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn status(mut self, status: StepStatus) -> Self {
        self.status = Some(status);
        self
    }
}

type Handler = Rc<dyn Fn(usize, usize, &mut App)>;

/// An Element Plus step bar.
#[derive(IntoElement)]
#[must_use]
pub struct Steps {
    scrollbar_always: bool,
    id: ElementId,
    items: Vec<StepItem>,
    active: usize,
    direction: StepsDirection,
    align_center: bool,
    simple: bool,
    space: Option<f32>,
    process_status: StepStatus,
    finish_status: StepStatus,
    /// Per-status instance overrides, indexed like [`StepStatus`].
    status_colors: [Option<Hsla>; 5],
    onchange: Option<Handler>,
}

/// Creates an empty step bar and adds steps with [`Steps::step`].
#[track_caller]
pub fn el_steps() -> Steps {
    Steps::new()
}

impl Default for Steps {
    fn default() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            items: Vec::new(),
            active: 0,
            direction: StepsDirection::Horizontal,
            align_center: false,
            simple: false,
            space: None,
            process_status: StepStatus::Process,
            finish_status: StepStatus::Finish,
            status_colors: [None; 5],
            onchange: None,
        }
    }
}

impl Steps {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn step(mut self, step: StepItem) -> Self {
        self.items.push(step);
        self
    }

    pub fn active(mut self, active: usize) -> Self {
        self.active = active;
        self
    }

    pub fn direction(mut self, direction: StepsDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn align_center(mut self, align: bool) -> Self {
        self.align_center = align;
        self
    }

    pub fn simple(mut self, simple: bool) -> Self {
        self.simple = simple;
        self
    }

    pub fn space(mut self, space: f32) -> Self {
        self.space = Some(space.max(0.));
        self
    }

    pub fn process_status(mut self, status: StepStatus) -> Self {
        self.process_status = status;
        self
    }

    pub fn finish_status(mut self, status: StepStatus) -> Self {
        self.finish_status = status;
        self
    }

    /// Overrides one status color for this instance; the theme color is the
    /// default. Disabled/wait colors are separate statuses.
    pub fn status_color(mut self, status: StepStatus, color: impl Into<Hsla>) -> Self {
        if let Some(slot) = self.status_colors.get_mut(status_index(status)) {
            *slot = Some(color.into());
        }
        self
    }

    /// Convenience for [`Self::status_color`] with [`StepStatus::Process`].
    pub fn active_color(self, color: impl Into<Hsla>) -> Self {
        self.status_color(StepStatus::Process, color)
    }

    /// Convenience for [`Self::status_color`] with [`StepStatus::Finish`].
    pub fn finish_color(self, color: impl Into<Hsla>) -> Self {
        self.status_color(StepStatus::Finish, color)
    }

    /// Convenience for [`Self::status_color`] with [`StepStatus::Wait`].
    pub fn inactive_color(self, color: impl Into<Hsla>) -> Self {
        self.status_color(StepStatus::Wait, color)
    }

    /// Convenience for [`Self::status_color`] with [`StepStatus::Error`].
    pub fn error_color(self, color: impl Into<Hsla>) -> Self {
        self.status_color(StepStatus::Error, color)
    }

    /// Convenience for [`Self::status_color`] with [`StepStatus::Success`].
    pub fn success_color(self, color: impl Into<Hsla>) -> Self {
        self.status_color(StepStatus::Success, color)
    }

    pub fn onchange(mut self, handler: impl Fn(usize, usize, &mut App) + 'static) -> Self {
        self.onchange = Some(Rc::new(handler));
        self
    }
}

#[derive(Default)]
struct StepsState {
    previous_active: Option<usize>,
}

fn status_index(status: StepStatus) -> usize {
    match status {
        StepStatus::Wait => 0,
        StepStatus::Process => 1,
        StepStatus::Finish => 2,
        StepStatus::Error => 3,
        StepStatus::Success => 4,
    }
}

fn status_for(
    index: usize,
    active: usize,
    item: &StepItem,
    process_status: StepStatus,
    finish_status: StepStatus,
) -> StepStatus {
    item.status.unwrap_or({
        if index < active {
            finish_status
        } else if index == active {
            process_status
        } else {
            StepStatus::Wait
        }
    })
}

impl RenderOnce for Steps {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| StepsState::default());
        if let Some(previous) = state.read(cx).previous_active
            && previous != self.active
            && let Some(handler) = self.onchange.clone()
        {
            handler(self.active, previous, cx);
        }
        state.update(cx, |state, _| state.previous_active = Some(self.active));
        let theme = Theme::current(cx);
        let statuses: Vec<_> = self
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                status_for(
                    index,
                    self.active,
                    item,
                    self.process_status,
                    self.finish_status,
                )
            })
            .collect();
        // Keep every step reachable when the row is too dense for its viewport.
        // Simple mode stays horizontal and scrolls; regular mode can stack.
        let narrow = self.direction == StepsDirection::Horizontal
            && f32::from(window.viewport_size().width)
                < self.items.len() as f32 * self.space.unwrap_or(116.);
        let vertical = !self.simple && (self.direction == StepsDirection::Vertical || narrow);
        let scroll = self.simple.then(|| {
            window
                .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| {
                    gpui::ScrollHandle::new()
                })
                .read(cx)
                .clone()
        });
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "steps".into())
            .flex()
            .min_w_0()
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .when(self.simple, |el| {
                el.items_center()
                    .p(px(theme.spacing_tokens().default))
                    .px(px(theme.spacing_tokens().small))
                    .rounded(px(theme.radii().small_control))
                    .bg(rgb(theme.fill(crate::theme::Fill::Light)))
            })
            .when(vertical, |el| el.flex_col())
            .when_some(scroll.as_ref(), |el, scroll| {
                el.overflow_x_scroll()
                    .track_scroll(scroll)
                    .on_scroll(|_, _, cx| cx.stop_propagation())
            });
        for (index, item) in self.items.iter().cloned().enumerate() {
            let Some(&status) = statuses.get(index) else {
                continue;
            };
            let color = self
                .status_colors
                .get(status_index(status))
                .copied()
                .flatten()
                .unwrap_or_else(|| {
                    let colors = theme.colors();
                    match status {
                        StepStatus::Wait => colors.text_disabled,
                        StepStatus::Process => colors.text_primary,
                        StepStatus::Finish => colors.brand,
                        StepStatus::Error => colors.danger,
                        StepStatus::Success => colors.success,
                    }
                });
            let last = index + 1 == self.items.len();
            if self.simple {
                let mut step = div()
                    .id(ElementId::NamedChild(
                        Arc::new(self.id.clone()),
                        format!("step-{index}").into(),
                    ))
                    .debug_selector(move || format!("step-{index}"))
                    .flex()
                    .items_center()
                    .when(!last && !narrow, |el| el.flex_1())
                    .when(narrow, |el| el.flex_none())
                    .child(
                        div()
                            .w(px(16.))
                            .h(px(16.))
                            .mr(px(theme.spacing_tokens().small))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(color)
                            .child(if let Some(icon) = item.icon.clone() {
                                icon.size(18.).into_any_element()
                            } else if status == StepStatus::Success {
                                el_component_icon("check").size(14.).into_any_element()
                            } else if status == StepStatus::Error {
                                el_component_icon("close").size(14.).into_any_element()
                            } else {
                                div().into_any_element()
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(crate::tokens::font_size::BASE))
                            .line_height(px(20.))
                            .when(status == StepStatus::Process, |el| {
                                el.font_weight(gpui::FontWeight::BOLD)
                            })
                            .text_color(color)
                            .child(item.title),
                    );
                if !last {
                    step = step.child(
                        div()
                            .flex_1()
                            .flex()
                            .items_center()
                            .justify_center()
                            .px(px(12.))
                            .child(
                                div().flex().items_center().justify_center().child(
                                    div()
                                        .text_color(rgb(theme.disabled_text()))
                                        .child(el_component_icon("arrow-right").size(14.)),
                                ),
                            ),
                    );
                }
                root = root.child(step);
                continue;
            }
            let custom_icon = item.icon.is_some();
            let icon_size = if custom_icon && !vertical { 40. } else { 24. };
            let connector_fill = statuses
                .get(index + 1)
                .is_some_and(|status| status.fills_connector());
            let mut step = div()
                .id(ElementId::NamedChild(
                    Arc::new(self.id.clone()),
                    format!("step-{index}").into(),
                ))
                .debug_selector(move || format!("step-{index}"))
                .relative()
                .when(!narrow && self.space.is_some(), |el| {
                    if vertical {
                        el.h(px(self.space.unwrap_or(0.)))
                    } else {
                        el.w(px(self.space.unwrap_or(0.)))
                    }
                })
                .when(self.space.is_none() && !vertical && !last, |el| el.flex_1())
                .when(vertical, |el| el.flex().items_start());
            if !last {
                let line = div()
                    .absolute()
                    .bg(rgb(theme.disabled_text()))
                    .when(vertical, |el| {
                        el.left(px(icon_size / 2. - 1.))
                            .top(px(0.))
                            .bottom(px(0.))
                            .w(px(2.))
                            .flex()
                            .flex_col()
                    })
                    .when(!vertical, |el| {
                        el.top(px(icon_size / 2. - 1.))
                            .left(px(0.))
                            .right(px(0.))
                            .h(px(2.))
                            .flex()
                    })
                    .child(
                        div()
                            .bg(color)
                            .when(vertical, |el| {
                                if connector_fill {
                                    el.h_full()
                                } else {
                                    el.h(px(0.))
                                }
                            })
                            .when(!vertical, |el| {
                                if connector_fill {
                                    el.w_full()
                                } else {
                                    el.w(px(0.))
                                }
                            }),
                    );
                step = step.child(line);
            }
            let icon = div()
                .relative()
                .w(px(icon_size))
                .h(px(icon_size))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(icon_size / 2.))
                .border_2()
                .border_color(color)
                .bg(rgb(theme.background()))
                .text_color(color)
                .child(if let Some(icon) = item.icon.clone() {
                    icon.size(24.).into_any_element()
                } else if status == StepStatus::Success {
                    el_component_icon("check").size(14.).into_any_element()
                } else if status == StepStatus::Error {
                    el_component_icon("close").size(14.).into_any_element()
                } else {
                    div()
                        .text_size(px(14.))
                        .font_weight(gpui::FontWeight::BOLD)
                        .child((index + 1).to_string())
                        .into_any_element()
                });
            let mut main = div()
                .when(vertical, |el| el.pl(px(10.)).flex_1())
                .when(self.align_center && !vertical, |el| {
                    el.text_center().px(px(20.))
                })
                .child(
                    div()
                        .text_size(px(crate::tokens::font_size::BASE))
                        .line_height(if vertical { px(24.) } else { px(38.) })
                        .when(status == StepStatus::Process, |el| {
                            el.font_weight(gpui::FontWeight::BOLD)
                        })
                        .text_color(color)
                        .child(item.title),
                );
            if let Some(description) = item.description {
                main = main.child(
                    div()
                        .mt(px(-5.))
                        .text_size(px(12.))
                        .line_height(px(20.))
                        .text_color(color)
                        .child(description),
                );
            }
            step = step.child(div().when(vertical, |el| el.flex()).child(icon).child(main));
            root = root.child(step);
        }
        if let Some(scroll) = scroll {
            crate::el_scrollbar()
                .id((self.id, "chrome"))
                .axis(gpui::Axis::Horizontal)
                .always(self.scrollbar_always)
                .decorate(root, scroll)
                .into_any_element()
        } else {
            root.into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn per_status_colors_are_independent() {
        let process = rgb(0x67c23a);
        let error = rgb(0xf56c6c);
        let steps = el_steps()
            .status_color(StepStatus::Process, process)
            .status_color(StepStatus::Error, error);
        assert_eq!(
            steps.status_colors[status_index(StepStatus::Process)],
            Some(process.into())
        );
        assert_eq!(
            steps.status_colors[status_index(StepStatus::Error)],
            Some(error.into())
        );
        assert_eq!(steps.status_colors[status_index(StepStatus::Wait)], None);
    }

    #[test]
    fn statuses_follow_active_process_and_finish_rules() {
        let items = [
            StepItem::new("One"),
            StepItem::new("Two"),
            StepItem::new("Three"),
        ];
        let statuses: Vec<_> = items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                status_for(index, 1, item, StepStatus::Process, StepStatus::Finish)
            })
            .collect();
        assert_eq!(
            statuses,
            vec![StepStatus::Finish, StepStatus::Process, StepStatus::Wait]
        );
        assert!(StepStatus::Finish.fills_connector());
        assert!(!StepStatus::Process.fills_connector());
    }

    #[gpui::test]
    fn horizontal_steps_stack_only_in_a_narrow_viewport(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(20.)).child(
                    el_steps()
                        .id("steps")
                        .active(1)
                        .step(StepItem::new("Account").description("Create account"))
                        .step(StepItem::new("Profile").description("Fill profile"))
                        .step(StepItem::new("Done").description("Review")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let first = view.debug_bounds("step-0").unwrap();
        let second = view.debug_bounds("step-1").unwrap();
        assert!(second.left() > first.left());
        assert_eq!(second.top(), first.top());
        view.simulate_resize(gpui::size(px(280.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let first = view.debug_bounds("step-0").unwrap();
        let second = view.debug_bounds("step-1").unwrap();
        assert_eq!(second.left(), first.left());
        assert!(second.top() > first.top());
    }
}

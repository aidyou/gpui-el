//! Element Plus Message.
//!
//! Follows `message.md`, `components/message/src`, and Theme Chalk
//! `message.scss`: transient semantic feedback, placement/offset, plain mode,
//! optional close, grouping, and a 3000 ms default auto-close timer.
//!
//! Accessibility: each message exposes `Role::Status` with its text as the
//! accessible name. Timed messages pause while a child control has focus or
//! while hovered (unless disabled). Use a zero duration or persistent
//! feedback for information that must be read in full.

use std::{
    collections::BTreeMap,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui::{
    App, ElementId, Entity, FocusHandle, IntoElement, RenderOnce, SharedString, Subscription,
    Window, deferred, div, prelude::*, px, rgb,
};

use crate::{
    FeedbackType, Locale, SelectableTextWrap, Theme, el_button, el_component_icon,
    el_selectable_text, layers,
};

/// Message placement relative to the window.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub enum MessagePlacement {
    #[default]
    Top,
    TopLeft,
    TopRight,
    Bottom,
    BottomLeft,
    BottomRight,
}

impl MessagePlacement {
    fn is_bottom(self) -> bool {
        matches!(self, Self::Bottom | Self::BottomLeft | Self::BottomRight)
    }

    fn alignment(self) -> (bool, bool, bool) {
        match self {
            Self::TopLeft | Self::BottomLeft => (false, true, false),
            Self::TopRight | Self::BottomRight => (true, false, false),
            _ => (false, false, true),
        }
    }
}

type CloseHandler = Rc<dyn Fn(&mut App)>;

/// One transient message configuration. The stack shows up to four lines;
/// use a dialog or notification when the full text must remain visible.
#[derive(Clone)]
pub struct MessageOptions {
    message: SharedString,
    kind: FeedbackType,
    plain: bool,
    show_close: bool,
    duration: Duration,
    offset: f32,
    placement: MessagePlacement,
    grouping: bool,
    repeat_num: u32,
    pause_on_hover: bool,
    onclose: Option<CloseHandler>,
}

impl MessageOptions {
    pub fn new(message: impl Into<SharedString>) -> Self {
        Self {
            message: message.into(),
            kind: FeedbackType::Info,
            plain: false,
            show_close: false,
            duration: Duration::from_millis(3000),
            offset: 16.,
            placement: MessagePlacement::Top,
            grouping: false,
            repeat_num: 1,
            pause_on_hover: true,
            onclose: None,
        }
    }

    pub fn kind(mut self, kind: FeedbackType) -> Self {
        self.kind = kind;
        self
    }

    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }

    pub fn show_close(mut self, show: bool) -> Self {
        self.show_close = show;
        self
    }

    /// Keeps the message visible until dismissed and adds a close button.
    pub fn persistent(self) -> Self {
        self.duration(Duration::ZERO).show_close(true)
    }

    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset.max(0.);
        self
    }

    pub fn placement(mut self, placement: MessagePlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn grouping(mut self, grouping: bool) -> Self {
        self.grouping = grouping;
        self
    }

    pub fn repeat_num(mut self, repeat: u32) -> Self {
        self.repeat_num = repeat.max(1);
        self
    }

    /// Pauses the auto-close timer while the pointer is over the message.
    pub fn pause_on_hover(mut self, pause: bool) -> Self {
        self.pause_on_hover = pause;
        self
    }

    pub fn onclose(mut self, handler: impl Fn(&mut App) + 'static) -> Self {
        self.onclose = Some(Rc::new(handler));
        self
    }
}

struct MessageItem {
    id: u64,
    options: MessageOptions,
    repeats: u32,
    close_task: Option<gpui::Task<()>>,
    /// Time left when a hovered message pauses its timer.
    remaining: Duration,
    deadline: Option<Instant>,
    hovered: bool,
    focused: bool,
}

impl MessageItem {
    fn paused(&self) -> bool {
        self.focused || (self.hovered && self.options.pause_on_hover)
    }
}

/// Keeps a feedback subtree's focus subscriptions alive only while it is rendered.
pub(crate) fn feedback_focus(
    id: ElementId,
    window: &mut Window,
    cx: &mut App,
    changed: impl Fn(bool, &mut App) + Clone + 'static,
) -> FocusHandle {
    struct FeedbackFocus {
        handle: FocusHandle,
        _enter: Subscription,
        _leave: Subscription,
    }
    window
        .use_keyed_state(id, cx, |window, cx| {
            let handle = cx.focus_handle();
            let enter = changed.clone();
            let _enter = window.on_focus_in(&handle, cx, move |_, cx| enter(true, cx));
            let _leave = window.on_focus_out(&handle, cx, move |_, _, cx| changed(false, cx));
            FeedbackFocus {
                handle,
                _enter,
                _leave,
            }
        })
        .read(cx)
        .handle
        .clone()
}

/// Shared message queue. Render one [`MessageStack`] at the window root.
#[derive(Default)]
pub struct MessageState {
    items: Vec<MessageItem>,
    next_id: u64,
}

impl MessageState {
    pub fn new(cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self::default())
    }

    pub fn push(&mut self, options: MessageOptions, cx: &mut gpui::Context<Self>) -> u64 {
        let grouped = if options.grouping {
            self.items
                .iter_mut()
                .find(|item| {
                    item.options.message == options.message
                        && item.options.kind == options.kind
                        && item.options.placement == options.placement
                        && item.options.plain == options.plain
                })
                .map(|item| {
                    item.close_task.take();
                    item.deadline = None;
                    item.options = options.clone();
                    item.repeats = item.repeats.saturating_add(options.repeat_num);
                    item.remaining = options.duration;
                    item.id
                })
        } else {
            None
        };
        if let Some(id) = grouped {
            self.schedule_close(id, options.duration, cx);
            cx.notify();
            return id;
        }
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.items.push(MessageItem {
            id,
            options: options.clone(),
            repeats: options.repeat_num,
            close_task: None,
            remaining: options.duration,
            deadline: None,
            hovered: false,
            focused: false,
        });
        self.schedule_close(id, options.duration, cx);
        cx.notify();
        id
    }

    fn schedule_close(&mut self, id: u64, duration: Duration, cx: &mut gpui::Context<Self>) {
        let Some(item) = self.items.iter_mut().find(|item| item.id == id) else {
            return;
        };
        if item.options.duration.is_zero() || item.paused() {
            return;
        }
        let task = cx.spawn(async move |entity, cx| {
            cx.background_executor().timer(duration).await;
            let _ = entity.update(cx, |state, cx| state.close_internal(id, cx));
        });
        item.close_task = Some(task);
        item.remaining = duration;
        item.deadline = Instant::now().checked_add(duration);
    }

    fn update_pause(
        &mut self,
        id: u64,
        hover: Option<bool>,
        focus: Option<bool>,
        cx: &mut gpui::Context<Self>,
    ) {
        let Some(item) = self.items.iter_mut().find(|item| item.id == id) else {
            return;
        };
        let was_paused = item.paused();
        if let Some(hover) = hover {
            item.hovered = hover;
        }
        if let Some(focus) = focus {
            item.focused = focus;
        }
        match (was_paused, item.paused()) {
            (false, true) => {
                item.close_task.take();
                if let Some(deadline) = item.deadline.take() {
                    item.remaining = deadline.saturating_duration_since(Instant::now());
                }
            }
            (true, false) => {
                let remaining = item.remaining;
                self.schedule_close(id, remaining, cx);
            }
            _ => {}
        }
    }

    fn close_internal(&mut self, id: u64, cx: &mut gpui::Context<Self>) {
        let Some(index) = self.items.iter().position(|item| item.id == id) else {
            return;
        };
        let item = self.items.remove(index);
        if let Some(handler) = item.options.onclose {
            handler(cx);
        }
        cx.notify();
    }

    pub fn close(&mut self, id: u64, cx: &mut gpui::Context<Self>) {
        if let Some(item) = self.items.iter_mut().find(|item| item.id == id) {
            item.close_task.take();
            item.deadline = None;
        }
        self.close_internal(id, cx);
    }

    pub fn close_all(&mut self, cx: &mut gpui::Context<Self>) {
        let ids: Vec<_> = self.items.iter().map(|item| item.id).collect();
        for id in ids {
            self.close(id, cx);
        }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// Renders a [`MessageState`] as window-level transient feedback.
#[derive(IntoElement)]
#[must_use]
pub struct MessageStack {
    id: ElementId,
    state: Entity<MessageState>,
}

/// Creates a message stack for a shared queue.
#[track_caller]
pub fn el_message_stack(state: Entity<MessageState>) -> MessageStack {
    MessageStack::new(state)
}

impl MessageStack {
    pub fn new(state: Entity<MessageState>) -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            state,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl RenderOnce for MessageStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let queue = self.state.clone();
        let items = self.state.read(cx);
        if items.items.is_empty() {
            return div().into_any_element();
        }
        let snapshots: Vec<_> = items
            .items
            .iter()
            .map(|item| (item.id, item.options.clone(), item.repeats))
            .collect();
        let theme = Theme::current(cx);
        let spacing = theme.spacing_tokens();
        let locale = Locale::current(cx);
        let viewport = window.viewport_size();
        let mut groups = BTreeMap::<MessagePlacement, Vec<_>>::new();
        for item in &snapshots {
            groups.entry(item.1.placement).or_default().push(item);
        }
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "message-stack".into())
            .absolute()
            .inset_0();
        for (placement, items) in groups {
            let (right, left, center) = placement.alignment();
            let offset = items.first().map(|item| item.1.offset).unwrap_or(16.);
            let mut stack = div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .gap(px(12.))
                .when(right, |el| el.items_end().pr(px(offset)))
                .when(left, |el| el.items_start().pl(px(offset)))
                .when(center, |el| el.items_center())
                .when(placement.is_bottom(), |el| el.justify_end().pb(px(offset)))
                .when(!placement.is_bottom(), |el| {
                    el.justify_start().pt(px(offset))
                });
            for &(id, ref options, repeats) in items {
                let focus_id =
                    ElementId::NamedChild(Arc::new(self.id.clone()), format!("focus-{id}").into());
                let focus = feedback_focus(focus_id, window, cx, {
                    let queue = queue.downgrade();
                    move |focused, cx| {
                        if let Some(queue) = queue.upgrade() {
                            queue.update(cx, |state, cx| {
                                state.update_pause(id, None, Some(focused), cx)
                            });
                        }
                    }
                });
                let color = options.kind.color(&theme);
                let background = if options.plain {
                    theme.overlay_background()
                } else {
                    options.kind.tint(&theme, 9)
                };
                let border = if options.plain {
                    theme.overlay_background()
                } else {
                    options.kind.tint(&theme, 8)
                };
                let mut message = div()
                    .id(ElementId::NamedChild(
                        Arc::new(self.id.clone()),
                        format!("message-{id}").into(),
                    ))
                    .track_focus(&focus)
                    .tab_stop(false)
                    .relative()
                    .max_w((viewport.width - px(32.)).max(px(0.)))
                    .px(px(spacing.large))
                    .py(px(spacing.small))
                    .flex()
                    .items_center()
                    .gap(px(spacing.small))
                    .rounded(px(if options.message.contains('\n') {
                        theme.radii().multiline
                    } else {
                        theme.radii().control
                    }))
                    .border_1()
                    .border_color(rgb(border))
                    .bg(rgb(background))
                    .text_color(rgb(color))
                    .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
                    .when(options.plain, |el| el.shadow(theme.overlay_shadow()))
                    .role(gpui::Role::Status)
                    .aria_label(options.message.clone())
                    .on_hover({
                        let queue = queue.clone();
                        move |hovered, _, cx| {
                            queue.update(cx, |state, cx| {
                                state.update_pause(id, Some(*hovered), None, cx)
                            })
                        }
                    })
                    .child(el_component_icon(options.kind.icon()).size(16.))
                    .child(
                        div()
                            .debug_selector(|| "message-text".into())
                            .min_w_0()
                            .child(
                                el_selectable_text(options.message.clone())
                                    .id(ElementId::NamedChild(
                                        Arc::new(self.id.clone()),
                                        format!("message-text-{id}").into(),
                                    ))
                                    .wrap(SelectableTextWrap::Wrap)
                                    .text_size(14.)
                                    .line_height(14.)
                                    .line_clamp(4)
                                    .color(rgb(color)),
                            ),
                    );
                if options.show_close {
                    message = message.child(
                        div()
                            .debug_selector(|| "message-close".into())
                            .flex_none()
                            .child(
                                el_button()
                                    .id(ElementId::NamedChild(
                                        Arc::new(self.id.clone()),
                                        format!("close-{id}").into(),
                                    ))
                                    .text()
                                    .small()
                                    .icon(el_component_icon("close").size(16.))
                                    .accessibility_label(locale.tag_close())
                                    .onclick({
                                        let state = self.state.clone();
                                        move |_, _, cx| {
                                            state.update(cx, |state, cx| state.close(id, cx))
                                        }
                                    }),
                            ),
                    );
                }
                if repeats > 1 {
                    // GPUI paints a div's border after its children. Paint the
                    // badge as a sibling so the border can't cross it.
                    stack = stack.child(
                        div().relative().child(message).child(
                            div()
                                .absolute()
                                .top(px(-8.))
                                .right(px(-8.))
                                .px(px(6.))
                                .py(px(2.))
                                .rounded_full()
                                .bg(theme.colors().danger)
                                .text_color(theme.colors().on_brand)
                                .text_size(px(12.))
                                .child(repeats.to_string()),
                        ),
                    );
                } else {
                    stack = stack.child(message);
                }
            }
            root = root.child(stack);
        }
        deferred(root)
            .with_priority(layers::message_priority(0))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn auto_close_and_grouping_follow_upstream_defaults(cx: &mut gpui::TestAppContext) {
        let state = cx.update(MessageState::new);
        state.update(cx, |state, cx| {
            state.push(
                MessageOptions::new("Saved")
                    .duration(Duration::from_millis(50))
                    .grouping(true),
                cx,
            );
            state.push(
                MessageOptions::new("Saved")
                    .duration(Duration::from_millis(50))
                    .grouping(true),
                cx,
            );
        });
        assert_eq!(cx.update(|cx| state.read(cx).len()), 1);
        assert_eq!(cx.update(|cx| state.read(cx).items[0].repeats), 2);
        cx.executor().advance_clock(Duration::from_millis(60));
        cx.run_until_parked();
        assert!(cx.update(|cx| state.read(cx).is_empty()));
    }

    #[gpui::test]
    fn grouped_badge_paints_above_message_border(cx: &mut gpui::TestAppContext) {
        struct Harness(Entity<MessageState>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(el_message_stack(self.0.clone()))
            }
        }

        let queue = cx.update(MessageState::new);
        let options = MessageOptions::new("Grouped message")
            .grouping(true)
            .show_close(true)
            .duration(Duration::ZERO);
        queue.update(cx, |state, cx| {
            state.push(options.clone(), cx);
        });
        let (_, view) = cx.add_window_view(|_, _| Harness(queue.clone()));
        view.update(|window, cx| {
            window.draw(cx).clear(cx);
            let badge_fill = gpui::solid_background(Theme::current(cx).colors().danger);
            assert!(
                !window
                    .painted_quads()
                    .iter()
                    .any(|quad| quad.background == badge_fill)
            );

            queue.update(cx, |state, cx| {
                for _ in 0..11 {
                    state.push(options.clone(), cx);
                }
            });
            window.draw(cx).clear(cx);
            let quads = window.painted_quads();
            let outline_color: gpui::Hsla = rgb(options.kind.tint(&Theme::current(cx), 8)).into();
            let outline = quads
                .iter()
                .find(|quad| quad.border_color == outline_color)
                .unwrap();
            let badge = quads
                .iter()
                .find(|quad| quad.background == badge_fill)
                .unwrap();
            assert!(badge.bounds.top() < outline.bounds.top());
            assert!(badge.bounds.bottom() > outline.bounds.top());
            assert!(badge.bounds.left() < outline.bounds.right());
            assert!(badge.bounds.right() > outline.bounds.right());
            assert!(
                badge.order > outline.order,
                "the message border must not paint over the badge"
            );
        });
        let close = view.debug_bounds("message-close").unwrap();
        view.simulate_click(close.center(), gpui::Modifiers::default());
        assert!(view.update(|_, cx| queue.read(cx).is_empty()));
    }

    #[gpui::test]
    fn close_button_focus_pauses_grouped_messages_even_without_hover_pause(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Harness(Entity<MessageState>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(el_message_stack(self.0.clone()))
            }
        }

        let queue = cx.update(MessageState::new);
        let options = MessageOptions::new("Saved")
            .show_close(true)
            .grouping(true)
            .pause_on_hover(false)
            .duration(Duration::from_millis(100));
        queue.update(cx, |state, cx| {
            state.push(options.clone(), cx);
        });
        let (_, view) = cx.add_window_view(|_, _| Harness(queue.clone()));
        view.update(|window, cx| {
            window.activate_window();
            window.draw(cx).clear(cx);
        });
        view.run_until_parked();
        view.update(|window, cx| {
            window.focus_next(cx);
            window.draw(cx).clear(cx);
        });
        view.run_until_parked();
        view.update(|_, cx| {
            assert!(queue.read(cx).items[0].focused);
            queue.update(cx, |state, cx| {
                state.push(options, cx);
            });
        });
        view.executor().advance_clock(Duration::from_millis(200));
        view.run_until_parked();
        view.update(|window, cx| {
            assert_eq!(queue.read(cx).items[0].repeats, 2);
            window.blur(cx);
            window.draw(cx).clear(cx);
        });
        view.run_until_parked();
        view.executor().advance_clock(Duration::from_millis(150));
        view.run_until_parked();
        assert!(view.update(|_, cx| queue.read(cx).is_empty()));
    }

    #[gpui::test]
    fn long_message_wraps_without_hiding_close_action(cx: &mut gpui::TestAppContext) {
        struct Harness(Entity<MessageState>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(el_message_stack(self.0.clone()))
            }
        }
        let queue = cx.update(MessageState::new);
        queue.update(cx, |state, cx| {
            state.push(
                MessageOptions::new(format!(
                    "{} {}",
                    "保存操作已完成。".repeat(24),
                    "X".repeat(160)
                ))
                .show_close(true)
                .duration(Duration::ZERO),
                cx,
            );
        });
        let (_, view) = cx.add_window_view(|_, _| Harness(queue.clone()));
        view.simulate_resize(gpui::size(px(200.), px(160.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let text = view.debug_bounds("message-text").unwrap();
        let close = view.debug_bounds("message-close").unwrap();
        assert!(text.size.height > px(14.) && text.size.height <= px(56.));
        assert!(text.right() <= close.left());
        assert!(close.right() <= px(200.) && close.bottom() <= px(160.));
        view.simulate_click(close.center(), gpui::Modifiers::default());
        assert!(view.update(|_, cx| queue.read(cx).is_empty()));
    }

    #[gpui::test]
    fn zero_duration_keeps_the_message_open(cx: &mut gpui::TestAppContext) {
        let state = cx.update(MessageState::new);
        state.update(cx, |state, cx| {
            state.push(
                MessageOptions::new("Persistent").duration(Duration::ZERO),
                cx,
            );
        });
        cx.executor().advance_clock(Duration::from_secs(10));
        cx.run_until_parked();
        assert_eq!(cx.update(|cx| state.read(cx).len()), 1);
    }
}

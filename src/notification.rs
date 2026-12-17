//! Element Plus Notification.
//!
//! Follows `notification.md`, `components/notification/src`, and Theme Chalk
//! `notification.scss`: corner placement, semantic types, title/message,
//! click/close callbacks, a 4500 ms default timer, hover pause, and an optional
//! countdown progress bar.
//!
//! Accessibility: each notification exposes `Role::Alert`; the title names it
//! and the message stays available as content. The timer pauses when a
//! control inside the notification receives focus. Use a zero duration
//! when the notification must not disappear before it is read.

use std::{
    collections::BTreeMap,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui::{
    App, ElementId, Entity, IntoElement, RenderOnce, SharedString, Window, deferred, div,
    prelude::*, px, relative, rgb,
};

use crate::{
    FeedbackType, Locale, Theme, el_button, el_component_icon, layers, message::feedback_focus,
};

/// Notification corner placement.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    Ord,
    PartialEq,
    PartialOrd,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum NotificationPosition {
    TopLeft,
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
}

impl NotificationPosition {
    fn is_bottom(self) -> bool {
        matches!(self, Self::BottomLeft | Self::BottomRight)
    }

    fn is_right(self) -> bool {
        matches!(self, Self::TopRight | Self::BottomRight)
    }
}

type Callback = Rc<dyn Fn(&mut App)>;

/// One notification configuration.
#[derive(Clone)]
pub struct NotificationOptions {
    title: Option<SharedString>,
    message: SharedString,
    kind: Option<FeedbackType>,
    duration: Duration,
    position: NotificationPosition,
    offset: f32,
    show_close: bool,
    progress: bool,
    pause_on_hover: bool,
    onclose: Option<Callback>,
    onclick: Option<Callback>,
}

impl NotificationOptions {
    pub fn new(message: impl Into<SharedString>) -> Self {
        Self {
            title: None,
            message: message.into(),
            kind: None,
            duration: Duration::from_millis(4500),
            position: NotificationPosition::TopRight,
            offset: 0.,
            show_close: true,
            progress: false,
            pause_on_hover: true,
            onclose: None,
            onclick: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn kind(mut self, kind: FeedbackType) -> Self {
        self.kind = Some(kind);
        self
    }

    /// Keeps the notification visible until dismissed and adds a close button.
    /// This is an in-window lifetime policy, not storage across application runs.
    pub fn persistent(self) -> Self {
        self.duration(Duration::ZERO).show_close(true)
    }

    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    pub fn position(mut self, position: NotificationPosition) -> Self {
        self.position = position;
        self
    }

    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset.max(0.);
        self
    }

    pub fn show_close(mut self, show: bool) -> Self {
        self.show_close = show;
        self
    }

    pub fn progress(mut self, progress: bool) -> Self {
        self.progress = progress;
        self
    }

    pub fn pause_on_hover(mut self, pause: bool) -> Self {
        self.pause_on_hover = pause;
        self
    }

    pub fn onclose(mut self, handler: impl Fn(&mut App) + 'static) -> Self {
        self.onclose = Some(Rc::new(handler));
        self
    }

    pub fn onclick(mut self, handler: impl Fn(&mut App) + 'static) -> Self {
        self.onclick = Some(Rc::new(handler));
        self
    }
}

/// Data the host can save and restore across runs. Callbacks and timers are
/// deliberately excluded; the host owns storage, action routing and retention.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct NotificationRecord {
    pub title: Option<String>,
    pub message: String,
    pub kind: Option<FeedbackType>,
    pub position: NotificationPosition,
}

impl NotificationRecord {
    /// Restores a dismissible notification without starting a timer.
    pub fn into_options(self) -> NotificationOptions {
        let mut options = NotificationOptions::new(self.message)
            .persistent()
            .position(self.position);
        options.title = self.title.map(Into::into);
        options.kind = self.kind;
        options
    }
}

struct NotificationItem {
    id: u64,
    options: NotificationOptions,
    remaining: Duration,
    started_at: Option<Instant>,
    hovered: bool,
    focused: bool,
    close_task: Option<gpui::Task<()>>,
}

impl NotificationItem {
    fn paused(&self) -> bool {
        self.focused || (self.hovered && self.options.pause_on_hover)
    }

    fn remaining_now(&self) -> Duration {
        self.remaining.saturating_sub(
            self.started_at
                .map(|started| started.elapsed())
                .unwrap_or_default(),
        )
    }
}

/// Shared notification queue. Render one [`NotificationStack`] at the window root.
#[derive(Default)]
pub struct NotificationState {
    items: Vec<NotificationItem>,
    next_id: u64,
}

impl NotificationState {
    pub fn new(cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self::default())
    }

    pub fn push(&mut self, options: NotificationOptions, cx: &mut gpui::Context<Self>) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.items.push(NotificationItem {
            id,
            remaining: options.duration,
            options,
            started_at: None,
            hovered: false,
            focused: false,
            close_task: None,
        });
        let duration = self
            .items
            .last()
            .map(|item| item.remaining)
            .unwrap_or_default();
        self.schedule_close(id, duration, cx);
        cx.notify();
        id
    }

    fn schedule_close(&mut self, id: u64, duration: Duration, cx: &mut gpui::Context<Self>) {
        let Some(item) = self.items.iter_mut().find(|item| item.id == id) else {
            return;
        };
        item.close_task.take();
        if item.options.duration.is_zero() || item.paused() {
            item.started_at = None;
            return;
        }
        item.remaining = duration;
        item.started_at = Some(Instant::now());
        let task = cx.spawn(async move |entity, cx| {
            cx.background_executor().timer(duration).await;
            let _ = entity.update(cx, |state, cx| state.close_internal(id, cx));
        });
        item.close_task = Some(task);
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
        }
        self.close_internal(id, cx);
    }

    pub fn close_all(&mut self, cx: &mut gpui::Context<Self>) {
        let ids: Vec<_> = self.items.iter().map(|item| item.id).collect();
        for id in ids {
            self.close(id, cx);
        }
    }

    pub fn set_hovered(&mut self, id: u64, hovered: bool, cx: &mut gpui::Context<Self>) {
        self.update_pause(id, Some(hovered), None, cx);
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
                item.remaining = item.remaining_now();
                item.started_at = None;
                item.close_task.take();
            }
            (true, false) => {
                let remaining = item.remaining;
                self.schedule_close(id, remaining, cx);
            }
            _ => return,
        }
        cx.notify();
    }

    /// Returns a snapshot of undismissed, non-expiring notifications. Save it
    /// in host-owned storage and restore each record into an empty queue via
    /// [`NotificationRecord::into_options`] and [`Self::push`]. Re-save after a
    /// dismissal so that dismissed notifications do not return on restart.
    pub fn persistent_records(&self) -> Vec<NotificationRecord> {
        self.items
            .iter()
            .filter(|item| item.options.duration.is_zero())
            .map(|item| NotificationRecord {
                title: item.options.title.as_ref().map(ToString::to_string),
                message: item.options.message.to_string(),
                kind: item.options.kind,
                position: item.options.position,
            })
            .collect()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// Renders a [`NotificationState`] as window-level corner notifications.
#[derive(IntoElement)]
#[must_use]
pub struct NotificationStack {
    id: ElementId,
    state: Entity<NotificationState>,
}

/// Creates a notification stack for a shared queue.
#[track_caller]
pub fn el_notification_stack(state: Entity<NotificationState>) -> NotificationStack {
    NotificationStack::new(state)
}

impl NotificationStack {
    pub fn new(state: Entity<NotificationState>) -> Self {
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

impl RenderOnce for NotificationStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let items = self.state.read(cx);
        if items.items.is_empty() {
            return div().into_any_element();
        }
        let theme = Theme::current(cx);
        let spacing = theme.spacing_tokens();
        let locale = Locale::current(cx);
        let viewport = window.viewport_size();
        let mut groups = BTreeMap::<NotificationPosition, Vec<_>>::new();
        for item in &items.items {
            groups.entry(item.options.position).or_default().push((
                item.id,
                item.options.clone(),
                item.remaining_now(),
            ));
        }
        if items
            .items
            .iter()
            .any(|item| item.options.progress && item.started_at.is_some())
        {
            window.request_animation_frame();
        }
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "notification-stack".into())
            .absolute()
            .inset_0();
        for (position, items) in groups {
            let offset = items
                .first()
                .map(|(_, options, _)| options.offset)
                .unwrap_or(0.);
            let mut stack = div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .gap(px(16.))
                .when(position.is_right(), |el| el.items_end().pr(px(offset)))
                .when(!position.is_right(), |el| el.items_start().pl(px(offset)))
                .when(position.is_bottom(), |el| el.justify_end().pb(px(offset)))
                .when(!position.is_bottom(), |el| {
                    el.justify_start().pt(px(offset))
                });
            for (id, options, remaining) in items {
                let focus_id =
                    ElementId::NamedChild(Arc::new(self.id.clone()), format!("focus-{id}").into());
                let focus = feedback_focus(focus_id, window, cx, {
                    let queue = self.state.downgrade();
                    move |focused, cx| {
                        if let Some(queue) = queue.upgrade() {
                            queue.update(cx, |state, cx| {
                                state.update_pause(id, None, Some(focused), cx)
                            });
                        }
                    }
                });
                let color = options
                    .kind
                    .map(|kind| kind.color(&theme))
                    .unwrap_or(theme.secondary_text());
                let mut notification = div()
                    .id(ElementId::NamedChild(
                        Arc::new(self.id.clone()),
                        format!("notification-{id}").into(),
                    ))
                    .track_focus(&focus)
                    .tab_stop(false)
                    .relative()
                    .w(px(330.))
                    .max_w(viewport.width - px(32.))
                    .px(px(spacing.large))
                    .py(px(spacing.default))
                    .pr(px(spacing.large + spacing.small))
                    .flex()
                    .gap(px(spacing.default))
                    .rounded(px(theme.radii().multiline))
                    .border_1()
                    .border_color(rgb(theme.border_lighter()))
                    .bg(rgb(theme.overlay_background()))
                    .shadow(theme.overlay_shadow())
                    .text_color(rgb(theme.primary_text()))
                    .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
                    // Announced as an alert; the title names it and the
                    // message stays available as its content.
                    .role(gpui::Role::Alert)
                    .aria_label(
                        options
                            .title
                            .clone()
                            .unwrap_or_else(|| options.message.clone()),
                    )
                    .on_hover({
                        let state = self.state.clone();
                        move |hovered, _, cx| {
                            state.update(cx, |state, cx| state.set_hovered(id, *hovered, cx))
                        }
                    })
                    .on_click({
                        let handler = options.onclick.clone();
                        move |_, _, cx| {
                            if let Some(handler) = handler.clone() {
                                handler(cx);
                            }
                            cx.stop_propagation();
                        }
                    });
                if let Some(kind) = options.kind {
                    notification = notification
                        .child(el_component_icon(kind.icon()).size(24.).color(rgb(color)));
                }
                let mut group = div().flex_1().min_w_0().mr(px(8.));
                if let Some(title) = options.title.clone().filter(|title| !title.is_empty()) {
                    group = group.child(
                        div()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_size(px(16.))
                            .line_height(px(24.))
                            .child(title),
                    );
                }
                if !options.message.is_empty() {
                    group = group.child(
                        div()
                            .mt(if options.title.is_some() {
                                px(spacing.tiny)
                            } else {
                                px(0.)
                            })
                            .text_size(px(14.))
                            .line_height(px(24.))
                            .text_color(rgb(theme.regular_text()))
                            .child(options.message.clone()),
                    );
                }
                notification = notification.child(group);
                if options.show_close {
                    notification = notification.child(
                        div()
                            .absolute()
                            .top(px(spacing.default))
                            .right(px(spacing.default))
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
                if options.progress && !options.duration.is_zero() {
                    let percentage =
                        (remaining.as_secs_f32() / options.duration.as_secs_f32()).clamp(0., 1.);
                    notification = notification.child(
                        // The track spans the frame, so 100% ends at the frame
                        // edge on any window width instead of assuming the
                        // 330 LP default, and the rounded corners clip it.
                        div()
                            .debug_selector(|| "notification-progress".into())
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .right_0()
                            .h(px(3.))
                            .rounded_bl(px(theme.radii().multiline))
                            .rounded_br(px(theme.radii().multiline))
                            .overflow_hidden()
                            .child(
                                div()
                                    .debug_selector(|| "notification-progress-fill".into())
                                    .h_full()
                                    .w(relative(percentage))
                                    .bg(rgb(color)),
                            ),
                    );
                }
                stack = stack.child(notification);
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
    fn closing_control_focus_and_hover_independently_hold_the_timer(cx: &mut gpui::TestAppContext) {
        struct Harness(Entity<NotificationState>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .child(el_notification_stack(self.0.clone()))
            }
        }
        let queue = cx.update(NotificationState::new);
        let id = queue.update(cx, |state, cx| {
            state.push(
                NotificationOptions::new("Saved").duration(Duration::from_secs(1)),
                cx,
            )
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
        view.update(|window, cx| {
            assert!(queue.read(cx).items[0].focused);
            queue.update(cx, |state, cx| state.set_hovered(id, true, cx));
            window.blur(cx);
            window.draw(cx).clear(cx);
        });
        view.run_until_parked();
        view.executor().advance_clock(Duration::from_secs(2));
        view.run_until_parked();
        view.update(|_, cx| {
            assert!(!queue.read(cx).is_empty());
            queue.update(cx, |state, cx| state.set_hovered(id, false, cx));
        });
        view.run_until_parked();
        view.executor().advance_clock(Duration::from_secs(2));
        view.run_until_parked();
        assert!(view.update(|_, cx| queue.read(cx).is_empty()));
    }

    #[gpui::test]
    fn progress_track_follows_a_narrow_frame(cx: &mut gpui::TestAppContext) {
        struct Harness(Entity<NotificationState>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .child(el_notification_stack(self.0.clone()))
            }
        }
        let queue = cx.update(NotificationState::new);
        queue.update(cx, |state, cx| {
            state.push(
                NotificationOptions::new("Saved")
                    .duration(Duration::from_secs(1))
                    .progress(true),
                cx,
            );
        });
        let (_, view) = cx.add_window_view(|_, _| Harness(queue.clone()));
        // A 200 LP window narrows the 330 LP default to 168 LP; a bar sized
        // from the default would run past the frame's right edge.
        view.simulate_resize(gpui::size(px(200.), px(400.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let track = view
            .debug_bounds("notification-progress")
            .expect("progress track");
        let fill = view
            .debug_bounds("notification-progress-fill")
            .expect("progress fill");
        assert!(
            fill.size.width <= track.size.width + px(1.),
            "fill {} exceeds track {}",
            fill.size.width,
            track.size.width
        );
        assert!(fill.size.width > px(150.), "a nearly full bar is drawn");
        assert!(track.right() <= px(200.), "the track fits the window");
    }

    #[gpui::test]
    fn persistent_records_round_trip_without_reviving_dismissed_or_timed_items(
        cx: &mut gpui::TestAppContext,
    ) {
        let source = cx.update(NotificationState::new);
        let record = source.update(cx, |state, cx| {
            let dismissed = state.push(NotificationOptions::new("Dismissed").persistent(), cx);
            state.push(NotificationOptions::new("Transient"), cx);
            state.push(
                NotificationOptions::new("Needs attention")
                    .title("Warning")
                    .kind(FeedbackType::Warning)
                    .position(NotificationPosition::BottomLeft)
                    .persistent(),
                cx,
            );
            state.close(dismissed, cx);
            let records = state.persistent_records();
            assert_eq!(records.len(), 1);
            assert_eq!(records[0].message, "Needs attention");
            serde_yaml_ng::to_string(&records).unwrap()
        });
        let records: Vec<NotificationRecord> = serde_yaml_ng::from_str(&record).unwrap();
        let restored = cx.update(NotificationState::new);
        restored.update(cx, |state, cx| {
            state.push(records[0].clone().into_options(), cx);
        });
        cx.executor().advance_clock(Duration::from_secs(10));
        cx.run_until_parked();
        cx.update(|cx| assert_eq!(restored.read(cx).persistent_records(), records));
    }

    #[gpui::test]
    fn auto_close_zero_duration_and_hover_pause(cx: &mut gpui::TestAppContext) {
        let state = cx.update(NotificationState::new);
        let id = state.update(cx, |state, cx| {
            state.push(
                NotificationOptions::new("Saved")
                    .duration(Duration::from_millis(100))
                    .pause_on_hover(true),
                cx,
            )
        });
        state.update(cx, |state, cx| state.set_hovered(id, true, cx));
        cx.executor().advance_clock(Duration::from_millis(200));
        cx.run_until_parked();
        assert_eq!(cx.update(|cx| state.read(cx).len()), 1);
        state.update(cx, |state, cx| state.set_hovered(id, false, cx));
        cx.executor().advance_clock(Duration::from_millis(120));
        cx.run_until_parked();
        assert!(cx.update(|cx| state.read(cx).is_empty()));

        state.update(cx, |state, cx| {
            state.push(
                NotificationOptions::new("Persistent").duration(Duration::ZERO),
                cx,
            );
        });
        cx.executor().advance_clock(Duration::from_secs(10));
        cx.run_until_parked();
        assert_eq!(cx.update(|cx| state.read(cx).len()), 1);
    }
}

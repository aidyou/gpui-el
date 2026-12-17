//! Element Plus Tooltip.
//!
//! Follows `tooltip.md`, `components/tooltip/src`, and Theme Chalk
//! `popper.scss`: twelve placements, dark/light effects, hover/click/focus/
//! contextmenu triggers, delayed show/hide, enterable content, and native
//! anchored popups with boundary fallback. Focus triggering binds the actual
//! trigger/container handle with [`Tooltip::focus_handle`], so descendant
//! focus opens and leaving the subtree closes; the Enter/Space fallback remains
//! for wrappers that cannot provide a handle.

use std::{
    collections::HashMap,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui::{
    Anchor, AnyElement, App, Bounds, ElementId, Entity, FocusHandle, Global, IntoElement,
    KeyDownEvent, MouseButton, Pixels, RenderOnce, SharedString, Size, Subscription, WeakEntity,
    Window, WindowId, anchored, canvas, deferred, div, prelude::*, px, rgb, size,
};

use crate::{
    Theme, TransitionEffect, el_transition, layers,
    popup::{arrow, resolve_placement},
};

pub use crate::popup::PopupPlacement;

/// Tooltip color treatment.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TooltipEffect {
    #[default]
    Dark,
    Light,
}

/// Tooltip activation method.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TooltipTrigger {
    #[default]
    Hover,
    Click,
    Focus,
    ContextMenu,
}

type Handler = Rc<dyn Fn(&mut App)>;
type TriggerKeyHandler = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>;

/// An Element Plus tooltip wrapper.
#[derive(IntoElement)]
#[must_use]
pub struct Tooltip {
    id: ElementId,
    child: AnyElement,
    content: AnyElement,
    placement: PopupPlacement,
    fallback_placements: Vec<PopupPlacement>,
    effect: TooltipEffect,
    trigger: TooltipTrigger,
    visible: Option<bool>,
    disabled: bool,
    offset: f32,
    width: Option<f32>,
    multiline_radius: bool,
    padding_x: f32,
    padding_y: f32,
    /// Body text size; pure tooltips stay at 12 LP, interactive popovers ask
    /// for a larger reading size.
    pub(crate) content_text_size: f32,
    show_arrow: bool,
    enterable: bool,
    shadow: bool,
    /// Keeps an open popup until the owner dismisses it: outside clicks,
    /// Escape, and the trigger no longer close it.
    persistent: bool,
    show_after: Duration,
    hide_after: Duration,
    auto_close: Duration,
    /// Places the popup at a window-space point instead of the trigger bounds.
    /// Owners that track a pointer (for example charts) pass the latest cursor
    /// position with [`Tooltip::pointer_anchor`].
    pointer_anchor: Option<gpui::Point<Pixels>>,
    accessibility_label: Option<SharedString>,
    /// Focusable trigger/container for [`TooltipTrigger::Focus`].
    focus_handle: Option<FocusHandle>,
    /// Focus target inside the popup. Click/context-menu popovers move focus
    /// here; hover tooltips never steal focus.
    content_focus: Option<FocusHandle>,
    /// Opens on Enter/Space pressed in the trigger subtree.
    activation: bool,
    onshow: Option<Handler>,
    onhide: Option<Handler>,
    /// Lets a menu-style owner open on a key pressed while the trigger has
    /// focus, without adding a second tab stop.
    on_trigger_key: Option<TriggerKeyHandler>,
}

/// Creates a tooltip and adds its trigger with [`Tooltip::child`].
#[track_caller]
pub fn el_tooltip() -> Tooltip {
    Tooltip::new()
}

impl Default for Tooltip {
    fn default() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            child: div().into_any_element(),
            content: String::new().into_any_element(),
            placement: PopupPlacement::Bottom,
            fallback_placements: Vec::new(),
            effect: TooltipEffect::Light,
            trigger: TooltipTrigger::Hover,
            visible: None,
            disabled: false,
            offset: 12.,
            width: None,
            multiline_radius: false,
            padding_x: 8.,
            padding_y: 4.,
            content_text_size: 12.,
            show_arrow: false,
            enterable: false,
            shadow: true,
            persistent: false,
            show_after: Duration::from_millis(50),
            // Hover hints should leave with the pointer; keeping them alive
            // after exit made the whole interface feel one interaction behind.
            hide_after: Duration::ZERO,
            auto_close: Duration::ZERO,
            pointer_anchor: None,
            accessibility_label: None,
            focus_handle: None,
            content_focus: None,
            activation: false,
            onshow: None,
            onhide: None,
            on_trigger_key: None,
        }
    }
}

impl Tooltip {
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

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }

    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn fallback_placements(
        mut self,
        placements: impl IntoIterator<Item = PopupPlacement>,
    ) -> Self {
        self.fallback_placements = placements.into_iter().collect();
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

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.));
        self
    }

    /// Uses the multi-line panel radius instead of the single-line control radius.
    pub(crate) fn multiline_radius(mut self) -> Self {
        self.multiline_radius = true;
        self
    }

    fn popup_radius(&self, theme: &Theme) -> Pixels {
        let radii = theme.radii();
        px(if self.multiline_radius {
            radii.multiline
        } else {
            radii.control
        })
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padding_x = padding.max(0.);
        self.padding_y = padding.max(0.);
        self
    }

    /// Sets the popup body text size without touching the 12 LP tooltip
    /// default used by short explanatory hints.
    pub fn content_text_size(mut self, size: f32) -> Self {
        self.content_text_size = size.max(0.);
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

    /// Keeps the popup open until its owner dismisses it.
    pub fn persistent(mut self, persistent: bool) -> Self {
        self.persistent = persistent;
        self
    }

    pub(crate) fn shadow(mut self, shadow: bool) -> Self {
        self.shadow = shadow;
        self
    }

    /// Delay before a hover-triggered tooltip appears.
    ///
    /// Defaults to 100 ms and only applies to [`TooltipTrigger::Hover`];
    /// click, focus, and context-menu triggers open immediately. Native macOS
    /// tooltips feel effectively immediate, so keep this short, or pass
    /// [`Duration::ZERO`] for no delay.
    pub fn show_after(mut self, delay: Duration) -> Self {
        self.show_after = delay;
        self
    }

    pub fn hide_after(mut self, delay: Duration) -> Self {
        self.hide_after = delay;
        self
    }

    /// Binds focus entry/exit to the actual trigger or an ancestor container.
    ///
    /// GPUI reports descendant focus through this handle, so a non-focusable
    /// wrapper can own the tooltip while the inner button remains the tab stop.
    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    pub fn auto_close(mut self, duration: Duration) -> Self {
        self.auto_close = duration;
        self
    }

    /// Anchors the popup to a window-space point instead of the trigger's
    /// bounds. Pair it with [`Tooltip::visible`] when the owner tracks the
    /// pointer itself; the value is used on every render, so the popup follows
    /// the latest position.
    pub fn pointer_anchor(mut self, position: gpui::Point<Pixels>) -> Self {
        self.pointer_anchor = Some(position);
        self
    }

    /// Moves focus into a click/context-menu popup when it opens, and restores
    /// the previous focus when it closes. Hover tooltips never take focus.
    pub(crate) fn content_focus(mut self, handle: FocusHandle) -> Self {
        self.content_focus = Some(handle);
        self
    }

    /// Opens on Enter/Space pressed inside the trigger subtree.
    pub(crate) fn open_on_trigger_activation(mut self) -> Self {
        self.activation = true;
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

    /// Handles a key pressed while the trigger subtree has focus, before the
    /// tooltip's own handling. Used by menus to open from the keyboard.
    pub(crate) fn on_trigger_key_down(
        mut self,
        handler: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_trigger_key = Some(Rc::new(handler));
        self
    }
}

#[derive(Default)]
struct OpenPopovers {
    windows: HashMap<WindowId, HashMap<ElementId, WeakEntity<TooltipState>>>,
    _on_close: Option<Subscription>,
}

impl Global for OpenPopovers {}

fn track_open_popover(
    id: &ElementId,
    state: &Entity<TooltipState>,
    open: bool,
    window: &Window,
    cx: &mut App,
) {
    let window_id = window.window_handle().window_id();
    if !cx.has_global::<OpenPopovers>() {
        if !open {
            return;
        }
        let on_close = cx.on_window_closed(|cx, id| {
            if cx.has_global::<OpenPopovers>() {
                cx.update_global::<OpenPopovers, _>(|popovers, _| {
                    popovers.windows.remove(&id);
                });
            }
        });
        cx.set_global(OpenPopovers {
            _on_close: Some(on_close),
            ..OpenPopovers::default()
        });
    }
    cx.update_global::<OpenPopovers, _>(|popovers, _| {
        if open {
            let entries = popovers.windows.entry(window_id).or_default();
            entries.retain(|_, entry| entry.upgrade().is_some());
            entries.insert(id.clone(), state.downgrade());
        } else if let Some(entries) = popovers.windows.get_mut(&window_id)
            && entries
                .get(id)
                .is_some_and(|entry| entry.entity_id() == state.entity_id())
        {
            entries.remove(id);
        }
    });
}

/// Closes an open click or context-menu popover from an event callback.
/// Use a unique element id within the window. If no such popover is open,
/// the request is ignored.
pub fn dismiss_popover(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) {
    // Events run outside the draw phase where GPUI exposes keyed element state.
    let window_id = window.window_handle().window_id();
    let Some(state) = cx
        .try_global::<OpenPopovers>()
        .and_then(|popovers| popovers.windows.get(&window_id))
        .and_then(|entries| entries.get(&id.into()))
        .and_then(WeakEntity::upgrade)
    else {
        return;
    };
    if state.read(cx).open {
        let onhide = state.read(cx).onhide.clone();
        apply_open(state.clone(), false, Duration::ZERO, None, onhide, cx);
        state.update(cx, |_, cx| cx.notify());
        window.refresh();
    }
}

#[derive(Default)]
struct TooltipState {
    open: bool,
    /// When the current open started. A click that opens a menu can otherwise
    /// reach an outside handler or a second toggle in the same gesture.
    opened_at: Option<Instant>,
    target_bounds: Option<Bounds<Pixels>>,
    pointer_anchor: Option<gpui::Point<Pixels>>,
    popup_bounds: Option<Bounds<Pixels>>,
    popup_size: Option<Size<Pixels>>,
    /// The pointer is inside an enterable popup. The trigger reports its own
    /// hover-out as the pointer crosses into the popup, so without this flag
    /// that leave schedules a hide that nothing later cancels.
    popup_hovered: bool,
    show_task: Option<gpui::Task<()>>,
    hide_task: Option<gpui::Task<()>>,
    auto_task: Option<gpui::Task<()>>,
    /// Open state seen by the last render, for one-shot focus movement.
    last_open: bool,
    /// Focus owner before a click/keyboard popup opened.
    previous_focus: Option<gpui::WeakFocusHandle>,
    /// The modal layer this popup belongs to, captured when it opened.
    layer: std::cell::Cell<Option<layers::PopupTicket>>,
    /// The owner's close callback, so programmatic dismissal also updates it.
    onhide: Option<Handler>,
}

fn apply_open(
    state: Entity<TooltipState>,
    open: bool,
    auto_close: Duration,
    onshow: Option<Handler>,
    onhide: Option<Handler>,
    cx: &mut App,
) {
    let changed = state.read(cx).open != open;
    state.update(cx, |state, _| {
        state.show_task.take();
        state.hide_task.take();
        state.auto_task.take();
        state.open = open;
        state.opened_at = open.then(Instant::now);
        if !open {
            state.pointer_anchor = None;
        }
    });
    if changed {
        if open {
            if let Some(handler) = onshow.clone() {
                handler(cx);
            }
        } else if let Some(handler) = onhide.clone() {
            handler(cx);
        }
    }
    if open && !auto_close.is_zero() {
        let task_state = state.clone();
        let task = cx.spawn(async move |cx| {
            cx.background_executor().timer(auto_close).await;
            task_state.update(cx, |state, cx| {
                state.auto_task.take();
                state.open = false;
                if let Some(handler) = onhide.clone() {
                    handler(cx);
                }
            });
        });
        state.update(cx, |state, _| state.auto_task = Some(task));
    }
}

fn schedule_show(
    state: Entity<TooltipState>,
    delay: Duration,
    auto_close: Duration,
    onshow: Option<Handler>,
    onhide: Option<Handler>,
    cx: &mut App,
) {
    state.update(cx, |state, _| {
        state.show_task.take();
        state.hide_task.take();
    });
    if delay.is_zero() {
        apply_open(state, true, auto_close, onshow, onhide, cx);
        return;
    }
    let task_state = state.clone();
    let task = cx.spawn(async move |cx| {
        cx.background_executor().timer(delay).await;
        task_state.update(cx, |state, cx| {
            state.show_task.take();
            state.open = true;
            cx.notify();
            cx.refresh_windows();
            if let Some(handler) = onshow.clone() {
                handler(cx);
            }
        });
    });
    state.update(cx, |state, _| state.show_task = Some(task));
}

fn schedule_hide(
    state: Entity<TooltipState>,
    delay: Duration,
    onshow: Option<Handler>,
    onhide: Option<Handler>,
    cx: &mut App,
) {
    state.update(cx, |state, _| {
        state.hide_task.take();
        state.auto_task.take();
    });
    if delay.is_zero() {
        apply_open(state, false, Duration::ZERO, onshow, onhide, cx);
        return;
    }
    let task_state = state.clone();
    let task = cx.spawn(async move |cx| {
        cx.background_executor().timer(delay).await;
        task_state.update(cx, |state, cx| {
            state.hide_task.take();
            state.open = false;
            if let Some(handler) = onhide.clone() {
                handler(cx);
            }
        });
    });
    state.update(cx, |state, _| state.hide_task = Some(task));
}

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| TooltipState::default());
        state.update(cx, |state, _| state.onhide = self.onhide.clone());
        let controlled = self.visible.unwrap_or_else(|| state.read(cx).open);
        if (self.disabled && state.read(cx).open)
            || (self.visible.is_some() && state.read(cx).open != controlled)
        {
            apply_open(
                state.clone(),
                controlled && !self.disabled,
                self.auto_close,
                self.onshow.clone(),
                self.onhide.clone(),
                cx,
            );
        }
        let open = state.read(cx).open && !self.disabled;
        let should_focus_content = !self.disabled
            && self.content_focus.is_some()
            && matches!(
                self.trigger,
                TooltipTrigger::Click | TooltipTrigger::ContextMenu
            );
        let last_open = state.read(cx).last_open;
        if open != last_open {
            if matches!(
                self.trigger,
                TooltipTrigger::Click | TooltipTrigger::ContextMenu
            ) {
                track_open_popover(&self.id, &state, open, window, cx);
            }
            if open {
                let previous = if should_focus_content {
                    window.focused(cx).map(|focus| focus.downgrade())
                } else {
                    None
                };
                let content_focus = self.content_focus.clone();
                state.update(cx, |state, _| {
                    state.last_open = true;
                    state.previous_focus = previous;
                });
                if should_focus_content && let Some(focus) = content_focus {
                    window.defer(cx, move |window, cx| {
                        if focus.is_rendered(window) {
                            focus.focus(window, cx);
                        }
                    });
                }
            } else {
                let previous = state.update(cx, |state, _| {
                    state.last_open = false;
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
        let priority = layers::sync(window, cx, open, &state, |state| &state.layer);
        let theme = Theme::current(cx);
        let popup_radius = self.popup_radius(&theme);
        let onhide = self.onhide.clone();
        let measure = state.clone();
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "tooltip-root".into())
            .relative()
            .child(
                canvas(
                    move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
                        if measure.read(cx).target_bounds != Some(bounds) {
                            measure.update(cx, |state, _| state.target_bounds = Some(bounds));
                            window.request_animation_frame();
                            window.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(self.child)
            .on_mouse_down_out({
                let state = state.clone();
                let onhide = onhide.clone();
                let persistent = self.persistent;
                move |event, window, cx| {
                    if persistent {
                        return;
                    }
                    if state
                        .read(cx)
                        .opened_at
                        .is_some_and(|at| at.elapsed() < Duration::from_millis(250))
                    {
                        return;
                    }
                    let inside = state
                        .read(cx)
                        .target_bounds
                        .is_some_and(|bounds| bounds.contains(&event.position))
                        || state
                            .read(cx)
                            .popup_bounds
                            .is_some_and(|bounds| bounds.contains(&event.position));
                    if !inside {
                        apply_open(
                            state.clone(),
                            false,
                            Duration::ZERO,
                            None,
                            onhide.clone(),
                            cx,
                        );
                        window.refresh();
                    }
                }
            })
            .on_key_down({
                let state = state.clone();
                let close = self.visible.is_none();
                let trigger_key = self.on_trigger_key.clone();
                let activation = self.activation && self.visible.is_none() && !self.disabled;
                let context_menu = self.trigger == TooltipTrigger::ContextMenu
                    && self.visible.is_none()
                    && !self.disabled;
                let auto_close = self.auto_close;
                let onshow = self.onshow.clone();
                let onhide = self.onhide.clone();
                let persistent = self.persistent;
                move |event, window, cx| {
                    let context_key = event.keystroke.key == "contextmenu"
                        || event.keystroke.key == "menu"
                        || (event.keystroke.key == "f10" && event.keystroke.modifiers.shift);
                    if (activation
                        && !state.read(cx).open
                        && matches!(event.keystroke.key.as_str(), "enter" | "space"))
                        || (context_menu && !state.read(cx).open && context_key)
                    {
                        apply_open(
                            state.clone(),
                            true,
                            auto_close,
                            onshow.clone(),
                            onhide.clone(),
                            cx,
                        );
                        window.prevent_default();
                        cx.stop_propagation();
                        window.refresh();
                        return;
                    }
                    if let Some(handler) = &trigger_key {
                        handler(event, window, cx);
                    }
                    if event.keystroke.key == "escape" && window.default_prevented() {
                        return;
                    }
                    if persistent && event.keystroke.key == "escape" && state.read(cx).open {
                        window.prevent_default();
                        cx.stop_propagation();
                        window.refresh();
                        return;
                    }
                    if close && event.keystroke.key == "escape" && state.read(cx).open {
                        apply_open(
                            state.clone(),
                            false,
                            Duration::ZERO,
                            None,
                            onhide.clone(),
                            cx,
                        );
                        window.prevent_default();
                        cx.stop_propagation();
                        window.refresh();
                    }
                }
            });
        let has_focus_handle = self.focus_handle.is_some();
        if self.trigger == TooltipTrigger::Focus
            && let Some(focus) = self.focus_handle.as_ref()
        {
            let focused = focus.contains_focused(window, cx);
            if focused && !state.read(cx).open && self.visible.is_none() {
                schedule_show(
                    state.clone(),
                    Duration::ZERO,
                    self.auto_close,
                    self.onshow.clone(),
                    self.onhide.clone(),
                    cx,
                );
                window.refresh();
            } else if !focused && state.read(cx).open && self.visible.is_none() {
                schedule_hide(
                    state.clone(),
                    self.hide_after,
                    self.onshow.clone(),
                    self.onhide.clone(),
                    cx,
                );
                window.refresh();
            }
        }
        if !self.disabled {
            root = match self.trigger {
                TooltipTrigger::Hover => root.on_hover({
                    let state = state.clone();
                    let enterable = self.enterable;
                    let show_after = self.show_after;
                    let hide_after = self.hide_after;
                    let auto_close = self.auto_close;
                    let onshow = self.onshow.clone();
                    let onhide = self.onhide.clone();
                    move |hovered, window, cx| {
                        if *hovered {
                            schedule_show(
                                state.clone(),
                                show_after,
                                auto_close,
                                onshow.clone(),
                                onhide.clone(),
                                cx,
                            );
                        } else if enterable {
                            // The pointer may already be inside the popup when
                            // this leave is delivered; the popup's own leave
                            // schedules the hide then.
                            if !state.read(cx).popup_hovered {
                                schedule_hide(
                                    state.clone(),
                                    hide_after,
                                    onshow.clone(),
                                    onhide.clone(),
                                    cx,
                                );
                            }
                        } else {
                            apply_open(
                                state.clone(),
                                false,
                                Duration::ZERO,
                                onshow.clone(),
                                onhide.clone(),
                                cx,
                            );
                        }
                        window.refresh();
                    }
                }),
                TooltipTrigger::Click => root.on_mouse_down(MouseButton::Left, {
                    let state = state.clone();
                    let auto_close = self.auto_close;
                    let onshow = self.onshow.clone();
                    let onhide = self.onhide.clone();
                    let persistent = self.persistent;
                    move |_, window, cx| {
                        if state.read(cx).open {
                            if persistent {
                                window.prevent_default();
                                window.refresh();
                                return;
                            }
                            if state
                                .read(cx)
                                .opened_at
                                .is_some_and(|at| at.elapsed() < Duration::from_millis(250))
                            {
                                window.refresh();
                                return;
                            }
                            apply_open(
                                state.clone(),
                                false,
                                Duration::ZERO,
                                onshow.clone(),
                                onhide.clone(),
                                cx,
                            );
                        } else {
                            schedule_show(
                                state.clone(),
                                Duration::ZERO,
                                auto_close,
                                onshow.clone(),
                                onhide.clone(),
                                cx,
                            );
                        }
                        window.refresh();
                    }
                }),
                TooltipTrigger::Focus if !has_focus_handle => root.on_key_down({
                    let state = state.clone();
                    let auto_close = self.auto_close;
                    let onshow = self.onshow.clone();
                    let onhide = self.onhide.clone();
                    move |event, window, cx| {
                        if matches!(event.keystroke.key.as_ref(), "enter" | "space") {
                            schedule_show(
                                state.clone(),
                                Duration::ZERO,
                                auto_close,
                                onshow.clone(),
                                onhide.clone(),
                                cx,
                            );
                            window.refresh();
                        }
                    }
                }),
                TooltipTrigger::Focus => root,
                TooltipTrigger::ContextMenu => root.on_mouse_down(MouseButton::Right, {
                    let state = state.clone();
                    let auto_close = self.auto_close;
                    let onshow = self.onshow.clone();
                    let onhide = self.onhide.clone();
                    move |event, window, cx| {
                        state.update(cx, |state, _| state.pointer_anchor = Some(event.position));
                        schedule_show(
                            state.clone(),
                            Duration::ZERO,
                            auto_close,
                            onshow.clone(),
                            onhide.clone(),
                            cx,
                        );
                        cx.stop_propagation();
                        window.refresh();
                    }
                }),
            };
        }
        if open && let Some(target) = state.read(cx).target_bounds {
            let anchor = self.pointer_anchor.or(state.read(cx).pointer_anchor);
            let target = anchor.map_or(target, |position| {
                Bounds::new(position, gpui::size(px(0.), px(0.)))
            });
            let viewport = window.viewport_size();
            let popup_size = state.read(cx).popup_size;
            let resolved = resolve_placement(
                self.placement,
                &self.fallback_placements,
                target,
                popup_size,
                viewport,
                self.offset,
            );
            let placement = resolved.placement;
            // The first frame has no measured popup yet. Keep it invisible
            // until the real size is known, so it never flashes in the wrong
            // direction before flipping.
            let unmeasured = popup_size.is_none();
            let dark = self.effect == TooltipEffect::Dark;
            let background = if dark {
                theme.primary_text()
            } else {
                theme.overlay_background()
            };
            let foreground = if dark {
                theme.background()
            } else {
                theme.regular_text()
            };
            let border = if dark {
                theme.primary_text()
            } else {
                theme.border_lighter()
            };
            let measured_size = popup_size.unwrap_or_else(|| size(px(150.), px(40.)));
            // A caller-supplied width is a contract, not a preference. Only
            // the auto-sized popup keeps the 320px reading measure; clamping a
            // fixed width here would paint its content outside the panel.
            let max_width = if self.width.is_some() {
                (viewport.width - px(8.)).max(px(0.))
            } else {
                px(320.).min((viewport.width - px(8.)).max(px(0.)))
            };
            let mut popup = div()
                .id(ElementId::NamedChild(
                    Arc::new(self.id.clone()),
                    "popup".into(),
                ))
                .debug_selector(|| "tooltip-popup".into())
                .role(gpui::Role::Tooltip)
                .relative()
                .flex()
                .flex_col()
                .min_w_0()
                .px(px(self.padding_x))
                .py(px(self.padding_y))
                .max_w(max_width)
                .rounded(popup_radius)
                .border_1()
                .border_color(rgb(border))
                .bg(rgb(background))
                .text_color(rgb(foreground))
                .text_size(px(self.content_text_size))
                .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
                .line_height(px(20.))
                .when(self.width.is_some(), |el| {
                    el.w(px(self.width.unwrap_or(0.)))
                })
                .when(self.shadow, |el| el.shadow(theme.overlay_shadow()))
                .when(unmeasured, |el| el.opacity(0.))
                .occlude()
                .on_key_down({
                    let state = state.clone();
                    let persistent = self.persistent;
                    move |event, window, cx| {
                        if event.keystroke.key == "escape" {
                            if persistent {
                                window.prevent_default();
                                cx.stop_propagation();
                                window.refresh();
                                return;
                            }
                            apply_open(state.clone(), false, Duration::ZERO, None, None, cx);
                            cx.stop_propagation();
                            window.refresh();
                        }
                    }
                })
                .on_hover({
                    let state = state.clone();
                    let enterable = self.enterable;
                    let hover_trigger = self.trigger == TooltipTrigger::Hover;
                    let hide_after = self.hide_after;
                    let onshow = self.onshow.clone();
                    let onhide = self.onhide.clone();
                    move |hovered, window, cx| {
                        if enterable {
                            state.update(cx, |state, _| state.popup_hovered = *hovered);
                        }
                        if *hovered && enterable {
                            state.update(cx, |state, _| {
                                state.hide_task.take();
                                state.auto_task.take();
                            });
                        } else if enterable && hover_trigger {
                            schedule_hide(
                                state.clone(),
                                hide_after,
                                onshow.clone(),
                                onhide.clone(),
                                cx,
                            );
                        }
                        window.refresh();
                    }
                });
            popup = popup.child(self.content);
            if self.show_arrow && !unmeasured {
                popup = popup.child(arrow(placement, measured_size, background, resolved.anchor));
            }
            let measure = state.clone();
            popup = popup.child(
                canvas(
                    move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
                        let changed = measure.read(cx).popup_bounds != Some(bounds)
                            || measure.read(cx).popup_size != Some(bounds.size);
                        if changed {
                            measure.update(cx, |state, _| {
                                state.popup_bounds = Some(bounds);
                                state.popup_size = Some(bounds.size);
                            });
                            window.request_animation_frame();
                            window.refresh();
                            // A paint callback runs after this frame's layout,
                            // so the new size cannot affect the frame that
                            // measured it. Ask for one more frame explicitly:
                            // otherwise the popup keeps its fallback anchor
                            // until some other event re-renders the owner.
                            window.defer(cx, |window, _| window.refresh());
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            );
            if let Some(label) = self.accessibility_label {
                popup = popup.aria_label(label);
            }
            root = root.child(
                deferred(
                    anchored()
                        .position(resolved.origin)
                        .anchor(Anchor::TopLeft)
                        .snap_to_window_with_margin(px(4.))
                        .child(
                            el_transition(
                                ElementId::NamedChild(
                                    Arc::new(self.id.clone()),
                                    "transition".into(),
                                ),
                                true,
                                TransitionEffect::FadeLinear,
                            )
                            .child(popup),
                        ),
                )
                .with_priority(priority),
            );
        } else {
            state.update(cx, |state, _| {
                state.popup_bounds = None;
                state.popup_size = None;
            });
        }
        root.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn tooltip_uses_platform_single_and_multiline_radii() {
        let mac = Theme::light().preset(crate::PlatformPreset::MacOs);
        assert_eq!(el_tooltip().popup_radius(&mac), px(8.));
        assert_eq!(el_tooltip().multiline_radius().popup_radius(&mac), px(12.));
        let windows = Theme::light().preset(crate::PlatformPreset::Windows);
        assert_eq!(el_tooltip().popup_radius(&windows), px(4.));
        assert_eq!(
            el_tooltip().multiline_radius().popup_radius(&windows),
            px(8.)
        );
        let themed = Theme::light()
            .preset(crate::PlatformPreset::MacOs)
            .corner_radii(crate::CornerRadii {
                control: Some(10.),
                ..Default::default()
            });
        assert_eq!(el_tooltip().popup_radius(&themed), px(10.));
    }

    #[test]
    fn hover_delay_defaults_to_50ms_and_remains_configurable() {
        assert_eq!(Tooltip::default().show_after, Duration::from_millis(50));
        assert_eq!(Tooltip::default().hide_after, Duration::ZERO);
        assert_eq!(
            Tooltip::default().show_after(Duration::ZERO).show_after,
            Duration::ZERO
        );
    }

    #[test]
    fn pointer_anchor_keeps_the_requested_window_position() {
        let anchor = gpui::point(px(42.), px(84.));
        assert_eq!(
            Tooltip::default().pointer_anchor(anchor).pointer_anchor,
            Some(anchor)
        );
    }

    #[gpui::test]
    fn hover_opens_and_delayed_hide_closes(cx: &mut gpui::TestAppContext) {
        struct Harness {
            shown: Rc<Cell<usize>>,
            hidden: Rc<Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let shown = self.shown.clone();
                let hidden = self.hidden.clone();
                div().size_full().child(
                    el_tooltip()
                        .id("tooltip")
                        .show_after(Duration::ZERO)
                        .content("Native tooltip")
                        .child(div().id("trigger").w(px(120.)).h(px(40.)))
                        .onshow(move |_| shown.set(shown.get() + 1))
                        .onhide(move |_| hidden.set(hidden.get() + 1)),
                )
            }
        }
        let shown = Rc::new(Cell::new(0));
        let hidden = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view({
            let shown = shown.clone();
            let hidden = hidden.clone();
            move |_, _| Harness { shown, hidden }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view.debug_bounds("tooltip-root").expect("tooltip trigger");
        view.simulate_mouse_move(trigger.center(), None, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("tooltip-popup").is_some());
        assert_eq!(shown.get(), 1);
        view.simulate_click(gpui::point(px(700.), px(500.)), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("tooltip-popup").is_none());
        assert_eq!(hidden.get(), 1);
    }

    #[gpui::test]
    fn focus_handle_opens_on_descendant_focus_and_closes_on_leave(cx: &mut gpui::TestAppContext) {
        struct Harness {
            trigger: FocusHandle,
            other: FocusHandle,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .child(
                        el_tooltip()
                            .id("focus-tooltip")
                            .trigger(TooltipTrigger::Focus)
                            .focus_handle(self.trigger.clone())
                            .show_after(Duration::ZERO)
                            .hide_after(Duration::ZERO)
                            .content("Focus tooltip")
                            .child(
                                div()
                                    .id("focus-trigger")
                                    .track_focus(&self.trigger)
                                    .focusable()
                                    .tab_stop(true)
                                    .w(px(120.))
                                    .h(px(40.)),
                            ),
                    )
                    .child(
                        div()
                            .id("other-trigger")
                            .track_focus(&self.other)
                            .focusable()
                            .tab_stop(true)
                            .w(px(120.))
                            .h(px(40.)),
                    )
            }
        }
        let trigger = cx.update(|cx| cx.focus_handle());
        let other = cx.update(|cx| cx.focus_handle());
        let (root, view) = cx.add_window_view({
            let trigger = trigger.clone();
            let other = other.clone();
            move |_, _| Harness { trigger, other }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        view.update(|window, cx| {
            window.focus(&trigger, cx);
        });
        view.update(|_, cx| root.update(cx, |_, cx| cx.notify()));
        view.run_until_parked();
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        assert!(view.update(|window, _| trigger.is_focused(window)));
        assert!(view.debug_bounds("tooltip-popup").is_some());
        view.update(|window, cx| {
            window.focus(&other, cx);
        });
        view.update(|_, cx| root.update(cx, |_, cx| cx.notify()));
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        assert!(view.debug_bounds("tooltip-popup").is_none());
    }

    #[gpui::test]
    fn long_tooltip_content_wraps_inside_the_popup(cx: &mut gpui::TestAppContext) {
        const LONG: &str = "This is a fairly long tooltip sentence that should wrap onto several lines when it exceeds the available reading measure of the tooltip panel. It keeps going so wrapping is guaranteed.";
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_tooltip()
                        .id("tooltip-wrapped")
                        .visible(true)
                        .content(div().debug_selector(|| "tooltip-body".into()).child(LONG))
                        .child(div().id("tooltip-wrap-trigger").w(px(120.)).h(px(40.))),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        for _ in 0..3 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        let popup = view.debug_bounds("tooltip-popup").expect("popup");
        let body = view.debug_bounds("tooltip-body").expect("body");
        assert!(
            popup.size.width <= px(320.),
            "popup should keep the 320 px reading measure, got {}",
            popup.size.width
        );
        assert!(
            body.size.height >= px(60.),
            "long text should occupy several wrapped lines, got {}",
            body.size.height
        );
        assert!(
            body.right() <= popup.right(),
            "body right {} exceeds popup right {}",
            body.right(),
            popup.right()
        );
        assert!(
            body.bottom() <= popup.bottom(),
            "body bottom {} exceeds popup bottom {}",
            body.bottom(),
            popup.bottom()
        );
    }

    #[gpui::test]
    fn short_tooltip_stays_shrink_to_fit(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_tooltip()
                        .id("tooltip-short")
                        .visible(true)
                        .content(
                            div()
                                .debug_selector(|| "tooltip-short-body".into())
                                .child("Native tooltip"),
                        )
                        .child(div().id("tooltip-short-trigger").w(px(120.)).h(px(40.))),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        for _ in 0..3 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        let popup = view.debug_bounds("tooltip-popup").expect("popup");
        let body = view.debug_bounds("tooltip-short-body").expect("body");
        assert!(
            popup.size.width < px(200.),
            "short tooltips should not take the full reading measure, got {}",
            popup.size.width
        );
        assert!(
            body.right() <= popup.right(),
            "short body overflows the popup"
        );
    }

    #[gpui::test]
    fn delayed_hide_uses_the_configured_timer(cx: &mut gpui::TestAppContext) {
        let state = cx.new(|_| TooltipState::default());
        let hidden = Rc::new(Cell::new(0));
        state.update(cx, |state, _| state.open = true);
        let handler = hidden.clone();
        cx.update(|cx| {
            schedule_hide(
                state.clone(),
                Duration::from_millis(50),
                None,
                Some(Rc::new(move |_| handler.set(handler.get() + 1))),
                cx,
            );
        });
        cx.executor().advance_clock(Duration::from_millis(60));
        cx.run_until_parked();
        assert!(!cx.update(|cx| state.read(cx).open));
        assert_eq!(hidden.get(), 1);
    }
}

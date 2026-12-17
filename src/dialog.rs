//! Element Plus Dialog.
//!
//! Follows `dialog.md`, `components/dialog/src`, and Theme Chalk
//! `dialog.scss`: a controlled modal surface with title/body/footer regions,
//! backdrop and Escape closing, focus entry/restoration, and basic dragging.
//!
//! Desktop default: a modal dialog presents as a sheet attached to the top of
//! the client area instead of a centered floating card. The sheet keeps the
//! Element Plus content contract but separates chrome from content: a compact
//! title row, an unpadded content region, and a dedicated action bar. The
//! default web scrim is reduced to a light window veil, and the sheet only
//! casts a downward shadow because its top edge meets the window chrome.
//! Explicit placement requests (`draggable`, `align_center`, `top`) keep the
//! movable floating-card presentation; [`DialogPresentation::Floating`] forces
//! it as well.
//!
//! Keyboard: Escape requests close, Tab/Shift+Tab stay inside the panel, the
//! close button is a normal tab stop, and `Cmd+Enter`/`Ctrl+Enter` requests
//! confirmation through [`Dialog::onconfirm`]. Plain Enter/Space activates the
//! focused control through GPUI's native button semantics.
//!
//! Accessibility: the panel is exposed as [`gpui::Role::Dialog`] with a name,
//! and modal input/focus containment is enforced natively. This GPUI version
//! has no accesskit "modal" flag, so assistive technology sees a dialog role
//! but not the modality attribute; see [`Dialog::modal`] for input blocking.

use std::{rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Corners, Decorations, Element, ElementId, FocusHandle,
    GlobalElementId, Hsla, InspectorElementId, IntoElement, LayoutId, MouseButton, Pixels, Point,
    RenderOnce, SharedString, Window, canvas, div, point, prelude::*, px, rgb, size,
};

use crate::{Locale, Theme, el_component_icon, layers, motion, tokens};

type DialogCloseFuture = std::pin::Pin<Box<dyn Future<Output = bool>>>;
type AsyncBeforeClose = Rc<dyn Fn(&mut Window, &mut App) -> DialogCloseFuture>;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type BeforeClose = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

/// How a dialog occupies the window.
///
/// `Auto` is the desktop default: modal tasks use a top-attached sheet,
/// non-modal dialogs stay movable floating panels. Explicit placement options
/// keep the floating-card form so hosts can still reproduce the Element Plus
/// web geometry when they need it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DialogPresentation {
    /// Sheets for modal tasks, floating cards when the dialog is non-modal or
    /// asks for explicit window placement.
    #[default]
    Auto,
    /// A top-attached sheet. The panel meets the top edge, keeps square upper
    /// corners, and uses a reduced window veil. Ignored while `fullscreen`.
    Sheet,
    /// The Element Plus centered/top-offset floating card. Use this for
    /// movable utility panels or when the web geometry is required.
    Floating,
}

/// Visible window radius for the backdrop, zero on tiled/fullscreen edges.
fn backdrop_radii(window: &Window, radius: Pixels) -> Corners<Pixels> {
    backdrop_radii_for(radius, window.window_decorations(), window.is_fullscreen())
}

fn backdrop_radii_for(
    radius: Pixels,
    decorations: Decorations,
    fullscreen: bool,
) -> Corners<Pixels> {
    if fullscreen {
        return Corners::default();
    }
    let Decorations::Client { tiling } = decorations else {
        return Corners::default();
    };
    let corner = |a: bool, b: bool| if !a && !b { radius } else { px(0.) };
    Corners {
        top_left: corner(tiling.top, tiling.left),
        top_right: corner(tiling.top, tiling.right),
        bottom_left: corner(tiling.bottom, tiling.left),
        bottom_right: corner(tiling.bottom, tiling.right),
    }
}

/// Client gutter that the host reserves for its shadow. The window normally
/// reports it, but fall back to the Linux CSD gutter when a host draws the
/// frame without publishing the inset: otherwise the mask covers the shadow.
fn client_inset(window: &Window) -> Pixels {
    window.client_inset().unwrap_or_else(|| {
        if cfg!(target_os = "linux")
            && matches!(window.window_decorations(), Decorations::Client { .. })
        {
            px(crate::window_frame::WINDOW_SHADOW_SIZE)
        } else {
            px(0.)
        }
    })
}

/// An Element Plus dialog.
#[derive(IntoElement)]
#[must_use]
pub struct Dialog {
    scrollbar_always: bool,
    id: ElementId,
    open: bool,
    presentation: DialogPresentation,
    title: Option<SharedString>,
    header: Option<AnyElement>,
    content: AnyElement,
    footer: Option<AnyElement>,
    width: Option<f32>,
    top: Option<f32>,
    inset: Option<f32>,
    reserved_right: Option<f32>,
    chrome_inset: Option<f32>,
    backdrop_radius: Option<f32>,
    background: Option<Hsla>,
    radius: Option<f32>,
    border: bool,
    title_divider: Option<bool>,
    fullscreen: bool,
    align_center: bool,
    center: bool,
    modal: bool,
    close_on_click_modal: bool,
    close_on_press_escape: bool,
    show_close: bool,
    draggable: bool,
    overflow: bool,
    accessibility_label: Option<SharedString>,
    before_close: Option<BeforeClose>,
    async_before_close: Option<AsyncBeforeClose>,
    onopen: Option<Handler>,
    onconfirm: Option<Handler>,
    onclose: Option<Handler>,
    onopened: Option<Handler>,
    onclosing: Option<Handler>,
    onclosed: Option<Handler>,
    initial_focus: Option<FocusHandle>,
    show_backdrop: bool,
}

/// Creates a controlled dialog.
#[track_caller]
pub fn el_dialog() -> Dialog {
    Dialog::new()
}

impl Default for Dialog {
    fn default() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            open: false,
            presentation: DialogPresentation::Auto,
            title: None,
            header: None,
            content: div().into_any_element(),
            footer: None,
            width: None,
            top: None,
            inset: None,
            reserved_right: None,
            chrome_inset: None,
            backdrop_radius: None,
            background: None,
            radius: None,
            border: false,
            title_divider: None,
            fullscreen: false,
            align_center: false,
            center: false,
            modal: true,
            close_on_click_modal: true,
            close_on_press_escape: true,
            show_close: true,
            draggable: false,
            overflow: false,
            accessibility_label: None,
            before_close: None,
            async_before_close: None,
            onopen: None,
            onconfirm: None,
            onclose: None,
            onopened: None,
            onclosing: None,
            onclosed: None,
            initial_focus: None,
            show_backdrop: true,
        }
    }
}

impl Dialog {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Chooses how the dialog occupies the window.
    ///
    /// The default [`DialogPresentation::Auto`] keeps modal tasks as
    /// top-attached sheets and moves movable/dock-style cases back to the
    /// floating card.
    pub fn presentation(mut self, presentation: DialogPresentation) -> Self {
        self.presentation = presentation;
        self
    }

    /// Presents this dialog as a top-attached sheet, even when it is non-modal.
    pub fn sheet(self) -> Self {
        self.presentation(DialogPresentation::Sheet)
    }

    /// Presents this dialog as the Element Plus floating card.
    pub fn floating(self) -> Self {
        self.presentation(DialogPresentation::Floating)
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.));
        self
    }

    pub fn top(mut self, top: f32) -> Self {
        self.top = Some(top.max(0.));
        self
    }

    /// Sets the window shadow/client gutter used by the host. The overlay is
    /// positioned relative to the window, not the invoking element.
    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = Some(inset.max(0.));
        self
    }

    /// Reserves host-drawn chrome above a sheet, such as a custom titlebar.
    /// Floating cards and fullscreen dialogs ignore it.
    pub fn chrome_inset(mut self, inset: f32) -> Self {
        self.chrome_inset = Some(inset.max(0.));
        self
    }

    /// Keeps a docked host surface on the right clear of the centered dialog.
    /// The backdrop still covers the full window; only the content area shrinks.
    pub fn reserved_right(mut self, width: f32) -> Self {
        self.reserved_right = Some(width.max(0.));
        self
    }

    /// Overrides the backdrop corner radius. Defaults to the host window
    /// radius published on [`Theme::window_radius`].
    pub fn backdrop_radius(mut self, radius: f32) -> Self {
        self.backdrop_radius = Some(radius.max(0.));
        self
    }

    /// Overrides the dialog surface color.
    pub fn background(mut self, color: impl Into<Hsla>) -> Self {
        self.background = Some(color.into());
        self
    }

    /// Overrides the floating-card corner radius.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.));
        self
    }

    /// Draws a hairline around the floating card.
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    /// Draws the title/body divider. Sheets already expose this divider as
    /// window chrome; the option makes floating cards match them.
    pub fn title_divider(mut self, divider: bool) -> Self {
        self.title_divider = Some(divider);
        self
    }

    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    pub fn align_center(mut self, align: bool) -> Self {
        self.align_center = align;
        self
    }

    pub fn center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }

    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    pub fn close_on_click_modal(mut self, close: bool) -> Self {
        self.close_on_click_modal = close;
        self
    }

    pub fn close_on_press_escape(mut self, close: bool) -> Self {
        self.close_on_press_escape = close;
        self
    }

    pub fn show_close(mut self, show: bool) -> Self {
        self.show_close = show;
        self
    }

    /// Enables dragging from the title bar, except for the close button and
    /// the custom header's content. Fullscreen, body and footer never drag.
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    pub fn overflow(mut self, overflow: bool) -> Self {
        self.overflow = overflow;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn before_close(
        mut self,
        handler: impl Fn(&mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.before_close = Some(Rc::new(handler));
        self.async_before_close = None;
        self
    }

    pub fn onopen(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onopen = Some(Rc::new(handler));
        self
    }

    /// Runs on `Cmd+Enter` (macOS) or `Ctrl+Enter` (Windows/Linux), giving the
    /// primary action a keyboard path while focus is anywhere in the dialog.
    ///
    /// The handler owns the result, including closing the dialog; a multiline
    /// editor keeps plain Enter for text input.
    pub fn onconfirm(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onconfirm = Some(Rc::new(handler));
        self
    }

    /// Shows the visual backdrop without changing whether the dialog blocks background input.
    pub fn show_backdrop(mut self, show: bool) -> Self {
        self.show_backdrop = show;
        self
    }

    /// Focuses a control inside the dialog on open. Without a valid target, the panel takes focus.
    pub fn initial_focus(mut self, focus: FocusHandle) -> Self {
        self.initial_focus = Some(focus);
        self
    }

    /// Replaces any synchronous guard. Repeated requests are ignored while the future is pending.
    pub fn before_close_async<F, Fut>(mut self, handler: F) -> Self
    where
        F: Fn(&mut Window, &mut App) -> Fut + 'static,
        Fut: Future<Output = bool> + 'static,
    {
        self.before_close = None;
        self.async_before_close = Some(Rc::new(move |window, cx| Box::pin(handler(window, cx))));
        self
    }

    /// Runs when the opening animation settles, unless interrupted by a close.
    pub fn onopened(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onopened = Some(Rc::new(handler));
        self
    }

    /// Runs when `open` switches to false, regardless of the source of the change.
    pub fn onclosing(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onclosing = Some(Rc::new(handler));
        self
    }

    /// Runs when the closing animation settles and focus can be restored.
    pub fn onclosed(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onclosed = Some(Rc::new(handler));
        self
    }

    /// Compatibility: reports an approved user close request. The host sets `open(false)`.
    pub fn onclose(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onclose = Some(Rc::new(handler));
        self
    }
}

struct DialogState {
    focus: FocusHandle,
    end: FocusHandle,
    scroll: gpui::ScrollHandle,
    previous_focus: Option<gpui::WeakFocusHandle>,
    target_open: bool,
    generation: u64,
    started: f64,
    from: f32,
    settled: bool,
    pending: Option<gpui::Task<()>>,
    confirming: bool,
    bounds: Option<Bounds<Pixels>>,
    backdrop_pressed: bool,
    drag: Option<(Point<Pixels>, Bounds<Pixels>, Point<Pixels>)>,
    offset: Point<Pixels>,
    layer: Option<layers::ModalTicket>,
    _activation: gpui::Subscription,
}

impl DialogState {
    fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle().tab_index(isize::MIN).tab_stop(false),
            end: cx.focus_handle().tab_index(isize::MAX).tab_stop(true),
            scroll: gpui::ScrollHandle::new(),
            previous_focus: None,
            target_open: false,
            generation: 0,
            started: 0.,
            from: 0.,
            settled: true,
            pending: None,
            confirming: false,
            bounds: None,
            backdrop_pressed: false,
            drag: None,
            offset: Point::default(),
            layer: None,
            _activation: cx.observe_window_activation(window, |state, window, _| {
                if !window.is_window_active() {
                    state.drag = None;
                    state.backdrop_pressed = false;
                }
            }),
        }
    }

    fn progress(&self, now: f64, duration: f64) -> (f32, bool) {
        let target = if self.target_open { 1. } else { 0. };
        if self.settled || duration <= 0. {
            return (target, true);
        }
        let t = ((now - self.started) / duration).clamp(0., 1.) as f32;
        let eased = motion::cubic_bezier(0.25, 0.1, 0.25, 1., t);
        (self.from + (target - self.from) * eased, t >= 1.)
    }
}

#[derive(Clone)]
struct CloseRequest {
    state: gpui::Entity<DialogState>,
    before: Option<BeforeClose>,
    before_async: Option<AsyncBeforeClose>,
    handler: Option<Handler>,
}

impl CloseRequest {
    fn run(&self, window: &mut Window, cx: &mut App) {
        let state = self.state.read(cx);
        if !state.target_open || state.confirming {
            return;
        }
        let Some(handler) = self.handler.clone() else {
            return;
        };
        let generation = state.generation;
        self.state.update(cx, |state, _| {
            state.drag = None;
            state.backdrop_pressed = false;
        });
        if let Some(before) = &self.before_async {
            self.state.update(cx, |state, _| state.confirming = true);
            let future = before(window, cx);
            let weak = self.state.downgrade();
            let task = window.spawn(cx, async move |cx| {
                let allowed = future.await;
                let _ = cx.update(|window, cx| {
                    let Some(state) = weak.upgrade().filter(|state| {
                        let state = state.read(cx);
                        state.target_open && state.generation == generation
                    }) else {
                        return;
                    };
                    state.update(cx, |state, _| state.confirming = false);
                    if allowed {
                        handler(window, cx);
                    }
                });
            });
            self.state.update(cx, |state, _| state.pending = Some(task));
        } else if self.before.as_ref().is_none_or(|before| before(window, cx)) {
            handler(window, cx);
        }
    }
}

pub(crate) fn cycle_focus(
    panel: &FocusHandle,
    end: &FocusHandle,
    reverse: bool,
    window: &mut Window,
    cx: &mut App,
) {
    if reverse {
        window.focus_prev(cx);
        if !panel.contains_focused(window, cx) || end.is_focused(window) {
            end.focus(window, cx);
            window.focus_prev(cx);
        }
    } else {
        window.focus_next(cx);
        if !panel.contains_focused(window, cx) || end.is_focused(window) {
            panel.focus(window, cx);
            window.focus_next(cx);
        }
    }
    if !panel.contains_focused(window, cx) || end.is_focused(window) {
        panel.focus(window, cx);
    }
}

fn scroll_body(scroll: &gpui::ScrollHandle, key: &str) -> bool {
    let max = scroll.max_offset().y;
    if max <= px(0.) {
        return false;
    }
    let offset = scroll.offset();
    let page = scroll.bounds().size.height;
    let y = match key {
        "pageup" => offset.y + page,
        "pagedown" => offset.y - page,
        "up" => offset.y + px(24.),
        "down" => offset.y - px(24.),
        "home" => px(0.),
        "end" => -max,
        _ => return false,
    };
    scroll.set_offset(point(offset.x, y.clamp(-max, px(0.))));
    true
}

fn drag_events(
    state: gpui::Entity<DialogState>,
    client: Bounds<Pixels>,
    overflow: bool,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let movement = state.clone();
            window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Capture {
                    return;
                }
                if let Some((origin, bounds, start)) = movement.read(cx).drag {
                    if event.pressed_button != Some(MouseButton::Left) {
                        movement.update(cx, |state, _| state.drag = None);
                        return;
                    }
                    let mut next = bounds.origin + event.position - origin;
                    if !overflow {
                        next.x = next.x.clamp(
                            client.left(),
                            (client.right() - bounds.size.width).max(client.left()),
                        );
                        next.y = next.y.clamp(
                            client.top(),
                            (client.bottom() - bounds.size.height).max(client.top()),
                        );
                    }
                    movement.update(cx, |state, _| state.offset = start + next - bounds.origin);
                    window.refresh();
                    cx.stop_propagation();
                }
            });
            window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, _, cx| {
                if phase == gpui::DispatchPhase::Capture
                    && event.button == MouseButton::Left
                    && state.read(cx).drag.is_some()
                {
                    state.update(cx, |state, _| state.drag = None);
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// Defers a dialog overlay at the window origin rather than at the origin of
/// whichever form control happened to render it. A picker nested inside a
/// field must still fill and center on the whole window.
struct WindowDeferred {
    child: Option<AnyElement>,
    priority: usize,
}

fn window_deferred(child: impl IntoElement, priority: usize) -> WindowDeferred {
    WindowDeferred {
        child: Some(child.into_any_element()),
        priority,
    }
}

impl Element for WindowDeferred {
    type RequestLayoutState = Option<LayoutId>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let style = gpui::Style {
            position: gpui::Position::Absolute,
            size: size(px(0.).into(), px(0.).into()),
            ..Default::default()
        };
        let overlay = self
            .child
            .as_mut()
            .map(|child| child.request_layout(window, cx));
        (window.request_layout(style, [], cx), overlay)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let (Some(child), Some(layout)) = (self.child.take(), *layout) {
            let viewport = window.viewport_size();
            window.compute_layout(
                layout,
                size(
                    AvailableSpace::Definite(viewport.width),
                    AvailableSpace::Definite(viewport.height),
                ),
                cx,
            );
            window.defer_draw(child, Point::default(), self.priority, None);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer_registry = layers::registry(window, cx);
        let state = window.use_keyed_state(self.id.clone(), cx, {
            let registry = layer_registry.downgrade();
            move |window, cx| {
                cx.on_release(move |state: &mut DialogState, cx| {
                    if let (Some(registry), Some(ticket)) = (registry.upgrade(), state.layer.take())
                    {
                        registry.update(cx, |registry, _| registry.close_modal(ticket));
                        cx.refresh_windows();
                    }
                })
                .detach();
                DialogState::new(window, cx)
            }
        });
        let focus = state.read(cx).focus.clone();
        let theme = Theme::current(cx);
        let now = motion::elapsed();
        let duration = if Theme::motion_reduced(cx) {
            0.
        } else {
            theme.motion_speed.scale(0.3)
        };
        if state.read(cx).target_open != self.open {
            let previous = (self.open && state.read(cx).settled)
                .then(|| window.focused(cx).map(|focus| focus.downgrade()));
            let from = state.read(cx).progress(now, duration).0;
            let generation = state.update(cx, |state, _| {
                state.target_open = self.open;
                state.generation = state.generation.wrapping_add(1);
                state.started = now;
                state.from = from;
                state.settled = false;
                state.drag = None;
                state.backdrop_pressed = false;
                state.pending.take();
                state.confirming = false;
                if let Some(previous) = previous {
                    state.previous_focus = previous;
                }
                state.generation
            });
            if self.open && state.read(cx).layer.is_none() {
                let ticket = layer_registry.update(cx, |registry, _| registry.open_modal());
                state.update(cx, |state, _| state.layer = Some(ticket));
            }
            let handler = if self.open {
                self.onopen
            } else {
                self.onclosing
            };
            if self.open {
                focus.focus(window, cx);
                if let Some(initial) = self.initial_focus {
                    let weak = state.downgrade();
                    let panel = focus.clone();
                    window.defer(cx, move |window, cx| {
                        if weak
                            .upgrade()
                            .is_some_and(|state| state.read(cx).generation == generation)
                            && panel.is_focused(window)
                            && panel.contains(&initial, window)
                        {
                            initial.focus(window, cx);
                        }
                    });
                }
            }
            if let Some(handler) = handler {
                window.defer(cx, move |window, cx| handler(window, cx));
            }
        }
        let (progress, finished) = state.read(cx).progress(now, duration);
        if finished && !state.read(cx).settled {
            let owned_focus = focus.contains_focused(window, cx);
            let (previous, generation, closing_layer) = state.update(cx, |state, _| {
                state.settled = true;
                if !self.open {
                    state.bounds = None;
                    state.offset = Point::default();
                }
                (
                    (!self.open).then(|| state.previous_focus.take()).flatten(),
                    state.generation,
                    if self.open { None } else { state.layer.take() },
                )
            });
            if let Some(ticket) = closing_layer {
                layer_registry.update(cx, |registry, _| registry.close_modal(ticket));
            }
            let handler = if self.open {
                self.onopened
            } else {
                self.onclosed
            };
            let weak = state.downgrade();
            window.defer(cx, move |window, cx| {
                if !weak
                    .upgrade()
                    .is_some_and(|state| state.read(cx).generation == generation)
                {
                    return;
                }
                if owned_focus
                    && !self.open
                    && window
                        .focused(cx)
                        .is_none_or(|current| !current.is_rendered(window))
                {
                    if let Some(previous) = previous
                        .and_then(|previous| previous.upgrade())
                        .filter(|previous| previous.is_rendered(window))
                    {
                        previous.focus(window, cx);
                    } else {
                        window.focus_next(cx);
                    }
                }
                if let Some(handler) = handler {
                    handler(window, cx);
                }
            });
        }
        if !self.open && finished {
            return div().absolute().into_any_element();
        }
        if !finished {
            window.request_animation_frame();
        }
        let child_id =
            |name: &'static str| ElementId::NamedChild(Arc::new(self.id.clone()), name.into());
        let close = CloseRequest {
            state: state.clone(),
            before: self.before_close,
            before_async: self.async_before_close,
            handler: self.onclose,
        };
        let confirm = self.onconfirm.clone();
        let locale = Locale::current(cx);
        let viewport = window.viewport_size();
        let inset = self
            .inset
            .map(px)
            .unwrap_or_else(|| client_inset(window))
            .max(px(0.))
            .min(viewport.width.min(viewport.height) * 0.5);
        let content_left = inset;
        let content_top = inset;
        let available_width =
            (viewport.width - inset * 2. - px(self.reserved_right.unwrap_or(0.).max(0.)))
                .max(px(0.));
        let available_height = (viewport.height - inset * 2.).max(px(0.));
        let gutter = px(16.)
            .min(available_width * 0.06)
            .min(available_height * 0.06);
        let dialog_tokens = theme.dialog_tokens();
        let scale = |value: f32| px(value).min(available_width * 0.25);
        // A modal task is a window-attached sheet by default. Movable or
        // explicitly placed dialogs keep the Element Plus floating card.
        let sheet = !self.fullscreen
            && match self.presentation {
                DialogPresentation::Sheet => true,
                DialogPresentation::Floating => false,
                DialogPresentation::Auto => {
                    self.modal && !self.draggable && !self.align_center && self.top.is_none()
                }
            };
        let sheet_chrome = if sheet {
            px(self.chrome_inset.unwrap_or(0.).max(0.))
        } else {
            px(0.)
        };
        let width = if self.fullscreen {
            available_width
        } else {
            self.width
                .map(px)
                .unwrap_or(if sheet {
                    px(tokens::sheet::DEFAULT_WIDTH)
                } else {
                    available_width * 0.5
                })
                .max(px(160.).min(available_width))
                .min(available_width - gutter * 2.)
        };
        let top = if self.fullscreen || sheet || self.align_center {
            px(0.)
        } else {
            self.top
                .map(px)
                .unwrap_or(available_height * 0.15)
                .min((available_height - px(120.)).max(gutter))
        };
        let max_height = if self.fullscreen {
            available_height
        } else if sheet {
            (available_height - gutter - sheet_chrome).max(px(0.))
        } else {
            (available_height - top - gutter * if self.align_center { 2. } else { 1. }).max(px(0.))
        };
        let offset = if self.fullscreen {
            Point::default()
        } else {
            state.read(cx).offset
        };
        let end = state.read(cx).end.clone();
        let label = self
            .accessibility_label
            .or_else(|| self.title.clone().filter(|title| !title.is_empty()));
        let scroll = state.read(cx).scroll.clone();
        let draggable = self.draggable && !self.fullscreen && !sheet;
        let has_title_bar =
            self.header.is_some() || self.title.is_some() || self.show_close || draggable;
        // Sheets slide down from the attached edge; floating cards keep the
        // Element Plus 20 px rise.
        let enter_offset = if sheet { px(12.) } else { px(20.) };
        // Only the newest modal traps Tab and swallows keys; an older modal
        // behind it must let the focused one handle traversal first.
        let owns_keys = state
            .read(cx)
            .layer
            .map(|ticket| layer_registry.read(cx).is_topmost(ticket))
            .unwrap_or(true);
        let mut panel = div()
            .id(child_id("panel"))
            .debug_selector(|| "dialog-panel".into())
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w(width)
            .max_h(max_height)
            .when(self.fullscreen, |el| el.h(available_height))
            // Header, body and footer own their padding. Keeping the panel
            // itself unpadded prevents region content from inheriting stacked
            // insets or depending on titlebar negative margins.
            .rounded(if self.fullscreen {
                px(self.backdrop_radius.unwrap_or(0.))
            } else if sheet {
                px(0.)
            } else {
                px(self.radius.unwrap_or(dialog_tokens.radius))
            })
            .when(self.fullscreen, |el| el.overflow_hidden())
            .when(sheet, |el| {
                el.rounded_bl(px(tokens::radius::SHEET))
                    .rounded_br(px(tokens::radius::SHEET))
            })
            .bg(self.background.unwrap_or_else(|| {
                rgb(if sheet {
                    theme.overlay_background()
                } else {
                    theme.background()
                })
                .into()
            }))
            .when(self.border, |el| {
                el.border_1().border_color(rgb(theme.border(false)))
            })
            .shadow(if sheet {
                theme.sheet_shadow()
            } else {
                theme.overlay_shadow()
            })
            .text_color(rgb(theme.primary_text()))
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .opacity(progress)
            .left(offset.x)
            .top(offset.y - enter_offset.min(gutter) * (1. - progress))
            .track_focus(&focus)
            .tab_index(isize::MAX)
            .tab_group()
            .tab_stop(false)
            .role(gpui::Role::Dialog)
            .when_some(label, |el, label| el.aria_label(label))
            .occlude()
            .capture_key_down({
                let panel = focus.clone();
                let end = end.clone();
                move |event, window, cx| {
                    if owns_keys
                        && (!self.open
                            || (self.modal
                                && event.keystroke.key == "tab"
                                && !event.keystroke.modifiers.control
                                && !event.keystroke.modifiers.platform
                                && !event.keystroke.modifiers.alt))
                    {
                        if self.open {
                            cycle_focus(&panel, &end, event.keystroke.modifiers.shift, window, cx);
                        }
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                }
            })
            .capture_key_up(move |_, window, cx| {
                if owns_keys && !self.open {
                    window.prevent_default();
                    cx.stop_propagation();
                }
            })
            .on_key_down({
                let close = close.clone();
                let confirm = confirm.clone();
                let panel = focus.clone();
                move |event, window, cx| {
                    let confirm_shortcut = event.keystroke.key == "enter"
                        && (event.keystroke.modifiers.platform
                            || event.keystroke.modifiers.control)
                        && !event.keystroke.modifiers.alt
                        && !event.keystroke.modifiers.shift;
                    if owns_keys && self.open && confirm_shortcut && !window.default_prevented() {
                        if let Some(handler) = &confirm {
                            handler(window, cx);
                        }
                        window.prevent_default();
                        cx.stop_propagation();
                    } else if event.keystroke.key == "escape" && !window.default_prevented() {
                        if self.close_on_press_escape {
                            close.run(window, cx);
                        }
                        if self.modal || self.close_on_press_escape {
                            window.prevent_default();
                            cx.stop_propagation();
                        }
                    } else if panel.is_focused(window) && scroll_body(&scroll, &event.keystroke.key)
                    {
                        window.refresh();
                        window.prevent_default();
                        cx.stop_propagation();
                    } else if self.modal {
                        cx.stop_propagation();
                    }
                }
            })
            .child(
                canvas(
                    {
                        let state = state.clone();
                        move |bounds: Bounds<Pixels>, _, cx| {
                            state.update(cx, |state, _| state.bounds = Some(bounds))
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            );
        if has_title_bar {
            // Keep the close icon on the title centerline and the margin
            // below the bar outside its drag hitbox. The sheet title row is
            // window chrome: a compact leading title with a trailing close
            // control, separated from content by a hairline rather than by
            // card padding.
            let row_height = px(if sheet {
                tokens::sheet::TITLE_HEIGHT
            } else {
                40.
            })
            .min(max_height);
            let horizontal_inset = if sheet {
                px(tokens::sheet::PADDING_X)
            } else {
                scale(dialog_tokens.header_padding_x)
            };
            let header_padding_y = if sheet {
                px(0.)
            } else {
                px(dialog_tokens.header_padding_y).min(row_height)
            };
            let close_size = px(tokens::control_height::DEFAULT)
                .min((row_height - header_padding_y * 2.).max(px(0.)))
                .min((width - horizontal_inset * 2.).max(px(0.)));
            let title_bar = div()
                .id(child_id("title"))
                .debug_selector(|| "dialog-title".into())
                .flex()
                .flex_none()
                .items_center()
                .min_h(row_height)
                .when(sheet, |el| {
                    el.px(horizontal_inset)
                        .when(self.title_divider.unwrap_or(true), |el| {
                            el.border_b_1().border_color(rgb(theme.border(false)))
                        })
                })
                .when(!sheet, |el| {
                    el.px(horizontal_inset)
                        .py(header_padding_y)
                        .when(self.title_divider.unwrap_or(false), |el| {
                            el.border_b_1().border_color(rgb(theme.border(false)))
                        })
                })
                .when(draggable && self.open, |el| {
                    let state = state.clone();
                    el.cursor_move()
                        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                            state.update(cx, |state, _| {
                                state.drag = state
                                    .bounds
                                    .map(|bounds| (event.position, bounds, state.offset));
                            });
                            cx.stop_propagation();
                        })
                });
            let title = div()
                .flex_1()
                .min_w_0()
                .when(self.center && self.show_close, |el| el.pl(close_size));
            let title = if let Some(header) = self.header {
                // Preserve interaction with custom header content, while
                // its surrounding title-bar space remains draggable.
                title
                    .flex()
                    .when(self.center, |el| el.justify_center())
                    .child(div().min_w_0().occlude().child(header))
            } else {
                title
                    .debug_selector(|| "dialog-title-text".into())
                    .when(self.center, |el| el.text_center())
                    .when(sheet, |el| {
                        el.text_size(px(tokens::font_size::MEDIUM))
                            .line_height(px(20.))
                            .font_weight(tokens::FONT_WEIGHT_PRIMARY)
                    })
                    .when(!sheet, |el| el.text_size(px(18.)).line_height(px(24.)))
                    .truncate()
                    .when_some(self.title, |el, title| el.child(title))
            };
            panel = panel.child(title_bar.child(title).when(self.show_close, |el| {
                let accent = if sheet {
                    theme.colors().focus
                } else {
                    theme.colors().brand
                };
                let pressed = rgb(theme.fill(crate::theme::Fill::Light));
                let primary_text = rgb(theme.primary_text());
                el.child(
                    div()
                        .id(child_id("close"))
                        .debug_selector(|| "dialog-close".into())
                        .role(gpui::Role::Button)
                        .aria_label(locale.tag_close())
                        .focusable()
                        .tab_stop(true)
                        .occlude()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(close_size)
                        .rounded(px(theme.radii().small_control))
                        .text_color(rgb(theme.secondary_text()))
                        .when(sheet, |el| {
                            el.hover(move |style| style.text_color(primary_text).bg(pressed))
                        })
                        .when(!sheet, |el| el.hover(move |style| style.text_color(accent)))
                        .active(move |style| style.bg(pressed))
                        .focus_visible(move |style| {
                            style.text_color(accent).shadow(vec![gpui::BoxShadow {
                                color: accent,
                                offset: Point::default(),
                                blur_radius: px(0.),
                                spread_radius: px(1.),
                                inset: true,
                            }])
                        })
                        .child(
                            el_component_icon("close")
                                .size(f32::from(close_size.min(px(if sheet { 14. } else { 16. })))),
                        )
                        .on_click({
                            let close = close.clone();
                            move |event, window, cx| {
                                if event.standard_click() {
                                    close.run(window, cx);
                                    cx.stop_propagation();
                                }
                            }
                        }),
                )
            }));
        }
        let body = div()
            .when(sheet, |el| {
                el.px(px(tokens::sheet::PADDING_X))
                    .py(px(tokens::sheet::BODY_PADDING_Y))
            })
            .when(!sheet, |el| {
                el.px(scale(dialog_tokens.body_padding_x))
                    .py(px(dialog_tokens.body_padding_y))
            })
            .text_size(px(if sheet { tokens::font_size::BASE } else { 14. }))
            .line_height(px(if sheet { 20. } else { 22. }))
            .text_color(rgb(theme.regular_text()))
            .whitespace_normal()
            .child(self.content);
        panel = panel.child(
            crate::el_scrollbar()
                .id(child_id("body"))
                .always(self.scrollbar_always)
                .viewport_debug("dialog-body")
                .flex()
                .keyboard(false)
                .handle(state.read(cx).scroll.clone())
                .child(body),
        );
        if let Some(footer) = self.footer {
            panel = panel.child(
                div().flex_none().child(
                    crate::el_scrollbar()
                        .id(child_id("footer"))
                        .always(self.scrollbar_always)
                        .max_height(f32::from((max_height * 0.45).max(px(32.)).min(max_height)))
                        .keyboard(false)
                        .child(
                            div()
                                .debug_selector(|| "dialog-footer".into())
                                .flex()
                                .items_center()
                                .when(sheet, |el| {
                                    el.px(px(tokens::sheet::PADDING_X))
                                        .py(px(tokens::sheet::FOOTER_PADDING_Y))
                                        .border_t_1()
                                        .border_color(rgb(theme.border_lighter()))
                                })
                                .when(!sheet, |el| {
                                    el.px(scale(dialog_tokens.footer_padding_x))
                                        .py(px(dialog_tokens.footer_padding_y))
                                })
                                .w_full()
                                .items_center()
                                .justify_end()
                                .when(self.center, |el| el.justify_center())
                                .child(footer),
                        ),
                ),
            );
        }
        // This marker is only installed for a modal. Keyboard traversal wraps
        // as soon as it reaches it, so it is never the final focused element.
        if self.modal {
            panel = panel.child(
                div()
                    .id(child_id("focus-end"))
                    .absolute()
                    .size_0()
                    .track_focus(&end),
            );
        }
        if !self.open && !self.modal {
            panel = panel.child(
                div()
                    .id(child_id("leaving-panel"))
                    .absolute()
                    .inset_0()
                    .occlude()
                    .on_scroll(|_, _, cx| cx.stop_propagation()),
            );
        }
        let priority = state
            .read(cx)
            .layer
            .map(|ticket| layer_registry.read(cx).modal_priority(ticket))
            .unwrap_or_else(layers::default_modal_priority);
        let client = Bounds::new(
            point(content_left, content_top + sheet_chrome),
            gpui::size(
                available_width,
                (available_height - sheet_chrome).max(px(0.)),
            ),
        );
        // Match the host window's visible corners: a square backdrop over a
        // rounded compositor surface leaves dark wedges in the shadow gutter.
        let mask_radii = backdrop_radii(
            window,
            px(self.backdrop_radius.unwrap_or(theme.window_radius)),
        );
        let overlay = div()
            .id(child_id("overlay"))
            .debug_selector(|| "dialog-overlay".into())
            .w(viewport.width)
            .h(viewport.height)
            .when(self.modal, |overlay| {
                overlay.child(
                    div()
                        .id(child_id("backdrop"))
                        .absolute()
                        .left(inset)
                        .top(inset)
                        .w((viewport.width - inset * 2.).max(px(0.)))
                        .h(available_height)
                        .rounded_tl(mask_radii.top_left)
                        .rounded_tr(mask_radii.top_right)
                        .rounded_bl(mask_radii.bottom_left)
                        .rounded_br(mask_radii.bottom_right)
                        .occlude()
                        .on_scroll(|_, _, cx| cx.stop_propagation())
                        .when(self.show_backdrop, |el| {
                            el.bg(if sheet {
                                theme.sheet_mask()
                            } else {
                                Theme::modal_mask()
                            })
                            .opacity(progress)
                        })
                        .on_mouse_down(MouseButton::Left, {
                            let state = state.clone();
                            move |_, _, cx| {
                                state.update(cx, |state, _| {
                                    state.backdrop_pressed = self.open && self.close_on_click_modal
                                });
                                cx.stop_propagation();
                            }
                        })
                        .on_mouse_up(MouseButton::Left, {
                            let close = close.clone();
                            let state = state.clone();
                            move |_, window, cx| {
                                if state.update(cx, |state, _| {
                                    std::mem::take(&mut state.backdrop_pressed)
                                }) {
                                    close.run(window, cx);
                                }
                                cx.stop_propagation();
                            }
                        })
                        .on_mouse_up_out(MouseButton::Left, {
                            let state = state.clone();
                            move |_, _, cx| {
                                state.update(cx, |state, _| state.backdrop_pressed = false)
                            }
                        }),
                )
            })
            .child(
                div()
                    .absolute()
                    .left(content_left)
                    .top(content_top + sheet_chrome)
                    .w(available_width)
                    .h((available_height - sheet_chrome).max(px(0.)))
                    .flex()
                    .justify_center()
                    .when(!self.fullscreen && self.align_center, |el| {
                        el.items_center()
                    })
                    .when(self.fullscreen || !self.align_center, |el| {
                        el.items_start().pt(top)
                    })
                    .child(panel),
            )
            .when(self.modal && !self.open, |el| {
                el.child(
                    div()
                        .id(child_id("leaving"))
                        .absolute()
                        .inset_0()
                        .occlude()
                        .on_scroll(|_, _, cx| cx.stop_propagation()),
                )
            })
            .when(draggable && self.open, |el| {
                el.child(drag_events(state, client, self.overflow))
            });
        window_deferred(overlay, priority).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::el_button;

    #[test]
    fn backdrop_radii_follow_the_window_corners() {
        let rounded = backdrop_radii_for(
            px(16.),
            Decorations::Client {
                tiling: gpui::Tiling::default(),
            },
            false,
        );
        assert_eq!(rounded, Corners::all(px(16.)));

        let tiled = backdrop_radii_for(
            px(16.),
            Decorations::Client {
                tiling: gpui::Tiling {
                    top: true,
                    left: true,
                    ..gpui::Tiling::default()
                },
            },
            false,
        );
        assert_eq!(tiled.top_left, px(0.));
        assert_eq!(tiled.top_right, px(0.));
        assert_eq!(tiled.bottom_left, px(0.));
        assert_eq!(tiled.bottom_right, px(16.));

        assert_eq!(
            backdrop_radii_for(px(16.), Decorations::Server, false),
            Corners::default()
        );
        assert_eq!(
            backdrop_radii_for(
                px(16.),
                Decorations::Client {
                    tiling: gpui::Tiling::default(),
                },
                true,
            ),
            Corners::default()
        );
    }

    #[gpui::test]
    fn closed_dialog_is_absent_and_long_body_preserves_controls(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Harness(u8);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_dialog()
                        .id("long")
                        .open(self.0 > 0)
                        .fullscreen(self.0 == 2)
                        .title("长内容确认")
                        .child(
                            div()
                                .h(px(1400.))
                                .debug_selector(|| "long-content".into())
                                .child("Details"),
                        )
                        .footer(el_button().label("OK")),
                )
            }
        }
        let (harness, view) = cx.add_window_view(|_, _| Harness(0));
        view.simulate_resize(gpui::size(px(300.), px(240.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("dialog-panel").is_none());
        harness.update(view, |this, cx| {
            this.0 = 1;
            cx.notify();
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let panel = view.debug_bounds("dialog-panel").unwrap();
        let body = view.debug_bounds("dialog-body").unwrap();
        let footer = view.debug_bounds("dialog-footer").unwrap();
        let close = view.debug_bounds("dialog-close").unwrap();
        assert!(body.size.height > px(0.) && body.size.height < px(1400.));
        assert!(footer.bottom() <= panel.bottom() && close.bottom() <= panel.bottom());
        let content = view.debug_bounds("long-content").unwrap();
        view.simulate_keystrokes("end");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("long-content").unwrap().top() < content.top());
        assert_eq!(view.debug_bounds("dialog-footer"), Some(footer));
        harness.update(view, |this, cx| {
            this.0 = 2;
            cx.notify();
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let panel = view.debug_bounds("dialog-panel").unwrap();
        assert_eq!(panel, view.debug_bounds("dialog-overlay").unwrap());
    }

    #[gpui::test]
    fn nested_dialog_centers_on_the_window(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    div().w(px(60.)).h(px(40.)).pl(px(120.)).pt(px(80.)).child(
                        el_dialog()
                            .id("nested")
                            .open(true)
                            .floating()
                            .align_center(true)
                            .width(320.)
                            .title("Nested")
                            .child("Body"),
                    ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let panel = view.debug_bounds("dialog-panel").unwrap();
        assert!((panel.center().x - px(400.)).abs() < px(2.));
        assert!((panel.center().y - px(300.)).abs() < px(2.));
        view.simulate_resize(gpui::size(px(240.), px(200.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let panel = view.debug_bounds("dialog-panel").unwrap();
        assert!((panel.center().x - px(120.)).abs() < px(2.));
        assert!((panel.center().y - px(100.)).abs() < px(2.));
        assert!(panel.left() >= px(0.) && panel.right() <= px(240.));
        assert!(panel.top() >= px(0.) && panel.bottom() <= px(200.));
    }

    #[gpui::test]
    fn modal_tabs_wrap_and_lifecycle_restores_focus(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Harness {
            open: bool,
            trigger: FocusHandle,
            first: FocusHandle,
            last: FocusHandle,
            events: Rc<std::cell::RefCell<Vec<&'static str>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let log = |event| {
                    let events = self.events.clone();
                    move |_: &mut Window, _: &mut App| events.borrow_mut().push(event)
                };
                let stop = |id, focus: &FocusHandle| {
                    div().id(id).track_focus(focus).tab_index(0).child(id)
                };
                div()
                    .tab_group()
                    .size_full()
                    .child(stop("trigger", &self.trigger))
                    .child(
                        el_dialog()
                            .id("modal")
                            .open(self.open)
                            .show_close(false)
                            .initial_focus(self.first.clone())
                            .child(stop("first", &self.first))
                            .footer(stop("last", &self.last))
                            .onopen(log("open"))
                            .onopened(log("opened"))
                            .onclose(log("request"))
                            .onclosing(log("closing"))
                            .onclosed(log("closed")),
                    )
            }
        }
        let events = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (host, view) = cx.add_window_view(|_, cx| Harness {
            open: false,
            trigger: cx.focus_handle().tab_stop(true),
            first: cx.focus_handle().tab_stop(true),
            last: cx.focus_handle().tab_stop(true),
            events: events.clone(),
        });
        let handles = host.read_with(view, |host, _| {
            (host.trigger.clone(), host.first.clone(), host.last.clone())
        });
        view.update(|window, cx| {
            handles.0.focus(window, cx);
            window.draw(cx).clear(cx);
        });
        host.update(view, |host, cx| {
            host.open = true;
            cx.notify();
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(*events.borrow(), ["open", "opened"]);
        assert!(view.update(|window, _| handles.1.is_focused(window)));
        for (step, (key, expected)) in [
            ("shift-tab", &handles.2),
            ("tab", &handles.1),
            ("tab", &handles.2),
            ("tab", &handles.1),
        ]
        .into_iter()
        .enumerate()
        {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.simulate_keystrokes(key);
            assert!(
                view.update(|window, _| expected.is_focused(window)),
                "{step}: {key}"
            );
        }
        view.simulate_keystrokes("escape");
        assert_eq!(*events.borrow(), ["open", "opened", "request"]);
        host.update(view, |host, cx| {
            host.open = false;
            cx.notify();
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            *events.borrow(),
            ["open", "opened", "request", "closing", "closed"]
        );
        assert!(view.update(|window, _| handles.0.is_focused(window)));
    }

    #[gpui::test]
    fn async_close_waits_and_discards_a_previous_open_cycle(cx: &mut gpui::TestAppContext) {
        use std::{cell::Cell, time::Duration};
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Harness(bool, Rc<Cell<usize>>, Rc<Cell<usize>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let requests = self.1.clone();
                let approvals = self.2.clone();
                div().size_full().child(
                    el_dialog()
                        .id("async-close")
                        .open(self.0)
                        .before_close_async(move |_, cx| {
                            let attempt = requests.get() + 1;
                            requests.set(attempt);
                            let timer = cx.background_executor().timer(Duration::from_millis(20));
                            async move {
                                timer.await;
                                attempt != 2
                            }
                        })
                        .onclose(move |_, _| approvals.set(approvals.get() + 1)),
                )
            }
        }
        let requests = Rc::new(Cell::new(0));
        let approvals = Rc::new(Cell::new(0));
        let (host, view) =
            cx.add_window_view(|_, _| Harness(true, requests.clone(), approvals.clone()));
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_keystrokes("escape escape");
        assert_eq!(requests.get(), 1);
        for open in [false, true] {
            host.update(view, |host, cx| {
                host.0 = open;
                cx.notify();
            });
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        let wait = |view: &mut gpui::VisualTestContext| {
            view.executor().advance_clock(Duration::from_millis(25));
            view.run_until_parked();
        };
        wait(view);
        assert_eq!(approvals.get(), 0);
        view.simulate_keystrokes("escape");
        wait(view);
        assert_eq!(approvals.get(), 0, "second request is denied");
        view.simulate_keystrokes("escape");
        wait(view);
        assert_eq!((requests.get(), approvals.get()), (3, 1));
    }

    #[gpui::test]
    fn compact_title_bar_owns_drag_but_not_close_or_body(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Harness(Rc<std::cell::Cell<usize>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let closes = self.0.clone();
                div().size_full().child(
                    el_dialog()
                        .id("drag-test")
                        .open(true)
                        .title("Drag here")
                        .draggable(true)
                        .child(div().h(px(80.)))
                        .onclose(move |_, _| closes.set(closes.get() + 1)),
                )
            }
        }
        let closes = Rc::new(std::cell::Cell::new(0));
        let (_, view) = cx.add_window_view(|_, _| Harness(closes.clone()));
        let draw = |view: &mut gpui::VisualTestContext| {
            view.update(|window, cx| window.draw(cx).clear(cx))
        };
        draw(view);
        let panel = view.debug_bounds("dialog-panel").unwrap();
        let title_bar = view.debug_bounds("dialog-title").unwrap();
        let title_text = view.debug_bounds("dialog-title-text").unwrap();
        let close = view.debug_bounds("dialog-close").unwrap();
        let body = view.debug_bounds("dialog-body").unwrap();
        assert_eq!(title_bar.left(), panel.left());
        assert_eq!(title_bar.right(), panel.right());
        assert_eq!(title_bar.top(), panel.top());
        assert_eq!(title_bar.size.height, px(40.));
        assert_eq!(title_text.center().y, close.center().y);
        assert_eq!(panel.right() - close.right(), px(16.));
        let mods = gpui::Modifiers::default();
        let delta = point(px(30.), px(24.));
        for origin in [
            body.center(),
            point(body.center().x, (body.top() + title_bar.bottom()) * 0.5),
            close.center(),
        ] {
            view.simulate_mouse_down(origin, MouseButton::Left, mods);
            view.simulate_mouse_move(origin + delta, Some(MouseButton::Left), mods);
            view.simulate_mouse_up(origin + delta, MouseButton::Left, mods);
            draw(view);
            assert_eq!(view.debug_bounds("dialog-panel"), Some(panel));
        }
        assert_eq!(closes.get(), 0);
        view.simulate_click(close.center(), mods);
        assert_eq!(closes.get(), 1);
        draw(view);
        let enter = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap()
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: enter.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.simulate_event(gpui::KeyUpEvent { keystroke: enter });
        assert_eq!(closes.get(), 2);
        let title = point(title_bar.right() - px(3.), title_bar.top() + px(3.));
        view.simulate_mouse_down(title, MouseButton::Left, mods);
        view.simulate_mouse_move(title + delta, Some(MouseButton::Left), mods);
        draw(view);
        let moved = view.debug_bounds("dialog-panel").unwrap();
        assert_eq!(moved.origin, panel.origin + delta);
        view.simulate_mouse_up(point(px(-4.), px(-4.)), MouseButton::Left, mods);
        view.simulate_mouse_move(title + delta * 2., Some(MouseButton::Left), mods);
        draw(view);
        assert_eq!(view.debug_bounds("dialog-panel"), Some(moved));
    }

    #[gpui::test]
    fn escape_and_backdrop_request_close(cx: &mut gpui::TestAppContext) {
        struct Harness {
            open: bool,
            closes: Rc<std::cell::Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let closes = self.closes.clone();
                div().size_full().child(
                    el_dialog()
                        .id("dialog")
                        .open(self.open)
                        .title("Confirm")
                        .child("Body")
                        .onclose(move |_, _| closes.set(closes.get() + 1)),
                )
            }
        }
        let closes = Rc::new(std::cell::Cell::new(0));
        let (harness, view) = cx.add_window_view({
            let closes = closes.clone();
            move |_, _| Harness { open: true, closes }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_keystrokes("escape");
        assert_eq!(closes.get(), 1);
        let overlay = view.debug_bounds("dialog-overlay").expect("dialog overlay");
        view.simulate_click(
            point(overlay.left(), overlay.top()),
            gpui::Modifiers::default(),
        );
        assert_eq!(closes.get(), 2);
        harness.update(cx, |harness, cx| {
            harness.open = false;
            cx.notify();
        });
    }

    #[gpui::test]
    fn modal_dialog_is_a_top_sheet_with_keyboard_confirm_and_close(cx: &mut gpui::TestAppContext) {
        use std::cell::Cell;
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Harness {
            floating: bool,
            confirms: Rc<Cell<usize>>,
            closes: Rc<Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let confirms = self.confirms.clone();
                let closes = self.closes.clone();
                div().size_full().child(
                    el_dialog()
                        .id("desktop-sheet")
                        .open(true)
                        .presentation(if self.floating {
                            DialogPresentation::Floating
                        } else {
                            DialogPresentation::Auto
                        })
                        .title("Desktop sheet")
                        .child("Body")
                        .footer(el_button().id("sheet-ok").label("OK"))
                        .onconfirm(move |_, _| confirms.set(confirms.get() + 1))
                        .onclose(move |_, _| closes.set(closes.get() + 1)),
                )
            }
        }
        let confirms = Rc::new(Cell::new(0));
        let closes = Rc::new(Cell::new(0));
        let (host, view) = cx.add_window_view(|_, _| Harness {
            floating: false,
            confirms: confirms.clone(),
            closes: closes.clone(),
        });
        view.simulate_resize(gpui::size(px(900.), px(700.)));
        let draw = |view: &mut gpui::VisualTestContext| {
            view.update(|window, cx| window.draw(cx).clear(cx))
        };
        let press = |view: &mut gpui::VisualTestContext, key: &str| {
            let keystroke = view.update(|_, cx| {
                gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap()
            });
            view.simulate_event(gpui::KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            });
            view.simulate_event(gpui::KeyUpEvent { keystroke });
        };
        draw(view);
        let overlay = view.debug_bounds("dialog-overlay").unwrap();
        let panel = view.debug_bounds("dialog-panel").unwrap();
        let title = view.debug_bounds("dialog-title").unwrap();
        let close = view.debug_bounds("dialog-close").unwrap();
        assert_eq!(panel.top(), overlay.top(), "sheet attaches to the top");
        assert_eq!(panel.size.width, px(560.), "sheet uses the desktop width");
        assert!(
            panel.left() > overlay.left(),
            "sheet is centered, not full-width"
        );
        assert_eq!(title.size.height, px(44.), "compact sheet title row");
        assert_eq!(
            close.size,
            gpui::size(px(32.), px(32.)),
            "close keeps a desktop hit target"
        );

        // Cmd+Enter / Ctrl+Enter confirms from anywhere in the dialog.
        press(view, "ctrl-enter");
        assert_eq!(confirms.get(), 1);
        assert_eq!(closes.get(), 0);

        // Tab traversal reaches the close control; Enter activates it. The
        // footer action is also in the ring, so allow a bounded number of
        // forward moves instead of assuming a single tab.
        for _ in 0..3 {
            if closes.get() > 0 {
                break;
            }
            view.simulate_keystrokes("tab");
            press(view, "enter");
        }
        assert_eq!(closes.get(), 1);

        // Explicit floating keeps the Element Plus card geometry.
        host.update(view, |host, cx| {
            host.floating = true;
            cx.notify();
        });
        draw(view);
        let overlay = view.debug_bounds("dialog-overlay").unwrap();
        let panel = view.debug_bounds("dialog-panel").unwrap();
        let title = view.debug_bounds("dialog-title").unwrap();
        assert!(
            panel.top() > overlay.top(),
            "floating card keeps its top offset"
        );
        assert_eq!(title.size.height, px(40.), "floating card keeps 40 px row");
    }
    #[gpui::test]
    fn floating_dialog_regions_own_their_padding_without_panel_padding(
        cx: &mut gpui::TestAppContext,
    ) {
        use crate::PlatformPreset;
        structurally_owned(cx, PlatformPreset::MacOs);
        fn structurally_owned(cx: &mut gpui::TestAppContext, preset: PlatformPreset) {
            struct Harness;
            impl gpui::Render for Harness {
                fn render(
                    &mut self,
                    _: &mut Window,
                    _: &mut gpui::Context<Self>,
                ) -> impl IntoElement {
                    div().size_full().child(
                        el_dialog()
                            .id("dialog-region-padding")
                            .floating()
                            .align_center(true)
                            .open(true)
                            .title("Title")
                            .title_divider(true)
                            .child(
                                div()
                                    .debug_selector(|| "dialog-region-content".into())
                                    .w_full()
                                    .h(px(24.))
                                    .child("Body"),
                            )
                            .footer(el_button().label("OK")),
                    )
                }
            }
            let mut theme = Theme::light().preset(preset);
            theme.reduced_motion = true;
            cx.set_global(theme);
            let (_, view) = cx.add_window_view(|_, _| Harness);
            view.simulate_resize(gpui::size(px(720.), px(480.)));
            view.update(|window, cx| window.draw(cx).clear(cx));
            let panel = view.debug_bounds("dialog-panel").expect("dialog panel");
            let title = view.debug_bounds("dialog-title").expect("dialog title");
            let content = view
                .debug_bounds("dialog-region-content")
                .expect("dialog body content");
            assert_eq!(content.left() - panel.left(), px(16.));
            assert_eq!(panel.right() - content.right(), px(16.));
            assert!(
                content.top() - title.bottom() >= px(16.),
                "body keeps its own top padding below the title row"
            );
        }
    }
}

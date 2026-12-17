//! Element Plus Drawer.
//!
//! Follows `drawer.md`, `components/drawer/src`, and Theme Chalk
//! `drawer.scss`: a controlled edge-anchored modal surface with four
//! directions, typed pixel/ratio sizing with min/max bounds, header/body/footer
//! regions, backdrop and Escape closing, a direction-aware slide transition,
//! focus entry/trapping/restoration, and an optional inner-edge resize handle
//! with pointer and arrow-key resizing.
//!
//! The open flag is controlled by the host. User-initiated closes are requests:
//! `before_close` can veto them and `before_close_async` can confirm them
//! later. Wire `onclose` to set `open(false)`. `onclosing` reports every
//! switch to closed, and `onclosed` reports the settled state after the leave
//! animation, when focus has been returned.
//!
//! Accessibility: the panel is exposed as [`gpui::Role::Dialog`] with a name,
//! and modal input/focus containment is enforced natively. This GPUI version
//! has no accesskit "modal" flag, so assistive technology sees a dialog role
//! but not the modality attribute.

use std::{pin::Pin, rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, ElementId, FocusHandle, Hsla, IntoElement, MouseButton, RenderOnce,
    SharedString, WeakFocusHandle, Window, deferred, div, point, prelude::*, px, rgb,
};

use crate::{Locale, Theme, el_button, el_component_icon, layers, motion};

type DrawerCloseFuture = Pin<Box<dyn Future<Output = bool>>>;
type AsyncBeforeClose = Rc<dyn Fn(&mut Window, &mut App) -> DrawerCloseFuture>;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type ResizeHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;
type BeforeClose = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

/// Drawer opening direction.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DrawerDirection {
    Left,
    #[default]
    Right,
    Top,
    Bottom,
}

/// A drawer's cross-axis size: logical pixels or a share of the viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawerSize {
    /// Logical pixels, clamped to the available viewport.
    Px(f32),
    /// A fraction of the viewport width (left/right) or height (top/bottom).
    Ratio(f32),
}

impl DrawerSize {
    fn resolve(self, extent: gpui::Pixels) -> gpui::Pixels {
        match self {
            DrawerSize::Px(value) => px(value.max(0.)).min(extent),
            DrawerSize::Ratio(ratio) => extent * ratio.clamp(0., 1.),
        }
    }
}

impl From<f32> for DrawerSize {
    fn from(value: f32) -> Self {
        DrawerSize::Px(value)
    }
}

/// An Element Plus drawer.
#[derive(IntoElement)]
#[must_use]
pub struct Drawer {
    scrollbar_always: bool,
    id: ElementId,
    open: bool,
    title: Option<SharedString>,
    header: Option<AnyElement>,
    content: AnyElement,
    footer: Option<AnyElement>,
    direction: DrawerDirection,
    inspector: bool,
    size: Option<DrawerSize>,
    min_size: Option<f32>,
    max_size: Option<f32>,
    resizable: bool,
    with_header: bool,
    modal: bool,
    close_on_click_modal: bool,
    close_on_press_escape: bool,
    show_close: bool,
    accessibility_label: Option<SharedString>,
    before_close: Option<BeforeClose>,
    async_before_close: Option<AsyncBeforeClose>,
    onopen: Option<Handler>,
    onclose: Option<Handler>,
    onopened: Option<Handler>,
    onclosing: Option<Handler>,
    onclosed: Option<Handler>,
    onresize: Option<ResizeHandler>,
    initial_focus: Option<FocusHandle>,
    header_padding: f32,
    header_spacing: f32,
    body_padding: f32,
    body_scroll: bool,
    panel_radius: Option<f32>,
    panel_shadow: bool,
    footer_padding: Option<f32>,
    footer_background: Option<Hsla>,
}

/// Creates a controlled drawer.
#[track_caller]
pub fn el_drawer() -> Drawer {
    Drawer::new()
}

impl Default for Drawer {
    fn default() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            open: false,
            title: None,
            header: None,
            content: div().into_any_element(),
            footer: None,
            direction: DrawerDirection::Right,
            inspector: false,
            size: None,
            min_size: None,
            max_size: None,
            resizable: false,
            with_header: true,
            modal: true,
            close_on_click_modal: true,
            close_on_press_escape: true,
            show_close: true,
            accessibility_label: None,
            before_close: None,
            async_before_close: None,
            onopen: None,
            onclose: None,
            onopened: None,
            onclosing: None,
            onclosed: None,
            onresize: None,
            initial_focus: None,
            header_padding: 20.,
            header_spacing: 32.,
            body_padding: 20.,
            body_scroll: true,
            panel_radius: None,
            panel_shadow: true,
            footer_padding: None,
            footer_background: None,
        }
    }
}

impl Drawer {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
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

    /// Renders in the parent's layout instead of overlaying the window. Put
    /// the inspector beside a flexible sibling; it occupies no space once closed.
    /// Inspectors have no backdrop or focus trap. `direction` still determines
    /// the size axis and resize edge; the parent determines the panel position.
    pub fn inspector(mut self, enabled: bool) -> Self {
        self.inspector = enabled;
        self
    }

    pub fn direction(mut self, direction: DrawerDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets the width for left/right drawers or height for top/bottom drawers,
    /// in logical pixels or as a viewport ratio.
    pub fn size(mut self, size: impl Into<DrawerSize>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Sets the drawer size as a fraction of the viewport, clamped to `0..=1`.
    pub fn size_ratio(mut self, ratio: f32) -> Self {
        self.size = Some(DrawerSize::Ratio(ratio));
        self
    }

    /// Lower bound in logical pixels, applied after the size resolves.
    pub fn min_size(mut self, min: f32) -> Self {
        self.min_size = Some(min.max(0.));
        self
    }

    /// Upper bound in logical pixels, applied after the size resolves.
    pub fn max_size(mut self, max: f32) -> Self {
        self.max_size = Some(max.max(0.));
        self
    }

    /// Enables a resize handle on the panel's inner edge.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Reports the size after a resize drag or arrow-key step.
    pub fn onresize(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.onresize = Some(Rc::new(handler));
        self
    }

    pub fn with_header(mut self, with_header: bool) -> Self {
        self.with_header = with_header;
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

    /// Sets the header's horizontal and top padding. Defaults to 20 LP.
    pub fn header_padding(mut self, padding: f32) -> Self {
        self.header_padding = padding.max(0.);
        self
    }

    /// Sets the blank space below the header. Defaults to 32 LP.
    pub fn header_spacing(mut self, spacing: f32) -> Self {
        self.header_spacing = spacing.max(0.);
        self
    }

    /// Sets the body padding. Defaults to 20 LP.
    pub fn body_padding(mut self, padding: f32) -> Self {
        self.body_padding = padding.max(0.);
        self
    }

    /// Keeps the body fixed while its content owns scrolling. The default
    /// scrolls the whole body, matching Element Plus.
    pub fn body_scroll(mut self, scroll: bool) -> Self {
        self.body_scroll = scroll;
        self
    }

    /// Rounds the panel corners that face the window interior. The panel also
    /// inherits the window's outer radius on the edge that touches the window.
    pub fn radius(mut self, radius: f32) -> Self {
        self.panel_radius = (radius.is_finite() && radius > 0.).then_some(radius);
        self
    }

    /// Draws the overlay shadow. Turn it off when a rounded panel must keep a
    /// clean silhouette; a facing-edge border is used instead.
    pub fn shadow(mut self, shadow: bool) -> Self {
        self.panel_shadow = shadow;
        self
    }

    /// Sets the footer padding on all sides. The default keeps Element Plus'
    /// asymmetric 20/10/20 vertical rhythm.
    pub fn footer_padding(mut self, padding: f32) -> Self {
        self.footer_padding = (padding.is_finite() && padding >= 0.).then_some(padding);
        self
    }

    /// Paints the footer surface across the full panel width.
    pub fn footer_background(mut self, color: impl Into<Hsla>) -> Self {
        self.footer_background = Some(color.into());
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Focuses a control inside the drawer on open. Without a valid target,
    /// the panel takes focus.
    pub fn initial_focus(mut self, focus: FocusHandle) -> Self {
        self.initial_focus = Some(focus);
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

    /// Replaces any synchronous guard. Repeated requests are ignored while the
    /// future is pending, and a request from an older open cycle is discarded.
    pub fn before_close_async<F, Fut>(mut self, handler: F) -> Self
    where
        F: Fn(&mut Window, &mut App) -> Fut + 'static,
        Fut: Future<Output = bool> + 'static,
    {
        self.before_close = None;
        self.async_before_close = Some(Rc::new(move |window, cx| Box::pin(handler(window, cx))));
        self
    }

    pub fn onopen(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onopen = Some(Rc::new(handler));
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

    /// Compatibility: reports an approved user close request. The host sets
    /// `open(false)`.
    pub fn onclose(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onclose = Some(Rc::new(handler));
        self
    }
}

struct DrawerState {
    focus: FocusHandle,
    end: FocusHandle,
    scroll: gpui::ScrollHandle,
    previous_focus: Option<WeakFocusHandle>,
    target_open: bool,
    generation: u64,
    started: f64,
    from: f32,
    settled: bool,
    pending: Option<gpui::Task<()>>,
    confirming: bool,
    backdrop_pressed: bool,
    resized: Option<f32>,
    resize_start: Option<ResizeDrag>,
    last_size: Option<DrawerSize>,
    layer: Option<layers::ModalTicket>,
}

#[derive(Clone, Copy, Debug)]
struct ResizeDrag {
    x: f32,
    y: f32,
    size: f32,
}

impl DrawerState {
    fn new(_window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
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
            backdrop_pressed: false,
            resized: None,
            resize_start: None,
            last_size: None,
            layer: None,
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
    state: gpui::Entity<DrawerState>,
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

/// Wraps Tab and Shift+Tab inside the topmost modal without letting a stray
/// focus escape to the background.
fn cycle_focus(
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

fn drag_drawer_size(
    direction: DrawerDirection,
    drag: ResizeDrag,
    x: f32,
    y: f32,
    extent: f32,
    min: Option<f32>,
    max: Option<f32>,
) -> f32 {
    let delta = match direction {
        DrawerDirection::Right => drag.x - x,
        DrawerDirection::Left => x - drag.x,
        DrawerDirection::Top => y - drag.y,
        DrawerDirection::Bottom => drag.y - y,
    };
    clamp_drawer_size(drag.size + delta, extent, min, max)
}

fn clamp_drawer_size(value: f32, extent: f32, min: Option<f32>, max: Option<f32>) -> f32 {
    let mut value = value.clamp(0., extent);
    if let Some(min) = min {
        value = value.max(min);
    }
    if let Some(max) = max {
        value = value.min(max);
    }
    value.clamp(0., extent)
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

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Drawer {
            scrollbar_always,
            id,
            open,
            title,
            header,
            content,
            footer,
            direction,
            inspector,
            size,
            min_size,
            max_size,
            resizable,
            with_header,
            modal,
            close_on_click_modal,
            close_on_press_escape,
            show_close,
            accessibility_label,
            before_close,
            async_before_close,
            onopen,
            onclose,
            onopened,
            onclosing,
            onclosed,
            onresize,
            initial_focus,
            header_padding,
            header_spacing,
            body_padding,
            body_scroll,
            panel_radius,
            panel_shadow,
            footer_padding,
            footer_background,
        } = self;

        let modal = modal && !inspector;
        let layer_registry = layers::registry(window, cx);
        let state = window.use_keyed_state(id.clone(), cx, {
            let registry = layer_registry.downgrade();
            move |window, cx| {
                cx.on_release(move |state: &mut DrawerState, cx| {
                    if let (Some(registry), Some(ticket)) = (registry.upgrade(), state.layer.take())
                    {
                        registry.update(cx, |registry, _| registry.close_modal(ticket));
                        cx.refresh_windows();
                    }
                })
                .detach();
                DrawerState::new(window, cx)
            }
        });
        let focus = state.read(cx).focus.clone();
        let theme = Theme::current(cx);
        let now = motion::elapsed();
        let duration = if Theme::motion_reduced(cx) {
            0.
        } else {
            theme.motion_speed.scale(if inspector { 0.2 } else { 0.3 })
        };

        if state.read(cx).target_open != open {
            let previous = (open && state.read(cx).settled)
                .then(|| window.focused(cx).map(|focus| focus.downgrade()));
            let from = state.read(cx).progress(now, duration).0;
            let generation = state.update(cx, |state, _| {
                state.target_open = open;
                state.generation = state.generation.wrapping_add(1);
                state.started = now;
                state.from = from;
                state.settled = false;
                state.backdrop_pressed = false;
                state.resized = None;
                state.resize_start = None;
                state.pending.take();
                state.confirming = false;
                if let Some(previous) = previous {
                    state.previous_focus = previous;
                }
                state.generation
            });
            if open && !inspector && state.read(cx).layer.is_none() {
                let ticket = layer_registry.update(cx, |registry, _| registry.open_modal());
                state.update(cx, |state, _| state.layer = Some(ticket));
            }
            let handler = if open { onopen } else { onclosing };
            if open && (!inspector || initial_focus.is_some()) {
                focus.focus(window, cx);
                if let Some(initial) = initial_focus {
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
                let previous = (!open).then(|| state.previous_focus.take()).flatten();
                let layer = if open { None } else { state.layer.take() };
                (previous, state.generation, layer)
            });
            if let Some(ticket) = closing_layer {
                layer_registry.update(cx, |registry, _| registry.close_modal(ticket));
            }
            let handler = if open { onopened } else { onclosed };
            let weak = state.downgrade();
            window.defer(cx, move |window, cx| {
                if !weak
                    .upgrade()
                    .is_some_and(|state| state.read(cx).generation == generation)
                {
                    return;
                }
                if owned_focus
                    && !open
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
        if !open && finished {
            return div().absolute().into_any_element();
        }
        if !finished {
            window.request_animation_frame();
        }

        let child_id =
            |name: &'static str| ElementId::NamedChild(Arc::new(id.clone()), name.into());
        let close = CloseRequest {
            state: state.clone(),
            before: before_close,
            before_async: async_before_close,
            handler: onclose,
        };
        let locale = Locale::current(cx);
        let viewport = window.viewport_size();
        let horizontal = matches!(direction, DrawerDirection::Left | DrawerDirection::Right);
        let extent = if horizontal {
            viewport.width
        } else {
            viewport.height
        };
        if state.read(cx).last_size != size {
            state.update(cx, |state, _| {
                state.last_size = size;
                state.resized = None;
                state.resize_start = None;
            });
        }
        if !resizable && state.read(cx).resized.is_some() {
            state.update(cx, |state, _| {
                state.resized = None;
                state.resize_start = None;
            });
        }
        let mut size = size.map(|size| size.resolve(extent)).unwrap_or_else(|| {
            if inspector {
                px(280.).min(extent * 0.45)
            } else {
                extent * 0.3
            }
        });
        if resizable && let Some(resized) = state.read(cx).resized {
            size = px(resized);
        }
        if let Some(min) = min_size {
            size = size.max(px(min));
        }
        if let Some(max) = max_size {
            size = size.min(px(max));
        }
        // Shrinking the window never leaves the panel wider than the viewport.
        let size = size.clamp(px(0.), extent);
        // Element Plus slides the panel out by its full size while the mask
        // fades; the panel itself stays opaque.
        let (dx, dy) = match direction {
            DrawerDirection::Left => (-size * (1. - progress), px(0.)),
            DrawerDirection::Right => (size * (1. - progress), px(0.)),
            DrawerDirection::Top => (px(0.), -size * (1. - progress)),
            DrawerDirection::Bottom => (px(0.), size * (1. - progress)),
        };
        let label = accessibility_label.or_else(|| title.clone().filter(|title| !title.is_empty()));
        // Only the newest modal traps Tab and swallows keys; an older modal
        // behind it must let the focused one handle traversal first.
        let owns_keys = state
            .read(cx)
            .layer
            .map(|ticket| layer_registry.read(cx).is_topmost(ticket))
            .unwrap_or(true);

        let outer_radius = if inspector {
            0.
        } else {
            theme.window_radius.max(0.)
        };
        let panel_radius = panel_radius.or_else(|| {
            if inspector {
                None
            } else {
                Some(theme.radii().panel)
            }
        });
        let mut panel = div()
            .id(child_id("panel"))
            .debug_selector(|| "drawer-panel".into())
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .bg(rgb(theme.background()))
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .when_some(panel_radius, |el, radius| match direction {
                DrawerDirection::Left => el.rounded_tr(px(radius)).rounded_br(px(radius)),
                DrawerDirection::Right => el.rounded_tl(px(radius)).rounded_bl(px(radius)),
                DrawerDirection::Top => el.rounded_bl(px(radius)).rounded_br(px(radius)),
                DrawerDirection::Bottom => el.rounded_tl(px(radius)).rounded_tr(px(radius)),
            })
            .when(outer_radius > 0., |el| match direction {
                DrawerDirection::Left => {
                    el.rounded_tl(px(outer_radius)).rounded_bl(px(outer_radius))
                }
                DrawerDirection::Right => {
                    el.rounded_tr(px(outer_radius)).rounded_br(px(outer_radius))
                }
                DrawerDirection::Top => {
                    el.rounded_tl(px(outer_radius)).rounded_tr(px(outer_radius))
                }
                DrawerDirection::Bottom => {
                    el.rounded_bl(px(outer_radius)).rounded_br(px(outer_radius))
                }
            })
            .when(panel_radius.is_some() || outer_radius > 0., |el| {
                el.overflow_hidden()
            })
            .when(!inspector && panel_shadow, |el| {
                el.shadow(theme.overlay_shadow()).left(dx).top(dy)
            })
            .when(!inspector && !panel_shadow, |el| match direction {
                DrawerDirection::Left => el.border_r_1(),
                DrawerDirection::Right => el.border_l_1(),
                DrawerDirection::Top => el.border_b_1(),
                DrawerDirection::Bottom => el.border_t_1(),
            })
            .when(!inspector && !panel_shadow, |el| {
                el.border_color(rgb(theme.border(false)))
            })
            .text_color(rgb(theme.primary_text()))
            .track_focus(&focus)
            .tab_index(isize::MIN)
            .tab_group()
            .tab_stop(false)
            .role(if inspector {
                gpui::Role::Complementary
            } else {
                gpui::Role::Dialog
            })
            .when_some(label, |el, label| el.aria_label(label))
            .occlude()
            .capture_key_down({
                let panel = focus.clone();
                let end = state.read(cx).end.clone();
                move |event, window, cx| {
                    if owns_keys
                        && (!open
                            || (modal
                                && event.keystroke.key == "tab"
                                && !event.keystroke.modifiers.control
                                && !event.keystroke.modifiers.platform
                                && !event.keystroke.modifiers.alt))
                    {
                        if open {
                            cycle_focus(&panel, &end, event.keystroke.modifiers.shift, window, cx);
                        }
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                }
            })
            .capture_key_up(move |_, window, cx| {
                if owns_keys && !open {
                    window.prevent_default();
                    cx.stop_propagation();
                }
            })
            .on_key_down({
                let close = close.clone();
                let panel = focus.clone();
                let scroll = state.read(cx).scroll.clone();
                let resize_state = state.clone();
                let resize_handler = onresize.clone();
                let resize_min = min_size;
                let resize_max = max_size;
                let resize_extent = f32::from(extent);
                move |event, window, cx| {
                    if event.keystroke.key == "escape" && !window.default_prevented() {
                        if close_on_press_escape {
                            close.run(window, cx);
                        }
                        if modal || close_on_press_escape {
                            window.prevent_default();
                            cx.stop_propagation();
                        }
                    } else if resizable
                        && panel.is_focused(window)
                        && event.keystroke.modifiers.control
                    {
                        let forward =
                            match (direction, event.keystroke.key.as_str()) {
                                (DrawerDirection::Right, "left")
                                | (DrawerDirection::Left, "right") => Some(true),
                                (DrawerDirection::Right, "right")
                                | (DrawerDirection::Left, "left") => Some(false),
                                (DrawerDirection::Top, "down")
                                | (DrawerDirection::Bottom, "up") => Some(true),
                                (DrawerDirection::Top, "up")
                                | (DrawerDirection::Bottom, "down") => Some(false),
                                _ => None,
                            };
                        let Some(forward) = forward else {
                            return;
                        };
                        let step = if event.keystroke.modifiers.shift {
                            40.
                        } else {
                            16.
                        };
                        let current = resize_state
                            .read(cx)
                            .resized
                            .unwrap_or_else(|| f32::from(size));
                        let next = clamp_drawer_size(
                            current + if forward { step } else { -step },
                            resize_extent,
                            resize_min,
                            resize_max,
                        );
                        resize_state.update(cx, |state, _| state.resized = Some(next));
                        if let Some(handler) = &resize_handler {
                            handler(next, window, cx);
                        }
                        window.refresh();
                        window.prevent_default();
                        cx.stop_propagation();
                    } else if panel.is_focused(window) && scroll_body(&scroll, &event.keystroke.key)
                    {
                        window.refresh();
                        window.prevent_default();
                        cx.stop_propagation();
                    } else if modal {
                        cx.stop_propagation();
                    }
                }
            });
        match direction {
            DrawerDirection::Left => {
                panel = panel.h_full().w(size);
            }
            DrawerDirection::Right => {
                panel = panel.h_full().w(size);
            }
            DrawerDirection::Top => {
                panel = panel.w_full().h(size);
            }
            DrawerDirection::Bottom => {
                panel = panel.w_full().h(size);
            }
        }
        if with_header {
            let mut header_row = div()
                .mb(px(header_spacing))
                .px(px(header_padding))
                .pt(px(header_padding))
                .flex()
                .items_center()
                .gap(px(12.));
            if let Some(custom) = header {
                header_row = header_row.child(custom);
            } else if let Some(title) = title.filter(|title| !title.is_empty()) {
                header_row = header_row.child(
                    div()
                        .flex_1()
                        .text_size(px(16.))
                        .line_height(px(24.))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .child(title),
                );
            } else {
                header_row = header_row.child(div().flex_1());
            }
            if show_close {
                header_row = header_row.child(
                    el_button()
                        .id(ElementId::NamedChild(Arc::new(id.clone()), "close".into()))
                        .text()
                        .small()
                        .icon(el_component_icon("close").size(20.))
                        .accessibility_label(locale.tag_close())
                        .onclick({
                            let close = close.clone();
                            move |_, window, cx| {
                                close.run(window, cx);
                            }
                        }),
                );
            }
            panel = panel.child(header_row);
        }
        let body_edge_state = state.clone();
        let body_size = size;
        panel = panel.child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .id(child_id("body-hit-area"))
                .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                    if !resizable {
                        return;
                    }
                    let distance = match direction {
                        DrawerDirection::Right => viewport.width - event.position.x,
                        DrawerDirection::Left => event.position.x,
                        DrawerDirection::Top => event.position.y,
                        DrawerDirection::Bottom => viewport.height - event.position.y,
                    };
                    if distance.abs() > px(8.) {
                        return;
                    }
                    body_edge_state.update(cx, |state, _| {
                        state.resize_start = Some(ResizeDrag {
                            x: f32::from(event.position.x),
                            y: f32::from(event.position.y),
                            size: f32::from(body_size),
                        });
                    });
                    cx.stop_propagation();
                })
                .child(if body_scroll {
                    crate::el_scrollbar()
                        .id(child_id("body"))
                        .viewport_debug("drawer-body")
                        .axis(gpui::Axis::Vertical)
                        .always(scrollbar_always)
                        .keyboard(false)
                        .handle(state.read(cx).scroll.clone())
                        .child(div().p(px(body_padding)).child(content))
                        .into_any_element()
                } else {
                    div()
                        .id(child_id("body"))
                        .debug_selector(|| "drawer-body".into())
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .p(px(body_padding))
                        .child(content)
                        .into_any_element()
                }),
        );
        if let Some(footer) = footer {
            let mut footer_row = div().w_full().flex().justify_end().child(footer);
            footer_row = if let Some(padding) = footer_padding {
                footer_row.p(px(padding))
            } else {
                footer_row.px(px(20.)).pt(px(10.)).pb(px(20.))
            };
            if let Some(background) = footer_background {
                footer_row = footer_row.bg(background);
            }
            panel = panel.child(footer_row);
        }
        if resizable {
            let handle_size = size;
            let move_state = state.clone();
            let key_state = state.clone();
            let key_handler = onresize.clone();
            let key_min = min_size;
            let key_max = max_size;
            let extent_px = extent;
            let mut handle = div()
                .id(child_id("resize"))
                .debug_selector(|| "drawer-resize".into())
                .absolute()
                .occlude()
                .cursor(if horizontal {
                    gpui::CursorStyle::ResizeLeftRight
                } else {
                    gpui::CursorStyle::ResizeUpDown
                })
                .focusable()
                .tab_stop(true)
                .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                    move_state.update(cx, |state, _| {
                        state.resize_start = Some(ResizeDrag {
                            x: f32::from(event.position.x),
                            y: f32::from(event.position.y),
                            size: f32::from(handle_size),
                        });
                    });
                    cx.stop_propagation();
                })
                .on_key_down(move |event, window, cx| {
                    let forward = match (direction, event.keystroke.key.as_str()) {
                        (DrawerDirection::Right, "left") | (DrawerDirection::Left, "right") => true,
                        (DrawerDirection::Right, "right") | (DrawerDirection::Left, "left") => {
                            false
                        }
                        (DrawerDirection::Top, "down") | (DrawerDirection::Bottom, "up") => true,
                        (DrawerDirection::Top, "up") | (DrawerDirection::Bottom, "down") => false,
                        _ => return,
                    };
                    let step = if event.keystroke.modifiers.shift {
                        40.
                    } else {
                        16.
                    };
                    let current = key_state
                        .read(cx)
                        .resized
                        .unwrap_or_else(|| f32::from(handle_size));
                    let next = clamp_drawer_size(
                        current + if forward { step } else { -step },
                        f32::from(extent_px),
                        key_min,
                        key_max,
                    );
                    key_state.update(cx, |state, _| state.resized = Some(next));
                    if let Some(handler) = &key_handler {
                        handler(next, window, cx);
                    }
                    window.refresh();
                    window.prevent_default();
                    cx.stop_propagation();
                });
            if horizontal {
                handle = handle.top_0().bottom_0().w(px(8.));
                handle = match direction {
                    DrawerDirection::Right => handle.left_0(),
                    _ => handle.right_0(),
                };
            } else {
                handle = handle.left_0().right_0().h(px(8.));
                handle = match direction {
                    DrawerDirection::Bottom => handle.top_0(),
                    _ => handle.bottom_0(),
                };
            }
            panel = panel.child(handle);
        }
        // This marker is only installed for a modal. Keyboard traversal wraps
        // as soon as it reaches it, so it is never the final focused element.
        if modal {
            panel = panel.child(
                div()
                    .id(child_id("focus-end"))
                    .absolute()
                    .size_0()
                    .track_focus(&state.read(cx).end),
            );
        }

        if inspector {
            let visible_size = size * progress;
            let resize_state = state.clone();
            let finish_resize = state.clone();
            return div()
                .id(child_id("inspector"))
                .debug_selector(|| "drawer-inspector".into())
                .relative()
                .flex()
                .flex_none()
                .overflow_hidden()
                .when(horizontal, |el| el.w(visible_size).h_full())
                .when(!horizontal, |el| el.flex_col().h(visible_size).w_full())
                .child(panel)
                .child(
                    gpui::canvas(
                        |_, _, _| {},
                        move |_, _, window, _| {
                            let state = resize_state.clone();
                            let handler = onresize.clone();
                            window.on_mouse_event(
                                move |event: &gpui::MouseMoveEvent, phase, window, cx| {
                                    if phase != gpui::DispatchPhase::Capture {
                                        return;
                                    }
                                    let Some(drag) = state.read(cx).resize_start else {
                                        return;
                                    };
                                    if event.pressed_button != Some(MouseButton::Left) {
                                        state.update(cx, |state, _| state.resize_start = None);
                                        return;
                                    }
                                    let next = drag_drawer_size(
                                        direction,
                                        drag,
                                        f32::from(event.position.x),
                                        f32::from(event.position.y),
                                        f32::from(extent),
                                        min_size,
                                        max_size,
                                    );
                                    state.update(cx, |state, _| state.resized = Some(next));
                                    if let Some(handler) = &handler {
                                        handler(next, window, cx);
                                    }
                                    window.refresh();
                                    cx.stop_propagation();
                                },
                            );
                            let state = finish_resize.clone();
                            window.on_mouse_event(
                                move |event: &gpui::MouseUpEvent, phase, _, cx| {
                                    if phase == gpui::DispatchPhase::Capture
                                        && event.button == MouseButton::Left
                                        && state.read(cx).resize_start.is_some()
                                    {
                                        state.update(cx, |state, _| state.resize_start = None);
                                        cx.stop_propagation();
                                    }
                                },
                            );
                        },
                    )
                    .absolute()
                    .size_0(),
                )
                .into_any_element();
        }

        let mut backdrop = div()
            .id(child_id("backdrop"))
            .debug_selector(|| "drawer-backdrop".into())
            .absolute()
            .inset_0()
            .rounded(px(if inspector { 0. } else { theme.window_radius }))
            .occlude()
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .opacity(progress);
        if modal {
            backdrop = backdrop.bg(Theme::modal_mask());
            if close_on_click_modal {
                backdrop = backdrop
                    .on_mouse_down(MouseButton::Left, {
                        let state = state.clone();
                        move |_, _, cx| {
                            state.update(cx, |state, _| state.backdrop_pressed = open);
                            cx.stop_propagation();
                        }
                    })
                    .on_mouse_up(MouseButton::Left, {
                        let close = close.clone();
                        let state = state.clone();
                        move |_, window, cx| {
                            if state
                                .update(cx, |state, _| std::mem::take(&mut state.backdrop_pressed))
                            {
                                close.run(window, cx);
                            }
                            cx.stop_propagation();
                        }
                    })
                    .on_mouse_up_out(MouseButton::Left, {
                        let state = state.clone();
                        move |_, _, cx| state.update(cx, |state, _| state.backdrop_pressed = false)
                    });
            } else {
                backdrop = backdrop.on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                });
            }
        }

        let resize_move_state = state.clone();
        let resize_up_state = state.clone();
        let resize_handler = onresize.clone();
        let edge_state = state.clone();
        let edge_size = size;
        let overlay = div()
            .id(child_id("overlay"))
            .debug_selector(|| "drawer-overlay".into())
            .absolute()
            .inset_0()
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                if !resizable {
                    return;
                }
                let distance = match direction {
                    DrawerDirection::Right => viewport.width - event.position.x,
                    DrawerDirection::Left => event.position.x,
                    DrawerDirection::Top => event.position.y,
                    DrawerDirection::Bottom => viewport.height - event.position.y,
                };
                if distance.abs() > px(8.) {
                    return;
                }
                edge_state.update(cx, |state, _| {
                    state.resize_start = Some(ResizeDrag {
                        x: f32::from(event.position.x),
                        y: f32::from(event.position.y),
                        size: f32::from(edge_size),
                    });
                });
                cx.stop_propagation();
            })
            .on_mouse_move(move |event, window, cx| {
                let Some(drag) = resize_move_state.read(cx).resize_start else {
                    return;
                };
                let next = drag_drawer_size(
                    direction,
                    drag,
                    f32::from(event.position.x),
                    f32::from(event.position.y),
                    f32::from(extent),
                    min_size,
                    max_size,
                );
                resize_move_state.update(cx, |state, _| state.resized = Some(next));
                if let Some(handler) = &resize_handler {
                    handler(next, window, cx);
                }
                window.refresh();
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                resize_up_state.update(cx, |state, _| state.resize_start = None);
            })
            .when(modal, |el| el.child(backdrop))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .when(horizontal, |el| el.items_center())
                    .when(!horizontal, |el| el.flex_col())
                    .when(
                        matches!(direction, DrawerDirection::Left | DrawerDirection::Top),
                        |el| el.justify_start(),
                    )
                    .when(
                        matches!(direction, DrawerDirection::Right | DrawerDirection::Bottom),
                        |el| el.justify_end(),
                    )
                    .child(panel),
            );
        // While leaving, the backdrop keeps blocking input until the animation
        // settles, and the drawer must not take new focus.
        let priority = state
            .read(cx)
            .layer
            .map(|ticket| layer_registry.read(cx).modal_priority(ticket))
            .unwrap_or_else(layers::default_modal_priority);
        deferred(overlay).with_priority(priority).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn right_drawer_is_edge_anchored_and_closes_on_escape(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Harness {
            closes: Rc<std::cell::Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let closes = self.closes.clone();
                div().size_full().child(
                    el_drawer()
                        .id("drawer")
                        .open(true)
                        .title("Details")
                        .child("Body")
                        .onclose(move |_, _| closes.set(closes.get() + 1)),
                )
            }
        }
        let closes = Rc::new(std::cell::Cell::new(0));
        let (_, view) = cx.add_window_view({
            let closes = closes.clone();
            move |_, _| Harness { closes }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let panel = view.debug_bounds("drawer-panel").expect("drawer panel");
        assert!((panel.right() - px(800.)).abs() < px(1.));
        assert!((panel.size.width - px(240.)).abs() < px(1.));
        view.simulate_keystrokes("escape");
        assert_eq!(closes.get(), 1);
    }

    #[test]
    fn resize_drag_geometry_uses_the_inner_edge_and_bounds() {
        let drag = ResizeDrag {
            x: 800.,
            y: 600.,
            size: 240.,
        };
        assert_eq!(
            drag_drawer_size(
                DrawerDirection::Right,
                drag,
                740.,
                600.,
                800.,
                Some(200.),
                Some(400.)
            ),
            300.
        );
        assert_eq!(
            drag_drawer_size(
                DrawerDirection::Left,
                drag,
                860.,
                600.,
                800.,
                Some(200.),
                Some(400.)
            ),
            300.
        );
        assert_eq!(
            drag_drawer_size(
                DrawerDirection::Top,
                drag,
                800.,
                660.,
                800.,
                Some(200.),
                Some(400.)
            ),
            300.
        );
        assert_eq!(
            drag_drawer_size(
                DrawerDirection::Bottom,
                drag,
                800.,
                540.,
                800.,
                Some(200.),
                Some(400.)
            ),
            300.
        );
        assert_eq!(
            drag_drawer_size(
                DrawerDirection::Right,
                drag,
                700.,
                600.,
                800.,
                Some(350.),
                Some(400.)
            ),
            350.
        );
    }

    #[gpui::test]
    fn inspector_allocates_space_without_a_backdrop(cx: &mut gpui::TestAppContext) {
        struct Probe;
        impl gpui::Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .w(px(500.))
                    .h(px(200.))
                    .child(
                        div()
                            .id("work")
                            .debug_selector(|| "inspector-work".into())
                            .flex_1(),
                    )
                    .child(
                        el_drawer()
                            .id("inspector")
                            .open(true)
                            .inspector(true)
                            .size(160.)
                            .child("Details"),
                    )
            }
        }
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        let (_, view) = cx.add_window_view(|_, _| Probe);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            view.debug_bounds("inspector-work").unwrap().size.width,
            px(340.)
        );
        assert_eq!(
            view.debug_bounds("drawer-inspector").unwrap().size.width,
            px(160.)
        );
        assert!(view.debug_bounds("drawer-backdrop").is_none());
    }

    #[gpui::test]
    fn resizable_drawer_steps_and_clamps_with_the_keyboard(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Harness {
            sizes: Rc<std::cell::RefCell<Vec<f32>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let sizes = self.sizes.clone();
                div().size_full().child(
                    el_drawer()
                        .id("resizable")
                        .open(true)
                        .size(240.)
                        .resizable(true)
                        .min_size(200.)
                        .max_size(400.)
                        .child("Body")
                        .onresize(move |size, _, _| sizes.borrow_mut().push(size)),
                )
            }
        }
        let sizes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let sizes = sizes.clone();
            move |_, _| Harness { sizes }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let panel = view.debug_bounds("drawer-panel").expect("drawer panel");
        assert!(view.debug_bounds("drawer-resize").is_some());
        view.simulate_keystrokes("ctrl-left");
        view.update(|window, cx| window.draw(cx).clear(cx));
        let resized = view.debug_bounds("drawer-panel").expect("resized panel");
        assert!((resized.size.width - px(256.)).abs() < px(1.));
        assert_eq!(sizes.borrow().last().copied(), Some(256.));
        view.simulate_keystrokes("ctrl-shift-left");
        view.update(|window, cx| window.draw(cx).clear(cx));
        let grown = view.debug_bounds("drawer-panel").expect("grown panel");
        assert!((grown.size.width - px(296.)).abs() < px(1.));
        for _ in 0..8 {
            view.simulate_keystrokes("ctrl-left");
        }
        view.update(|window, cx| window.draw(cx).clear(cx));
        let clamped = view.debug_bounds("drawer-panel").expect("clamped panel");
        assert!((clamped.size.width - px(400.)).abs() < px(1.));
        // Growing a right drawer moves its inner edge left.
        assert!(panel.left() > resized.left());
    }

    #[gpui::test]
    fn closed_drawer_paints_and_focuses_nothing(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_drawer()
                        .id("closed")
                        .open(false)
                        .title("Hidden")
                        .child("Body"),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("drawer-panel").is_none());
        assert!(view.debug_bounds("drawer-overlay").is_none());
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
                        el_drawer()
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
    fn async_close_discards_an_older_open_cycle(cx: &mut gpui::TestAppContext) {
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
                    el_drawer()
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
    fn fixed_body_constrains_a_nested_scrollbar(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    crate::el_drawer()
                        .id("fixed-body-scroll")
                        .open(true)
                        .direction(DrawerDirection::Bottom)
                        .size(300.)
                        .with_header(false)
                        .body_padding(0.)
                        .body_scroll(false)
                        .child(
                            div()
                                .size_full()
                                .min_h_0()
                                .flex()
                                .flex_col()
                                .child(div().h(px(40.)).flex_none())
                                .child(
                                    div().flex().flex_col().flex_1().min_h_0().child(
                                        crate::el_scrollbar()
                                            .id("fixed-body-nested-scroll")
                                            .axis(gpui::Axis::Vertical)
                                            .flex()
                                            .viewport_debug("fixed-body-viewport")
                                            .child(div().h(px(1200.))),
                                    ),
                                ),
                        ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(600.), px(400.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let viewport = view
            .debug_bounds("fixed-body-viewport")
            .expect("nested scrollbar viewport");
        assert!(viewport.size.height > px(0.));
        assert!(
            viewport.size.height < px(1200.),
            "the fixed body must constrain the nested viewport: {}",
            viewport.size.height
        );
    }

    #[gpui::test]
    fn opening_bottom_drawer_slides_over_time(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: false,
            ..Theme::light()
        });
        struct Harness {
            open: bool,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_drawer()
                        .id("motion-drawer")
                        .open(self.open)
                        .direction(DrawerDirection::Bottom)
                        .size_ratio(0.3)
                        .child("Body"),
                )
            }
        }
        let (host, view) = cx.add_window_view(|_, cx| {
            cx.set_reduce_motion(false);
            Harness { open: false }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|_, cx| assert!(!Theme::motion_reduced(cx)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        host.update(view, |host, cx| {
            host.open = true;
            cx.notify();
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let start = view.debug_bounds("drawer-panel").expect("open panel").top();
        std::thread::sleep(std::time::Duration::from_millis(80));
        view.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx)
        });
        let mid = view.debug_bounds("drawer-panel").expect("mid panel").top();
        assert!(mid < start, "drawer should slide up: {start:?} -> {mid:?}");
    }

    #[gpui::test]
    fn typed_sizes_resolve_min_max_and_window_bounds(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Harness {
            size: DrawerSize,
            min: Option<f32>,
            max: Option<f32>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mut drawer = el_drawer()
                    .id("sized")
                    .open(true)
                    .direction(DrawerDirection::Right)
                    .title("Sized")
                    .child("Body")
                    .size(self.size);
                if let Some(min) = self.min {
                    drawer = drawer.min_size(min);
                }
                if let Some(max) = self.max {
                    drawer = drawer.max_size(max);
                }
                div().size_full().child(drawer)
            }
        }
        let width_for = |cx: &mut gpui::TestAppContext, size, min, max| {
            let (_, view) = cx.add_window_view(|_, _| Harness { size, min, max });
            view.simulate_resize(gpui::size(px(800.), px(600.)));
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.debug_bounds("drawer-panel")
                .expect("drawer panel")
                .size
                .width
        };
        // 25% of 800 = 200, raised to the 300 px minimum.
        assert_eq!(
            width_for(cx, DrawerSize::Ratio(0.25), Some(300.), None),
            px(300.)
        );
        // 500 px capped at 400.
        assert_eq!(
            width_for(cx, DrawerSize::Px(500.), None, Some(400.)),
            px(400.)
        );
        // A pixel size wider than the window shrinks to the viewport.
        assert_eq!(width_for(cx, DrawerSize::Px(2000.), None, None), px(800.));
        // Ratios are clamped to the viewport share.
        assert_eq!(width_for(cx, DrawerSize::Ratio(2.), None, None), px(800.));
    }
}

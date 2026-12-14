//! Element Plus Scrollbar.
//!
//! GPUI scroll containers have no scrollbar chrome of their own, so this
//! component wraps the content in an overflow container and draws the Theme
//! Chalk thumbs itself: 6 px bars inset 2 px, 4 px radius, secondary-color
//! fills at 0.3 opacity (0.5 hovered).
//!
//! The viewport is a single tab stop with a visible focus ring. Arrow keys
//! scroll 40 px, PageUp/PageDown scroll one viewport, and Home/End jump to the
//! start/end; keys that can move the viewport are not forwarded to an outer
//! scroller. Its accessible group name is localized.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui::{
    AnyElement, App, Axis, CursorStyle, ElementId, Entity, IntoElement, MouseButton, ParentElement,
    Pixels, Point, RenderOnce, ScrollHandle, Size, Window, div, prelude::*, px,
};

#[cfg(test)]
use gpui::rgb;

use crate::{Locale, Theme, TransitionEffect, el_transition};

const SCROLLBAR_IDLE: Duration = Duration::from_millis(1500);

/// Shared builder API for components that own an internal scrollbar.
macro_rules! scrollbar_always_setter {
    ($($field:ident).+) => {
        /// Keeps internal scrollbars visible when their content overflows.
        /// Defaults to `false`: only scrolling, edge hover or dragging reveals them.
        pub fn scrollbar_always(mut self, always: bool) -> Self {
            self.$($field).+ = always;
            self
        }
    };
}
pub(crate) use scrollbar_always_setter;

/// Each axis owns its idle timer so a different axis cannot keep it visible.
#[derive(Clone, Default)]
pub(crate) struct ScrollActivity(Rc<ScrollActivityInner>);

#[derive(Default)]
struct ScrollActivityInner {
    active: Cell<bool>,
    hide: RefCell<Option<gpui::Task<()>>>,
}

impl ScrollActivity {
    pub(crate) fn active(&self) -> bool {
        self.0.active.get()
    }

    pub(crate) fn reveal(&self, owner: gpui::EntityId, cx: &mut App) {
        self.0.active.set(true);
        let activity = Rc::downgrade(&self.0);
        let timer = cx.background_executor().timer(SCROLLBAR_IDLE);
        *self.0.hide.borrow_mut() = Some(cx.spawn(async move |cx| {
            timer.await;
            if let Some(activity) = activity.upgrade() {
                activity.active.set(false);
                cx.update(|cx| cx.notify(owner));
            }
        }));
        // The offset was already applied. Only thumb geometry/visibility needs
        // another paint; refreshing the window here invalidates the host as well.
        cx.notify(owner);
    }
}

pub(crate) fn bounded_offset(handle: &ScrollHandle) -> Point<Pixels> {
    let offset = handle.offset();
    let max = handle.max_offset();
    Point::new(
        offset.x.clamp(-max.x, px(0.)),
        offset.y.clamp(-max.y, px(0.)),
    )
}

/// Bar metrics from Theme Chalk `scrollbar.scss`.
const BAR: f32 = 6.;
const INSET: f32 = 2.;
/// The track's full width, including its hover and pointer target.
pub(crate) const TRACK_SIZE: Pixels = px(16.);
const RADIUS: f32 = 4.;
/// Upstream `min-size`, the shortest a thumb can get.
const DEFAULT_MIN_SIZE: f32 = 20.;
/// One arrow-key scroll step, in logical pixels.
const KEY_STEP: f32 = 40.;

/// Applies one keyboard scroll command to an offset in GPUI's negative
/// translation space. Returns `None` for keys the viewport does not own.
fn scroll_from_key(
    offset: Point<Pixels>,
    max: Point<Pixels>,
    viewport: Size<Pixels>,
    key: &str,
) -> Option<Point<Pixels>> {
    let page = viewport.height;
    let mut next = offset;
    match key {
        "up" if max.y > px(0.) => next.y += px(KEY_STEP),
        "down" if max.y > px(0.) => next.y -= px(KEY_STEP),
        "pageup" if max.y > px(0.) => next.y += page,
        "pagedown" if max.y > px(0.) => next.y -= page,
        "left" if max.x > px(0.) => next.x += px(KEY_STEP),
        "right" if max.x > px(0.) => next.x -= px(KEY_STEP),
        "home" if max.x > px(0.) || max.y > px(0.) => {
            next.x = px(0.);
            next.y = px(0.);
        }
        "end" if max.x > px(0.) || max.y > px(0.) => {
            next.x = -max.x;
            next.y = -max.y;
        }
        _ => return None,
    }
    next.x = next.x.clamp(-max.x, px(0.));
    next.y = next.y.clamp(-max.y, px(0.));
    Some(next)
}

/// Scroll offsets reported while the viewport moves, in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollbarEvent {
    pub scroll_left: f32,
    pub scroll_top: f32,
}

/// The viewport edge a [`Scrollbar::onreached`] callback reports.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScrollbarDirection {
    Top,
    Bottom,
    Left,
    Right,
}

type ScrollHandler = Box<dyn Fn(&ScrollbarEvent, &mut Window, &mut App)>;
type EndReachedHandler = Box<dyn Fn(&ScrollbarDirection, &mut Window, &mut App)>;

#[derive(Clone, Copy)]
struct ThumbDrag {
    axis: Axis,
    pointer: Point<Pixels>,
    position: Point<f32>,
}

#[derive(Default)]
struct ScrollbarState {
    handle: ScrollHandle,
    hover_x: bool,
    hover_y: bool,
    activity_x: ScrollActivity,
    activity_y: ScrollActivity,
    seen_offset: Option<Point<Pixels>>,
    drag: Option<ThumbDrag>,
    /// Viewport size and maximum offset seen at paint time. Comparing it
    /// detects the first frame, when the handle has no geometry yet, and
    /// later resizes, both of which need another render for the thumbs.
    seen: Option<(Size<Pixels>, Point<Pixels>)>,
    /// Scroll position reported by the last event delivery, for end-reached
    /// edges. GPUI translates content with a negative offset; this is the
    /// positive, DOM-like position.
    prev_position: Point<f32>,
}

/// The visible part of one scrollbar thumb.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Thumb {
    pub(crate) length: f32,
    pub(crate) position: f32,
    pub(crate) travel: f32,
    inset: f32,
}

impl Thumb {
    pub(crate) fn click_position(self, pointer: f32, max: f32) -> Option<f32> {
        (self.travel > 0.).then(|| {
            (pointer - self.inset - self.length / 2.).clamp(0., self.travel) / self.travel * max
        })
    }
}

fn thumb(viewport: f32, max: f32, offset: f32, min_size: f32) -> Option<Thumb> {
    overlay_thumb(viewport, max, offset, min_size, INSET)
}

pub(crate) fn overlay_thumb(
    viewport: f32,
    max: f32,
    offset: f32,
    min_size: f32,
    inset: f32,
) -> Option<Thumb> {
    let track = viewport - 2. * inset;
    if !(track.is_finite() && track > 0. && max.is_finite() && max > 0.) {
        return None;
    }
    let length = (viewport * (viewport / (viewport + max))).clamp(min_size.clamp(0., track), track);
    let travel = track - length;
    let position = inset + (offset / max).clamp(0., 1.) * travel;
    Some(Thumb {
        length,
        position,
        travel,
        inset,
    })
}

/// The end an offset sits at, if any: the far end, the near end, or neither.
fn end_for(offset: f32, max: f32, distance: f32) -> Option<bool> {
    if max - offset <= distance {
        Some(true)
    } else if offset <= distance {
        Some(false)
    } else {
        None
    }
}

/// The end an offset crossed since the previous delivery, or `None` when the
/// viewport stayed on the same side of both edges.
fn newly_reached(prev: f32, now: f32, max: f32, distance: f32) -> Option<bool> {
    let was = end_for(prev, max, distance);
    let is = end_for(now, max, distance);
    (is != was).then_some(is).flatten()
}

/// The DOM-like scroll position: GPUI translates the content with a negative
/// offset, so flipping the sign gives a position that grows downward like
/// `scrollTop`.
fn scrolled_position(handle: &ScrollHandle) -> Point<f32> {
    let offset = handle.offset();
    Point::new(-offset.x.as_f32(), -offset.y.as_f32())
}

/// Delivers `onscroll` and `onreached` from one observed offset.
struct Sink {
    onscroll: Option<ScrollHandler>,
    onreached: Option<EndReachedHandler>,
    distance: f32,
}

impl Sink {
    fn deliver(
        &self,
        state: &Entity<ScrollbarState>,
        handle: &ScrollHandle,
        window: &mut Window,
        cx: &mut App,
    ) {
        let position = scrolled_position(handle);
        let max = handle.max_offset();
        if let Some(onscroll) = &self.onscroll {
            onscroll(
                &ScrollbarEvent {
                    scroll_left: position.x,
                    scroll_top: position.y,
                },
                window,
                cx,
            );
        }
        if self.onreached.is_some() {
            let prev = state.read(cx).prev_position;
            let mut directions = Vec::new();
            if let Some(reached) = newly_reached(prev.y, position.y, max.y.as_f32(), self.distance)
            {
                directions.push(if reached {
                    ScrollbarDirection::Bottom
                } else {
                    ScrollbarDirection::Top
                });
            }
            if let Some(reached) = newly_reached(prev.x, position.x, max.x.as_f32(), self.distance)
            {
                directions.push(if reached {
                    ScrollbarDirection::Right
                } else {
                    ScrollbarDirection::Left
                });
            }
            for direction in directions {
                if let Some(handler) = &self.onreached {
                    handler(&direction, window, cx);
                }
            }
        }
        state.update(cx, |state, _| state.prev_position = position);
    }
}

/// Creates a Scrollbar with the default Element Plus metrics.
///
/// A call-site ID is provided by default. Set an explicit [`Scrollbar::id`]
/// when several scrollbars are created at the same call site, for example in
/// a loop, so the tracked state stays with its own viewport.
#[track_caller]
pub fn el_scrollbar() -> Scrollbar {
    Scrollbar::default().id(ElementId::CodeLocation(*std::panic::Location::caller()))
}

/// A scroll viewport with Element Plus styled scrollbars.
///
/// Content taller than the viewport scrolls on its own; content wider than it
/// must state a width (for example `div().w(px(1200.))`) because GPUI has no
/// inline-block wrapper that would size a block child to its contents.
///
/// Pass a [`ScrollHandle`] to read or set the offset imperatively, which is
/// the native replacement for the upstream `setScrollTop`, `setScrollLeft`
/// and `scrollTo` exposes. Native differences: the gradient `mask` property,
/// the `wrap`/`view` class and style hooks, and the `noresize` flag are not
/// reproduced because layout owns the geometry here. Unlike the upstream
/// hover-only behavior, the desktop overlay reveals the axis that moved and
/// fades out after 1.5 seconds idle. Hovering an edge or dragging keeps that
/// axis visible. Wheel events stay within the viewport, including at its edges.
/// Chrome has its own view. Expensive content still needs its own caching
/// or virtualization; the scrollbar does not provide either.
#[derive(IntoElement)]
#[must_use]
pub struct Scrollbar {
    id: Option<ElementId>,
    height: Option<f32>,
    max_height: Option<f32>,
    flex: bool,
    axis: Option<Axis>,
    viewport_debug: Option<&'static str>,
    always: bool,
    follow_system_visibility: bool,
    native: bool,
    keyboard: bool,
    min_size: f32,
    handle: Option<ScrollHandle>,
    overlay: bool,
    viewport_width_offset: f32,
    children: Vec<AnyElement>,
    onscroll: Option<ScrollHandler>,
    onreached: Option<EndReachedHandler>,
    distance: f32,
    inactive_color: Option<gpui::Hsla>,
    active_color: Option<gpui::Hsla>,
    track_color: Option<gpui::Hsla>,
}

impl Default for Scrollbar {
    fn default() -> Self {
        Self {
            id: None,
            height: None,
            max_height: None,
            flex: false,
            axis: None,
            viewport_debug: None,
            always: false,
            follow_system_visibility: false,
            native: false,
            keyboard: true,
            min_size: DEFAULT_MIN_SIZE,
            handle: None,
            overlay: false,
            viewport_width_offset: 0.,
            children: Vec::new(),
            onscroll: None,
            onreached: None,
            distance: 0.,
            inactive_color: None,
            active_color: None,
            track_color: None,
        }
    }
}

impl Scrollbar {
    /// Creates a scrollbar with a stable GPUI element ID.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self::default().id(id)
    }

    /// Enables pointer tracking for this ID.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Fixes the viewport height in logical pixels.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.is_finite().then_some(height);
        self
    }

    /// Scrolls once the content grows past this height in logical pixels.
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height.is_finite().then_some(max_height);
        self
    }

    /// Uses the available flex space instead of assuming a percentage height.
    pub fn flex(mut self) -> Self {
        self.flex = true;
        self
    }

    /// Selects one axis; by default both axes are enabled.
    /// For an overlay, this limits the chrome without changing the host viewport.
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = Some(axis);
        self
    }

    pub(crate) fn viewport_debug(mut self, name: &'static str) -> Self {
        self.viewport_debug = Some(name);
        self
    }

    /// Keeps thumbs visible where content overflows. The default (`false`)
    /// reveals them only during scrolling, edge hover, or drag.
    /// Calling this switches from system visibility to an explicit setting.
    pub fn always(mut self, always: bool) -> Self {
        self.always = always;
        self.follow_system_visibility = false;
        self
    }

    /// Defers thumb visibility to the host platform's scrollbar preference.
    /// If auto-hide is enabled, the overlay appears during scrolling, edge
    /// hover, or drag.
    /// This does not replace them with operating-system-drawn scrollbars.
    pub fn follow_system_visibility(mut self, enabled: bool) -> Self {
        self.follow_system_visibility = enabled;
        self
    }

    #[cfg(test)]
    fn shows_thumbs(&self, interactive: bool, system_auto_hide: impl FnOnce() -> bool) -> bool {
        thumbs_visible(
            self.native,
            interactive,
            self.follow_system_visibility,
            self.always,
            system_auto_hide,
        )
    }

    /// Skips the custom thumbs and leaves the plain overflow container.
    pub fn native(mut self, native: bool) -> Self {
        self.native = native;
        self
    }

    /// Lets the viewport own scroll keys and focus. Disable this when the
    /// scrollbar is only visual chrome inside another keyboard target, such
    /// as a select popup.
    pub fn keyboard(mut self, keyboard: bool) -> Self {
        self.keyboard = keyboard;
        self
    }

    /// Overrides the resting thumb color; the theme secondary text color at
    /// 30% opacity by default.
    pub fn inactive_color(mut self, color: impl Into<gpui::Hsla>) -> Self {
        self.inactive_color = Some(color.into());
        self
    }

    /// Overrides the hovered/dragged thumb color.
    pub fn active_color(mut self, color: impl Into<gpui::Hsla>) -> Self {
        self.active_color = Some(color.into());
        self
    }

    pub(crate) fn with_colors(
        mut self,
        thumb: Option<gpui::Hsla>,
        track: Option<gpui::Hsla>,
    ) -> Self {
        self.inactive_color = thumb;
        self.active_color = thumb;
        self.track_color = track;
        self
    }

    /// Sets the minimum thumb length in logical pixels, like `min-size`.
    pub fn min_size(mut self, min_size: f32) -> Self {
        self.min_size = min_size;
        self
    }

    /// Extends the measured viewport width for horizontal thumb geometry.
    /// Use this when the chrome spans pinned columns outside the scrollable
    /// viewport, so the track and thumb still represent the full table width.
    pub fn viewport_width_offset(mut self, offset: f32) -> Self {
        self.viewport_width_offset = if offset.is_nan() {
            0.
        } else {
            offset.clamp(0., 1_000_000.)
        };
        self
    }

    /// Tracks this viewport with the given handle, which can then read the
    /// offset and maximum, and set the offset for manual scrolling.
    pub fn handle(mut self, handle: ScrollHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    /// Draws the scrollbar over a sibling viewport that already tracks `handle`.
    /// Mount this in a container aligned with that viewport. The overlay does not
    /// lay out content, handle wheel or keyboard input, or change the viewport's
    /// scroll policy. In this mode `onscroll` and `onreached` only report thumb
    /// drags and track clicks, not scrolling performed by the host.
    pub fn overlay(mut self, handle: ScrollHandle) -> Self {
        self.overlay = true;
        self.handle = Some(handle);
        self
    }

    /// Attaches shared scrollbar chrome to a viewport whose layout or wheel
    /// handling must stay with the host (for example, a virtual list).
    pub(crate) fn decorate(self, viewport: impl IntoElement, handle: ScrollHandle) -> gpui::Div {
        div()
            .relative()
            .min_w_0()
            .min_h_0()
            .child(viewport)
            .child(self.overlay(handle))
    }

    /// Reports viewport scrolling in logical pixels. In overlay mode, only
    /// changes made by the scrollbar itself are reported.
    #[track_caller]
    pub fn onscroll(
        mut self,
        handler: impl Fn(&ScrollbarEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onscroll = Some(Box::new(handler));
        self
    }

    /// Reports the viewport edge that was newly reached while scrolling.
    /// `distance` widens the edge in logical pixels, like the upstream
    /// `distance` attribute.
    #[track_caller]
    pub fn onreached(
        mut self,
        distance: f32,
        handler: impl Fn(&ScrollbarDirection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.distance = distance;
        self.onreached = Some(Box::new(handler));
        self
    }
}

impl ParentElement for Scrollbar {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(children);
    }
}

fn thumbs_visible(
    native: bool,
    interactive: bool,
    follow_system_visibility: bool,
    always: bool,
    system_auto_hide: impl FnOnce() -> bool,
) -> bool {
    !native
        && (interactive
            || if follow_system_visibility {
                !system_auto_hide()
            } else {
                always
            })
}

/// The scrollbar chrome renders in its own view so scrolling repaints the
/// thumbs without rebuilding the host content. The comment keeps the intent
/// next to the state it protects.
struct ScrollbarChrome {
    id: ElementId,
    state: Entity<ScrollbarState>,
    handle: ScrollHandle,
    sink: Rc<Sink>,
    axis: Option<Axis>,
    follow_system_visibility: bool,
    always: bool,
    min_size: f32,
    viewport_width_offset: f32,
    inactive_color: Option<gpui::Hsla>,
    active_color: Option<gpui::Hsla>,
    track_color: Option<gpui::Hsla>,
}

impl gpui::Render for ScrollbarChrome {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let id = self.id.clone();
        let state = self.state.clone();
        let handle = self.handle.clone();
        let sink = self.sink.clone();
        let chrome = cx.entity();
        let mut viewport = handle.bounds().size;
        viewport.width += px(self.viewport_width_offset);
        let max = handle.max_offset();
        let position = scrolled_position(&handle);
        let always_visible = thumbs_visible(
            false,
            false,
            self.follow_system_visibility,
            self.always,
            || cx.should_auto_hide_scrollbars(),
        );
        let colors = Theme::current(cx).colors();
        let thumb_base = self.inactive_color.unwrap_or(colors.text_secondary);
        let (thumb_idle, thumb_hover) = if colors.high_contrast {
            (colors.text_primary, colors.text_primary)
        } else {
            let idle = self
                .inactive_color
                .unwrap_or_else(|| thumb_base.opacity(0.3));
            let hover = self.active_color.unwrap_or_else(|| thumb_base.opacity(0.5));
            (idle, hover)
        };
        let min_size = self.min_size;

        let mut root = div().relative().w_full().h_full().min_w_0().min_h_0();
        let make_track = |axis: Axis, geometry: Thumb| {
            let vertical = axis == Axis::Vertical;
            let stored = state.read(cx);
            let hovered = if vertical {
                stored.hover_y
            } else {
                stored.hover_x
            };
            let active = if vertical {
                stored.activity_y.active()
            } else {
                stored.activity_x.active()
            };
            let engaged = hovered || stored.drag.is_some_and(|drag| drag.axis == axis);
            let visible = always_visible || active || engaged;
            let clickable = visible && geometry.travel > 0.;
            let hover_state = state.clone();
            let drag_state = state.clone();
            let drag_handle = handle.clone();
            let track_handle = handle.clone();
            let track_state = state.clone();
            let track_sink = sink.clone();
            let hover_chrome = chrome.clone();
            let click_chrome = chrome.clone();
            let drag_chrome = chrome.clone();
            let key = if vertical { "vertical" } else { "horizontal" };
            let track_color = self
                .track_color
                .unwrap_or_else(|| thumb_base.opacity(if engaged { 0.13 } else { 0.07 }));
            div()
                .id((id.clone(), key))
                .debug_selector(move || {
                    if vertical {
                        "scrollbar-region-v".into()
                    } else {
                        "scrollbar-region-h".into()
                    }
                })
                .cursor(CursorStyle::Arrow)
                .absolute()
                .when(vertical, |el| el.top_0().bottom_0().right_0().w(TRACK_SIZE))
                .when(!vertical, |el| {
                    el.left_0().right_0().bottom_0().h(TRACK_SIZE)
                })
                .on_hover(move |hovered, window, cx| {
                    hover_state.update(cx, |state, _| {
                        if vertical {
                            state.hover_y = *hovered;
                        } else {
                            state.hover_x = *hovered;
                        }
                    });
                    cx.notify(hover_chrome.entity_id());
                    window.refresh();
                })
                .child(
                    el_transition(
                        (id.clone(), if vertical { "fade-y" } else { "fade-x" }),
                        visible,
                        TransitionEffect::FadeLinear,
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            // The fade wrapper has no in-flow children. Use the
                            // measured viewport so the nested rail cannot collapse.
                            .when(vertical, |el| el.h(viewport.height))
                            // The fade wrapper has no in-flow children. Horizontal
                            // chrome needs an explicit track height too, otherwise
                            // its rail and pointer target sit above the region.
                            .when(!vertical, |el| el.w(viewport.width).h(TRACK_SIZE))
                            .debug_selector(move || {
                                if vertical {
                                    "scrollbar-track-v".into()
                                } else {
                                    "scrollbar-track-h".into()
                                }
                            })
                            .when(clickable, |el| {
                                el.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                                    let local = event.position - track_handle.bounds().origin;
                                    let max = track_handle.max_offset();
                                    let (pointer, limit) = if vertical {
                                        (local.y, max.y)
                                    } else {
                                        (local.x, max.x)
                                    };
                                    if let Some(target) =
                                        geometry.click_position(pointer.as_f32(), limit.as_f32())
                                    {
                                        let mut offset = bounded_offset(&track_handle);
                                        if vertical {
                                            offset.y = px(-target);
                                        } else {
                                            offset.x = px(-target);
                                        }
                                        if offset != bounded_offset(&track_handle) {
                                            track_handle.set_offset(offset);
                                            track_sink.deliver(
                                                &track_state,
                                                &track_handle,
                                                window,
                                                cx,
                                            );
                                            cx.notify(click_chrome.entity_id());
                                            window.refresh();
                                        }
                                        window.prevent_default();
                                        cx.stop_propagation();
                                    }
                                })
                            })
                            .child(
                                div()
                                    .absolute()
                                    .rounded(px(RADIUS))
                                    .bg(track_color)
                                    .debug_selector(move || {
                                        if vertical {
                                            "scrollbar-track-background-v".into()
                                        } else {
                                            "scrollbar-track-background-h".into()
                                        }
                                    })
                                    .when(vertical, |el| {
                                        el.top(px(INSET))
                                            .bottom(px(INSET))
                                            .right(px(INSET))
                                            .w(px(BAR))
                                    })
                                    .when(!vertical, |el| {
                                        el.left(px(INSET))
                                            .right(px(INSET))
                                            .bottom(px(INSET))
                                            .h(px(BAR))
                                    }),
                            )
                            .child(
                                div()
                                    .id((
                                        id.clone(),
                                        if vertical {
                                            "thumb-hit-y"
                                        } else {
                                            "thumb-hit-x"
                                        },
                                    ))
                                    .absolute()
                                    .cursor(CursorStyle::Arrow)
                                    .when(vertical, |el| {
                                        el.top(px(geometry.position))
                                            .right_0()
                                            .w_full()
                                            .h(px(geometry.length))
                                    })
                                    .when(!vertical, |el| {
                                        el.left(px(geometry.position))
                                            .bottom_0()
                                            .h_full()
                                            .w(px(geometry.length))
                                    })
                                    .when(clickable, |el| {
                                        el.on_mouse_down(
                                            MouseButton::Left,
                                            move |event, window, cx| {
                                                let position = scrolled_position(&drag_handle);
                                                drag_state.update(cx, |state, _| {
                                                    state.drag = Some(ThumbDrag {
                                                        axis,
                                                        pointer: event.position,
                                                        position,
                                                    });
                                                });
                                                cx.notify(drag_chrome.entity_id());
                                                window.prevent_default();
                                                cx.stop_propagation();
                                                window.refresh();
                                            },
                                        )
                                    })
                                    .child(
                                        div()
                                            .absolute()
                                            .rounded(px(RADIUS))
                                            .debug_selector(move || {
                                                if vertical {
                                                    "scrollbar-thumb-v".into()
                                                } else {
                                                    "scrollbar-thumb-h".into()
                                                }
                                            })
                                            .bg(if engaged { thumb_hover } else { thumb_idle })
                                            .when(vertical, |el| {
                                                el.top_0().bottom_0().right(px(INSET)).w(px(BAR))
                                            })
                                            .when(!vertical, |el| {
                                                el.left_0().right_0().bottom(px(INSET)).h(px(BAR))
                                            }),
                                    ),
                            ),
                    ),
                )
        };
        if self.axis != Some(Axis::Horizontal)
            && let Some(geometry) = thumb(
                viewport.height.as_f32(),
                max.y.as_f32(),
                position.y,
                min_size,
            )
        {
            root = root.child(make_track(Axis::Vertical, geometry));
        }
        if self.axis != Some(Axis::Vertical)
            && let Some(geometry) = thumb(
                viewport.width.as_f32(),
                max.x.as_f32(),
                position.x,
                min_size,
            )
        {
            root = root.child(make_track(Axis::Horizontal, geometry));
        }

        let sync_state = state.clone();
        let sync_handle = handle.clone();
        let sync_chrome = chrome.clone();
        root = root.child(
            gpui::canvas(
                move |_, _, _| {},
                move |_, _, window, cx| {
                    let viewport = sync_handle.bounds().size;
                    let max = sync_handle.max_offset();
                    let offset = bounded_offset(&sync_handle);
                    let previous = sync_state.read(cx).seen_offset;
                    if previous != Some(offset) {
                        sync_state.update(cx, |state, _| state.seen_offset = Some(offset));
                        let stored = sync_state.read(cx);
                        let x = stored.activity_x.clone();
                        let y = stored.activity_y.clone();
                        if previous.is_some() {
                            if previous.is_some_and(|previous| previous.x != offset.x)
                                && max.x > px(0.)
                            {
                                x.reveal(sync_chrome.entity_id(), cx);
                            }
                            if previous.is_some_and(|previous| previous.y != offset.y)
                                && max.y > px(0.)
                            {
                                y.reveal(sync_chrome.entity_id(), cx);
                            }
                        }
                    }
                    if sync_state.read(cx).seen != Some((viewport, max)) {
                        sync_state.update(cx, |state, _| state.seen = Some((viewport, max)));
                        cx.notify(sync_chrome.entity_id());
                        window.refresh();
                    }
                },
            )
            .absolute()
            .inset_0(),
        );

        let up_state = state.clone();
        let move_state = state.clone();
        let event_chrome = chrome.clone();
        root = root.child(
            gpui::canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    let up_state = up_state.clone();
                    let up_chrome = event_chrome.clone();
                    window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, _, cx| {
                        if phase == gpui::DispatchPhase::Capture
                            && event.button == MouseButton::Left
                            && up_state.read(cx).drag.is_some()
                        {
                            finish_drag(&up_state, up_chrome.entity_id(), cx);
                            cx.stop_propagation();
                        }
                    });
                    let state = move_state.clone();
                    let handle = handle.clone();
                    let sink = sink.clone();
                    let move_chrome = event_chrome.clone();
                    window.on_mouse_event(
                        move |event: &gpui::MouseMoveEvent, phase, window, cx| {
                            if phase != gpui::DispatchPhase::Capture {
                                return;
                            }
                            let Some(drag) = state.read(cx).drag else {
                                return;
                            };
                            if event.pressed_button != Some(MouseButton::Left) {
                                finish_drag(&state, move_chrome.entity_id(), cx);
                                return;
                            }
                            let max = handle.max_offset();
                            let viewport = handle.bounds().size;
                            let mut offset = bounded_offset(&handle);
                            let (span, limit, delta, target) = match drag.axis {
                                Axis::Vertical => (
                                    viewport.height,
                                    max.y,
                                    event.position.y - drag.pointer.y,
                                    &mut offset.y,
                                ),
                                Axis::Horizontal => (
                                    viewport.width,
                                    max.x,
                                    event.position.x - drag.pointer.x,
                                    &mut offset.x,
                                ),
                            };
                            if let Some(geometry) =
                                thumb(span.as_f32(), limit.as_f32(), 0., min_size)
                                    .filter(|thumb| thumb.travel > 0.)
                            {
                                let position = drag.position_component()
                                    + delta.as_f32() * limit.as_f32() / geometry.travel;
                                *target = px(-position.clamp(0., limit.as_f32()));
                                if offset != bounded_offset(&handle) {
                                    handle.set_offset(offset);
                                    sink.deliver(&state, &handle, window, cx);
                                    cx.notify(move_chrome.entity_id());
                                    window.refresh();
                                }
                            }
                            cx.stop_propagation();
                        },
                    );
                },
            )
            .absolute()
            .inset_0(),
        );

        root
    }
}

impl ThumbDrag {
    /// The position component this drag is adjusting.
    fn position_component(&self) -> f32 {
        match self.axis {
            Axis::Vertical => self.position.y,
            Axis::Horizontal => self.position.x,
        }
    }
}

fn finish_drag(state: &Entity<ScrollbarState>, owner: gpui::EntityId, cx: &mut App) {
    if let Some(drag) = state.read(cx).drag {
        let activity = state.update(cx, |state, _| {
            state.drag = None;
            if drag.axis == Axis::Vertical {
                state.activity_y.clone()
            } else {
                state.activity_x.clone()
            }
        });
        activity.reveal(owner, cx);
    }
}

impl RenderOnce for Scrollbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Scrollbar {
            id,
            height,
            max_height,
            flex,
            axis,
            viewport_debug,
            always,
            follow_system_visibility,
            native,
            keyboard,
            min_size,
            handle: requested_handle,
            overlay,
            viewport_width_offset,
            children,
            onscroll,
            onreached,
            distance,
            inactive_color,
            active_color,
            track_color,
        } = self;
        let id = id.unwrap_or_else(|| ElementId::CodeLocation(*std::panic::Location::caller()));
        let state = window.use_keyed_state(id.clone(), cx, |_, _| ScrollbarState::default());
        let focus = window
            .use_keyed_state((id.clone(), "keyboard-focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        if let Some(handle) = requested_handle {
            state.update(cx, |state, _| state.handle = handle);
        }
        let handle = state.read(cx).handle.clone();
        let mut viewport = handle.bounds().size;
        viewport.width += px(viewport_width_offset);
        let min_size = if min_size > 0. {
            min_size
        } else {
            DEFAULT_MIN_SIZE
        };
        let sink = Rc::new(Sink {
            onscroll,
            onreached,
            distance,
        });
        let focus_ring = Theme::current(cx).colors().focus;
        let label = Locale::current(cx).scrollbar_label();

        let mut root = div()
            .id(id.clone())
            .when(overlay, |el| {
                el.absolute()
                    .inset_0()
                    .h(px(height.unwrap_or(f32::from(viewport.height))))
            })
            .when(!overlay, |el| {
                // Without a maximum height, the wrapped viewport fills its parent.
                el.relative()
                    .when(flex, |el| el.flex().flex_col().flex_auto())
                    .when_some(height, |el, height| el.h(px(height)))
                    .when(!flex && height.is_none() && max_height.is_none(), |el| {
                        el.h_full()
                    })
                    .when_some(max_height, |el, max| el.max_h(px(max)))
            })
            .min_w_0()
            .min_h_0();

        if !overlay {
            root = root.child(
                div()
                    .id((id.clone(), "view"))
                    .when_some(viewport_debug, |el, name| {
                        el.debug_selector(move || name.into())
                    })
                    .w_full()
                    .when(flex, |el| el.flex_auto())
                    .when_some(height, |el, height| el.h(px(height)))
                    .when(!flex && height.is_none() && max_height.is_none(), |el| {
                        el.h_full()
                    })
                    .when_some(max_height, |el, max| el.max_h(px(max)))
                    .min_h_0()
                    .when(axis != Some(Axis::Vertical), |el| el.overflow_x_scroll())
                    .when(axis != Some(Axis::Horizontal), |el| el.overflow_y_scroll())
                    .when(axis.is_some(), |el| el.restrict_scroll_to_axis())
                    .track_scroll(&handle)
                    .when(keyboard, |el| el.track_focus(&focus))
                    .tab_stop(keyboard)
                    .when(keyboard, |el| el.focusable())
                    .role(gpui::Role::Group)
                    .aria_label(label)
                    .focus_visible(move |style| {
                        style.shadow(vec![gpui::BoxShadow {
                            color: focus_ring,
                            offset: gpui::point(px(0.), px(0.)),
                            blur_radius: px(0.),
                            spread_radius: px(2.),
                            inset: false,
                        }])
                    })
                    .children(children)
                    .on_key_down({
                        let state = state.clone();
                        let handle = handle.clone();
                        let sink = sink.clone();
                        move |event: &gpui::KeyDownEvent, window, cx| {
                            if !keyboard {
                                return;
                            }
                            let max = handle.max_offset();
                            let offset = handle.offset();
                            let Some(next) = scroll_from_key(
                                offset,
                                max,
                                handle.bounds().size,
                                event.keystroke.key.as_str(),
                            ) else {
                                return;
                            };
                            // The viewport owns keys that can scroll it, and
                            // does not forward them to an outer scroll area.
                            cx.stop_propagation();
                            if next != offset {
                                handle.set_offset(next);
                                sink.deliver(&state, &handle, window, cx);
                                window.refresh();
                            }
                        }
                    })
                    .on_scroll({
                        let state = state.clone();
                        let handle = handle.clone();
                        let sink = sink.clone();
                        move |_, window, cx| {
                            sink.deliver(&state, &handle, window, cx);
                            // The viewport owns the wheel, like the other
                            // scroll containers in this crate.
                            cx.stop_propagation();
                        }
                    }),
            );
        }

        if !native {
            let chrome_id = id.clone();
            let chrome_state = state.clone();
            let chrome_handle = handle.clone();
            let chrome_sink = sink.clone();
            let chrome =
                window.use_keyed_state((id.clone(), "chrome"), cx, |_, _| ScrollbarChrome {
                    id: chrome_id.clone(),
                    state: chrome_state.clone(),
                    handle: chrome_handle.clone(),
                    sink: chrome_sink.clone(),
                    axis,
                    follow_system_visibility,
                    always,
                    min_size,
                    viewport_width_offset,
                    inactive_color,
                    active_color,
                    track_color,
                });
            chrome.update(cx, |chrome, _| {
                chrome.id = id.clone();
                chrome.state = state.clone();
                chrome.handle = handle.clone();
                chrome.sink = sink.clone();
                chrome.axis = axis;
                chrome.follow_system_visibility = follow_system_visibility;
                chrome.always = always;
                chrome.min_size = min_size;
                chrome.viewport_width_offset = viewport_width_offset;
                chrome.inactive_color = inactive_color;
                chrome.active_color = active_color;
                chrome.track_color = track_color;
            });
            root = root.child(div().absolute().inset_0().child(chrome));
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_visibility_is_opt_in_and_respects_explicit_overrides() {
        let scrollbar = Scrollbar::new("visibility");
        assert!(!scrollbar.shows_thumbs(false, || false));
        let scrollbar = scrollbar.follow_system_visibility(true);
        assert!(scrollbar.shows_thumbs(false, || false));
        assert!(!scrollbar.shows_thumbs(false, || true));
        assert!(scrollbar.shows_thumbs(true, || true));
        let scrollbar = scrollbar.always(false);
        assert!(!scrollbar.shows_thumbs(false, || false));
        assert!(scrollbar.always(true).shows_thumbs(false, || true));
        assert!(
            !Scrollbar::new("native")
                .follow_system_visibility(true)
                .native(true)
                .shows_thumbs(true, || false)
        );
    }

    #[test]
    fn thumb_colors_are_optional() {
        let idle = rgb(0x909399);
        let hover = rgb(0x606266);
        let scrollbar = Scrollbar::new("colors")
            .inactive_color(idle)
            .active_color(hover);
        assert_eq!(scrollbar.inactive_color, Some(idle.into()));
        assert_eq!(scrollbar.active_color, Some(hover.into()));
    }
    use std::cell::RefCell;

    #[test]
    fn thumb_scales_with_the_overflow_and_clamps_to_the_track() {
        // A 200 px viewport over 600 px of content shows a third of it.
        let geometry = thumb(200., 400., 0., DEFAULT_MIN_SIZE).unwrap();
        assert!((geometry.length - 200. * 200. / 600.).abs() < 0.001);
        assert_eq!(geometry.position, INSET);
        // At the far end the thumb sits at the bottom of the track.
        let geometry = thumb(200., 400., 400., DEFAULT_MIN_SIZE).unwrap();
        assert_eq!(geometry.position, 200. - INSET - geometry.length);
        // A tiny thumb grows to the minimum size.
        let geometry = thumb(100., 900., 0., DEFAULT_MIN_SIZE).unwrap();
        assert_eq!(geometry.length, DEFAULT_MIN_SIZE);
        // A thumb longer than the track shrinks to it.
        let geometry = thumb(200., 2., 0., DEFAULT_MIN_SIZE).unwrap();
        assert_eq!(geometry.length, 200. - 2. * INSET);
    }

    #[test]
    fn track_click_jumps_to_the_pointer_position() {
        let geometry = thumb(200., 400., 0., DEFAULT_MIN_SIZE).unwrap();
        assert_eq!(geometry.click_position(0., 400.), Some(0.));
        assert!((geometry.click_position(100., 400.).unwrap() - 200.).abs() < 0.01);
        assert_eq!(geometry.click_position(200., 400.), Some(400.));
    }

    #[gpui::test]
    fn scrolling_reveals_only_moving_axes_and_idle_hides_them(cx: &mut gpui::TestAppContext) {
        struct Harness(ScrollHandle);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(240.)).child(
                    el_scrollbar()
                        .id("transient")
                        .height(180.)
                        .handle(self.0.clone())
                        .child(div().w(px(800.)).h(px(800.))),
                )
            }
        }
        let handle = ScrollHandle::new();
        let (_, view) = cx.add_window_view(|_, cx| {
            cx.set_reduce_motion(true);
            Harness(handle.clone())
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        let center = handle.bounds().center();
        view.simulate_mouse_move(center, None, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("scrollbar-track-v").is_none());
        let wheel = |x, y| gpui::ScrollEvent {
            position: center,
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(x), px(y))),
            modifiers: Default::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        };
        view.simulate_event(wheel(0., -3000.));
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        assert!(view.debug_bounds("scrollbar-track-v").is_some());
        assert!(view.debug_bounds("scrollbar-track-h").is_none());
        assert_eq!(bounded_offset(&handle).y, -handle.max_offset().y);
        view.executor().advance_clock(Duration::from_millis(1000));
        view.simulate_event(wheel(0., -40.)); // At the boundary: must not renew the timer.
        view.simulate_event(wheel(-50., 0.));
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        assert!(view.debug_bounds("scrollbar-track-h").is_some());
        view.executor().advance_clock(Duration::from_millis(550));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("scrollbar-track-v").is_none());
        assert!(view.debug_bounds("scrollbar-track-h").is_some());
        view.executor().advance_clock(SCROLLBAR_IDLE);
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("scrollbar-track-h").is_none());
    }

    #[gpui::test]
    fn fast_scroll_keeps_both_thumbs_inside_the_viewport(cx: &mut gpui::TestAppContext) {
        struct Harness(ScrollHandle);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(20.)).w(px(280.)).child(
                    el_scrollbar()
                        .id("fast-scroller")
                        .height(160.)
                        .always(true)
                        .handle(self.0.clone())
                        .child(div().w(px(1800.)).h(px(2400.))),
                )
            }
        }
        let handle = ScrollHandle::new();
        let (_, view) = cx.add_window_view(|_, _| Harness(handle.clone()));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let bounds = handle.bounds();
        let max = handle.max_offset();
        assert!(max.x > px(0.) && max.y > px(0.));
        for (vertical, limit, selector) in [
            (true, max.y, "scrollbar-thumb-v"),
            (false, max.x, "scrollbar-thumb-h"),
        ] {
            for direction in [-1., 1., -1.] {
                view.update(|window, cx| {
                    for speed in [0.4, 2.] {
                        let delta = limit * (direction * speed);
                        window.dispatch_event(
                            gpui::PlatformInput::Scroll(gpui::ScrollEvent {
                                position: bounds.center(),
                                delta: gpui::ScrollDelta::Pixels(if vertical {
                                    gpui::point(px(0.), delta)
                                } else {
                                    gpui::point(delta, px(0.))
                                }),
                                modifiers: Default::default(),
                                touch_phase: gpui::TouchPhase::Moved,
                                source: gpui::ScrollSource::Pointer,
                            }),
                            cx,
                        );
                    }
                    window.draw(cx).clear(cx);
                });
                let thumb = view
                    .debug_bounds(selector)
                    .expect("visible scrollbar thumb");
                assert!(
                    bounds.contains(&thumb.origin) && bounds.contains(&thumb.bottom_right()),
                    "{selector} escaped {bounds:?} after scroll {direction}: {thumb:?}"
                );
                let (start, end, near, far) = if vertical {
                    (thumb.top(), thumb.bottom(), bounds.top(), bounds.bottom())
                } else {
                    (thumb.left(), thumb.right(), bounds.left(), bounds.right())
                };
                let error = if direction > 0. {
                    start - near - px(INSET)
                } else {
                    far - end - px(INSET)
                };
                assert!(
                    error.abs() <= px(1.),
                    "{selector} missed its end: {thumb:?}"
                );
            }
        }
    }

    #[test]
    fn thumb_is_hidden_without_overflow() {
        assert!(thumb(200., 0., 0., DEFAULT_MIN_SIZE).is_none());
        assert!(thumb(0., 100., 0., DEFAULT_MIN_SIZE).is_none());
    }

    #[test]
    fn end_detection_reports_newly_reached_edges_only() {
        assert_eq!(newly_reached(0., 0., 400., 0.), None);
        assert_eq!(newly_reached(0., 100., 400., 0.), None);
        assert_eq!(newly_reached(100., 400., 400., 0.), Some(true));
        assert_eq!(newly_reached(400., 400., 400., 0.), None);
        assert_eq!(newly_reached(400., 0., 400., 0.), Some(false));
        // A positive distance widens the edge.
        assert_eq!(newly_reached(100., 390., 400., 20.), Some(true));
        assert_eq!(newly_reached(100., 370., 400., 0.), None);
    }

    #[gpui::test]
    fn scrolling_reports_offsets_and_reaching_the_end(cx: &mut gpui::TestAppContext) {
        struct Harness {
            handle: ScrollHandle,
            scrolled: Rc<RefCell<Vec<ScrollbarEvent>>>,
            ends: Rc<RefCell<Vec<ScrollbarDirection>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let handle = self.handle.clone();
                let scrolled = self.scrolled.clone();
                let ends = self.ends.clone();
                el_scrollbar()
                    .id("scroller")
                    .height(200.)
                    .handle(handle)
                    .onscroll(move |event, _, _| scrolled.borrow_mut().push(*event))
                    .onreached(0., move |direction, _, _| {
                        ends.borrow_mut().push(*direction)
                    })
                    .child(
                        div()
                            .w(px(400.))
                            .h(px(600.))
                            .bg(rgb(0xff0000))
                            .child("content"),
                    )
            }
        }
        let handle = ScrollHandle::new();
        let scrolled: Rc<RefCell<Vec<ScrollbarEvent>>> = Rc::new(RefCell::new(Vec::new()));
        let ends: Rc<RefCell<Vec<ScrollbarDirection>>> = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let handle = handle.clone();
            let scrolled = scrolled.clone();
            let ends = ends.clone();
            move |_, _| Harness {
                handle,
                scrolled,
                ends,
            }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let max = handle.max_offset();
        assert!(max.y > px(0.), "the viewport should overflow vertically");
        assert_eq!(max.x, px(0.), "the content is narrower than the viewport");

        // Scroll to the bottom in one wheel event.
        view.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(10.), px(10.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), -max.y)),
            modifiers: Default::default(),
            touch_phase: Default::default(),
            source: Default::default(),
        });
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let events = scrolled.borrow();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].scroll_top, max.y.as_f32());
        assert_eq!(*ends.borrow(), vec![ScrollbarDirection::Bottom]);
    }

    #[gpui::test]
    fn max_height_limits_the_scroll_box(cx: &mut gpui::TestAppContext) {
        // Mirrors the gallery: a scrollable main region, a centered column,
        // and a padded section box around the scrollbar. A root that only
        // clamps itself would let the content grow past the maximum here.
        struct Harness {
            handle: ScrollHandle,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().id("main").size_full().overflow_y_scroll().child(
                    div()
                        .w_full()
                        .max_w(px(760.))
                        .mx_auto()
                        .flex()
                        .flex_col()
                        .gap(px(28.))
                        .child(
                            div().border_1().child(
                                div().p(px(24.)).child(
                                    el_scrollbar()
                                        .id("scroller")
                                        .max_height(200.)
                                        .handle(self.handle.clone())
                                        .child(div().h(px(600.)).child("content")),
                                ),
                            ),
                        )
                        .child(div().h(px(40.)).child("next section")),
                )
            }
        }
        let handle = ScrollHandle::new();
        let (_, view) = cx.add_window_view({
            let handle = handle.clone();
            move |_, _| Harness { handle }
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        // The scroll box stops at the maximum height instead of growing with
        // its content and painting over the next section.
        assert_eq!(handle.bounds().size.height, px(200.));
        assert_eq!(handle.max_offset().y, px(400.));
    }

    #[gpui::test]
    fn short_content_keeps_the_box_content_sized(cx: &mut gpui::TestAppContext) {
        // The gallery max-height demo starts with five 36 px rows: the box
        // must stay at 180 px and only grow into the 200 px limit later.
        struct Harness {
            handle: ScrollHandle,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_scrollbar()
                    .id("scroller")
                    .max_height(200.)
                    .handle(self.handle.clone())
                    .child(div().h(px(180.)).child("five rows"))
            }
        }
        let handle = ScrollHandle::new();
        let (_, view) = cx.add_window_view({
            let handle = handle.clone();
            move |_, _| Harness { handle }
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        assert_eq!(handle.bounds().size.height, px(180.));
        assert_eq!(handle.max_offset().y, px(0.));
    }

    #[gpui::test]
    fn wide_content_scrolls_horizontally(cx: &mut gpui::TestAppContext) {
        struct Harness {
            handle: ScrollHandle,
            scrolled: Rc<RefCell<Vec<ScrollbarEvent>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let scrolled = self.scrolled.clone();
                el_scrollbar()
                    .id("scroller")
                    .height(160.)
                    .handle(self.handle.clone())
                    .onscroll(move |event, _, _| scrolled.borrow_mut().push(*event))
                    .child(div().w(px(3000.)).h(px(120.)).child("wide"))
            }
        }
        let handle = ScrollHandle::new();
        let scrolled: Rc<RefCell<Vec<ScrollbarEvent>>> = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let handle = handle.clone();
            let scrolled = scrolled.clone();
            move |_, _| Harness { handle, scrolled }
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        let max = handle.max_offset();
        assert!(max.x > px(0.), "wide content should overflow horizontally");
        assert_eq!(
            max.y,
            px(0.),
            "short content should not overflow vertically"
        );
        // A horizontal wheel delta scrolls the viewport and reports it.
        view.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(10.), px(10.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(-max.x, px(0.))),
            modifiers: Default::default(),
            touch_phase: Default::default(),
            source: Default::default(),
        });
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let events = scrolled.borrow();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].scroll_left, max.x.as_f32());
        assert_eq!(events[0].scroll_top, 0.);
    }

    #[gpui::test]
    fn scrolling_does_not_render_child_view_content(cx: &mut gpui::TestAppContext) {
        struct Rows {
            renders: Rc<std::cell::Cell<usize>>,
        }
        impl gpui::Render for Rows {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                self.renders.set(self.renders.get() + 1);
                div()
                    .w_full()
                    .h(px(600.))
                    .bg(rgb(0xffffff))
                    .bg(rgb(0xffffff))
            }
        }
        struct Harness {
            handle: ScrollHandle,
            rows: Entity<Rows>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().bg(rgb(0xffffff)).child(
                    el_scrollbar()
                        .id("child-content")
                        .height(200.)
                        .handle(self.handle.clone())
                        .child(self.rows.clone()),
                )
            }
        }
        let handle = ScrollHandle::new();
        let renders = Rc::new(std::cell::Cell::new(0));
        let rows = cx.update({
            let renders = renders.clone();
            move |cx| cx.new(|_| Rows { renders })
        });
        let (_, view) = cx.add_window_view({
            let handle = handle.clone();
            let rows = rows.clone();
            move |_, _| Harness { handle, rows }
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        let mut counts = Vec::new();
        for _ in 0..6 {
            view.update(|window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::Scroll(gpui::ScrollEvent {
                        position: gpui::point(px(10.), px(10.)),
                        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-20.))),
                        modifiers: Default::default(),
                        touch_phase: Default::default(),
                        source: Default::default(),
                    }),
                    cx,
                );
                window.draw(cx).clear(cx);
            });
            view.run_until_parked();
            counts.push(renders.get());
        }
        assert!(
            handle.offset().y < px(0.),
            "the wheel must move the viewport"
        );
        assert_eq!(
            counts[1], counts[5],
            "child content stays in the promoted scroll layer"
        );
    }

    #[gpui::test]
    fn child_view_resize_updates_the_scroll_range(cx: &mut gpui::TestAppContext) {
        struct Rows {
            height: Rc<std::cell::Cell<f32>>,
        }
        impl gpui::Render for Rows {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w_full().h(px(self.height.get()))
            }
        }
        struct Harness {
            handle: ScrollHandle,
            rows: Entity<Rows>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_scrollbar()
                    .id("resizable")
                    .height(200.)
                    .handle(self.handle.clone())
                    .child(self.rows.clone())
            }
        }
        let handle = ScrollHandle::new();
        let height = Rc::new(std::cell::Cell::new(100.));
        let rows = cx.update({
            let height = height.clone();
            move |cx| cx.new(|_| Rows { height })
        });
        let (harness, view) = cx.add_window_view({
            let handle = handle.clone();
            let rows = rows.clone();
            move |_, _| Harness { handle, rows }
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        assert_eq!(handle.max_offset().y, px(0.));
        height.set(600.);
        let rows_for_update = rows.clone();
        // The viewport must relayout before it can publish the new content
        // bounds; a child entity notification alone does not re-render its
        // owner in the current GPUI layout model.
        view.update(move |_, cx| {
            rows_for_update.update(cx, |_, cx| cx.notify());
            cx.notify(harness.entity_id());
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        assert_eq!(handle.max_offset().y, px(400.));
    }

    #[gpui::test]
    fn hovering_shows_the_thumb(cx: &mut gpui::TestAppContext) {
        struct Harness {
            handle: ScrollHandle,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_scrollbar()
                    .id("scroller")
                    .height(200.)
                    .handle(self.handle.clone())
                    .child(div().h(px(600.)).child("content"))
            }
        }
        let handle = ScrollHandle::new();
        let (_, view) = cx.add_window_view({
            let handle = handle.clone();
            move |_, _| Harness { handle }
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        // Hovering the viewport renders the thumb, which can then be dragged.
        view.simulate_mouse_move(
            handle.bounds().top_right() + gpui::point(px(-5.), px(20.)),
            None,
            Default::default(),
        );
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        let viewport = handle.bounds().size;
        let max = handle.max_offset();
        let geometry = thumb(
            viewport.height.as_f32(),
            max.y.as_f32(),
            0.,
            DEFAULT_MIN_SIZE,
        )
        .unwrap();
        let thumb_center = gpui::point(
            px(viewport.width.as_f32() - INSET - BAR / 2.),
            px(geometry.position + geometry.length / 2.),
        );
        view.simulate_mouse_down(thumb_center, gpui::MouseButton::Left, Default::default());
        view.simulate_mouse_move(
            thumb_center + gpui::point(px(0.), px(30.)),
            Some(MouseButton::Left),
            Default::default(),
        );
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            scrolled_position(&handle).y > 0.,
            "the hovered thumb should be draggable"
        );
    }

    #[gpui::test]
    fn dragging_the_thumb_moves_the_viewport(cx: &mut gpui::TestAppContext) {
        struct Harness {
            handle: ScrollHandle,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_scrollbar()
                    .id("scroller")
                    .height(200.)
                    .always(true)
                    .handle(self.handle.clone())
                    .child(div().w(px(400.)).h(px(600.)).child("content"))
            }
        }
        let handle = ScrollHandle::new();
        let (_, view) = cx.add_window_view({
            let handle = handle.clone();
            move |_, _| Harness { handle }
        });
        // Two draws let the sync canvas publish the geometry and render the
        // thumb from it.
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        let viewport = handle.bounds().size;
        let max = handle.max_offset();
        let geometry = thumb(
            viewport.height.as_f32(),
            max.y.as_f32(),
            0.,
            DEFAULT_MIN_SIZE,
        )
        .unwrap();
        let thumb_center = gpui::point(
            px(viewport.width.as_f32() - INSET - BAR / 2.),
            px(geometry.position + geometry.length / 2.),
        );
        view.simulate_mouse_down(thumb_center, gpui::MouseButton::Left, Default::default());
        view.simulate_mouse_move(
            thumb_center + gpui::point(px(0.), px(30.)),
            Some(MouseButton::Left),
            Default::default(),
        );
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let position = scrolled_position(&handle);
        assert!(position.y > 0., "dragging the thumb should scroll down");
        // The thumb follows the pointer: 30 px of travel is worth
        // 30 * max / travel px of content.
        let track = viewport.height.as_f32() - 2. * INSET;
        let expected = 30. * max.y.as_f32() / (track - geometry.length);
        assert!(
            (position.y - expected).abs() < 0.5,
            "{} vs {expected}",
            position.y
        );
        let outside = handle.bounds().bottom_right() + gpui::point(px(30.), px(20.));
        view.simulate_mouse_move(outside, Some(MouseButton::Left), Default::default());
        assert_eq!(
            bounded_offset(&handle).y,
            -max.y,
            "drag follows the pointer outside the viewport"
        );
        view.simulate_mouse_up(outside, MouseButton::Left, Default::default());
        view.simulate_mouse_move(thumb_center, Some(MouseButton::Left), Default::default());
        assert_eq!(
            bounded_offset(&handle).y,
            -max.y,
            "a later press cannot resume the completed drag"
        );
    }

    #[gpui::test]
    fn clicking_the_track_jumps_to_the_pointer(cx: &mut gpui::TestAppContext) {
        struct Harness {
            handle: ScrollHandle,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_scrollbar()
                    .id("scroller")
                    .height(200.)
                    .always(true)
                    .handle(self.handle.clone())
                    .child(div().flex_none().w(px(2000.)).h(px(600.)).child("content"))
            }
        }
        let handle = ScrollHandle::new();
        let (_, view) = cx.add_window_view({
            let handle = handle.clone();
            move |_, _| Harness { handle }
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        let viewport = handle.bounds().size;
        let max = handle.max_offset();
        let geometry = thumb(
            viewport.height.as_f32(),
            max.y.as_f32(),
            0.,
            DEFAULT_MIN_SIZE,
        )
        .unwrap();
        let track = view
            .debug_bounds("scrollbar-track-v")
            .expect("track should be laid out");
        let background = view
            .debug_bounds("scrollbar-track-background-v")
            .expect("track background should be laid out");
        assert_eq!(background.size.height, viewport.height - px(2. * INSET));
        assert_eq!(background.size.width, px(BAR));
        let horizontal_background = view
            .debug_bounds("scrollbar-track-background-h")
            .expect("horizontal track background should be laid out");
        assert_eq!(
            horizontal_background.size.width,
            viewport.width - px(2. * INSET)
        );
        assert_eq!(horizontal_background.size.height, px(BAR));
        let click = gpui::point(
            track.origin.x + track.size.width / 2.,
            track.origin.y + track.size.height * 0.75,
        );
        let axis_position = f32::from(click.y - handle.bounds().origin.y);
        view.simulate_mouse_move(click, None, Default::default());
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_mouse_down(click, gpui::MouseButton::Left, Default::default());
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let position = scrolled_position(&handle).y;
        let expected = geometry
            .click_position(axis_position, max.y.as_f32())
            .unwrap();
        assert!(
            (position - expected).abs() < 0.5,
            "{position} vs {expected}"
        );
    }

    #[gpui::test]
    fn overlay_axis_limits_chrome_without_limiting_host_scroll(cx: &mut gpui::TestAppContext) {
        struct Harness(ScrollHandle);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_scrollbar()
                    .id("vertical-overlay")
                    .axis(Axis::Vertical)
                    .always(true)
                    .decorate(
                        div()
                            .id("two-axis-host")
                            .w(px(240.))
                            .h(px(180.))
                            .overflow_scroll()
                            .track_scroll(&self.0)
                            .child(div().w(px(500.)).h(px(500.))),
                        self.0.clone(),
                    )
            }
        }
        let handle = ScrollHandle::new();
        let (_, view) = cx.add_window_view(|_, cx| {
            cx.set_reduce_motion(true);
            Harness(handle.clone())
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        assert!(handle.max_offset().x > px(0.) && handle.max_offset().y > px(0.));
        assert!(view.debug_bounds("scrollbar-thumb-v").is_some());
        assert!(view.debug_bounds("scrollbar-region-h").is_none());
    }

    #[gpui::test]
    fn overlay_reports_only_pointer_scrolling_without_owning_the_viewport(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Harness {
            handle: ScrollHandle,
            events: Rc<std::cell::Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let events = self.events.clone();
                div()
                    .relative()
                    .w(px(300.))
                    .h(px(200.))
                    .child(
                        div()
                            .id("host")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.handle)
                            .child(div().h(px(600.))),
                    )
                    .child(
                        div().absolute().inset_0().child(
                            el_scrollbar()
                                .id("overlay")
                                .always(true)
                                .overlay(self.handle.clone())
                                .onscroll(move |_, _, _| events.set(events.get() + 1)),
                        ),
                    )
            }
        }
        let handle = ScrollHandle::new();
        let events = Rc::new(std::cell::Cell::new(0));
        let (_, view) = cx.add_window_view({
            let handle = handle.clone();
            let events = events.clone();
            move |_, _| Harness { handle, events }
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        assert_eq!(handle.max_offset().y, px(400.));
        handle.set_offset(gpui::point(px(0.), px(-30.)));
        view.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        assert_eq!(events.get(), 0);
        let track = view
            .debug_bounds("scrollbar-track-v")
            .expect("host has an overlay track");
        let click = gpui::point(track.center().x, track.origin.y + track.size.height * 0.75);
        view.simulate_mouse_move(click, None, Default::default());
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_mouse_down(click, MouseButton::Left, Default::default());
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            handle.offset().y < px(-30.),
            "track={track:?}, handle={:?}, offset={:?}",
            handle.bounds(),
            handle.offset()
        );
        assert_eq!(events.get(), 1);
    }

    #[test]
    fn keyboard_commands_respect_axes_and_bounds() {
        let max = Point::new(px(300.), px(200.));
        let viewport = Size::new(px(100.), px(120.));
        let origin = Point::new(px(0.), px(0.));
        assert_eq!(
            scroll_from_key(origin, max, viewport, "down"),
            Some(Point::new(px(0.), px(-KEY_STEP)))
        );
        assert_eq!(
            scroll_from_key(origin, max, viewport, "right"),
            Some(Point::new(px(-KEY_STEP), px(0.)))
        );
        assert_eq!(
            scroll_from_key(Point::new(px(0.), px(-KEY_STEP)), max, viewport, "pageup"),
            Some(Point::new(px(0.), px(0.)))
        );
        assert_eq!(
            scroll_from_key(origin, max, viewport, "end"),
            Some(Point::new(px(-300.), px(-200.)))
        );
        assert_eq!(
            scroll_from_key(Point::new(px(-300.), px(-200.)), max, viewport, "home"),
            Some(origin)
        );
        // An axis with no overflow does not consume that axis's keys.
        assert_eq!(
            scroll_from_key(origin, Point::new(px(0.), px(0.)), viewport, "down"),
            None
        );
        assert_eq!(
            scroll_from_key(origin, Point::new(px(300.), px(0.)), viewport, "down"),
            None
        );
    }

    #[gpui::test]
    fn keyboard_scrolls_the_focused_viewport(cx: &mut gpui::TestAppContext) {
        struct Harness {
            handle: ScrollHandle,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().id("keyboard-root").tab_group().size_full().child(
                    div().w(px(200.)).h(px(120.)).child(
                        el_scrollbar()
                            .id("keyboard-scroll")
                            .height(120.)
                            .handle(self.handle.clone())
                            .child(
                                div()
                                    .w(px(800.))
                                    .h(px(600.))
                                    .bg(rgb(0xff0000))
                                    .child("content"),
                            ),
                    ),
                )
            }
        }
        let handle = ScrollHandle::new();
        let (_, view) = cx.add_window_view({
            let handle = handle.clone();
            move |_, _| Harness { handle }
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        }
        assert!(handle.max_offset().y > px(0.));
        assert!(handle.max_offset().x > px(0.));

        view.update(|window, cx| {
            window.focus_next(cx);
            window.draw(cx).clear(cx);
        });
        view.simulate_keystrokes("down");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(handle.offset().y, px(-KEY_STEP));

        view.simulate_keystrokes("right");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(handle.offset().x, px(-KEY_STEP));

        view.simulate_keystrokes("end");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            handle.offset(),
            gpui::point(-handle.max_offset().x, -handle.max_offset().y)
        );

        view.simulate_keystrokes("home");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(handle.offset(), gpui::point(px(0.), px(0.)));
    }
}

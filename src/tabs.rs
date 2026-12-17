//! Element Plus Tabs.
//!
//! Follows `tabs.md`, `tabs.tsx`, `tab-pane.ts`, and Theme Chalk `tabs.scss`:
//! line/card/border-card/pill styles, four positions, stretch, controlled or
//! default selection, synchronous before-leave, keyboard navigation,
//! closable/addable/editable tabs, an animated active bar over a full-width
//! track, animated horizontal overflow navigation, and lazy panes.

use std::{collections::HashSet, rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, Bounds, ElementId, Entity, FocusHandle, Hsla, IntoElement, Pixels, RenderOnce,
    ScrollHandle, SharedString, Window, canvas, div, point, prelude::*, px, rgb,
};

use crate::{Locale, Theme, el_component_icon};

/// Desktop tab metrics, aligned with the 32 px default control height used by
/// buttons and inputs. Web tabs at 40 px read as oversized on desktop.
const TAB_HEIGHT: f32 = 32.;
const TAB_PILL_HEIGHT: f32 = 28.;
const TAB_PADDING_X: f32 = 16.;
const TAB_HEADER_GAP: f32 = 12.;
const TAB_BORDER_CARD_PADDING: f32 = 12.;

/// Rounds only the corners on the outer edge of a tab strip.
fn round_outer_corners(
    el: gpui::Stateful<gpui::Div>,
    index: usize,
    last_index: usize,
    position: TabsPosition,
) -> gpui::Stateful<gpui::Div> {
    match position {
        TabsPosition::Top => el
            .when(index == 0, |el| el.rounded_tl(px(5.)))
            .when(index == last_index, |el| el.rounded_tr(px(5.))),
        TabsPosition::Bottom => el
            .when(index == 0, |el| el.rounded_bl(px(5.)))
            .when(index == last_index, |el| el.rounded_br(px(5.))),
        TabsPosition::Left => el
            .when(index == 0, |el| el.rounded_tl(px(5.)))
            .when(index == last_index, |el| el.rounded_bl(px(5.))),
        TabsPosition::Right => el
            .when(index == 0, |el| el.rounded_tr(px(5.)))
            .when(index == last_index, |el| el.rounded_br(px(5.))),
    }
}

struct TabScrollButton {
    id: ElementId,
    debug: &'static str,
    icon: &'static str,
    label: &'static str,
    enabled: bool,
    forward: bool,
    scroll: ScrollHandle,
    state: Entity<TabsState>,
    text: Hsla,
    hover_background: Hsla,
    radius: f32,
}

fn tab_scroll_button(button: TabScrollButton) -> impl IntoElement {
    let TabScrollButton {
        id,
        debug,
        icon,
        label,
        enabled,
        forward,
        scroll,
        state,
        text,
        hover_background,
        radius,
    } = button;
    let mut element = div()
        .id(id)
        .debug_selector(move || debug.into())
        .flex_shrink_0()
        .w(px(24.))
        .h(px(TAB_HEIGHT))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius))
        .text_color(text)
        .role(gpui::Role::Button)
        .aria_label(label);
    if enabled {
        element = element
            .focusable()
            .tab_stop(true)
            .hover(move |style| style.bg(hover_background))
            .on_click(move |_, window, cx| {
                let viewport = scroll.bounds().size.width;
                let offset = scroll.offset();
                let max = scroll.max_offset().x;
                let page = (viewport * 0.8).max(px(40.));
                let current = state.read(cx).scroll_anim.map_or(offset.x, |anim| anim.to);
                let x = if forward {
                    (current - page).max(-max)
                } else {
                    (current + page).min(px(0.))
                };
                start_scroll_animation(&state, &scroll, x, window, cx);
                cx.stop_propagation();
            });
    } else {
        element = element.opacity(0.35);
    }
    element.child(el_component_icon(icon).size(16.))
}

/// A tab name, matching Element Plus string/number pane names.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum TabValue {
    String(SharedString),
    Number(i64),
}

impl From<&str> for TabValue {
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<String> for TabValue {
    fn from(value: String) -> Self {
        Self::String(value.into())
    }
}

impl From<SharedString> for TabValue {
    fn from(value: SharedString) -> Self {
        Self::String(value)
    }
}

impl From<i32> for TabValue {
    fn from(value: i32) -> Self {
        Self::Number(value as i64)
    }
}

impl From<i64> for TabValue {
    fn from(value: i64) -> Self {
        Self::Number(value)
    }
}

impl From<usize> for TabValue {
    fn from(value: usize) -> Self {
        Self::Number(value as i64)
    }
}

/// Tabs visual treatment.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TabsType {
    /// Underlined tabs over a full-width rule.
    #[default]
    Default,
    /// An enclosed card strip with a rounded fill behind the selected tab.
    Card,
    /// A bordered surface whose selected tab fuses with the pane below it.
    BorderCard,
    /// A compact capsule selection inside a muted rounded track.
    Pill,
}

/// Tabs header position.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TabsPosition {
    #[default]
    Top,
    Right,
    Bottom,
    Left,
}

impl TabsPosition {
    fn vertical(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

/// One tab pane.
pub struct TabPane {
    name: TabValue,
    label: SharedString,
    content: AnyElement,
    disabled: bool,
    closable: Option<bool>,
    lazy: bool,
}

impl TabPane {
    pub fn new(name: impl Into<TabValue>, label: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            content: div().into_any_element(),
            disabled: false,
            closable: None,
            lazy: false,
        }
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = Some(closable);
        self
    }

    pub fn lazy(mut self, lazy: bool) -> Self {
        self.lazy = lazy;
        self
    }
}

type BeforeLeave = Rc<dyn Fn(TabValue, TabValue) -> bool>;
type TabHandler = Rc<dyn Fn(TabValue, &mut Window, &mut App)>;
type ChangeHandler = Rc<dyn Fn(TabValue, &mut App)>;
type AddHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// An Element Plus tabs component.
#[derive(IntoElement)]
#[must_use]
pub struct Tabs {
    id: ElementId,
    panes: Vec<TabPane>,
    active: Option<TabValue>,
    default_value: Option<TabValue>,
    kind: TabsType,
    position: TabsPosition,
    stretch: bool,
    closable: bool,
    addable: bool,
    editable: bool,
    /// Render only the tab strip. Use this when the host owns the panel body
    /// below a shared header, such as a configuration dialog.
    header_only: bool,
    item_height: Option<f32>,
    item_text_size: Option<f32>,
    item_font_weight: Option<gpui::FontWeight>,
    header_gap: Option<f32>,
    show_track: bool,
    active_color: Option<Hsla>,
    inactive_color: Option<Hsla>,
    active_background: Option<Hsla>,
    header_background: Option<Hsla>,
    content_background: Option<Hsla>,
    border_color: Option<Hsla>,
    before_leave: Option<BeforeLeave>,
    ontabclick: Option<TabHandler>,
    onchange: Option<ChangeHandler>,
    onremove: Option<TabHandler>,
    onadd: Option<AddHandler>,
}

/// Creates empty tabs and adds panes with [`Tabs::pane`].
#[track_caller]
pub fn el_tabs() -> Tabs {
    Tabs::new()
}

impl Default for Tabs {
    fn default() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            panes: Vec::new(),
            active: None,
            default_value: None,
            kind: TabsType::Default,
            position: TabsPosition::Top,
            stretch: false,
            closable: false,
            addable: false,
            editable: false,
            header_only: false,
            item_height: None,
            item_text_size: None,
            item_font_weight: None,
            header_gap: None,
            show_track: true,
            active_color: None,
            inactive_color: None,
            active_background: None,
            header_background: None,
            content_background: None,
            border_color: None,
            before_leave: None,
            ontabclick: None,
            onchange: None,
            onremove: None,
            onadd: None,
        }
    }
}

impl Tabs {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn pane(mut self, pane: TabPane) -> Self {
        self.panes.push(pane);
        self
    }

    pub fn active(mut self, value: impl Into<TabValue>) -> Self {
        self.active = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<TabValue>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn kind(mut self, kind: TabsType) -> Self {
        self.kind = kind;
        self
    }

    pub fn position(mut self, position: TabsPosition) -> Self {
        self.position = position;
        self
    }

    pub fn stretch(mut self, stretch: bool) -> Self {
        self.stretch = stretch;
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn addable(mut self, addable: bool) -> Self {
        self.addable = addable;
        self
    }

    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// Render only the tab strip and let the host place the panel body.
    pub fn header_only(mut self, header_only: bool) -> Self {
        self.header_only = header_only;
        self
    }

    /// Overrides the tab item height. Non-positive values restore the kind's
    /// default height.
    pub fn item_height(mut self, height: f32) -> Self {
        self.item_height = (height.is_finite() && height > 0.).then_some(height);
        self
    }

    /// Overrides the tab item font size. Non-positive values restore 14 LP.
    pub fn item_text_size(mut self, size: f32) -> Self {
        self.item_text_size = (size.is_finite() && size > 0.).then_some(size);
        self
    }

    /// Overrides the tab item font weight.
    pub fn item_font_weight(mut self, weight: gpui::FontWeight) -> Self {
        self.item_font_weight = Some(weight);
        self
    }

    /// Hides the 2 LP line under default tabs, for hosts that draw their own
    /// header border.
    pub fn show_track(mut self, show: bool) -> Self {
        self.show_track = show;
        self
    }

    /// Overrides the gap between the tab strip and its body. The default is
    /// 12 LP for line tabs; card variants keep their own inset.
    pub fn header_gap(mut self, gap: f32) -> Self {
        self.header_gap = Some(gap.max(0.));
        self
    }

    /// Overrides the active tab text, indicator, and hover color.
    pub fn active_color(mut self, color: impl Into<Hsla>) -> Self {
        self.active_color = Some(color.into());
        self
    }

    /// Overrides inactive tab text. Disabled tabs keep the theme's disabled
    /// text color.
    pub fn inactive_color(mut self, color: impl Into<Hsla>) -> Self {
        self.inactive_color = Some(color.into());
        self
    }

    /// Overrides the selected tab surface for [`TabsType::Card`],
    /// [`TabsType::BorderCard`], and [`TabsType::Pill`].
    pub fn active_background(mut self, color: impl Into<Hsla>) -> Self {
        self.active_background = Some(color.into());
        self
    }

    /// Overrides the tab-strip/header surface for card and pill styles.
    pub fn header_background(mut self, color: impl Into<Hsla>) -> Self {
        self.header_background = Some(color.into());
        self
    }

    /// Overrides the pane surface behind tab content. [`TabsType::BorderCard`]
    /// also uses it for its container and selected tab unless
    /// [`Tabs::active_background`] is set.
    pub fn content_background(mut self, color: impl Into<Hsla>) -> Self {
        self.content_background = Some(color.into());
        self
    }

    /// Overrides tab separators, the line-tab track, and the
    /// [`TabsType::BorderCard`] container border.
    pub fn border_color(mut self, color: impl Into<Hsla>) -> Self {
        self.border_color = Some(color.into());
        self
    }

    pub fn before_leave(mut self, handler: impl Fn(TabValue, TabValue) -> bool + 'static) -> Self {
        self.before_leave = Some(Rc::new(handler));
        self
    }

    pub fn ontabclick(
        mut self,
        handler: impl Fn(TabValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.ontabclick = Some(Rc::new(handler));
        self
    }

    pub fn onchange(mut self, handler: impl Fn(TabValue, &mut App) + 'static) -> Self {
        self.onchange = Some(Rc::new(handler));
        self
    }

    pub fn onremove(mut self, handler: impl Fn(TabValue, &mut Window, &mut App) + 'static) -> Self {
        self.onremove = Some(Rc::new(handler));
        self
    }

    pub fn onadd(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onadd = Some(Rc::new(handler));
        self
    }
}

/// Element Plus' 0.3 s active-indicator transition.
const ACTIVE_BAR_SECS: f64 = 0.3;
/// Desktop tab-strip scroll transition.
const TAB_SCROLL_SECS: f64 = 0.25;

/// A sampled active-indicator transition. The indicator interpolates its
/// offset and length, so switching from a tab on the left to one on the right
/// sweeps the underline across the strip instead of jumping.
#[derive(Clone)]
struct ActiveBar {
    from_origin: Pixels,
    from_size: Pixels,
    to_origin: Pixels,
    to_size: Pixels,
    started: f64,
    target: TabValue,
}

impl ActiveBar {
    fn sample(&self, now: f64, reduced: bool) -> (Pixels, Pixels, bool) {
        let progress = if reduced {
            1.
        } else {
            ((now - self.started) / ACTIVE_BAR_SECS).clamp(0., 1.) as f32
        };
        let eased = crate::motion::ease_in_out(progress);
        (
            self.from_origin + (self.to_origin - self.from_origin) * eased,
            self.from_size + (self.to_size - self.from_size) * eased,
            progress >= 1.,
        )
    }
}

#[derive(Default)]
struct TabsState {
    active: Option<TabValue>,
    visited: HashSet<TabValue>,
    /// One focus handle per tab, so the active tab is the single tab stop and
    /// arrow navigation can move focus with the selection.
    focus: std::collections::HashMap<TabValue, FocusHandle>,
    /// Last measured tab bounds, for keeping the active tab visible.
    bounds: std::collections::HashMap<TabValue, Bounds<Pixels>>,
    scroll: ScrollHandle,
    /// Whether the horizontal tab strip needs scroll buttons.
    overflow: bool,
    /// Last measured viewport width of the horizontal tab strip.
    viewport: Pixels,
    /// Last measured content width of the horizontal tab strip.
    nav_width: Pixels,
    /// Active tab already revealed, so manual scrolling is not undone.
    scrolled_active: Option<TabValue>,
    /// Measured position of the scrollable tab strip, used to place the active
    /// indicator in strip coordinates.
    nav_bounds: Option<Bounds<Pixels>>,
    /// Current active-indicator transition.
    active_bar: Option<ActiveBar>,
    /// Tab selected before the current one, used to reveal the next tab in the
    /// direction of travel.
    previous_active: Option<TabValue>,
    /// In-flight horizontal strip scroll.
    scroll_anim: Option<ScrollAnimation>,
    /// Pane order from the previous render, used to re-anchor an uncontrolled
    /// active tab to its neighbor after the host removes that pane.
    pane_order: Vec<TabValue>,
}

#[derive(Clone, Copy)]
struct ScrollAnimation {
    from: Pixels,
    to: Pixels,
    started: f64,
}

impl ScrollAnimation {
    fn sample(&self, now: f64, reduced: bool) -> (Pixels, bool) {
        let progress = if reduced {
            1.
        } else {
            ((now - self.started) / TAB_SCROLL_SECS).clamp(0., 1.) as f32
        };
        let eased = crate::motion::ease_in_out(progress);
        (self.from + (self.to - self.from) * eased, progress >= 1.)
    }
}

fn start_scroll_animation(
    state: &Entity<TabsState>,
    scroll: &ScrollHandle,
    target: Pixels,
    window: &mut Window,
    cx: &mut App,
) {
    let offset = scroll.offset();
    let max = scroll.max_offset().x;
    let target = target.clamp(-max, px(0.));
    if (target - offset.x).abs() < px(0.5) {
        state.update(cx, |state, _| state.scroll_anim = None);
        return;
    }
    if Theme::motion_reduced(cx) {
        scroll.set_offset(point(target, offset.y));
        state.update(cx, |state, _| state.scroll_anim = None);
        window.refresh();
        return;
    }
    state.update(cx, |state, _| {
        state.scroll_anim = Some(ScrollAnimation {
            from: offset.x,
            to: target,
            started: crate::motion::elapsed(),
        });
    });
    window.refresh();
}

fn step_scroll_animation(
    state: &Entity<TabsState>,
    scroll: &ScrollHandle,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(animation) = state.read(cx).scroll_anim else {
        return;
    };
    let (x, finished) = animation.sample(crate::motion::elapsed(), Theme::motion_reduced(cx));
    let offset = scroll.offset();
    let x = x.clamp(-scroll.max_offset().x, px(0.));
    scroll.set_offset(point(x, offset.y));
    if finished {
        state.update(cx, |state, _| state.scroll_anim = None);
        window.refresh();
    } else {
        window.request_animation_frame();
    }
}

/// Picks the next enabled pane in the previous strip order, then the previous
/// one, when an uncontrolled active pane disappears. Newly inserted panes not
/// present in the previous order still count as a fallback.
fn nearest_available_pane(
    previous_order: &[TabValue],
    panes: &[TabPane],
    removed: &TabValue,
) -> Option<TabValue> {
    let is_available = |name: &TabValue| {
        panes
            .iter()
            .find(|pane| &pane.name == name)
            .is_some_and(|pane| !pane.disabled)
    };
    if let Some(index) = previous_order.iter().position(|name| name == removed) {
        let after = previous_order.get(index + 1..).unwrap_or_default();
        let before = previous_order.get(..index).unwrap_or_default();
        if let Some(next) = after
            .iter()
            .chain(before.iter().rev())
            .find(|name| is_available(name))
        {
            return Some((*next).clone());
        }
    }
    panes
        .iter()
        .find(|pane| !pane.disabled)
        .map(|pane| pane.name.clone())
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| TabsState::default());
        let pane_order: Vec<TabValue> = self.panes.iter().map(|pane| pane.name.clone()).collect();
        let live: HashSet<TabValue> = pane_order.iter().cloned().collect();
        state.update(cx, |state, cx| {
            for pane in &self.panes {
                state
                    .focus
                    .entry(pane.name.clone())
                    .or_insert_with(|| cx.focus_handle());
            }
        });
        if state.read(cx).active.is_none() {
            let initial = self
                .active
                .clone()
                .or_else(|| self.default_value.clone())
                .or_else(|| self.panes.first().map(|pane| pane.name.clone()))
                .unwrap_or(TabValue::Number(0));
            state.update(cx, |state, _| state.active = Some(initial));
        }
        if let Some(active) = self.active.clone()
            && state.read(cx).active.as_ref() != Some(&active)
        {
            let removed = state
                .read(cx)
                .active
                .clone()
                .filter(|name| !live.contains(name));
            let removed_had_focus = removed.as_ref().is_some_and(|removed| {
                state
                    .read(cx)
                    .focus
                    .get(removed)
                    .is_some_and(|focus| focus.is_focused(window))
            });
            let focus = state
                .read(cx)
                .focus
                .get(&active)
                .filter(|_| live.contains(&active))
                .cloned();
            state.update(cx, |state, _| {
                state.previous_active = state.active.clone();
                state.active = Some(active);
            });
            if removed_had_focus && let Some(focus) = focus {
                // The host still owns the controlled value; focus only follows
                // its choice when the keyboard close removed the old tab.
                focus.focus(window, cx);
            }
        }
        if self.active.is_none()
            && let Some(removed) = state
                .read(cx)
                .active
                .clone()
                .filter(|name| !live.contains(name))
        {
            // An uncontrolled selection owns its own active tab, so keep it
            // valid when the host removes the active pane. A controlled value
            // remains the host's decision even if it no longer exists.
            let previous_order = state.read(cx).pane_order.clone();
            if let Some(active) = nearest_available_pane(&previous_order, &self.panes, &removed) {
                let removed_had_focus = state
                    .read(cx)
                    .focus
                    .get(&removed)
                    .is_some_and(|focus| focus.is_focused(window));
                let focus = state.read(cx).focus.get(&active).cloned();
                state.update(cx, |state, _| {
                    state.previous_active = None;
                    state.active = Some(active.clone());
                    state.visited.insert(active);
                    state.scrolled_active = None;
                });
                if removed_had_focus && let Some(focus) = focus {
                    // The keyboard close originated on the removed tab; move
                    // the single tab stop to the replacement so arrows and
                    // Delete keep working without a pointer.
                    focus.focus(window, cx);
                }
            }
        }
        state.update(cx, |state, _| state.pane_order = pane_order);
        let current = state
            .read(cx)
            .active
            .clone()
            .or_else(|| self.panes.first().map(|pane| pane.name.clone()))
            .unwrap_or(TabValue::Number(0));
        state.update(cx, |state, _| {
            state.visited.insert(current.clone());
        });
        state.update(cx, |state, _| {
            state.bounds.retain(|name, _| live.contains(name));
        });
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let colors = theme.colors();
        let mac_inactive = cfg!(target_os = "macos") && !window.is_window_active();
        let accent: Hsla = if mac_inactive {
            colors.inactive_accent
        } else {
            self.active_color.unwrap_or(colors.brand)
        };
        let active_text: Hsla = if mac_inactive {
            colors.inactive_on_accent
        } else {
            accent
        };
        let inactive_text: Hsla = self.inactive_color.unwrap_or(colors.text_primary);
        let focus_color = colors.focus;
        let content_background: Hsla = self.content_background.unwrap_or(colors.surface_overlay);
        let standalone_content_background = if self.kind == TabsType::BorderCard {
            None
        } else {
            self.content_background
        };
        let active_background: Hsla = if mac_inactive {
            colors.surface_muted
        } else {
            self.active_background.unwrap_or_else(|| match self.kind {
                TabsType::Card => colors.surface_muted,
                TabsType::BorderCard => content_background,
                TabsType::Pill => colors.surface_overlay,
                TabsType::Default => gpui::transparent_black(),
            })
        };
        let header_background: Hsla = self.header_background.unwrap_or(colors.surface_muted);
        let border: Hsla = self.border_color.unwrap_or(colors.border_light);
        let container_border: Hsla = self.border_color.unwrap_or(colors.border);
        let panes: Vec<_> = self
            .panes
            .iter()
            .map(|pane| (pane.name.clone(), pane.disabled))
            .collect();
        let active_index = panes
            .iter()
            .position(|(name, _)| *name == current)
            .unwrap_or(0);
        let last_index = panes.len().saturating_sub(1);
        let previous_index = state
            .read(cx)
            .previous_active
            .as_ref()
            .and_then(|previous| panes.iter().position(|(name, _)| name == previous));
        let reveal_name = match previous_index {
            Some(previous) if previous < active_index => {
                panes.get(active_index + 1).map(|(name, _)| name.clone())
            }
            Some(previous) if previous > active_index && active_index > 0 => {
                panes.get(active_index - 1).map(|(name, _)| name.clone())
            }
            _ => None,
        };
        let before_leave = self.before_leave.clone();
        let onchange = self.onchange.clone();
        let activate_state = state.clone();
        let activate_panes = panes.clone();
        let activate = Rc::new(move |index: usize, window: &mut Window, cx: &mut App| {
            let Some((name, disabled)) = activate_panes.get(index) else {
                return;
            };
            if *disabled {
                return;
            }
            let old = activate_state
                .read(cx)
                .active
                .clone()
                .unwrap_or(TabValue::Number(0));
            if let Some(handler) = before_leave.clone()
                && !handler(name.clone(), old.clone())
            {
                return;
            }
            if old != *name {
                activate_state.update(cx, |state, _| {
                    state.previous_active = Some(old.clone());
                    state.active = Some(name.clone());
                    state.visited.insert(name.clone());
                });
                if let Some(focus) = activate_state.read(cx).focus.get(name).cloned() {
                    focus.focus(window, cx);
                }
                if let Some(handler) = onchange.clone() {
                    handler(name.clone(), cx);
                }
                window.refresh();
            }
        });
        let vertical = self.position.vertical();
        let editable = self.editable;
        let addable = self.addable || editable;
        let globally_closable = self.closable || editable;
        let mut nav = div()
            .id(ElementId::NamedChild(
                Arc::new(self.id.clone()),
                "nav".into(),
            ))
            .debug_selector(|| "tabs-nav".into())
            .flex()
            .flex_shrink_0()
            .relative()
            .when(self.kind == TabsType::Pill, |el| {
                let radius = theme.radii().control;
                el.bg(header_background).rounded(px(radius)).p(px(2.))
            })
            .when(vertical, |el| el.flex_col())
            .when(self.stretch, |el| el.w_full())
            .on_key_down({
                let activate = activate.clone();
                let panes = panes.clone();
                let state = state.clone();
                move |event, window, cx| {
                    if panes.is_empty() {
                        return;
                    }
                    let index = panes
                        .iter()
                        .position(|(name, _)| Some(name) == state.read(cx).active.as_ref())
                        .unwrap_or(0);
                    // Horizontal strips move with Left/Right, vertical strips
                    // with Up/Down, like the platform's tab controls.
                    let key = event.keystroke.key.as_str();
                    let (forward, backward) = if vertical {
                        (key == "down", key == "up")
                    } else {
                        (key == "right", key == "left")
                    };
                    let next = if forward || backward {
                        let mut candidate = index;
                        for _ in 0..panes.len() {
                            candidate = if forward {
                                (candidate + 1) % panes.len()
                            } else {
                                (candidate + panes.len() - 1) % panes.len()
                            };
                            if panes.get(candidate).is_some_and(|(_, disabled)| !disabled) {
                                break;
                            }
                        }
                        Some(candidate)
                    } else if event.keystroke.key == "home" {
                        panes.iter().position(|(_, disabled)| !disabled)
                    } else if event.keystroke.key == "end" {
                        panes.iter().rposition(|(_, disabled)| !disabled)
                    } else {
                        None
                    };
                    if let Some(next) = next {
                        activate(next, window, cx);
                        cx.stop_propagation();
                    }
                }
            });
        for (index, pane) in self.panes.iter().enumerate() {
            let pane_name = pane.name.clone();
            let active = pane.name == current;
            let disabled = pane.disabled;
            let closable = pane.closable.unwrap_or(globally_closable);
            let activate = activate.clone();
            let tabclick = self.ontabclick.clone();
            let remove = self.onremove.clone();
            let click_name = pane_name.clone();
            let close_name = pane_name.clone();
            let focus = state.read(cx).focus.get(&pane_name).cloned();
            let close_hover = theme.colors().text_placeholder;
            let kind = self.kind;
            let tab_position = self.position;
            let item_height = self.item_height.unwrap_or(if kind == TabsType::Pill {
                TAB_PILL_HEIGHT
            } else {
                TAB_HEIGHT
            });
            let outer_horizontal = !vertical && kind == TabsType::Default;
            let pad_left = if outer_horizontal && index == 0 {
                px(0.)
            } else {
                px(TAB_PADDING_X)
            };
            let pad_right = if outer_horizontal && index == last_index {
                px(0.)
            } else {
                px(TAB_PADDING_X)
            };
            let mut item = div()
                .id(ElementId::NamedChild(
                    Arc::new(self.id.clone()),
                    format!("tab-{index}").into(),
                ))
                .debug_selector(move || format!("tab-{index}"))
                .h(px(item_height))
                .pl(pad_left)
                .pr(pad_right)
                .flex()
                .items_center()
                .justify_center()
                .gap(px(5.))
                .text_size(px(self.item_text_size.unwrap_or(14.)))
                .font_weight(self.item_font_weight.unwrap_or(gpui::FontWeight::MEDIUM))
                .text_color(if disabled {
                    rgb(theme.disabled_text()).into()
                } else if active {
                    active_text
                } else {
                    inactive_text
                })
                .role(gpui::Role::Tab)
                .aria_selected(active)
                .rounded(px(theme.radii().small_control))
                .relative()
                .when_some(focus, |el, focus| {
                    // Roving tab stop: only the active tab is reachable with
                    // Tab; arrows move focus together with the selection.
                    el.track_focus(&focus).tab_stop(active && !disabled)
                })
                .when(self.stretch, |el| el.flex_1())
                .when(self.position == TabsPosition::Left, |el| el.justify_end())
                .when(self.position == TabsPosition::Right, |el| {
                    el.justify_start()
                })
                .when(kind == TabsType::Card, |el| {
                    // Element Plus card strips are enclosed by a separator
                    // border. The selected tab additionally fills its whole
                    // card, so inactive tabs still have a visible structure.
                    let el = el.rounded(px(0.)).border_color(border);
                    let el = if vertical {
                        el.when(index != last_index, |el| el.border_b_1())
                    } else {
                        el.when(index != last_index, |el| el.border_r_1())
                    };
                    if active {
                        round_outer_corners(
                            el.bg(active_background),
                            index,
                            last_index,
                            tab_position,
                        )
                    } else {
                        el
                    }
                })
                .when(kind == TabsType::BorderCard, |el| {
                    // The active card shares the overlay background with the
                    // pane and omits its divider, so the two surfaces read as
                    // one continuous card.
                    let el = el.rounded(px(0.));
                    if active {
                        let el = round_outer_corners(el, index, last_index, tab_position)
                            .bg(active_background)
                            .border_color(container_border);
                        match tab_position {
                            TabsPosition::Top | TabsPosition::Bottom => {
                                el.border_l_1().border_r_1()
                            }
                            TabsPosition::Left | TabsPosition::Right => {
                                el.border_t_1().border_b_1()
                            }
                        }
                    } else {
                        let el = el.border_color(border);
                        match tab_position {
                            TabsPosition::Top => el.border_b_1(),
                            TabsPosition::Bottom => el.border_t_1(),
                            TabsPosition::Left | TabsPosition::Right => el.border_b_1(),
                        }
                    }
                })
                .when(kind == TabsType::Pill, |el| {
                    let radius = (theme.radii().control - 2.).max(0.);
                    let el = el.rounded(px(radius));
                    if active {
                        el.bg(active_background).border_1().border_color(border)
                    } else {
                        el
                    }
                })
                .when(!disabled, |el| {
                    el.hover(move |style| style.text_color(accent))
                        .focus_visible(move |style| {
                            style.shadow(vec![gpui::BoxShadow {
                                color: focus_color,
                                offset: point(px(0.), px(0.)),
                                blur_radius: px(0.),
                                spread_radius: px(2.),
                                inset: true,
                            }])
                        })
                        .focusable()
                        .tab_stop(true)
                        .when(closable, |el| {
                            let remove = remove.clone();
                            let close_name = close_name.clone();
                            let remove_key = remove.clone();
                            let key_name = close_name.clone();
                            el.aria_keyshortcuts(if cfg!(target_os = "macos") {
                                "Delete Backspace Meta+W"
                            } else {
                                "Delete Backspace"
                            })
                            .on_key_down(move |event, window, cx| {
                                let key = &event.keystroke;
                                let cmd_w = cfg!(target_os = "macos") && key.key == "w"
                                    && key.modifiers.platform && !key.modifiers.shift
                                    && !key.modifiers.alt && !key.modifiers.control;
                                if (key.modifiers == Default::default() && matches!(key.key.as_str(), "delete" | "backspace") || cmd_w)
                                    && !event.is_held && !window.default_prevented()
                                    && let Some(handler) = remove_key.as_ref()
                                {
                                    handler(key_name.clone(), window, cx);
                                    window.prevent_default();
                                    cx.stop_propagation();
                                    window.refresh();
                                }
                            })
                            .on_aux_click(move |event, window, cx| {
                                if matches!(event, gpui::ClickEvent::Mouse(mouse) if mouse.up.button == gpui::MouseButton::Middle)
                                    && let Some(handler) = &remove
                                {
                                    handler(close_name.clone(), window, cx);
                                    cx.stop_propagation();
                                    window.refresh();
                                }
                            })
                        })
                        .on_click(move |_, window, cx| {
                            if let Some(handler) = tabclick.clone() {
                                handler(click_name.clone(), window, cx);
                            }
                            activate(index, window, cx);
                        })
                });
            item = item.child(pane.label.clone());
            if closable && !disabled {
                item = item.child(
                    div()
                        .id(ElementId::NamedChild(
                            Arc::new(self.id.clone()),
                            format!("close-{index}").into(),
                        ))
                        .debug_selector(move || format!("tab-close-{index}"))
                        .w(px(20.))
                        .h(px(20.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(10.))
                        .role(gpui::Role::Button)
                        .aria_label(locale.tabs_close())
                        .hover(move |style| style.bg(close_hover).text_color(gpui::white()))
                        .on_click(move |_, window, cx| {
                            if let Some(handler) = remove.clone() {
                                handler(close_name.clone(), window, cx);
                            }
                            cx.stop_propagation();
                        })
                        .child(el_component_icon("close").size(12.)),
                );
            }
            let measure_state = state.clone();
            let measure_name = pane_name.clone();
            item = item.child(
                canvas(
                    move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
                        let changed = measure_state
                            .read(cx)
                            .bounds
                            .get(&measure_name)
                            .is_none_or(|known| known != &bounds);
                        if changed {
                            measure_state.update(cx, |state, _| {
                                state.bounds.insert(measure_name.clone(), bounds);
                            });
                            window.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            );
            nav = nav.child(item);
        }
        if addable {
            nav = nav.child(
                div()
                    .id(ElementId::NamedChild(
                        Arc::new(self.id.clone()),
                        "add".into(),
                    ))
                    .debug_selector(|| "tab-add".into())
                    .w(px(20.))
                    .h(px(20.))
                    .ml(px(10.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(theme.radii().small_control))
                    .border_1()
                    .border_color(rgb(theme.border(false)))
                    .text_color(rgb(theme.primary_text()))
                    .role(gpui::Role::Button)
                    .aria_label(locale.tabs_add())
                    .focusable()
                    .tab_stop(true)
                    .hover(move |style| style.text_color(accent))
                    .on_click({
                        let onadd = self.onadd.clone();
                        move |_, window, cx| {
                            if let Some(handler) = onadd.clone() {
                                handler(window, cx);
                            }
                        }
                    })
                    .child(el_component_icon("plus").size(12.)),
            );
        }
        let nav_measure_state = state.clone();
        nav = nav.child(
            canvas(
                move |bounds: Bounds<Pixels>, window, cx: &mut App| {
                    let changed = nav_measure_state
                        .read(cx)
                        .nav_bounds
                        .is_none_or(|known| known != bounds);
                    if changed {
                        nav_measure_state.update(cx, |state, _| {
                            state.nav_bounds = Some(bounds);
                        });
                        window.refresh();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        );
        if self.kind == TabsType::Default
            && let Some(bar) = state.read(cx).active_bar.clone()
        {
            let reduced = Theme::motion_reduced(cx);
            let (origin, size, finished) = bar.sample(crate::motion::elapsed(), reduced);
            if !finished && !reduced {
                window.request_animation_frame();
            }
            let mut indicator = div()
                .debug_selector(|| "tabs-active-bar".into())
                .absolute()
                .bg(accent);
            indicator = match self.position {
                TabsPosition::Top => indicator.left(origin).bottom_0().w(size).h(px(2.)),
                TabsPosition::Bottom => indicator.left(origin).top_0().w(size).h(px(2.)),
                TabsPosition::Left => indicator.right_0().top(origin).w(px(2.)).h(size),
                TabsPosition::Right => indicator.left_0().top(origin).w(px(2.)).h(size),
            };
            nav = nav.child(indicator);
        }
        // A scrolling flex row has no intrinsic width in Taffy, so give the
        // strip the measured sum of its tabs. The first frame falls back to
        // auto sizing and the second frame scrolls.
        let measured_nav = {
            let state = state.read(cx);
            let mut bounds = state.bounds.values();
            match bounds.next() {
                Some(first) => {
                    let (mut left, mut right) = (first.left(), first.right());
                    for bounds in bounds {
                        left = left.min(bounds.left());
                        right = right.max(bounds.right());
                    }
                    (right - left).max(px(0.))
                }
                None => px(0.),
            }
        } + if addable { px(30.) } else { px(0.) };
        if !vertical && !self.stretch && measured_nav > px(0.) {
            nav = nav.w(measured_nav);
        }
        let mut header = div()
            .id(ElementId::NamedChild(
                Arc::new(self.id.clone()),
                "header".into(),
            ))
            .debug_selector(|| "tabs-header".into())
            .relative()
            .flex()
            .items_center()
            .when(self.header_only, |el| el.w_full())
            .when(vertical, |el| el.flex_col().h_full())
            .when(
                self.position == TabsPosition::Top && self.kind != TabsType::BorderCard,
                |el| el.mb(px(self.header_gap.unwrap_or(TAB_HEADER_GAP))),
            )
            .when(
                self.position == TabsPosition::Bottom && self.kind != TabsType::BorderCard,
                |el| el.mt(px(self.header_gap.unwrap_or(10.))),
            )
            .when(
                self.position == TabsPosition::Left && self.kind != TabsType::BorderCard,
                |el| el.mr(px(self.header_gap.unwrap_or(10.))),
            )
            .when(
                self.position == TabsPosition::Right && self.kind != TabsType::BorderCard,
                |el| el.ml(px(self.header_gap.unwrap_or(10.))),
            );
        if self.kind == TabsType::Default && self.show_track {
            let mut track = div()
                .debug_selector(|| "tabs-track".into())
                .absolute()
                .bg(border);
            track = match self.position {
                TabsPosition::Top => track.left_0().right_0().bottom_0().h(px(2.)),
                TabsPosition::Bottom => track.left_0().right_0().top_0().h(px(2.)),
                TabsPosition::Left => track.top_0().bottom_0().right_0().w(px(2.)),
                TabsPosition::Right => track.top_0().bottom_0().left_0().w(px(2.)),
            };
            header = header.child(track);
        }
        if vertical {
            header = header.child(nav);
        } else {
            let scroll = state.read(cx).scroll.clone();
            let overflow = state.read(cx).overflow && !self.stretch;
            let overflow_state = state.clone();
            let overflow_scroll = scroll.clone();
            window.defer(cx, move |window, cx| {
                let viewport = overflow_scroll.bounds().size.width;
                if viewport <= px(0.) {
                    return;
                }
                let arrows = if overflow_state.read(cx).overflow {
                    px(48.)
                } else {
                    px(0.)
                };
                let overflow = !self.stretch && measured_nav > viewport + arrows + px(1.);
                let changed = {
                    let state = overflow_state.read(cx);
                    state.overflow != overflow || (state.viewport - viewport).abs() > px(0.5)
                };
                if changed {
                    overflow_state.update(cx, |state, _| {
                        state.overflow = overflow;
                        if (state.viewport - viewport).abs() > px(0.5)
                            || (state.nav_width - measured_nav).abs() > px(0.5)
                        {
                            state.scrolled_active = None;
                        }
                        state.viewport = viewport;
                        state.nav_width = measured_nav;
                    });
                    window.refresh();
                }
            });
            let offset = scroll.offset();
            let max = scroll.max_offset().x;
            if overflow {
                header = header.child(tab_scroll_button(TabScrollButton {
                    id: ElementId::NamedChild(Arc::new(self.id.clone()), "scroll-prev".into()),
                    debug: "tabs-scroll-prev",
                    icon: "arrow-left",
                    label: locale.tabs_scroll_left(),
                    enabled: offset.x < px(-0.5),
                    forward: false,
                    scroll: scroll.clone(),
                    state: state.clone(),
                    text: theme.colors().text_secondary,
                    hover_background: theme.colors().surface_muted,
                    radius: theme.radii().small_control,
                }));
            }
            let tab_viewport = div()
                .id(ElementId::NamedChild(
                    Arc::new(self.id.clone()),
                    "nav-scroll".into(),
                ))
                .debug_selector(|| "tabs-nav-scroll".into())
                .flex_1()
                .min_w_0()
                .overflow_x_scroll()
                .track_scroll(&scroll)
                .on_scroll({
                    let state = state.clone();
                    move |_, window, cx| {
                        state.update(cx, |state, _| state.scroll_anim = None);
                        window.refresh();
                        cx.stop_propagation();
                    }
                })
                .child(nav);
            header = header.child(div().relative().flex_1().min_w_0().child(tab_viewport));
            if overflow {
                header = header.child(tab_scroll_button(TabScrollButton {
                    id: ElementId::NamedChild(Arc::new(self.id.clone()), "scroll-next".into()),
                    debug: "tabs-scroll-next",
                    icon: "arrow-right",
                    label: locale.tabs_scroll_right(),
                    enabled: offset.x > -max + px(0.5),
                    forward: true,
                    scroll: scroll.clone(),
                    state: state.clone(),
                    text: theme.colors().text_secondary,
                    hover_background: theme.colors().surface_muted,
                    radius: theme.radii().small_control,
                }));
            }
            let anim_state = state.clone();
            let anim_scroll = scroll.clone();
            header = header.child(
                canvas(
                    move |_, window, cx: &mut App| {
                        step_scroll_animation(&anim_state, &anim_scroll, window, cx);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            );
            // Keep the active tab reachable when the strip is narrower than
            // its tabs: scroll it into the visible range after layout.
            let scroll_state = state.clone();
            let active_name = current.clone();
            let reveal_name = reveal_name.clone();
            window.defer(cx, move |window, cx| {
                let (bounds, reveal, scroll, scrolled) = {
                    let state = scroll_state.read(cx);
                    (
                        state.bounds.get(&active_name).copied(),
                        reveal_name
                            .as_ref()
                            .and_then(|name| state.bounds.get(name).copied()),
                        state.scroll.clone(),
                        state.scrolled_active.as_ref() == Some(&active_name),
                    )
                };
                if scrolled {
                    return;
                }
                let Some(bounds) = bounds else {
                    return;
                };
                let viewport = scroll.bounds();
                if viewport.size.width <= px(0.) {
                    return;
                }
                let offset = scroll.offset();
                let (left, right) = reveal.map_or((bounds.left(), bounds.right()), |reveal| {
                    (
                        bounds.left().min(reveal.left()),
                        bounds.right().max(reveal.right()),
                    )
                });
                let mut x = offset.x;
                if left < viewport.left() {
                    x += viewport.left() - left;
                }
                if right > viewport.right() {
                    x -= right - viewport.right();
                }
                start_scroll_animation(&scroll_state, &scroll, x, window, cx);
                scroll_state.update(cx, |state, _| {
                    state.scrolled_active = Some(active_name);
                    state.previous_active = None;
                });
            });
        }
        let bar_state = state.clone();
        let bar_active = current.clone();
        let bar_position = self.position;
        let bar_kind = self.kind;
        let bar_first = active_index == 0;
        let bar_last = active_index == last_index;
        window.defer(cx, move |window, cx| {
            if bar_kind != TabsType::Default {
                if bar_state.read(cx).active_bar.is_some() {
                    bar_state.update(cx, |state, _| state.active_bar = None);
                    window.refresh();
                }
                return;
            }
            let (active_bounds, nav_bounds, current_bar) = {
                let state = bar_state.read(cx);
                (
                    state.bounds.get(&bar_active).copied(),
                    state.nav_bounds,
                    state.active_bar.clone(),
                )
            };
            let (Some(active_bounds), Some(nav_bounds)) = (active_bounds, nav_bounds) else {
                return;
            };
            let (origin, size) = match bar_position {
                TabsPosition::Top | TabsPosition::Bottom => {
                    let left = if bar_first { px(0.) } else { px(TAB_PADDING_X) };
                    let right = if bar_last { px(0.) } else { px(TAB_PADDING_X) };
                    (
                        active_bounds.left() + left - nav_bounds.left(),
                        (active_bounds.size.width - left - right).max(px(0.)),
                    )
                }
                TabsPosition::Left | TabsPosition::Right => (
                    active_bounds.top() - nav_bounds.top(),
                    active_bounds.size.height,
                ),
            };
            let changed = current_bar.as_ref().is_none_or(|bar| {
                bar.target != bar_active || bar.to_origin != origin || bar.to_size != size
            });
            if !changed {
                return;
            }
            let now = crate::motion::elapsed();
            let reduced = Theme::motion_reduced(cx);
            let (from_origin, from_size) = current_bar
                .map(|bar| {
                    let (origin, size, _) = bar.sample(now, reduced);
                    (origin, size)
                })
                .unwrap_or((origin, size));
            bar_state.update(cx, |state, _| {
                state.active_bar = Some(ActiveBar {
                    from_origin,
                    from_size,
                    to_origin: origin,
                    to_size: size,
                    started: now,
                    target: bar_active,
                });
            });
            window.refresh();
        });
        if self.kind == TabsType::Card {
            // Keep Element Plus' enclosed card strip: the outline makes
            // unselected tabs visible even when only the active one is filled.
            let radius = px(theme.radii().control);
            header = match self.position {
                TabsPosition::Top => header.rounded_tl(radius).rounded_tr(radius),
                TabsPosition::Bottom => header.rounded_bl(radius).rounded_br(radius),
                TabsPosition::Left => header.rounded_tl(radius).rounded_bl(radius),
                TabsPosition::Right => header.rounded_tr(radius).rounded_br(radius),
            }
            .border_1()
            .border_color(border);
            if self.header_background.is_some() {
                header = header.bg(header_background);
            }
        } else if self.kind == TabsType::BorderCard {
            // Match the container's inner radius so the muted header does not
            // paint square corners over the bordered surface.
            let radius = px(theme.radii().control);
            header = match self.position {
                TabsPosition::Top => header.rounded_tl(radius).rounded_tr(radius),
                TabsPosition::Bottom => header.rounded_bl(radius).rounded_br(radius),
                TabsPosition::Left => header.rounded_tl(radius).rounded_bl(radius),
                TabsPosition::Right => header.rounded_tr(radius).rounded_br(radius),
            }
            .bg(header_background);
        }
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "tabs".into())
            .flex()
            .when(vertical, |el| el.flex_row())
            .when(!vertical, |el| el.flex_col())
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .when(self.kind == TabsType::BorderCard, |el| {
                el.rounded(px(theme.radii().control))
                    .border_1()
                    .border_color(container_border)
                    .bg(content_background)
            });
        if self.header_only {
            return root.child(header).into_any_element();
        }
        let mut content = div()
            .id(ElementId::NamedChild(
                Arc::new(self.id.clone()),
                "content".into(),
            ))
            .debug_selector(|| "tabs-content".into())
            .flex_1()
            .when(self.kind == TabsType::BorderCard, |el| {
                el.p(px(TAB_BORDER_CARD_PADDING))
            })
            .when_some(standalone_content_background, |el, background| {
                el.bg(background)
            });
        for (index, pane) in self.panes.into_iter().enumerate() {
            let active = pane.name == current;
            if pane.lazy && !state.read(cx).visited.contains(&pane.name) {
                continue;
            }
            content = content.child(
                div()
                    .id(ElementId::NamedChild(
                        Arc::new(self.id.clone()),
                        format!("pane-{index}").into(),
                    ))
                    .debug_selector(move || {
                        if active {
                            format!("pane-active-{index}")
                        } else {
                            format!("pane-inactive-{index}")
                        }
                    })
                    .when(!active, |el| el.hidden())
                    .child(pane.content),
            );
        }
        if matches!(self.position, TabsPosition::Bottom | TabsPosition::Right) {
            root = root.child(content).child(header);
        } else {
            root = root.child(header).child(content);
        }
        root.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_bar_interpolates_towards_the_target_tab() {
        let bar = ActiveBar {
            from_origin: px(0.),
            from_size: px(40.),
            to_origin: px(100.),
            to_size: px(80.),
            started: 10.,
            target: TabValue::from("second"),
        };
        let (origin, size, finished) = bar.sample(10. + ACTIVE_BAR_SECS / 2., false);
        assert!(!finished);
        assert!((origin - px(50.)).abs() < px(0.5));
        assert!((size - px(60.)).abs() < px(0.5));

        let (origin, size, finished) = bar.sample(10. + ACTIVE_BAR_SECS, false);
        assert!(finished);
        assert_eq!((origin, size), (px(100.), px(80.)));
    }

    #[test]
    fn tab_scroll_animation_interpolates_between_offsets() {
        let animation = ScrollAnimation {
            from: px(0.),
            to: px(-200.),
            started: 10.,
        };
        let (offset, finished) = animation.sample(10. + TAB_SCROLL_SECS / 2., false);
        assert!(!finished);
        assert!((offset - px(-100.)).abs() < px(0.5));
        let (offset, finished) = animation.sample(10. + TAB_SCROLL_SECS, false);
        assert!(finished);
        assert_eq!(offset, px(-200.));
    }

    #[test]
    fn color_roles_can_be_overridden() {
        let accent = rgb(0x67c23a);
        let inactive = rgb(0x606266);
        let active_background = rgb(0xf0f2f5);
        let header_background = rgb(0xf5f7fa);
        let content_background = rgb(0xffffff);
        let border = rgb(0xdcdfe6);
        let widget = el_tabs()
            .active_color(accent)
            .inactive_color(inactive)
            .active_background(active_background)
            .header_background(header_background)
            .content_background(content_background)
            .border_color(border);
        assert_eq!(widget.active_color, Some(accent.into()));
        assert_eq!(widget.inactive_color, Some(inactive.into()));
        assert_eq!(widget.active_background, Some(active_background.into()));
        assert_eq!(widget.header_background, Some(header_background.into()));
        assert_eq!(widget.content_background, Some(content_background.into()));
        assert_eq!(widget.border_color, Some(border.into()));
    }
    use std::cell::Cell;

    #[gpui::test]
    fn clicking_tabs_switches_content_and_respects_disabled(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(20.)).child(
                    el_tabs()
                        .id("tabs")
                        .pane(TabPane::new("first", "First").content("First pane"))
                        .pane(TabPane::new("second", "Second").content("Second pane"))
                        .pane(
                            TabPane::new("disabled", "Disabled")
                                .disabled(true)
                                .content("Disabled pane"),
                        ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("pane-active-0").is_some());
        assert!(view.debug_bounds("pane-active-1").is_none());
        assert!(view.debug_bounds("tabs-scroll-next").is_none());
        let second = view.debug_bounds("tab-1").expect("second tab");
        view.simulate_click(second.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("pane-active-0").is_none());
        assert!(view.debug_bounds("pane-active-1").is_some());
        let disabled = view.debug_bounds("tab-2").expect("disabled tab");
        view.simulate_click(disabled.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("pane-active-1").is_some());
    }

    #[gpui::test]
    fn arrow_keys_follow_the_tab_axis(cx: &mut gpui::TestAppContext) {
        struct Harness {
            vertical: bool,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let position = if self.vertical {
                    TabsPosition::Left
                } else {
                    TabsPosition::Top
                };
                div().p(px(20.)).child(
                    el_tabs()
                        .id(("axis-tabs", self.vertical as u32))
                        .position(position)
                        .pane(TabPane::new("first", "First").content("First pane"))
                        .pane(TabPane::new("second", "Second").content("Second pane")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness { vertical: false });
        view.simulate_resize(gpui::size(px(600.), px(400.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let first = view.debug_bounds("tab-0").expect("first tab");
        view.simulate_click(first.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_keystrokes("down");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            view.debug_bounds("pane-active-0").is_some(),
            "a horizontal strip ignores Up/Down"
        );
        view.simulate_keystrokes("right");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("pane-active-1").is_some());

        let (_, vertical) = cx.add_window_view(|_, _| Harness { vertical: true });
        vertical.simulate_resize(gpui::size(px(600.), px(400.)));
        vertical.update(|window, cx| window.draw(cx).clear(cx));
        let first = vertical.debug_bounds("tab-0").expect("first tab");
        vertical.simulate_click(first.center(), gpui::Modifiers::default());
        vertical.update(|window, cx| window.draw(cx).clear(cx));
        vertical.simulate_keystrokes("right");
        vertical.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            vertical.debug_bounds("pane-active-0").is_some(),
            "a vertical strip ignores Left/Right"
        );
        vertical.simulate_keystrokes("down");
        vertical.update(|window, cx| window.draw(cx).clear(cx));
        assert!(vertical.debug_bounds("pane-active-1").is_some());
    }

    #[gpui::test]
    fn lazy_panes_are_created_on_first_activation(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_tabs()
                    .id("lazy-tabs")
                    .pane(TabPane::new("first", "First").content("First pane"))
                    .pane(
                        TabPane::new("second", "Second")
                            .lazy(true)
                            .content(div().debug_selector(|| "lazy-content".into()).child("Lazy")),
                    )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(520.), px(300.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("lazy-content").is_none());
        let second = view.debug_bounds("tab-1").expect("second tab");
        view.simulate_click(second.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("lazy-content").is_some());
        let first = view.debug_bounds("tab-0").expect("first tab");
        view.simulate_click(first.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let second = view.debug_bounds("tab-1").expect("second tab");
        view.simulate_click(second.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("lazy-content").is_some());
    }

    #[gpui::test]
    fn line_tabs_show_a_track_and_follow_the_active_tab(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(520.)).child(
                    el_tabs()
                        .id("line-tabs")
                        .pane(TabPane::new("first", "First").content("First pane"))
                        .pane(TabPane::new("second", "Second").content("Second pane"))
                        .pane(TabPane::new("third", "Third").content("Third pane")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, cx| {
            cx.set_reduce_motion(true);
            Harness
        });
        view.simulate_resize(gpui::size(px(520.), px(300.)));
        for _ in 0..3 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        let track = view.debug_bounds("tabs-track").expect("tab track");
        assert!((track.size.width - px(520.)).abs() < px(1.));
        let first = view.debug_bounds("tab-0").expect("first tab");
        let first_bar = view
            .debug_bounds("tabs-active-bar")
            .expect("active indicator");
        assert!(first_bar.left() >= first.left());
        assert!(first_bar.right() <= first.right());
        let third = view.debug_bounds("tab-2").expect("third tab");
        view.simulate_click(third.center(), gpui::Modifiers::default());
        for _ in 0..3 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        let third = view.debug_bounds("tab-2").expect("third tab");
        let third_bar = view
            .debug_bounds("tabs-active-bar")
            .expect("active indicator");
        assert!(third_bar.left() > first_bar.left());
        assert!((third_bar.left() - (third.left() + px(TAB_PADDING_X))).abs() < px(1.));
        assert!((third_bar.right() - third.right()).abs() < px(1.));
    }

    #[gpui::test]
    fn edge_selection_starts_scroll_animation_during_paint(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mut tabs = el_tabs().id("animated-edge-tabs");
                for index in 0..7 {
                    tabs = tabs.pane(
                        TabPane::new(index, format!("Tab {index}"))
                            .content(format!("Pane {index}")),
                    );
                }
                div().w(px(300.)).child(tabs)
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(300.), px(240.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let third = view.debug_bounds("tab-2").expect("third tab");
        view.simulate_click(third.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.update(|window, cx| window.draw(cx).clear(cx));
    }

    #[gpui::test]
    fn card_tabs_use_the_desktop_control_height(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(520.)).child(
                    el_tabs()
                        .id("card-tabs")
                        .kind(TabsType::Card)
                        .pane(TabPane::new("first", "First").content("First pane"))
                        .pane(TabPane::new("second", "Second").content("Second pane")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(520.), px(300.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let first = view.debug_bounds("tab-0").expect("first card tab");
        let second = view.debug_bounds("tab-1").expect("second card tab");
        assert!((first.size.height - px(TAB_HEIGHT)).abs() < px(0.5));
        assert!((second.size.height - px(TAB_HEIGHT)).abs() < px(0.5));
    }

    #[gpui::test]
    fn border_card_active_tab_joins_the_content_surface(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(520.)).child(
                    el_tabs()
                        .id("border-card-tabs")
                        .kind(TabsType::BorderCard)
                        .pane(TabPane::new("first", "First").content("First pane"))
                        .pane(TabPane::new("second", "Second").content("Second pane")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(520.), px(300.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let active = view.debug_bounds("tab-0").expect("active border card tab");
        let content = view
            .debug_bounds("tabs-content")
            .expect("border card content");
        assert!((active.size.height - px(TAB_HEIGHT)).abs() < px(0.5));
        assert!(
            (active.bottom() - content.top()).abs() < px(0.5),
            "active tab {active:?} should fuse with content {content:?}"
        );
    }

    #[gpui::test]
    fn pill_tabs_use_a_compact_capsule_track(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(420.)).child(
                    el_tabs()
                        .id("pill-tabs")
                        .kind(TabsType::Pill)
                        .stretch(true)
                        .pane(TabPane::new("first", "First").content("First pane"))
                        .pane(TabPane::new("second", "Second").content("Second pane")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(420.), px(300.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let nav = view.debug_bounds("tabs-nav").expect("pill track");
        let item = view.debug_bounds("tab-0").expect("pill item");
        assert!((nav.size.height - px(TAB_HEIGHT)).abs() < px(0.5));
        assert!((item.size.height - px(TAB_PILL_HEIGHT)).abs() < px(0.5));
    }

    #[gpui::test]
    fn selecting_near_an_edge_reveals_the_next_tab_in_that_direction(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mut tabs = el_tabs().id("edge-tabs");
                for index in 0..7 {
                    tabs = tabs.pane(
                        TabPane::new(index, format!("Tab {index}"))
                            .content(format!("Pane {index}")),
                    );
                }
                div().w(px(300.)).child(tabs)
            }
        }
        let (_, view) = cx.add_window_view(|_, cx| {
            cx.set_reduce_motion(true);
            Harness
        });
        view.simulate_resize(gpui::size(px(300.), px(240.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let third = view.debug_bounds("tab-2").expect("third tab");
        view.simulate_click(third.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let viewport = view
            .debug_bounds("tabs-nav-scroll")
            .expect("tab strip viewport");
        let fourth = view.debug_bounds("tab-3").expect("fourth tab");
        assert!(fourth.left() < viewport.right());
        assert!(fourth.right() <= viewport.right() + px(1.));

        let second = view.debug_bounds("tab-1").expect("second tab");
        view.simulate_click(second.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let first = view.debug_bounds("tab-0").expect("first tab");
        assert!(first.left() >= viewport.left() - px(1.));
        assert!(first.right() > viewport.left());
    }

    #[gpui::test]
    fn overflowing_tabs_use_prev_next_scroll_buttons(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mut tabs = el_tabs().id("overflow-tabs");
                for index in 0..16 {
                    tabs = tabs.pane(
                        TabPane::new(index, format!("Tab {index}"))
                            .content(format!("Pane {index}")),
                    );
                }
                div().w(px(420.)).h(px(300.)).child(tabs)
            }
        }
        let (_, view) = cx.add_window_view(|_, cx| {
            cx.set_reduce_motion(true);
            Harness
        });
        view.simulate_resize(gpui::size(px(420.), px(300.)));
        for _ in 0..4 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        assert!(view.debug_bounds("tabs-scroll-prev").is_some());
        let next = view
            .debug_bounds("tabs-scroll-next")
            .expect("next scroll button");
        let before = view.debug_bounds("tab-15").expect("last tab").left();
        view.simulate_click(next.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let after = view.debug_bounds("tab-15").expect("last tab").left();
        assert!(after < before, "before={before:?}, after={after:?}");
        let prev = view
            .debug_bounds("tabs-scroll-prev")
            .expect("previous scroll button");
        view.simulate_click(prev.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let restored = view.debug_bounds("tab-15").expect("last tab").left();
        assert!(restored > after);
    }

    #[gpui::test]
    fn before_leave_can_block_a_switch(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(20.)).child(
                    el_tabs()
                        .id("tabs")
                        .before_leave(|_, _| false)
                        .pane(TabPane::new("first", "First").content("First pane"))
                        .pane(TabPane::new("second", "Second").content("Second pane")),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let second = view.debug_bounds("tab-1").expect("second tab");
        view.simulate_click(second.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("pane-active-0").is_some());
        assert!(view.debug_bounds("pane-active-1").is_none());
    }

    #[gpui::test]
    fn editable_tabs_report_close_and_add(cx: &mut gpui::TestAppContext) {
        struct Harness {
            removed: Rc<Cell<usize>>,
            added: Rc<Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let removed = self.removed.clone();
                let added = self.added.clone();
                div().p(px(20.)).child(
                    el_tabs()
                        .id("tabs")
                        .kind(TabsType::Card)
                        .editable(true)
                        .pane(TabPane::new("first", "First").content("First pane"))
                        .onremove(move |_, _, _| removed.set(removed.get() + 1))
                        .onadd(move |_, _| added.set(added.get() + 1)),
                )
            }
        }
        let removed = Rc::new(Cell::new(0));
        let added = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view({
            let removed = removed.clone();
            let added = added.clone();
            move |_, _| Harness { removed, added }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let close = view.debug_bounds("tab-close-0").expect("close tab");
        view.simulate_click(close.center(), gpui::Modifiers::default());
        let add = view.debug_bounds("tab-add").expect("add tab");
        view.simulate_click(add.center(), gpui::Modifiers::default());
        assert_eq!(removed.get(), 1);
        assert_eq!(added.get(), 1);
    }

    #[gpui::test]
    fn keyboard_close_reanchors_an_uncontrolled_tab_to_an_available_neighbor(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Harness {
            panes: Vec<&'static str>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let panes = self.panes.clone();
                let owner = cx.entity();
                let mut tabs = el_tabs().id("close-reanchor-tabs").editable(true).onremove(
                    move |value, _, cx| {
                        let TabValue::String(name) = value else {
                            return;
                        };
                        let name = name.to_string();
                        owner.update(cx, |this, cx| {
                            this.panes.retain(|pane| *pane != name);
                            cx.notify();
                        });
                    },
                );
                for name in panes {
                    let pane = TabPane::new(name, name).content(name);
                    tabs = tabs.pane(if name == "disabled" {
                        pane.disabled(true)
                    } else {
                        pane
                    });
                }
                div().p(px(20.)).child(tabs)
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness {
            panes: vec!["first", "second", "disabled", "third"],
        });
        view.simulate_resize(gpui::size(px(720.), px(400.)));
        view.update(|window, cx| window.draw(cx).clear(cx));

        let second = view.debug_bounds("tab-1").expect("second tab");
        view.simulate_click(second.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("pane-active-1").is_some());

        // The focused active tab handles Delete; the host removes the pane and
        // leaves selection to this uncontrolled tabs instance.
        view.simulate_keystrokes("delete");
        view.update(|window, cx| window.draw(cx).clear(cx));

        assert!(
            view.debug_bounds("pane-active-2").is_some(),
            "the next enabled pane should become visible"
        );
        assert!(view.debug_bounds("pane-active-0").is_none());
        assert!(
            view.debug_bounds("pane-active-1").is_none(),
            "a disabled pane must not become active"
        );

        // Focus moves with the re-anchored selection, so the strip remains
        // operable from the keyboard.
        view.simulate_keystrokes("right");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("pane-active-0").is_some());
    }

    #[gpui::test]
    fn keyboard_close_follows_the_controlled_host_choice_and_focus(cx: &mut gpui::TestAppContext) {
        struct Harness {
            panes: Vec<&'static str>,
            active: &'static str,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let panes = self.panes.clone();
                let active = self.active;
                let owner = cx.entity();
                let changed = cx.entity();
                let mut tabs = el_tabs()
                    .id("close-controlled-tabs")
                    .editable(true)
                    .active(active);
                for name in panes {
                    let pane = TabPane::new(name, name).content(name);
                    tabs = tabs.pane(if name == "disabled" {
                        pane.disabled(true)
                    } else {
                        pane
                    });
                }
                tabs.onremove(move |value, _, cx| {
                    let TabValue::String(name) = value else {
                        return;
                    };
                    let name = name.to_string();
                    owner.update(cx, |this, cx| {
                        let Some(index) = this.panes.iter().position(|pane| *pane == name) else {
                            return;
                        };
                        this.panes.remove(index);
                        if this.active == name.as_str() {
                            // The host owns the controlled value and picks the
                            // previous neighbor, the opposite of the internal
                            // uncontrolled preference.
                            this.active = this
                                .panes
                                .get(index.saturating_sub(1))
                                .or_else(|| this.panes.first())
                                .copied()
                                .unwrap_or("first");
                        }
                        cx.notify();
                    });
                })
                .onchange(move |value, cx| {
                    let TabValue::String(name) = value else {
                        return;
                    };
                    changed.update(cx, |this, cx| {
                        this.active = this
                            .panes
                            .iter()
                            .copied()
                            .find(|pane| *pane == name.as_str())
                            .unwrap_or(this.active);
                        cx.notify();
                    });
                })
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness {
            panes: vec!["first", "second", "third"],
            active: "second",
        });
        view.simulate_resize(gpui::size(px(720.), px(400.)));
        view.update(|window, cx| window.draw(cx).clear(cx));

        let second = view.debug_bounds("tab-1").expect("second tab");
        view.simulate_click(second.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("pane-active-1").is_some());

        view.simulate_keystrokes("delete");
        view.update(|window, cx| window.draw(cx).clear(cx));

        assert!(
            view.debug_bounds("pane-active-0").is_some(),
            "the controlled host chose the previous pane"
        );
        assert!(view.debug_bounds("pane-active-1").is_none());

        view.simulate_keystrokes("right");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            view.debug_bounds("pane-active-1").is_some(),
            "focus follows the host-chosen pane after a keyboard close"
        );
    }

    #[gpui::test]
    fn refused_keyboard_close_keeps_the_active_tab_operable(cx: &mut gpui::TestAppContext) {
        struct Harness {
            removals: Rc<Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let removals = self.removals.clone();
                div().p(px(20.)).child(
                    el_tabs()
                        .id("refused-close-tabs")
                        .editable(true)
                        .pane(TabPane::new("first", "First").content("First pane"))
                        .pane(TabPane::new("second", "Second").content("Second pane"))
                        .pane(TabPane::new("third", "Third").content("Third pane"))
                        .onremove(move |_, _, _| removals.set(removals.get() + 1)),
                )
            }
        }
        let removals = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view({
            let removals = removals.clone();
            move |_, _| Harness { removals }
        });
        view.simulate_resize(gpui::size(px(720.), px(400.)));
        view.update(|window, cx| window.draw(cx).clear(cx));

        let second = view.debug_bounds("tab-1").expect("second tab");
        view.simulate_click(second.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("pane-active-1").is_some());

        view.simulate_keystrokes("delete");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(removals.get(), 1);
        assert!(
            view.debug_bounds("pane-active-1").is_some(),
            "a host that refuses removal keeps the same active pane"
        );

        view.simulate_keystrokes("right");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            view.debug_bounds("pane-active-2").is_some(),
            "the refused close leaves the tab focused and operational"
        );
    }

    #[gpui::test]
    fn narrow_strip_scrolls_the_active_tab_into_view(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mut tabs = el_tabs().id("tabs");
                for index in 0..6 {
                    let name = format!("tab-{index}");
                    tabs = tabs
                        .pane(TabPane::new(name.clone(), format!("Label {index}")).content(name));
                }
                div().w(px(240.)).child(tabs)
            }
        }
        let (_, view) = cx.add_window_view(|_, cx| {
            cx.set_reduce_motion(true);
            Harness
        });
        view.simulate_resize(gpui::size(px(320.), px(240.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("tabs-nav-scroll").is_some());
        let second = view.debug_bounds("tab-1").expect("second tab");
        view.simulate_click(second.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_keystrokes("end");
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let viewport = view
            .debug_bounds("tabs-nav-scroll")
            .expect("tab strip viewport");
        let last = view.debug_bounds("tab-5").expect("last tab");
        assert!(
            last.left() >= viewport.left() - px(1.) && last.right() <= viewport.right() + px(1.),
            "the active tab should be scrolled into the visible strip: {last:?} in {viewport:?}"
        );
    }
}

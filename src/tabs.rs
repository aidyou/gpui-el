//! Element Plus Tabs.
//!
//! Follows `tabs.md`, `tabs.tsx`, `tab-pane.ts`, and Theme Chalk `tabs.scss`:
//! line/card/border-card styles, four positions, stretch, controlled or
//! default selection, synchronous before-leave, keyboard navigation,
//! closable/addable/editable tabs, horizontal overflow navigation, and lazy
//! panes.

use std::{collections::HashSet, rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, Hsla, IntoElement, Pixels, RenderOnce,
    ScrollHandle, SharedString, Window, canvas, div, point, prelude::*, px, rgb,
};

use crate::{Locale, Theme, el_icon};

struct TabScrollButton {
    id: ElementId,
    debug: &'static str,
    icon: &'static str,
    label: &'static str,
    enabled: bool,
    forward: bool,
    scroll: ScrollHandle,
    text: Hsla,
    hover_background: Hsla,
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
        text,
        hover_background,
    } = button;
    let mut element = div()
        .id(id)
        .debug_selector(move || debug.into())
        .flex_shrink_0()
        .w(px(24.))
        .h(px(40.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(3.))
        .text_color(text)
        .role(gpui::Role::Button)
        .aria_label(label);
    if enabled {
        element = element
            .cursor_pointer()
            .focusable()
            .tab_stop(true)
            .hover(move |style| style.bg(hover_background))
            .on_click(move |_, window, cx| {
                let viewport = scroll.bounds().size.width;
                let offset = scroll.offset();
                let max = scroll.max_offset().x;
                let page = (viewport * 0.8).max(px(40.));
                let x = if forward {
                    (offset.x - page).max(-max)
                } else {
                    (offset.x + page).min(px(0.))
                };
                scroll.set_offset(point(x, offset.y));
                window.refresh();
                cx.stop_propagation();
            });
    } else {
        element = element.opacity(0.35);
    }
    element.child(el_icon(icon).size(16.))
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
    #[default]
    Default,
    Card,
    BorderCard,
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
    active_color: Option<Hsla>,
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
            active_color: None,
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

    /// Overrides the active tab text, indicator, and hover color.
    pub fn active_color(mut self, color: impl Into<Hsla>) -> Self {
        self.active_color = Some(color.into());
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
    /// Active tab already revealed, so manual scrolling is not undone.
    scrolled_active: Option<TabValue>,
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| TabsState::default());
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
            state.update(cx, |state, _| state.active = Some(active));
        }
        let current = state
            .read(cx)
            .active
            .clone()
            .or_else(|| self.panes.first().map(|pane| pane.name.clone()))
            .unwrap_or(TabValue::Number(0));
        state.update(cx, |state, _| {
            state.visited.insert(current.clone());
        });
        let live: HashSet<TabValue> = self.panes.iter().map(|pane| pane.name.clone()).collect();
        state.update(cx, |state, _| {
            state.bounds.retain(|name, _| live.contains(name));
        });
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let accent: Hsla = self.active_color.unwrap_or(theme.colors().brand);
        let panes: Vec<_> = self
            .panes
            .iter()
            .map(|pane| (pane.name.clone(), pane.disabled))
            .collect();
        state.update(cx, |state, cx| {
            for pane in &self.panes {
                state
                    .focus
                    .entry(pane.name.clone())
                    .or_insert_with(|| cx.focus_handle());
            }
        });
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
                    let forward = matches!(event.keystroke.key.as_ref(), "right" | "down");
                    let backward = matches!(event.keystroke.key.as_ref(), "left" | "up");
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
            let mut item = div()
                .id(ElementId::NamedChild(
                    Arc::new(self.id.clone()),
                    format!("tab-{index}").into(),
                ))
                .debug_selector(move || format!("tab-{index}"))
                .h(px(40.))
                .px(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(5.))
                .text_size(px(14.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(if disabled {
                    rgb(theme.disabled_text()).into()
                } else if active {
                    accent
                } else {
                    rgb(theme.primary_text()).into()
                })
                .role(gpui::Role::Tab)
                .aria_selected(active)
                .relative()
                .when_some(focus, |el, focus| {
                    // Roving tab stop: only the active tab is reachable with
                    // Tab; arrows move focus together with the selection.
                    el.track_focus(&focus).tab_stop(active && !disabled)
                })
                .when(self.stretch, |el| el.flex_1())
                .when(self.kind == TabsType::Default, |el| {
                    let border_color = if active {
                        accent
                    } else {
                        gpui::transparent_black()
                    };
                    match self.position {
                        TabsPosition::Top => el.border_b_2().border_color(border_color),
                        TabsPosition::Bottom => el.border_t_2().border_color(border_color),
                        TabsPosition::Left => el.border_r_2().border_color(border_color),
                        TabsPosition::Right => el.border_l_2().border_color(border_color),
                    }
                })
                .when(self.kind != TabsType::Default, |el| {
                    el.border_1()
                        .border_color(rgb(if active {
                            theme.border(false)
                        } else {
                            theme.border_lighter()
                        }))
                        .when(active, |el| el.bg(rgb(theme.overlay_background())))
                })
                .when(!disabled, |el| {
                    el.cursor_pointer()
                        .hover(move |style| style.text_color(accent))
                        .focusable()
                        .tab_stop(true)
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
                        .w(px(14.))
                        .h(px(14.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(7.))
                        .cursor_pointer()
                        .aria_label(locale.tabs_close())
                        .on_click(move |_, window, cx| {
                            if let Some(handler) = remove.clone() {
                                handler(close_name.clone(), window, cx);
                            }
                            cx.stop_propagation();
                        })
                        .child(el_icon("close").size(12.)),
                );
            }
            let measure_state = state.clone();
            let measure_name = pane_name.clone();
            item = item.child(
                canvas(
                    move |bounds: Bounds<Pixels>, _, cx: &mut App| {
                        let changed = measure_state
                            .read(cx)
                            .bounds
                            .get(&measure_name)
                            .is_none_or(|known| known != &bounds);
                        if changed {
                            measure_state.update(cx, |state, _| {
                                state.bounds.insert(measure_name.clone(), bounds);
                            });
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
                    .rounded(px(3.))
                    .border_1()
                    .border_color(rgb(theme.border(false)))
                    .text_color(rgb(theme.primary_text()))
                    .cursor_pointer()
                    .aria_label(locale.tabs_add())
                    .focusable()
                    .tab_stop(true)
                    .on_click({
                        let onadd = self.onadd.clone();
                        move |_, window, cx| {
                            if let Some(handler) = onadd.clone() {
                                handler(window, cx);
                            }
                        }
                    })
                    .child(el_icon("plus").size(12.)),
            );
        }
        // A scrolling flex row has no intrinsic width in Taffy, so give the
        // strip the measured sum of its tabs. The first frame falls back to
        // auto sizing and the second frame scrolls.
        let measured_nav = state
            .read(cx)
            .bounds
            .values()
            .fold(px(0.), |total, bounds| total + bounds.size.width)
            + if addable { px(30.) } else { px(0.) };
        if !vertical && !self.stretch && measured_nav > px(0.) {
            nav = nav.w(measured_nav);
        }
        let mut header = div()
            .id(ElementId::NamedChild(
                Arc::new(self.id.clone()),
                "header".into(),
            ))
            .debug_selector(|| "tabs-header".into())
            .flex()
            .items_center()
            .when(vertical, |el| el.flex_col())
            .when(self.position == TabsPosition::Bottom, |el| el.mt(px(10.)))
            .when(self.position == TabsPosition::Left, |el| el.mr(px(10.)))
            .when(self.position == TabsPosition::Right, |el| el.ml(px(10.)));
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
                        if (state.viewport - viewport).abs() > px(0.5) {
                            state.scrolled_active = None;
                        }
                        state.viewport = viewport;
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
                    text: theme.colors().text_secondary,
                    hover_background: theme.colors().surface_muted,
                }));
            }
            header = header.child(
                div()
                    .id(ElementId::NamedChild(
                        Arc::new(self.id.clone()),
                        "nav-scroll".into(),
                    ))
                    .debug_selector(|| "tabs-nav-scroll".into())
                    .flex_1()
                    .min_w_0()
                    .overflow_x_scroll()
                    .track_scroll(&scroll)
                    .on_scroll(|_, window, cx| {
                        window.refresh();
                        cx.stop_propagation();
                    })
                    .child(nav),
            );
            if overflow {
                header = header.child(tab_scroll_button(TabScrollButton {
                    id: ElementId::NamedChild(Arc::new(self.id.clone()), "scroll-next".into()),
                    debug: "tabs-scroll-next",
                    icon: "arrow-right",
                    label: locale.tabs_scroll_right(),
                    enabled: offset.x > -max + px(0.5),
                    forward: true,
                    scroll: scroll.clone(),
                    text: theme.colors().text_secondary,
                    hover_background: theme.colors().surface_muted,
                }));
            }
            // Keep the active tab reachable when the strip is narrower than
            // its tabs: scroll it into the visible range after layout.
            let scroll_state = state.clone();
            let active_name = current.clone();
            window.defer(cx, move |window, cx| {
                let (bounds, scroll, scrolled) = {
                    let state = scroll_state.read(cx);
                    (
                        state.bounds.get(&active_name).copied(),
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
                let max = scroll.max_offset();
                let mut x = offset.x;
                if bounds.left() < viewport.left() {
                    x += viewport.left() - bounds.left();
                }
                if bounds.right() > viewport.right() {
                    x -= bounds.right() - viewport.right();
                }
                let x = x.clamp(-max.x, px(0.));
                if x != offset.x {
                    scroll.set_offset(point(x, offset.y));
                    window.refresh();
                }
                scroll_state.update(cx, |state, _| {
                    state.scrolled_active = Some(active_name);
                });
            });
        }
        if self.kind == TabsType::BorderCard {
            header = header
                .bg(rgb(theme.fill(crate::theme::Fill::Light)))
                .border_b_1();
        }
        let mut content = div()
            .id(ElementId::NamedChild(
                Arc::new(self.id.clone()),
                "content".into(),
            ))
            .debug_selector(|| "tabs-content".into())
            .flex_1()
            .when(self.kind == TabsType::BorderCard, |el| el.p(px(15.)));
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
        let mut root = div()
            .id(self.id)
            .debug_selector(|| "tabs".into())
            .flex()
            .when(vertical, |el| el.flex_row())
            .when(!vertical, |el| el.flex_col())
            .when(self.kind == TabsType::BorderCard, |el| {
                el.rounded(px(4.))
                    .border_1()
                    .border_color(rgb(theme.border(false)))
                    .bg(rgb(theme.overlay_background()))
            });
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
    fn active_color_role_is_optional() {
        let accent = rgb(0x67c23a);
        let widget = el_tabs().active_color(accent);
        assert_eq!(widget.active_color, Some(accent.into()));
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
        let (_, view) = cx.add_window_view(|_, _| Harness);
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
        let (_, view) = cx.add_window_view(|_, _| Harness);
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

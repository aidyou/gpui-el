//! Element Plus Dropdown.
//!
//! Follows `dropdown.md`, `dropdown.vue`, `dropdown.ts`, and Theme Chalk
//! `dropdown.scss`: hover/click/contextmenu activation, 150 ms delays, light
//! popper surface, three menu sizes, disabled/divided items, command events,
//! hide-on-click, keyboard navigation, and a split-button trigger.

use std::{
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, ElementId, FocusHandle, Hsla, IntoElement, Keystroke, RenderOnce,
    ScrollHandle, SharedString, WeakFocusHandle, Window, div, prelude::*, px, rgb,
};

use crate::{
    Button, ButtonSize, ButtonType, Icon, Locale, PopupPlacement, Theme, Tooltip, TooltipEffect,
    el_button, el_component_icon,
};

/// Dropdown activation method.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DropdownTrigger {
    Hover,
    #[default]
    Click,
    ContextMenu,
}

/// One dropdown menu item.
#[derive(Clone)]
pub struct DropdownItem {
    command: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    disabled: bool,
    divided: bool,
    action: Option<ClickHandler>,
}

impl DropdownItem {
    pub fn new(command: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            command: command.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            divided: false,
            action: None,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn action(mut self, action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some(Rc::new(action));
        self
    }

    pub fn divided(mut self, divided: bool) -> Self {
        self.divided = divided;
        self
    }
}

type CommandHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type VisibleHandler = Rc<dyn Fn(bool, &mut App)>;
type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type OpenItems = Box<dyn FnOnce(&mut App) -> Vec<DropdownItem>>;

/// An Element Plus dropdown menu.
#[derive(IntoElement)]
#[must_use]
pub struct Dropdown {
    scrollbar_always: bool,
    id: ElementId,
    child: AnyElement,
    items: Vec<DropdownItem>,
    open_items: Option<OpenItems>,
    placement: PopupPlacement,
    effect: TooltipEffect,
    trigger: DropdownTrigger,
    hide_on_click: bool,
    show_arrow: bool,
    show_timeout: Duration,
    hide_timeout: Duration,
    max_height: Option<f32>,
    disabled: bool,
    size: ButtonSize,
    split_button: bool,
    button_type: ButtonType,
    label: Option<SharedString>,
    visible: Option<bool>,
    accessibility_label: Option<SharedString>,
    oncommand: Option<CommandHandler>,
    onvisible_change: Option<VisibleHandler>,
    onclick: Option<ClickHandler>,
}

/// Creates a dropdown and adds its trigger with [`Dropdown::child`].
#[track_caller]
pub fn el_dropdown() -> Dropdown {
    Dropdown::new()
}

impl Default for Dropdown {
    fn default() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            child: div().into_any_element(),
            items: Vec::new(),
            open_items: None,
            placement: PopupPlacement::Bottom,
            effect: TooltipEffect::Light,
            trigger: DropdownTrigger::Click,
            hide_on_click: true,
            show_arrow: true,
            show_timeout: Duration::from_millis(150),
            hide_timeout: Duration::from_millis(150),
            max_height: None,
            disabled: false,
            size: ButtonSize::Default,
            split_button: false,
            button_type: ButtonType::Default,
            label: None,
            visible: None,
            accessibility_label: None,
            oncommand: None,
            onvisible_change: None,
            onclick: None,
        }
    }
}

impl Dropdown {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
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

    pub fn item(mut self, item: DropdownItem) -> Self {
        self.items.push(item);
        self
    }

    pub(crate) fn open_items(
        mut self,
        items: impl FnOnce(&mut App) -> Vec<DropdownItem> + 'static,
    ) -> Self {
        self.open_items = Some(Box::new(items));
        self
    }

    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn effect(mut self, effect: TooltipEffect) -> Self {
        self.effect = effect;
        self
    }

    pub fn trigger(mut self, trigger: DropdownTrigger) -> Self {
        self.trigger = trigger;
        self
    }

    pub fn hide_on_click(mut self, hide: bool) -> Self {
        self.hide_on_click = hide;
        self
    }

    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    pub fn show_timeout(mut self, delay: Duration) -> Self {
        self.show_timeout = delay;
        self
    }

    pub fn hide_timeout(mut self, delay: Duration) -> Self {
        self.hide_timeout = delay;
        self
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(0.));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn split_button(mut self, split: bool) -> Self {
        self.split_button = split;
        self
    }

    pub fn button_type(mut self, kind: ButtonType) -> Self {
        self.button_type = kind;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = Some(visible);
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn oncommand(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.oncommand = Some(Rc::new(handler));
        self
    }

    pub fn onvisible_change(mut self, handler: impl Fn(bool, &mut App) + 'static) -> Self {
        self.onvisible_change = Some(Rc::new(handler));
        self
    }

    pub fn onclick(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onclick = Some(Rc::new(handler));
        self
    }
}

/// Each mounted menu owns this index. IDs (rather than strong handles) let rows
/// notify each other without keeping closed menus or virtualized options alive.
#[derive(Clone, Default)]
pub(crate) struct HoverRows(
    Rc<std::cell::RefCell<std::collections::BTreeMap<usize, gpui::EntityId>>>,
);

type RowRenderer = Box<dyn Fn(&mut App) -> AnyElement>;

#[derive(Default)]
struct HoverRow(Option<RowRenderer>);

impl gpui::Render for HoverRow {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        self.0
            .as_ref()
            .map(|render| render(cx))
            .unwrap_or_else(|| div().into_any_element())
    }
}

impl HoverRows {
    pub(crate) fn row(
        &self,
        index: usize,
        key: ElementId,
        window: &mut Window,
        cx: &mut App,
        render: impl Fn(&mut App) -> AnyElement + 'static,
    ) -> AnyElement {
        // Keep the hit target's identity across mouse-down and mouse-up even if
        // focus changes cause the host to render in between.
        let row = window.use_keyed_state((key, "hover-view"), cx, |_, _| HoverRow::default());
        row.update(cx, |row, _| row.0 = Some(Box::new(render)));
        self.0.borrow_mut().insert(index, row.entity_id());
        row.into_any_element()
    }

    pub(crate) fn moved(&self, previous: Option<usize>, current: usize, cx: &mut App) {
        if previous == Some(current) {
            return;
        }
        let rows = self.0.borrow();
        for index in previous.into_iter().chain(Some(current)) {
            if let Some(id) = rows.get(&index) {
                cx.notify(*id);
            }
        }
    }
}

#[derive(Default)]
struct DropdownState {
    open: bool,
    active: Option<usize>,
    last_open: bool,
    /// Set when the keyboard opened the menu, so the menu can take focus
    /// without stealing it for hover/click activation.
    keyboard_open: bool,
    previous_focus: Option<WeakFocusHandle>,
    menu_focus: Option<FocusHandle>,
    scroll: ScrollHandle,
    typeahead: Option<(String, Instant)>,
    open_items: Vec<DropdownItem>,
}

impl DropdownState {
    fn highlight(&mut self, index: usize) {
        self.active = Some(index);
        self.scroll.scroll_to_item(index);
    }

    fn search(&mut self, key: &Keystroke, items: &[DropdownItem], now: Instant) -> Option<usize> {
        if key.modifiers.control || key.modifiers.platform || key.modifiers.alt {
            return None;
        }
        let text = key.key_char.as_deref().unwrap_or(&key.key);
        let mut chars = text.chars();
        let ch = chars
            .next()
            .filter(|ch| !ch.is_control() && !ch.is_whitespace())?;
        if chars.next().is_some() {
            return None;
        }
        let typed: String = ch.to_lowercase().collect();
        let recent = self
            .typeahead
            .take()
            .filter(|(_, at)| now.saturating_duration_since(*at) < Duration::from_millis(700));
        let (prefix, include_active) = match recent {
            Some((prefix, _)) if prefix != typed => (prefix + &typed, true),
            _ => (typed, false),
        };
        let start = self
            .active
            .filter(|index| *index < items.len())
            .unwrap_or(0);
        let start = if self.active.is_some() && !include_active {
            start.saturating_add(1)
        } else {
            start
        };
        let found = items
            .iter()
            .enumerate()
            .skip(start)
            .chain(items.iter().enumerate().take(start))
            .find(|(_, item)| !item.disabled && item.label.to_lowercase().starts_with(&prefix))
            .map(|(index, _)| index);
        self.typeahead = Some((prefix, now));
        found
    }
}

/// The next enabled item after `from`, wrapping around. `None` when every
/// item is disabled.
fn step_enabled(enabled: &[bool], from: Option<usize>, forward: bool) -> Option<usize> {
    if enabled.is_empty() {
        return None;
    }
    let mut candidate = match from {
        Some(index) if index < enabled.len() => index,
        _ if forward => enabled.len() - 1,
        _ => 0,
    };
    for _ in 0..enabled.len() {
        candidate = if forward {
            (candidate + 1) % enabled.len()
        } else {
            (candidate + enabled.len() - 1) % enabled.len()
        };
        if enabled.get(candidate).copied().unwrap_or(false) {
            return Some(candidate);
        }
    }
    None
}

fn button_with_type(mut button: Button, kind: ButtonType) -> Button {
    button = match kind {
        ButtonType::Default => button,
        ButtonType::Primary => button.primary(),
        ButtonType::Success => button.success(),
        ButtonType::Warning => button.warning(),
        ButtonType::Danger => button.danger(),
        ButtonType::Info => button.info(),
    };
    button
}

fn button_with_size(button: Button, size: ButtonSize) -> Button {
    match size {
        ButtonSize::Small => button.small(),
        ButtonSize::Default => button,
        ButtonSize::Large => button.large(),
    }
}

impl RenderOnce for Dropdown {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| DropdownState::default());
        let open = self.visible.unwrap_or_else(|| state.read(cx).open);
        if self.visible.is_some() && state.read(cx).open != open {
            state.update(cx, |state, _| state.open = open);
        }
        if state.read(cx).menu_focus.is_none() {
            let focus = cx.focus_handle();
            state.update(cx, |state, _| state.menu_focus = Some(focus));
        }
        if state.read(cx).last_open != open || self.open_items.is_none() {
            let extra = if open && !self.disabled {
                self.open_items
                    .take()
                    .map(|items| items(cx))
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            state.update(cx, |state, _| state.open_items = extra);
        }
        if open && !self.disabled {
            self.items.extend(state.read(cx).open_items.iter().cloned());
        }
        let first_enabled = self.items.iter().position(|item| !item.disabled);
        if state.read(cx).last_open != open {
            state.update(cx, |state, _| {
                state.last_open = open;
                state.typeahead = None;
                if open {
                    state.active = None;
                    if let Some(index) = first_enabled {
                        state.highlight(index);
                    }
                }
            });
            if open {
                // A pointer click or right-click opens for keyboard use too:
                // the menu takes focus and remembers what had it, so Escape
                // restores the trigger. A hover menu must not steal focus.
                let keyboard = state.read(cx).keyboard_open;
                let pointer = matches!(
                    self.trigger,
                    DropdownTrigger::Click | DropdownTrigger::ContextMenu
                );
                if keyboard || pointer {
                    if pointer && !keyboard {
                        let previous = window.focused(cx).map(|focus| focus.downgrade());
                        state.update(cx, |state, _| {
                            if state.previous_focus.is_none() {
                                state.previous_focus = previous;
                            }
                        });
                    }
                    state.update(cx, |state, _| state.keyboard_open = false);
                    if let Some(focus) = state.read(cx).menu_focus.clone() {
                        let weak = state.downgrade();
                        window.defer(cx, move |window, cx| {
                            if weak.upgrade().is_some_and(|state| state.read(cx).open) {
                                focus.focus(window, cx);
                            }
                        });
                    }
                }
            } else if let Some(previous) = state.update(cx, |state, _| state.previous_focus.take())
            {
                // A keyboard-opened menu returns focus to the trigger when it
                // closes, including after choosing an item.
                window.defer(cx, move |window, cx| {
                    if let Some(previous) = previous
                        .upgrade()
                        .filter(|previous| previous.is_rendered(window))
                    {
                        previous.focus(window, cx);
                    } else {
                        window.focus_next(cx);
                    }
                });
            }
        }
        let theme = Theme::current(cx);
        let viewport_limit = (window.viewport_size().height - px(16.)).max(px(0.));
        let menu_max_height = self
            .max_height
            .map(|height| px(height).min(viewport_limit))
            .unwrap_or(viewport_limit);
        let popup_metrics = crate::menu::popup_list_metrics(&theme);
        // Hovered rows use the configured primary fill and white ink, matching
        // the select panel and the app's native menu popovers.
        let item_hover_bg = theme.colors().brand;
        let item_hover_text: Hsla = theme.colors().on_brand;
        let locale = Locale::current(cx);
        let items = Rc::new(if open { self.items } else { Vec::new() });
        let command_items = items.clone();
        let oncommand = self.oncommand.clone();
        let hide_on_click = self.hide_on_click;
        let command_state = state.clone();
        let command = Rc::new(move |index: usize, window: &mut Window, cx: &mut App| {
            let Some(item) = command_items.get(index) else {
                return;
            };
            if item.disabled {
                return;
            }
            if let Some(action) = &item.action {
                action(window, cx);
            } else if let Some(handler) = oncommand.clone() {
                handler(item.command.clone(), window, cx);
            }
            if hide_on_click {
                command_state.update(cx, |state, _| state.open = false);
                window.refresh();
            }
        });
        let menu_state = state.clone();
        let menu_focus = state.read(cx).menu_focus.clone();
        let enabled: Vec<bool> = items.iter().map(|item| !item.disabled).collect();
        let mut menu = div()
            .id(ElementId::NamedChild(
                Arc::new(self.id.clone()),
                "menu".into(),
            ))
            .debug_selector(|| "dropdown-menu".into())
            .flex()
            .flex_col()
            .py(px(popup_metrics.popup_padding))
            .max_h(menu_max_height)
            .overflow_y_scroll()
            .track_scroll(&state.read(cx).scroll)
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .when_some(menu_focus, |el, focus| {
                el.track_focus(&focus).tab_stop(false)
            })
            .role(gpui::Role::Menu)
            .on_key_down({
                let state = menu_state.clone();
                let command = command.clone();
                let enabled = enabled.clone();
                let items = items.clone();
                move |event, window, cx| {
                    let current = state.read(cx).active;
                    let key = event.keystroke.key.as_str();
                    match key {
                        "down" | "up" => {
                            if let Some(index) = step_enabled(&enabled, current, key == "down") {
                                state.update(cx, |state, _| {
                                    state.typeahead = None;
                                    state.highlight(index);
                                });
                                window.refresh();
                                cx.stop_propagation();
                            }
                        }
                        "home" | "end" => {
                            let found = if key == "home" {
                                enabled.iter().position(|item| *item)
                            } else {
                                enabled.iter().rposition(|item| *item)
                            };
                            if let Some(index) = found {
                                state.update(cx, |state, _| {
                                    state.typeahead = None;
                                    state.highlight(index);
                                });
                                window.refresh();
                                cx.stop_propagation();
                            }
                        }
                        "enter" | "space" => {
                            let index = current
                                .filter(|index| enabled.get(*index).copied().unwrap_or(false))
                                .or_else(|| enabled.iter().position(|item| *item));
                            if let Some(index) = index {
                                command(index, window, cx);
                                cx.stop_propagation();
                            }
                        }
                        "escape" => {
                            state.update(cx, |state, _| {
                                state.open = false;
                                state.active = None;
                            });
                            window.prevent_default();
                            window.refresh();
                            cx.stop_propagation();
                        }
                        // Tab leaves the menu; the owner returns focus to the
                        // trigger through the close transition.
                        "tab" => {
                            state.update(cx, |state, _| state.open = false);
                            window.refresh();
                        }
                        _ => {
                            let found = state.update(cx, |state, _| {
                                state.search(&event.keystroke, &items, Instant::now())
                            });
                            if let Some(index) = found {
                                state.update(cx, |state, _| state.highlight(index));
                                window.refresh();
                                cx.stop_propagation();
                            }
                        }
                    }
                }
            });
        let hover_rows = HoverRows::default();
        let size = self.size;
        for (index, item) in items.iter().cloned().enumerate() {
            let command = command.clone();
            let state = state.clone();
            let updates = hover_rows.clone();
            let id = self.id.clone();
            let ink = rgb(if item.disabled {
                theme.disabled_text()
            } else {
                theme.regular_text()
            });
            let divider = rgb(theme.border_lighter());
            let key = ElementId::NamedChild(Arc::new(id.clone()), format!("item-{index}").into());
            let row = hover_rows.row(index, key, window, cx, move |cx| {
                let active = state.read(cx).active == Some(index);
                let command = command.clone();
                let row_state = state.clone();
                let updates = updates.clone();
                let mut row = div()
                    .id(ElementId::NamedChild(
                        Arc::new(id.clone()),
                        format!("item-{index}").into(),
                    ))
                    .debug_selector(move || format!("dropdown-item-{index}"))
                    .flex()
                    .items_center()
                    .h(px(match size {
                        ButtonSize::Large => 36.,
                        ButtonSize::Default => 32.,
                        ButtonSize::Small => 24.,
                    }))
                    .mx(px(popup_metrics.item_inset))
                    .rounded(px(popup_metrics.item_radius))
                    .px(px(popup_metrics.item_padding_x))
                    .text_size(px(match size {
                        ButtonSize::Large | ButtonSize::Default => 14.,
                        ButtonSize::Small => 12.,
                    }))
                    .text_color(ink)
                    .role(gpui::Role::MenuItem)
                    .aria_selected(active)
                    .when(item.divided, |el| {
                        el.mt(px(match size {
                            ButtonSize::Large => 8.,
                            ButtonSize::Default => 6.,
                            ButtonSize::Small => 4.,
                        }))
                        .border_t_1()
                        .border_color(divider)
                    })
                    .when(active && !item.disabled, |el| {
                        el.bg(item_hover_bg).text_color(item_hover_text)
                    })
                    .when(!item.disabled, |el| {
                        el.on_mouse_move(move |_, _, cx| {
                            if row_state.read(cx).active != Some(index) {
                                let previous =
                                    row_state.update(cx, |state, _| state.active.replace(index));
                                updates.moved(previous, index, cx);
                            }
                        })
                        .on_click(move |_, window, cx| command(index, window, cx))
                    })
                    .when(item.disabled, |el| {
                        el.on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                    });
                if let Some(icon) = item.icon.clone() {
                    row = row.child(div().mr(px(5.)).child(icon.size(14.)));
                }
                row.child(item.label.clone()).into_any_element()
            });
            menu = menu.child(row);
        }
        let menu = crate::el_scrollbar()
            .id((self.id.clone(), "menu-scrollbar"))
            .axis(gpui::Axis::Vertical)
            .always(self.scrollbar_always)
            .decorate(menu, state.read(cx).scroll.clone())
            .into_any_element();
        let visible_handler = self.onvisible_change.clone();
        let tooltip = Tooltip::new()
            .multiline_radius()
            .id(self.id.clone())
            .content(menu)
            .placement(self.placement)
            .effect(self.effect)
            .trigger(match self.trigger {
                DropdownTrigger::Hover => crate::TooltipTrigger::Hover,
                DropdownTrigger::Click => crate::TooltipTrigger::Click,
                DropdownTrigger::ContextMenu => crate::TooltipTrigger::ContextMenu,
            })
            .enterable(true)
            .visible(open)
            .disabled(self.disabled)
            .offset(0.)
            .padding(0.)
            .show_arrow(self.show_arrow)
            .shadow(true)
            .show_after(if self.trigger == DropdownTrigger::Hover {
                self.show_timeout
            } else {
                Duration::ZERO
            })
            .hide_after(if self.trigger == DropdownTrigger::Hover {
                self.hide_timeout
            } else {
                Duration::ZERO
            })
            .onshow({
                let state = state.clone();
                let onvisible = visible_handler.clone();
                move |app| {
                    state.update(app, |state, cx| {
                        state.open = true;
                        state.active = first_enabled;
                        cx.notify();
                    });
                    if let Some(handler) = onvisible.clone() {
                        handler(true, app);
                    }
                    app.refresh_windows();
                }
            })
            .onhide({
                let state = state.clone();
                let onvisible = visible_handler.clone();
                move |app| {
                    state.update(app, |state, cx| {
                        state.open = false;
                        state.active = None;
                        cx.notify();
                    });
                    if let Some(handler) = onvisible.clone() {
                        handler(false, app);
                    }
                    app.refresh_windows();
                }
            })
            .on_trigger_key_down({
                let state = state.clone();
                let context = self.trigger == DropdownTrigger::ContextMenu;
                let disabled = self.disabled;
                move |event, window, cx| {
                    if disabled || window.default_prevented() || state.read(cx).open {
                        return;
                    }
                    let key = event.keystroke.key.as_str();
                    let open = if context {
                        matches!(key, "contextmenu" | "menu")
                            || (key == "f10" && event.keystroke.modifiers.shift)
                    } else {
                        matches!(key, "enter" | "space" | "down")
                    };
                    if !open {
                        return;
                    }
                    let previous = window.focused(cx).map(|focus| focus.downgrade());
                    state.update(cx, |state, _| {
                        state.open = true;
                        state.active = first_enabled;
                        state.keyboard_open = true;
                        state.previous_focus = previous;
                    });
                    window.prevent_default();
                    window.refresh();
                    cx.stop_propagation();
                }
            });
        let tooltip = if let Some(label) = self.accessibility_label {
            tooltip.accessibility_label(label)
        } else {
            tooltip.accessibility_label(locale.dropdown_toggle())
        };
        if self.split_button {
            let main_handler = self.onclick.clone();
            let main = button_with_size(
                button_with_type(
                    el_button()
                        .id(ElementId::NamedChild(
                            Arc::new(self.id.clone()),
                            "main".into(),
                        ))
                        .label(
                            self.label
                                .unwrap_or_else(|| locale.dropdown_actions().into()),
                        ),
                    self.button_type,
                )
                .disabled(self.disabled)
                .onclick(move |_, window, cx| {
                    if let Some(handler) = main_handler.clone() {
                        handler(window, cx);
                    }
                }),
                self.size,
            );
            let caret = button_with_size(
                el_button()
                    .id(ElementId::NamedChild(
                        Arc::new(self.id.clone()),
                        "caret".into(),
                    ))
                    .icon(el_component_icon("arrow-down").size(14.))
                    .accessibility_label(locale.dropdown_toggle())
                    .disabled(self.disabled),
                self.size,
            );
            div()
                .flex()
                .items_center()
                .child(main)
                .child(tooltip.child(caret))
                .into_any_element()
        } else {
            tooltip.child(self.child).into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[gpui::test]
    fn hovering_into_a_hover_menu_keeps_it_open(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(20.)).child(
                    div().debug_selector(|| "dropdown-area".into()).child(
                        el_dropdown()
                            .trigger(DropdownTrigger::Hover)
                            .id("dropdown")
                            .item(DropdownItem::new("save", "Save"))
                            .child(div().w(px(140.)).h(px(40.))),
                    ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view
            .debug_bounds("dropdown-area")
            .expect("dropdown trigger");
        view.simulate_mouse_move(trigger.center(), None, Default::default());
        view.run_until_parked();
        view.executor().advance_clock(Duration::from_millis(170));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        // Pump the frame requested by the popup measurement, as the app loop
        // would before the pointer can reach the menu.
        view.executor().advance_clock(Duration::from_millis(20));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let menu = view
            .debug_bounds("dropdown-menu")
            .expect("hover opens the menu");
        // Entering the menu must cancel the trigger's pending hide.
        view.simulate_mouse_move(menu.center(), None, Default::default());
        view.run_until_parked();
        view.executor().advance_clock(Duration::from_millis(400));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            view.debug_bounds("dropdown-menu").is_some(),
            "the menu closed while the pointer was inside it"
        );
    }

    #[gpui::test]
    fn hover_command_closes_and_disabled_items_do_not_fire(cx: &mut gpui::TestAppContext) {
        struct Harness {
            commands: Rc<Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let commands = self.commands.clone();
                div().p(px(20.)).child(
                    div().debug_selector(|| "dropdown-area".into()).child(
                        el_dropdown()
                            .trigger(DropdownTrigger::Hover)
                            .id("dropdown")
                            .item(DropdownItem::new("save", "Save"))
                            .item(DropdownItem::new("delete", "Delete").disabled(true))
                            .child(div().w(px(140.)).h(px(40.)))
                            .oncommand(move |command, _, _| {
                                if command == "save" {
                                    commands.set(commands.get() + 1);
                                }
                            }),
                    ),
                )
            }
        }
        let commands = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view({
            let commands = commands.clone();
            move |_, _| Harness { commands }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view
            .debug_bounds("dropdown-area")
            .expect("dropdown trigger");
        view.simulate_mouse_move(trigger.center(), None, Default::default());
        view.run_until_parked();
        view.executor().advance_clock(Duration::from_millis(170));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("dropdown-menu").is_some());
        let disabled = view.debug_bounds("dropdown-item-1").expect("disabled item");
        view.simulate_click(disabled.center(), gpui::Modifiers::default());
        assert_eq!(commands.get(), 0);
        let save = view.debug_bounds("dropdown-item-0").expect("save item");
        view.simulate_click(save.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(commands.get(), 1);
        assert!(view.debug_bounds("dropdown-menu").is_none());
    }

    #[gpui::test]
    fn hide_on_click_false_keeps_the_menu_open(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(20.)).child(
                    div().debug_selector(|| "dropdown-area".into()).child(
                        el_dropdown()
                            .id("dropdown")
                            .trigger(DropdownTrigger::Click)
                            .hide_on_click(false)
                            .item(DropdownItem::new("save", "Save"))
                            .child(div().w(px(140.)).h(px(40.))),
                    ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view
            .debug_bounds("dropdown-area")
            .expect("dropdown trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let save = view.debug_bounds("dropdown-item-0").expect("save item");
        view.simulate_click(save.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("dropdown-menu").is_some());
    }

    #[gpui::test]
    fn keyboard_opens_skips_disabled_and_restores_trigger_focus(cx: &mut gpui::TestAppContext) {
        struct Harness {
            commands: Rc<RefCell<Vec<String>>>,
            focus: FocusHandle,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let commands = self.commands.clone();
                div().p(px(20.)).tab_group().child(
                    el_dropdown()
                        .id("keyboard")
                        .trigger(DropdownTrigger::Click)
                        .max_height(75.)
                        .item(DropdownItem::new("a", "A").disabled(true))
                        .item(DropdownItem::new("b", "B"))
                        .item(DropdownItem::new("c", "C"))
                        .item(DropdownItem::new("z-disabled", "Zebra").disabled(true))
                        .item(DropdownItem::new("z", "Zinc"))
                        .child(
                            div()
                                .id("trigger-wrap")
                                .track_focus(&self.focus)
                                .tab_stop(true)
                                .child(el_button().id("trigger").label("Actions")),
                        )
                        .oncommand(move |command, _, _| {
                            commands.borrow_mut().push(command.to_string())
                        }),
                )
            }
        }
        let commands = Rc::new(RefCell::new(Vec::new()));
        let (host, view) = cx.add_window_view({
            let commands = commands.clone();
            move |_, cx| Harness {
                commands,
                focus: cx.focus_handle(),
            }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let focus = host.read_with(view, |host, _| host.focus.clone());
        view.update(|window, cx| {
            focus.focus(window, cx);
            window.draw(cx).clear(cx);
        });
        view.simulate_keystrokes("down");
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            view.debug_bounds("dropdown-menu").is_some(),
            "Down on the focused trigger opens the menu"
        );

        // Down skips the disabled first item; type-ahead skips the disabled
        // matching item and brings the last row into the scroll viewport.
        view.simulate_keystrokes("down");
        view.simulate_keystrokes("z");
        view.update(|window, cx| window.draw(cx).clear(cx));
        let menu = view.debug_bounds("dropdown-menu").unwrap();
        let last = view.debug_bounds("dropdown-item-4").unwrap();
        assert!(menu.contains(&last.center()), "active item must be visible");
        view.simulate_keystrokes("enter");
        assert_eq!(*commands.borrow(), ["z"]);
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("dropdown-menu").is_none());

        // Focus returned to the trigger, so Enter opens again; Esc closes and
        // restores it once more.
        view.simulate_keystrokes("enter");
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("dropdown-menu").is_some());
        view.simulate_keystrokes("escape");
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("dropdown-menu").is_none());
        view.simulate_keystrokes("enter");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            view.debug_bounds("dropdown-menu").is_some(),
            "Esc returns focus to the trigger"
        );
    }

    #[gpui::test]
    fn pointer_opened_menu_accepts_keys_and_releases_focus_on_close(cx: &mut gpui::TestAppContext) {
        struct Harness {
            commands: Rc<RefCell<Vec<String>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let commands = self.commands.clone();
                div().p(px(20.)).tab_group().child(
                    div().debug_selector(|| "dropdown-area".into()).child(
                        el_dropdown()
                            .id("pointer")
                            .trigger(DropdownTrigger::Click)
                            .item(DropdownItem::new("a", "A").disabled(true))
                            .item(DropdownItem::new("b", "B"))
                            .item(DropdownItem::new("c", "C"))
                            .child(div().w(px(140.)).h(px(40.)))
                            .oncommand(move |command, _, _| {
                                commands.borrow_mut().push(command.to_string())
                            }),
                    ),
                )
            }
        }
        let commands = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let commands = commands.clone();
            move |_, _| Harness { commands }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view
            .debug_bounds("dropdown-area")
            .expect("dropdown trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            view.debug_bounds("dropdown-menu").is_some(),
            "a pointer click opens the menu"
        );
        // The menu holds focus, so Enter activates the highlighted item (the
        // first enabled one) without tabbing back from the trigger.
        view.simulate_keystrokes("enter");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(commands.borrow().as_slice(), ["b"]);
        assert!(view.debug_bounds("dropdown-menu").is_none());

        // Reopening with the pointer and pressing Escape closes the menu and
        // hands focus back, so Enter no longer reaches a row.
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.simulate_keystrokes("escape");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("dropdown-menu").is_none());
        view.simulate_keystrokes("enter");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(commands.borrow().as_slice(), ["b"]);
    }

    #[gpui::test]
    fn popup_items_use_menu_inset_and_padding(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(20.)).child(
                    div().debug_selector(|| "dropdown-area".into()).child(
                        el_dropdown()
                            .id("inset-dropdown")
                            .trigger(DropdownTrigger::Click)
                            .item(DropdownItem::new("one", "One"))
                            .item(DropdownItem::new("two", "Two"))
                            .child(div().w(px(140.)).h(px(40.))),
                    ),
                )
            }
        }
        cx.update(|cx| Theme::light().preset(crate::PlatformPreset::MacOs).set(cx));
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = view.debug_bounds("dropdown-area").expect("trigger");
        view.simulate_click(trigger.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let menu = view.debug_bounds("dropdown-menu").expect("menu");
        let item = view.debug_bounds("dropdown-item-0").expect("first item");
        let metrics = view.update(|_, cx| crate::menu::popup_list_metrics(&Theme::current(cx)));
        assert_eq!(metrics.item_inset, 4.);
        assert_eq!(item.left() - menu.left(), px(metrics.item_inset));
        assert_eq!(menu.right() - item.right(), px(metrics.item_inset));
        assert_eq!(item.top() - menu.top(), px(metrics.popup_padding));
    }
}

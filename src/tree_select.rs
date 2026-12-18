//! Element Plus TreeSelect.
//!
//! Follows `tree-select.md`, `tree-select.vue`, `tree-select/src`, and Theme
//! Chalk `tree-select.scss`: a Select-like trigger over an expandable tree,
//! single/multiple values, disabled nodes, filtering, and clearable display.
//!
//! Native differences: this implementation covers static and lazily loaded
//! trees plus node-key values, `option_render`, and viewport-only rows.
//! Cache-data, imperative tree/select exposes, and configurable popper
//! placement are not mapped.

use std::{collections::BTreeSet, rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, Bounds, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Window,
    anchored, deferred, div, point, prelude::*, px, rgb,
};

use crate::{CascaderOption, InputSize, Locale, Theme, el_component_icon, el_input, layers};

/// Controlled TreeSelect value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TreeSelectValue {
    Single(Option<SharedString>),
    Multiple(Vec<SharedString>),
}

impl Default for TreeSelectValue {
    fn default() -> Self {
        Self::Single(None)
    }
}

type ChangeHandler = Rc<dyn Fn(TreeSelectValue, &mut Window, &mut App)>;
type VisibleHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type FocusHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type LoadHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;
type OptionRender = Rc<dyn Fn(&CascaderOption) -> AnyElement>;

#[derive(Clone)]
struct TreeSelectProps {
    value: TreeSelectValue,
    options: Vec<CascaderOption>,
    multiple: bool,
    check_strictly: bool,
    filterable: bool,
    disabled: bool,
}

#[derive(Clone, Default)]
struct TreeSelectHandlers {
    onchange: Option<ChangeHandler>,
    onvisiblechange: Option<VisibleHandler>,
    onclear: Option<FocusHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
}

struct TreeSelectState {
    open: bool,
    query: String,
    expanded: BTreeSet<SharedString>,
    active: usize,
    bounds: Option<Bounds<Pixels>>,
    popup_bounds: Option<Bounds<Pixels>>,
    props: TreeSelectProps,
    handlers: TreeSelectHandlers,
    last_value: TreeSelectValue,
    scroll: gpui::ScrollHandle,
    last_active: Option<usize>,
    layer: std::cell::Cell<Option<layers::PopupTicket>>,
}

impl Default for TreeSelectState {
    fn default() -> Self {
        Self {
            open: false,
            query: String::new(),
            expanded: BTreeSet::new(),
            active: 0,
            bounds: None,
            popup_bounds: None,
            props: TreeSelectProps {
                value: TreeSelectValue::default(),
                options: Vec::new(),
                multiple: false,
                check_strictly: false,
                filterable: false,
                disabled: false,
            },
            handlers: TreeSelectHandlers::default(),
            last_value: TreeSelectValue::default(),
            scroll: gpui::ScrollHandle::new(),
            last_active: None,
            layer: Default::default(),
        }
    }
}

impl TreeSelectState {
    fn sync_value(&mut self, value: TreeSelectValue) {
        if self.last_value == value {
            return;
        }
        self.last_value = value;
        if !self.open {
            self.query.clear();
        }
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.open == open {
            return;
        }
        self.open = open;
        self.active = 0;
        self.query.clear();
        if let Some(handler) = self.handlers.onvisiblechange.clone() {
            handler(open, window, cx);
        }
    }

    fn accept_input(&mut self, query: SharedString) {
        if self.props.disabled || !self.props.filterable {
            return;
        }
        self.query = query.to_string();
        self.open = true;
        self.active = 0;
    }

    fn toggle_expand(&mut self, value: SharedString) {
        if self.props.disabled {
            return;
        }
        if self.expanded.contains(&value) {
            self.expanded.remove(&value);
        } else {
            self.expanded.insert(value);
        }
    }

    fn click_row(&mut self, row: TreeRow, window: &mut Window, cx: &mut App) {
        if self.props.disabled || row.disabled {
            return;
        }
        if row.has_children && !self.props.check_strictly {
            self.toggle_expand(row.value);
        } else {
            self.select_value(row.value, window, cx);
        }
    }

    fn select_value(&mut self, value: SharedString, window: &mut Window, cx: &mut App) {
        if self.props.disabled {
            return;
        }
        let selection = if self.props.multiple {
            let mut values = match &self.props.value {
                TreeSelectValue::Multiple(values) => values.clone(),
                _ => Vec::new(),
            };
            if let Some(index) = values.iter().position(|selected| selected == &value) {
                values.remove(index);
            } else {
                values.push(value);
            }
            TreeSelectValue::Multiple(values)
        } else {
            self.query.clear();
            self.set_open(false, window, cx);
            TreeSelectValue::Single(Some(value))
        };
        self.props.value = selection.clone();
        self.last_value = selection.clone();
        if let Some(handler) = self.handlers.onchange.clone() {
            handler(selection, window, cx);
        }
    }

    fn node_disabled(&self, value: &SharedString) -> bool {
        find_node(&self.props.options, value).is_some_and(CascaderOption::is_disabled)
    }

    fn clear(&mut self, window: &mut Window, cx: &mut App) {
        if self.props.disabled {
            return;
        }
        // Clearing follows Select: a disabled selection is pinned by the host
        // and survives, while enabled values are removed.
        let selection = if self.props.multiple {
            let values = match &self.props.value {
                TreeSelectValue::Multiple(values) => values
                    .iter()
                    .filter(|value| self.node_disabled(value))
                    .cloned()
                    .collect(),
                _ => Vec::new(),
            };
            TreeSelectValue::Multiple(values)
        } else if let TreeSelectValue::Single(Some(value)) = &self.props.value
            && self.node_disabled(value)
        {
            TreeSelectValue::Single(Some(value.clone()))
        } else {
            TreeSelectValue::Single(None)
        };
        if selection != self.props.value {
            self.props.value = selection.clone();
            self.last_value = selection.clone();
            if let Some(handler) = self.handlers.onchange.clone() {
                handler(selection, window, cx);
            }
        }
        if let Some(handler) = self.handlers.onclear.clone() {
            handler(window, cx);
        }
        self.set_open(false, window, cx);
    }

    /// Moves the active row by `delta`, wrapping around and skipping disabled
    /// rows. Returns false when every row is disabled so the highlight stays
    /// where it was instead of landing on an unusable row.
    fn move_active(&mut self, rows: &[TreeRow], delta: i32) -> bool {
        let len = rows.len();
        if len == 0 {
            return false;
        }
        self.active = self.active.min(len - 1);
        let mut target = self.active as i32;
        for _ in 0..len {
            target = (target + delta).rem_euclid(len as i32);
            if rows.get(target as usize).is_some_and(|row| !row.disabled) {
                self.active = target as usize;
                return true;
            }
        }
        false
    }

    fn rows(&self) -> Vec<TreeRow> {
        if self.query.is_empty() {
            let mut rows = Vec::new();
            flatten_visible(&self.props.options, &self.expanded, 0, &[], &mut rows);
            rows
        } else {
            let query = self.query.to_lowercase();
            let mut rows = Vec::new();
            flatten_all(&self.props.options, 0, &[], &mut rows);
            rows.retain(|row| row.label.to_lowercase().contains(&query));
            rows
        }
    }

    fn key(&mut self, key: &str, window: &mut Window, cx: &mut App) -> bool {
        if self.props.disabled {
            return false;
        }
        let rows = self.rows();
        match key {
            "down" | "up" => {
                if !self.open {
                    self.set_open(true, window, cx);
                }
                self.move_active(&rows, if key == "down" { 1 } else { -1 });
                true
            }
            "right" => {
                if let Some(row) = rows.get(self.active)
                    && row.has_children
                    && !row.disabled
                {
                    self.expanded.insert(row.value.clone());
                }
                true
            }
            "left" => {
                if let Some(row) = rows.get(self.active) {
                    if row.has_children && self.expanded.contains(&row.value) {
                        self.expanded.remove(&row.value);
                    } else if let Some(parent) = row
                        .path
                        .get(..row.path.len().saturating_sub(1))
                        .and_then(|path| path.last())
                    {
                        self.expanded.remove(parent);
                        self.active = rows
                            .iter()
                            .position(|candidate| candidate.value == *parent)
                            .unwrap_or(self.active);
                    }
                }
                true
            }
            "enter" => {
                if !self.open {
                    self.set_open(true, window, cx);
                } else if let Some(row) = rows.get(self.active) {
                    self.click_row(row.clone(), window, cx);
                }
                true
            }
            "escape" => {
                self.query.clear();
                self.set_open(false, window, cx);
                true
            }
            _ => false,
        }
    }
}

#[derive(Clone)]
struct TreeRow {
    value: SharedString,
    label: SharedString,
    disabled: bool,
    has_children: bool,
    leaf: bool,
    depth: usize,
    path: Vec<SharedString>,
    option: CascaderOption,
}

fn flatten_visible(
    options: &[CascaderOption],
    expanded: &BTreeSet<SharedString>,
    depth: usize,
    prefix: &[SharedString],
    out: &mut Vec<TreeRow>,
) {
    for option in options {
        let mut path = prefix.to_vec();
        path.push(option.value().clone());
        out.push(TreeRow {
            value: option.value().clone(),
            label: option.label().clone(),
            disabled: option.is_disabled(),
            has_children: !option.child_options().is_empty(),
            leaf: option.is_leaf(),
            depth,
            path: path.clone(),
            option: option.clone(),
        });
        if !option.child_options().is_empty() && expanded.contains(option.value()) {
            flatten_visible(option.child_options(), expanded, depth + 1, &path, out);
        }
    }
}

fn flatten_all(
    options: &[CascaderOption],
    depth: usize,
    prefix: &[SharedString],
    out: &mut Vec<TreeRow>,
) {
    for option in options {
        let mut path = prefix.to_vec();
        path.push(option.value().clone());
        out.push(TreeRow {
            value: option.value().clone(),
            label: option.label().clone(),
            disabled: option.is_disabled(),
            has_children: !option.child_options().is_empty(),
            leaf: option.is_leaf(),
            depth,
            path: path.clone(),
            option: option.clone(),
        });
        flatten_all(option.child_options(), depth + 1, &path, out);
    }
}

fn find_node<'a>(
    options: &'a [CascaderOption],
    value: &SharedString,
) -> Option<&'a CascaderOption> {
    options.iter().find_map(|option| {
        if option.value() == value {
            Some(option)
        } else {
            find_node(option.child_options(), value)
        }
    })
}

fn selected_values(value: &TreeSelectValue) -> Vec<&SharedString> {
    match value {
        TreeSelectValue::Single(value) => value.iter().collect(),
        TreeSelectValue::Multiple(values) => values.iter().collect(),
    }
}

/// An Element Plus tree selector.
#[derive(IntoElement)]
#[must_use]
pub struct TreeSelect {
    scrollbar_always: bool,
    max_height: Option<f32>,
    id: ElementId,
    value: TreeSelectValue,
    options: Vec<CascaderOption>,
    multiple: bool,
    check_strictly: bool,
    filterable: bool,
    size: InputSize,
    disabled: bool,
    clearable: bool,
    lazy: bool,
    onload: Option<LoadHandler>,
    option_render: Option<OptionRender>,
    placeholder: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    onchange: Option<ChangeHandler>,
    onvisiblechange: Option<VisibleHandler>,
    onclear: Option<FocusHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
}

/// Creates a tree selector.
#[track_caller]
pub fn el_tree_select() -> TreeSelect {
    TreeSelect::new()
}

impl Default for TreeSelect {
    fn default() -> Self {
        Self {
            scrollbar_always: false,
            max_height: None,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            value: TreeSelectValue::default(),
            options: Vec::new(),
            multiple: false,
            check_strictly: false,
            filterable: false,
            size: InputSize::Default,
            disabled: false,
            clearable: false,
            lazy: false,
            onload: None,
            option_render: None,
            placeholder: None,
            accessibility_label: None,
            onchange: None,
            onvisiblechange: None,
            onclear: None,
            onfocus: None,
            onblur: None,
        }
    }
}

impl TreeSelect {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    pub fn new() -> Self {
        Self::default()
    }

    /// Caps the popup height in logical pixels; overflowing nodes scroll
    /// inside an internal scrollbar. Unset uses the available window height.
    /// Values are always clamped to the window viewport.
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(if height.is_finite() {
            height.max(0.)
        } else {
            0.
        });
        self
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn value(mut self, value: TreeSelectValue) -> Self {
        self.value = value;
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = CascaderOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn check_strictly(mut self, strict: bool) -> Self {
        self.check_strictly = strict;
        self
    }

    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    /// Replaces each node's text with custom native content.
    pub fn option_render(
        mut self,
        render: impl Fn(&CascaderOption) -> AnyElement + 'static,
    ) -> Self {
        self.option_render = Some(Rc::new(render));
        self
    }

    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    pub fn large(self) -> Self {
        self.size(InputSize::Large)
    }

    pub fn small(self) -> Self {
        self.size(InputSize::Small)
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    #[track_caller]
    /// Enables lazy child loading for non-leaf nodes with no children.
    pub fn lazy(mut self, lazy: bool) -> Self {
        self.lazy = lazy;
        self
    }

    /// Receives the node path when a lazy node is activated.
    pub fn onload(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onload = Some(Rc::new(handler));
        self
    }

    pub fn onchange(
        mut self,
        handler: impl Fn(TreeSelectValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onchange = Some(Rc::new(handler));
        self
    }

    #[track_caller]
    pub fn onvisiblechange(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onvisiblechange = Some(Rc::new(handler));
        self
    }

    #[track_caller]
    pub fn onclear(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onclear = Some(Rc::new(handler));
        self
    }

    pub fn onfocus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onfocus = Some(Rc::new(handler));
        self
    }

    pub fn onblur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onblur = Some(Rc::new(handler));
        self
    }
}

fn measure(
    state: gpui::Entity<TreeSelectState>,
    popup: bool,
    control_height: Option<f32>,
) -> AnyElement {
    let canvas = gpui::canvas(
        move |bounds: Bounds<Pixels>, _, cx: &mut App| {
            let bounds = if let Some(height) = control_height {
                gpui::Bounds::new(bounds.origin, gpui::size(bounds.size.width, px(height)))
            } else {
                bounds
            };
            state.update(cx, |state, _| {
                if popup {
                    state.popup_bounds = Some(bounds);
                } else {
                    state.bounds = Some(bounds);
                }
            });
        },
        |_, _, _, _| {},
    );
    if popup {
        canvas.absolute().inset_0().into_any_element()
    } else {
        canvas.w_full().h(px(0.)).into_any_element()
    }
}

impl RenderOnce for TreeSelect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let TreeSelect {
            scrollbar_always,
            max_height,
            id,
            value,
            options,
            multiple,
            check_strictly,
            filterable,
            size,
            disabled,
            clearable,
            lazy,
            onload,
            option_render,
            placeholder,
            accessibility_label,
            onchange,
            onvisiblechange,
            onclear,
            onfocus,
            onblur,
        } = self;
        let props = TreeSelectProps {
            value: value.clone(),
            options: options.clone(),
            multiple,
            check_strictly,
            filterable,
            disabled,
        };
        let handlers = TreeSelectHandlers {
            onchange,
            onvisiblechange,
            onclear,
            onfocus,
            onblur,
        };
        let state = window.use_keyed_state(id.clone(), cx, |_, _| TreeSelectState::default());
        state.update(cx, |state, _| {
            state.props = props.clone();
            state.handlers = handlers;
        });
        state.update(cx, |state, _| state.sync_value(value.clone()));
        let open = state.read(cx).open && !disabled;
        let popup_layer = layers::sync(window, cx, open, &state, |state| &state.layer);
        let query = state.read(cx).query.clone();
        let display = if !query.is_empty() {
            query.clone()
        } else {
            selected_values(&value)
                .iter()
                .filter_map(|value| find_node(&options, value).map(|node| node.label().clone()))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let locale = Locale::current(cx);
        let theme = Theme::current(cx);
        let popup_metrics = crate::menu::popup_list_metrics(&theme);
        let mut input = el_input()
            .id(ElementId::NamedChild(Arc::new(id.clone()), "input".into()))
            .value(display)
            .placeholder(placeholder.unwrap_or_else(|| locale.tree_select_placeholder().into()))
            .size(size)
            .disabled(disabled)
            .readonly(!filterable)
            .clearable(clearable)
            .suffix(
                div()
                    .flex()
                    .items_center()
                    .text_color(rgb(theme.disabled_text()))
                    .child(
                        el_component_icon("arrow-down")
                            .size(size.font_size())
                            .rotate(if open { std::f32::consts::PI } else { 0. }),
                    ),
            )
            .oninput({
                let state = state.clone();
                move |reported, _, cx| state.update(cx, |state, _| state.accept_input(reported))
            })
            .onmousedown({
                let state = state.clone();
                move |_, window, cx| {
                    if !disabled {
                        let open = !state.read(cx).open;
                        state.update(cx, |state, cx| state.set_open(open, window, cx));
                        window.refresh();
                    }
                    false
                }
            })
            .onfocus({
                let state = state.clone();
                move |window, cx| {
                    state.update(cx, |state, cx| {
                        if let Some(handler) = state.handlers.onfocus.clone() {
                            handler(window, cx);
                        }
                    });
                }
            })
            .onblur({
                let state = state.clone();
                move |window, cx| {
                    state.update(cx, |state, cx| {
                        if let Some(handler) = state.handlers.onblur.clone() {
                            handler(window, cx);
                        }
                    });
                }
            })
            .onclear({
                let state = state.clone();
                move |_, window, cx| {
                    state.update(cx, |state, cx| state.clear(window, cx));
                    window.refresh();
                }
            })
            .on_key_down_filter({
                let state = state.clone();
                move |event, window, cx| {
                    let handled =
                        state.update(cx, |state, cx| state.key(&event.keystroke.key, window, cx));
                    if handled {
                        window.refresh();
                    }
                    handled
                }
            });
        if let Some(label) = accessibility_label {
            input = input.aria_label(label);
        }
        let mut root = div()
            .id(id.clone())
            .relative()
            .w_full()
            .child(measure(state.clone(), false, Some(size.height())))
            .child(input)
            .on_mouse_down_out({
                let state = state.clone();
                move |event, window, cx| {
                    let inside_popup = state
                        .read(cx)
                        .popup_bounds
                        .is_some_and(|bounds| bounds.contains(&event.position))
                        || state
                            .read(cx)
                            .bounds
                            .is_some_and(|target| target.contains(&event.position));
                    if !inside_popup {
                        state.update(cx, |state, cx| state.set_open(false, window, cx));
                        window.refresh();
                    }
                }
            });
        if open && let Some(target) = state.read(cx).bounds {
            let viewport = window.viewport_size();
            let viewport_limit = (viewport.height - px(8.)).max(px(0.));
            let max_h = max_height
                .map(|height| px(height).min(viewport_limit))
                .unwrap_or(viewport_limit);
            let rows = state.read(cx).rows();
            let mut panel = div()
                .id(ElementId::NamedChild(Arc::new(id.clone()), "panel".into()))
                .debug_selector(|| "tree-select-panel".into())
                .w(px(280.))
                .max_h(max_h)
                .py(px(popup_metrics.popup_padding))
                .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
                .rounded(px(theme.radii().multiline))
                .border_1()
                .border_color(rgb(theme.border_lighter()))
                .bg(rgb(theme.overlay_background()))
                .shadow(theme.overlay_shadow())
                .overflow_y_scroll()
                .track_scroll(&state.read(cx).scroll)
                .occlude()
                .on_scroll(|_, _, cx| cx.stop_propagation());
            let row_height = 28.;
            let virtualize = rows.len() > 40;
            let (first, last) = if virtualize {
                let viewport = f32::from(max_h);
                let active = state.read(cx).active;
                if state.read(cx).last_active != Some(active) {
                    state.update(cx, |state, _| state.last_active = Some(active));
                    let scroll = state.read(cx).scroll.clone();
                    let top = active as f32 * row_height;
                    let offset = scroll.offset().y;
                    let top_px = -f32::from(offset);
                    if top < top_px {
                        scroll.set_offset(point(px(0.), px(-top)));
                    } else if top + row_height > top_px + viewport {
                        scroll.set_offset(point(px(0.), px(-(top + row_height - viewport))));
                    }
                }
                let scroll = state.read(cx).scroll.clone();
                let content = rows.len() as f32 * row_height;
                let max_offset = (content - viewport).max(0.);
                let offset = (-f32::from(scroll.offset().y)).min(max_offset);
                if -f32::from(scroll.offset().y) > max_offset {
                    scroll.set_offset(point(px(0.), px(-max_offset)));
                }
                let visible = (viewport / row_height).ceil() as usize + 2;
                let first = (offset / row_height).floor().max(0.) as usize;
                let first = first.saturating_sub(2).min(rows.len().saturating_sub(1));
                (first, (first + visible + 2).min(rows.len()))
            } else {
                (0, rows.len())
            };
            if virtualize && first > 0 {
                panel = panel.child(div().flex_none().h(px(first as f32 * row_height)));
            }
            for (index, row) in rows
                .iter()
                .enumerate()
                .skip(first)
                .take(last.saturating_sub(first))
            {
                let selected = selected_values(&value).contains(&&row.value);
                let active = state.read(cx).active == index;
                let expanded = state.read(cx).expanded.contains(&row.value);
                let mut node = div()
                    .id(ElementId::NamedChild(
                        Arc::new(id.clone()),
                        format!("node-{index}").into(),
                    ))
                    .flex_none()
                    .h(px(28.))
                    .mx(px(popup_metrics.item_inset))
                    .rounded(px(popup_metrics.item_radius))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .pl(px(popup_metrics.item_padding_x + row.depth as f32 * 16.))
                    .pr(px(popup_metrics.item_padding_x))
                    .text_size(px(14.))
                    .whitespace_nowrap()
                    .truncate()
                    .text_color(if row.disabled {
                        rgb(theme.disabled_text())
                    } else if selected {
                        theme.colors().brand.to_rgb()
                    } else {
                        rgb(theme.regular_text())
                    })
                    .when(active && !row.disabled, |el| {
                        el.bg(rgb(theme.fill(crate::theme::Fill::Light)))
                    })
                    .when(!row.disabled, |el| {
                        el.hover(|style| style.bg(rgb(theme.fill(crate::theme::Fill::Light))))
                    })
                    .child(match option_render.as_ref() {
                        Some(render) => render(&row.option),
                        None => row.label.clone().into_any_element(),
                    });
                if row.has_children || (lazy && !row.leaf) {
                    node = node.child(
                        div()
                            .id(ElementId::NamedChild(
                                Arc::new(id.clone()),
                                format!("expand-{index}").into(),
                            ))
                            .w(px(16.))
                            .h(px(16.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                el_component_icon(if expanded {
                                    "arrow-down"
                                } else {
                                    "arrow-right"
                                })
                                .size(12.)
                                .color(rgb(theme.secondary_text())),
                            )
                            .on_click({
                                let state = state.clone();
                                let value = row.value.clone();
                                let path = row.path.clone();
                                let load = onload.clone();
                                let has_children = row.has_children;
                                let leaf = row.leaf;
                                move |_, window, cx| {
                                    cx.stop_propagation();
                                    if lazy
                                        && !has_children
                                        && !leaf
                                        && let Some(handler) = &load
                                    {
                                        handler(path.clone(), window, cx);
                                    } else {
                                        state.update(cx, |state, _| {
                                            state.toggle_expand(value.clone())
                                        });
                                    }
                                    window.refresh();
                                }
                            }),
                    );
                } else if multiple && selected {
                    node = node.child(
                        div()
                            .flex_1()
                            .flex()
                            .justify_end()
                            .child(el_component_icon("check").size(12.)),
                    );
                }
                node = node.on_click({
                    let state = state.clone();
                    let row = (*row).clone();
                    let load = onload.clone();
                    move |_, window, cx| {
                        cx.stop_propagation();
                        if lazy
                            && !row.has_children
                            && !row.leaf
                            && let Some(handler) = &load
                        {
                            handler(row.path.clone(), window, cx);
                        } else {
                            state.update(cx, |state, cx| state.click_row(row.clone(), window, cx));
                        }
                        window.refresh();
                    }
                });
                panel = panel.child(node);
            }
            if virtualize && last < rows.len() {
                panel = panel.child(
                    div()
                        .flex_none()
                        .h(px((rows.len() - last) as f32 * row_height)),
                );
            }
            root = root.child(
                deferred(
                    anchored()
                        .attach(target, gpui::Anchor::BottomLeft)
                        .offset(point(px(0.), px(4.)))
                        .snap_to_window_with_margin(px(4.))
                        .child(
                            crate::el_scrollbar()
                                .id((id.clone(), "popup-scrollbar"))
                                .axis(gpui::Axis::Vertical)
                                .always(scrollbar_always)
                                .decorate(panel, state.read(cx).scroll.clone())
                                .child(measure(state.clone(), true, None)),
                        ),
                )
                .with_priority(popup_layer),
            );
        } else {
            state.update(cx, |state, _| {
                state.popup_bounds = None;
                state.scroll.set_offset(point(px(0.), px(0.)));
            });
        }
        root.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_node_content_is_optional() {
        let tree =
            el_tree_select().option_render(|option| option.label().clone().into_any_element());
        assert!(tree.option_render.is_some());
    }

    #[test]
    fn lazy_loading_is_configurable() {
        let tree = el_tree_select().lazy(true).onload(|_, _, _| {});
        assert!(tree.lazy);
        assert!(tree.onload.is_some());
    }

    fn options() -> Vec<CascaderOption> {
        vec![CascaderOption::new("root", "Root").children([
            CascaderOption::new("branch", "Branch").children([CascaderOption::new("leaf", "Leaf")]),
            CascaderOption::new("disabled", "Disabled").disabled(true),
        ])]
    }

    #[test]
    fn visible_rows_follow_expanded_nodes() {
        let mut expanded = BTreeSet::new();
        let mut rows = Vec::new();
        flatten_visible(&options(), &expanded, 0, &[], &mut rows);
        assert_eq!(rows.len(), 1);
        expanded.insert("root".into());
        rows.clear();
        flatten_visible(&options(), &expanded, 0, &[], &mut rows);
        assert_eq!(rows.len(), 3);
        expanded.insert("branch".into());
        rows.clear();
        flatten_visible(&options(), &expanded, 0, &[], &mut rows);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[2].depth, 2);
        assert_eq!(rows[2].label, "Leaf");
    }

    #[test]
    fn node_lookup_and_selection_values_are_stable() {
        assert_eq!(
            find_node(&options(), &"leaf".into()).unwrap().label(),
            "Leaf"
        );
        assert!(find_node(&options(), &"missing".into()).is_none());
        let value = TreeSelectValue::Multiple(vec!["root".into(), "leaf".into()]);
        assert_eq!(selected_values(&value), ["root", "leaf"]);
    }

    #[gpui::test]
    fn selecting_a_leaf_reports_and_closes(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<TreeSelectState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| TreeSelectState::default());
                state.update(cx, |state, _| {
                    state.props.options = options();
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            state.update(cx, |state, cx| {
                state.select_value("leaf".into(), window, cx)
            });
            assert!(!state.read(cx).open);
        });
        assert_eq!(
            *changes.borrow(),
            [TreeSelectValue::Single(Some("leaf".into()))]
        );
    }

    #[gpui::test]
    fn keyboard_navigation_and_clear_respect_disabled_nodes(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<TreeSelectState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| TreeSelectState::default());
                state.update(cx, |state, _| {
                    state.props.options = vec![
                        CascaderOption::new("a", "A"),
                        CascaderOption::new("off1", "Off 1").disabled(true),
                        CascaderOption::new("off2", "Off 2").disabled(true),
                        CascaderOption::new("b", "B"),
                    ];
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| {
                // Down and Up wrap around the two disabled rows instead of
                // parking the highlight on them.
                state.active = 0;
                assert!(state.key("down", window, cx));
                assert_eq!(state.active, 3);
                assert!(state.key("down", window, cx));
                assert_eq!(state.active, 0);
                assert!(state.key("up", window, cx));
                assert_eq!(state.active, 3);
            });
        });
        // Clearing keeps disabled selections, like Select, and only reports a
        // change for the values it actually removed.
        changes.borrow_mut().clear();
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| {
                state.props.multiple = true;
                state.props.value = TreeSelectValue::Multiple(vec!["a".into(), "off1".into()]);
                state.clear(window, cx);
                assert_eq!(
                    state.props.value,
                    TreeSelectValue::Multiple(vec!["off1".into()])
                );
                state.props.multiple = false;
                state.props.value = TreeSelectValue::Single(Some("off1".into()));
                state.clear(window, cx);
                assert_eq!(
                    state.props.value,
                    TreeSelectValue::Single(Some("off1".into()))
                );
            });
        });
        assert_eq!(
            *changes.borrow(),
            [TreeSelectValue::Multiple(vec!["off1".into()])]
        );
    }

    #[gpui::test]
    fn an_all_disabled_list_keeps_the_highlight_and_cannot_select(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<TreeSelectState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| TreeSelectState::default());
                state.update(cx, |state, _| {
                    state.props.options = vec![
                        CascaderOption::new("off1", "Off 1").disabled(true),
                        CascaderOption::new("off2", "Off 2").disabled(true),
                    ];
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| {
                assert!(state.key("down", window, cx));
                assert_eq!(state.active, 0, "no enabled row to move to");
                assert!(state.key("enter", window, cx));
            });
        });
        assert!(changes.borrow().is_empty());
    }

    #[gpui::test]
    fn ten_thousand_tree_nodes_build_only_the_visible_window(cx: &mut gpui::TestAppContext) {
        use std::cell::{Cell, RefCell};
        struct Harness {
            painted: Rc<Cell<usize>>,
            seen: Rc<RefCell<Vec<SharedString>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let painted = self.painted.clone();
                let seen = self.seen.clone();
                let options: Vec<CascaderOption> = (0..10_000)
                    .map(|index| CascaderOption::new(format!("v{index}"), format!("Node {index}")))
                    .collect();
                div().p(px(20.)).w(px(240.)).child(
                    el_tree_select()
                        .id("virtual-tree-select")
                        .filterable(true)
                        .options(options)
                        .option_render(move |option| {
                            painted.set(painted.get() + 1);
                            seen.borrow_mut().push(option.value().clone());
                            div().child(option.label().clone()).into_any_element()
                        }),
                )
            }
        }
        let painted = Rc::new(Cell::new(0));
        let seen = Rc::new(RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let painted = painted.clone();
            let seen = seen.clone();
            move |_, _| Harness { painted, seen }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_click(gpui::point(px(100.), px(36.)), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        painted.set(0);
        seen.borrow_mut().clear();
        view.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            painted.get() > 0 && painted.get() < 100,
            "{}",
            painted.get()
        );

        view.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(100.), px(220.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-340_000.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        painted.set(0);
        seen.borrow_mut().clear();
        view.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            painted.get() > 0 && painted.get() < 100,
            "{}",
            painted.get()
        );
        assert!(seen.borrow().iter().any(|value| value.as_ref() == "v9999"));

        view.simulate_keystrokes("9999");
        painted.set(0);
        seen.borrow_mut().clear();
        view.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(!seen.borrow().is_empty());
        assert!(seen.borrow().iter().all(|value| value.as_ref() == "v9999"));
        assert!(painted.get() < 20, "{}", painted.get());
    }

    #[test]
    fn max_height_is_configurable() {
        let tree = el_tree_select().max_height(160.);
        assert_eq!(tree.max_height, Some(160.));
        assert_eq!(el_tree_select().max_height(-4.).max_height, Some(0.));
        assert_eq!(el_tree_select().max_height(f32::NAN).max_height, Some(0.));
    }

    #[gpui::test]
    fn max_height_and_window_cap_the_tree_popup(cx: &mut gpui::TestAppContext) {
        struct Harness {
            max_height: Option<f32>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mut tree = el_tree_select()
                    .id("height-tree")
                    .options((0..40).map(|index| {
                        CascaderOption::new(format!("v{index}"), format!("Option {index}"))
                    }));
                if let Some(height) = self.max_height {
                    tree = tree.max_height(height);
                }
                div().p(px(20.)).w(px(240.)).child(tree)
            }
        }
        let (_, capped) = cx.add_window_view(|_, _| Harness {
            max_height: Some(120.),
        });
        capped.simulate_resize(gpui::size(px(800.), px(600.)));
        capped.update(|window, cx| window.draw(cx).clear(cx));
        capped.simulate_click(gpui::point(px(100.), px(36.)), gpui::Modifiers::default());
        capped.update(|window, cx| window.draw(cx).clear(cx));
        capped.run_until_parked();
        capped.update(|window, cx| window.draw(cx).clear(cx));
        let panel = capped
            .debug_bounds("tree-select-panel")
            .expect("tree select panel");
        assert!(
            panel.size.height <= px(122.),
            "configured max_height should cap the tree panel, got {}",
            panel.size.height
        );

        let (_, window_capped) = cx.add_window_view(|_, _| Harness { max_height: None });
        window_capped.simulate_resize(gpui::size(px(800.), px(220.)));
        window_capped.update(|window, cx| window.draw(cx).clear(cx));
        window_capped.simulate_click(gpui::point(px(100.), px(36.)), gpui::Modifiers::default());
        window_capped.update(|window, cx| window.draw(cx).clear(cx));
        window_capped.run_until_parked();
        window_capped.update(|window, cx| window.draw(cx).clear(cx));
        let panel = window_capped
            .debug_bounds("tree-select-panel")
            .expect("tree select panel");
        assert!(
            panel.size.height <= px(214.),
            "unset max_height should clamp to the 220px window, got {}",
            panel.size.height
        );
        assert!(
            panel.size.height >= px(160.),
            "the window cap should still allow a usable panel, got {}",
            panel.size.height
        );
    }
}

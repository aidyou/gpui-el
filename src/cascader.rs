//! Element Plus Cascader.
//!
//! Follows `cascader.md`, `cascader.vue`, `cascader.ts`, and Theme Chalk
//! `cascader.scss`: hierarchical options, path values, column expansion,
//! single/multiple leaf selection, filtering, and clearable display.
//!
//! Native differences: this implementation covers static and lazily loaded
//! options plus leaf or strict parent selection, `option_render`, and
//! viewport-only column rendering. Collapse-tag tooltips, imperative exposes,
//! and configurable popper placement are not mapped.

use std::{rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, Bounds, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Window,
    anchored, deferred, div, point, prelude::*, px, rgb,
};

use crate::{InputSize, Locale, Theme, el_component_icon, el_input, layers};

/// One node in a Cascader tree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CascaderOption {
    value: SharedString,
    label: SharedString,
    disabled: bool,
    children: Vec<CascaderOption>,
    /// Marks an empty node as a true leaf so lazy loading is not attempted.
    leaf: bool,
}

impl CascaderOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            children: Vec::new(),
            leaf: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = CascaderOption>) -> Self {
        self.children = children.into_iter().collect();
        self.leaf = false;
        self
    }

    pub(crate) fn set_children(&mut self, children: Vec<CascaderOption>) {
        self.children = children;
        self.leaf = false;
    }

    /// Marks this node as a leaf, so a lazy cascader does not request children.
    pub fn leaf(mut self, leaf: bool) -> Self {
        self.leaf = leaf;
        self
    }

    pub fn value(&self) -> &SharedString {
        &self.value
    }

    pub fn is_leaf(&self) -> bool {
        self.leaf
    }

    pub fn label(&self) -> &SharedString {
        &self.label
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn child_options(&self) -> &[CascaderOption] {
        &self.children
    }

    pub(crate) fn child_options_mut(&mut self) -> &mut [CascaderOption] {
        &mut self.children
    }
}

/// Controlled Cascader selection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CascaderSelection {
    Single(Vec<SharedString>),
    Multiple(Vec<Vec<SharedString>>),
}

impl Default for CascaderSelection {
    fn default() -> Self {
        Self::Single(Vec::new())
    }
}

type ChangeHandler = Rc<dyn Fn(CascaderSelection, &mut Window, &mut App)>;
type VisibleHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type FocusHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type LoadHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;
type FilterMethod = Rc<dyn Fn(&CascaderOption, &str) -> bool>;
type OptionRender = Rc<dyn Fn(&CascaderOption) -> AnyElement>;

#[derive(Clone)]
struct CascaderProps {
    selection: CascaderSelection,
    options: Vec<CascaderOption>,
    multiple: bool,
    filterable: bool,
    check_strictly: bool,
    filter_method: Option<FilterMethod>,
    lazy: bool,
    disabled: bool,
}

#[derive(Clone, Default)]
struct CascaderHandlers {
    onchange: Option<ChangeHandler>,
    onvisiblechange: Option<VisibleHandler>,
    onclear: Option<FocusHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
    onload: Option<LoadHandler>,
}

struct CascaderState {
    open: bool,
    query: String,
    expanded: Vec<SharedString>,
    active: (usize, usize),
    bounds: Option<Bounds<Pixels>>,
    popup_bounds: Option<Bounds<Pixels>>,
    props: CascaderProps,
    handlers: CascaderHandlers,
    last_selection: CascaderSelection,
    scrolls: Vec<gpui::ScrollHandle>,
    last_active: Option<(usize, usize)>,
    layer: std::cell::Cell<Option<layers::PopupTicket>>,
}

impl Default for CascaderState {
    fn default() -> Self {
        Self {
            open: false,
            query: String::new(),
            expanded: Vec::new(),
            active: (0, 0),
            bounds: None,
            popup_bounds: None,
            props: CascaderProps {
                selection: CascaderSelection::default(),
                options: Vec::new(),
                multiple: false,
                filterable: false,
                check_strictly: false,
                filter_method: None,
                lazy: false,
                disabled: false,
            },
            handlers: CascaderHandlers::default(),
            last_selection: CascaderSelection::default(),
            scrolls: Vec::new(),
            last_active: None,
            layer: Default::default(),
        }
    }
}

impl CascaderState {
    fn sync_selection(&mut self, selection: CascaderSelection) {
        if self.last_selection == selection {
            return;
        }
        self.last_selection = selection;
        if !self.open {
            self.query.clear();
        }
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.open == open {
            return;
        }
        self.open = open;
        if open {
            self.query.clear();
            let path = match &self.props.selection {
                CascaderSelection::Single(path) if !path.is_empty() => path.clone(),
                CascaderSelection::Multiple(paths) => paths.first().cloned().unwrap_or_default(),
                _ => Vec::new(),
            };
            self.expanded = path
                .iter()
                .take(path.len().saturating_sub(1))
                .cloned()
                .collect();
            self.active = (self.expanded.len(), 0);
        } else {
            self.query.clear();
        }
        if let Some(handler) = self.handlers.onvisiblechange.clone() {
            handler(open, window, cx);
        }
    }

    fn accept_input(&mut self, query: SharedString, window: &mut Window, cx: &mut App) {
        if self.props.disabled || !self.props.filterable {
            return;
        }
        self.set_open(true, window, cx);
        self.query = query.to_string();
        self.active = (0, 0);
    }

    /// Single guard for pointer clicks, keyboard activation and search
    /// results: disabled nodes are never selectable, lazy unloaded parents
    /// request children instead of being selected as leaves, and loaded
    /// parents expand (or select under `check_strictly`).
    fn activate_node(
        &mut self,
        path: Vec<SharedString>,
        node: CascaderOption,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.props.disabled || node.disabled {
            return;
        }
        if self.props.lazy
            && node.children.is_empty()
            && !node.leaf
            && let Some(handler) = self.handlers.onload.clone()
        {
            handler(path, window, cx);
            return;
        }
        if node.children.is_empty() || self.props.check_strictly {
            self.select_path(path, window, cx);
        } else {
            self.expanded = path;
            self.active = (self.expanded.len(), 0);
        }
    }

    fn select_path(&mut self, path: Vec<SharedString>, window: &mut Window, cx: &mut App) {
        if self.props.disabled || !path_selectable(&self.props.options, &path) {
            return;
        }
        let selection = if self.props.multiple {
            let mut paths = match &self.props.selection {
                CascaderSelection::Multiple(paths) => paths.clone(),
                _ => Vec::new(),
            };
            if let Some(index) = paths.iter().position(|selected| selected == &path) {
                paths.remove(index);
            } else {
                paths.push(path);
            }
            CascaderSelection::Multiple(paths)
        } else {
            self.query.clear();
            self.set_open(false, window, cx);
            CascaderSelection::Single(path)
        };
        self.props.selection = selection.clone();
        self.last_selection = selection.clone();
        if let Some(handler) = self.handlers.onchange.clone() {
            handler(selection, window, cx);
        }
    }

    fn clear(&mut self, window: &mut Window, cx: &mut App) {
        if self.props.disabled {
            return;
        }
        let selection = if self.props.multiple {
            CascaderSelection::Multiple(Vec::new())
        } else {
            CascaderSelection::Single(Vec::new())
        };
        self.props.selection = selection.clone();
        self.last_selection = selection.clone();
        if let Some(handler) = self.handlers.onchange.clone() {
            handler(selection, window, cx);
        }
        if let Some(handler) = self.handlers.onclear.clone() {
            handler(window, cx);
        }
        self.set_open(false, window, cx);
    }

    fn navigate(&mut self, direction: i32) {
        let nodes = column_nodes(&self.props.options, &self.expanded, self.active.0);
        if nodes.is_empty() {
            self.active.1 = 0;
            return;
        }
        let mut index = self.active.1.min(nodes.len() - 1);
        for _ in 0..nodes.len() {
            index = (index as i32 + direction).rem_euclid(nodes.len() as i32) as usize;
            if nodes.get(index).is_some_and(|(_, node)| !node.disabled) {
                self.active.1 = index;
                return;
            }
        }
    }

    fn key(&mut self, key: &str, window: &mut Window, cx: &mut App) -> bool {
        if self.props.disabled {
            return false;
        }
        if !self.query.is_empty() {
            let paths = filtered_paths(
                &self.props.options,
                &self.query,
                self.props.check_strictly,
                self.props.filter_method.as_ref(),
            );
            match key {
                "up" | "down" => {
                    if !paths.is_empty() {
                        self.active.1 = (self.active.1 as i32 + if key == "down" { 1 } else { -1 })
                            .rem_euclid(paths.len() as i32)
                            as usize;
                    }
                    return true;
                }
                "enter" => {
                    if let Some(path) = paths.get(self.active.1) {
                        self.select_path(path.clone(), window, cx);
                    }
                    return true;
                }
                "escape" => {
                    self.query.clear();
                    self.set_open(false, window, cx);
                    return true;
                }
                _ => return false,
            }
        }
        match key {
            "down" | "up" => {
                if !self.open {
                    self.set_open(true, window, cx);
                }
                self.navigate(if key == "down" { 1 } else { -1 });
                true
            }
            "left" => {
                if self.active.0 > 0 {
                    self.active.0 -= 1;
                    self.expanded.truncate(self.active.0);
                    self.active.1 = 0;
                }
                true
            }
            "right" => {
                let nodes = column_nodes(&self.props.options, &self.expanded, self.active.0);
                if let Some((path, node)) = nodes.get(self.active.1)
                    && !node.disabled
                {
                    if !node.children.is_empty() {
                        self.expanded = path.clone();
                        self.active = (self.active.0 + 1, 0);
                    } else if self.props.lazy
                        && !node.leaf
                        && let Some(handler) = self.handlers.onload.clone()
                    {
                        handler(path.clone(), window, cx);
                    }
                }
                true
            }
            "enter" => {
                if !self.open {
                    self.set_open(true, window, cx);
                } else if let Some((path, node)) =
                    column_nodes(&self.props.options, &self.expanded, self.active.0)
                        .get(self.active.1)
                {
                    self.activate_node(path.clone(), node.clone(), window, cx);
                }
                true
            }
            "escape" => {
                self.set_open(false, window, cx);
                true
            }
            _ => false,
        }
    }
}

fn column_nodes(
    options: &[CascaderOption],
    expanded: &[SharedString],
    column: usize,
) -> Vec<(Vec<SharedString>, CascaderOption)> {
    let mut nodes: Vec<_> = options
        .iter()
        .cloned()
        .map(|node| (vec![node.value.clone()], node))
        .collect();
    let mut path = Vec::new();
    for value in expanded.iter().take(column) {
        path.push(value.clone());
        let Some((_, node)) = nodes.iter().find(|(_, node)| node.value == *value) else {
            return Vec::new();
        };
        nodes = node
            .children
            .iter()
            .cloned()
            .map(|child| {
                let mut child_path = path.clone();
                child_path.push(child.value.clone());
                (child_path, child)
            })
            .collect();
    }
    nodes
}

fn leaf_paths(
    options: &[CascaderOption],
    prefix: &[SharedString],
    out: &mut Vec<Vec<SharedString>>,
) {
    for option in options {
        let mut path = prefix.to_vec();
        path.push(option.value.clone());
        if option.children.is_empty() {
            out.push(path);
        } else {
            leaf_paths(&option.children, &path, out);
        }
    }
}

fn filtered_paths(
    options: &[CascaderOption],
    query: &str,
    check_strictly: bool,
    filter_method: Option<&FilterMethod>,
) -> Vec<Vec<SharedString>> {
    let query = query.to_lowercase();
    let mut paths = Vec::new();
    if check_strictly {
        all_paths(options, &[], &mut paths);
    } else {
        leaf_paths(options, &[], &mut paths);
    }
    paths.retain(|path| {
        path_selectable(options, path)
            && path.iter().enumerate().any(|(index, _)| {
                path.get(..=index)
                    .and_then(|prefix| node_for_path(options, prefix))
                    .is_some_and(|node| match filter_method {
                        // A host predicate, when present, is the only filter:
                        // the default label match must not resurrect nodes
                        // the host explicitly rejected.
                        Some(method) => method(node, &query),
                        None => node.label.to_lowercase().contains(&query),
                    })
            })
    });
    paths
}

/// A path is selectable only when no node along it is disabled; Element Plus
/// disables the whole subtree under a disabled node.
fn path_selectable(options: &[CascaderOption], path: &[SharedString]) -> bool {
    let mut nodes = options;
    for value in path {
        let Some(node) = nodes.iter().find(|node| node.value == *value) else {
            return false;
        };
        if node.disabled {
            return false;
        }
        nodes = &node.children;
    }
    true
}

fn all_paths(
    options: &[CascaderOption],
    prefix: &[SharedString],
    out: &mut Vec<Vec<SharedString>>,
) {
    for option in options {
        let mut path = prefix.to_vec();
        path.push(option.value.clone());
        out.push(path.clone());
        all_paths(&option.children, &path, out);
    }
}

fn node_for_path<'a>(
    options: &'a [CascaderOption],
    path: &[SharedString],
) -> Option<&'a CascaderOption> {
    let mut nodes = options;
    let mut selected = None;
    for value in path {
        selected = nodes.iter().find(|node| node.value == *value);
        let node = selected?;
        nodes = &node.children;
    }
    selected
}

fn path_labels(path: &[SharedString], options: &[CascaderOption]) -> Vec<SharedString> {
    let mut nodes = options;
    let mut labels = Vec::new();
    for value in path {
        let Some(node) = nodes.iter().find(|node| node.value == *value) else {
            break;
        };
        labels.push(node.label.clone());
        nodes = &node.children;
    }
    labels
}

fn selection_paths(selection: &CascaderSelection) -> Vec<&Vec<SharedString>> {
    match selection {
        CascaderSelection::Single(path) => (!path.is_empty()).then_some(path).into_iter().collect(),
        CascaderSelection::Multiple(paths) => paths.iter().collect(),
    }
}

/// An Element Plus hierarchical selector.
#[derive(IntoElement)]
#[must_use]
pub struct Cascader {
    scrollbar_always: bool,
    max_height: Option<f32>,
    id: ElementId,
    selection: CascaderSelection,
    options: Vec<CascaderOption>,
    multiple: bool,
    filterable: bool,
    check_strictly: bool,
    filter_method: Option<FilterMethod>,
    option_render: Option<OptionRender>,
    lazy: bool,
    onload: Option<LoadHandler>,
    show_all_levels: bool,
    separator: SharedString,
    size: InputSize,
    disabled: bool,
    clearable: bool,
    placeholder: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    onchange: Option<ChangeHandler>,
    onvisiblechange: Option<VisibleHandler>,
    onclear: Option<FocusHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
}

/// Creates a cascader.
#[track_caller]
pub fn el_cascader() -> Cascader {
    Cascader::new()
}

impl Default for Cascader {
    fn default() -> Self {
        Self {
            scrollbar_always: false,
            max_height: None,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            selection: CascaderSelection::default(),
            options: Vec::new(),
            multiple: false,
            filterable: false,
            check_strictly: false,
            filter_method: None,
            option_render: None,
            lazy: false,
            onload: None,
            show_all_levels: true,
            separator: " / ".into(),
            size: InputSize::Default,
            disabled: false,
            clearable: false,
            placeholder: None,
            accessibility_label: None,
            header: None,
            footer: None,
            onchange: None,
            onvisiblechange: None,
            onclear: None,
            onfocus: None,
            onblur: None,
        }
    }
}

impl Cascader {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    pub fn new() -> Self {
        Self::default()
    }

    /// Caps the cascader column and filter-result height in logical pixels;
    /// overflowing content scrolls inside internal scrollbars. Unset uses the
    /// available window height. Values are always clamped to the window
    /// viewport.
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

    pub fn selection(mut self, selection: CascaderSelection) -> Self {
        self.selection = selection;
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

    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    /// Allows parent nodes to be selected directly, like `check-strictly`.
    pub fn check_strictly(mut self, strict: bool) -> Self {
        self.check_strictly = strict;
        self
    }

    /// Overrides the default label/path filtering.
    pub fn filter_method(
        mut self,
        method: impl Fn(&CascaderOption, &str) -> bool + 'static,
    ) -> Self {
        self.filter_method = Some(Rc::new(method));
        self
    }

    /// Replaces each option's text with custom native content.
    pub fn option_render(
        mut self,
        render: impl Fn(&CascaderOption) -> AnyElement + 'static,
    ) -> Self {
        self.option_render = Some(Rc::new(render));
        self
    }

    pub fn show_all_levels(mut self, show: bool) -> Self {
        self.show_all_levels = show;
        self
    }

    pub fn separator(mut self, separator: impl Into<SharedString>) -> Self {
        self.separator = separator.into();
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

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    #[track_caller]
    /// Enables lazy child loading for non-leaf nodes with no children.
    pub fn lazy(mut self, lazy: bool) -> Self {
        self.lazy = lazy;
        self
    }

    /// Receives the node path when a lazy node is activated; the host updates
    /// `options` with the loaded children.
    pub fn onload(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onload = Some(Rc::new(handler));
        self
    }

    pub fn onchange(
        mut self,
        handler: impl Fn(CascaderSelection, &mut Window, &mut App) + 'static,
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
    state: gpui::Entity<CascaderState>,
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

impl RenderOnce for Cascader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Cascader {
            scrollbar_always,
            max_height,
            id,
            selection,
            options,
            multiple,
            filterable,
            check_strictly,
            filter_method,
            option_render,
            lazy,
            onload,
            show_all_levels,
            separator,
            size,
            disabled,
            clearable,
            placeholder,
            accessibility_label,
            header,
            footer,
            onchange,
            onvisiblechange,
            onclear,
            onfocus,
            onblur,
        } = self;
        let props = CascaderProps {
            selection: selection.clone(),
            options: options.clone(),
            multiple,
            filterable,
            check_strictly,
            filter_method,
            lazy,
            disabled,
        };
        let handlers = CascaderHandlers {
            onchange,
            onvisiblechange,
            onclear,
            onfocus,
            onblur,
            onload,
        };
        let state = window.use_keyed_state(id.clone(), cx, |_, _| CascaderState::default());
        state.update(cx, |state, _| {
            state.props = props.clone();
            state.handlers = handlers;
        });
        state.update(cx, |state, _| state.sync_selection(selection.clone()));
        let open = state.read(cx).open && !disabled;
        let popup_layer = layers::sync(window, cx, open, &state, |state| &state.layer);
        let query = state.read(cx).query.clone();
        let display = if !query.is_empty() {
            query.clone()
        } else {
            selection_paths(&selection)
                .iter()
                .map(|path| {
                    let labels = path_labels(path, &options);
                    if show_all_levels {
                        labels.join(separator.as_ref())
                    } else {
                        labels.last().cloned().unwrap_or_default().to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        let locale = Locale::current(cx);
        let theme = Theme::current(cx);
        let popup_metrics = crate::menu::popup_list_metrics(&theme);
        let mut input = el_input()
            .id(ElementId::NamedChild(Arc::new(id.clone()), "input".into()))
            .value(display)
            .placeholder(placeholder.unwrap_or_else(|| locale.cascader_placeholder().into()))
            .combo_expanded(open)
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
                move |reported, window, cx| {
                    state.update(cx, |state, cx| state.accept_input(reported, window, cx))
                }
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
            let viewport_limit = (viewport.height - px(16.)).max(px(0.));
            let list_max_height = max_height
                .map(|height| px(height).min(viewport_limit))
                .unwrap_or(viewport_limit);
            let column_h = list_max_height;
            let mut panel = div()
                .id(ElementId::NamedChild(Arc::new(id.clone()), "panel".into()))
                .debug_selector(|| "cascader-panel".into())
                .flex()
                .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
                .rounded(px(theme.radii().multiline))
                .border_1()
                .border_color(rgb(theme.border_lighter()))
                .bg(rgb(theme.overlay_background()))
                .shadow(theme.overlay_shadow())
                .occlude();
            let spacing = theme.spacing_tokens();
            if let Some(header) = header {
                panel = panel.child(
                    div()
                        .px(px(spacing.small))
                        .py(px(spacing.small))
                        .border_b_1()
                        .child(header),
                );
            }
            if query.is_empty() {
                let column_count = state.read(cx).expanded.len() + 1;
                state.update(cx, |state, _| {
                    while state.scrolls.len() < column_count {
                        state.scrolls.push(gpui::ScrollHandle::new());
                    }
                });
                let active = state.read(cx).active;
                if state.read(cx).last_active != Some(active) {
                    state.update(cx, |state, _| state.last_active = Some(active));
                    if let Some(scroll) = state.read(cx).scrolls.get(active.0).cloned() {
                        let top = active.1 as f32 * 34.;
                        let offset = scroll.offset().y;
                        let top_px = -f32::from(offset);
                        let viewport = f32::from(column_h);
                        if top < top_px {
                            scroll.set_offset(point(px(0.), px(-top)));
                        } else if top + 34. > top_px + viewport {
                            scroll.set_offset(point(px(0.), px(-(top + 34. - viewport))));
                        }
                    }
                }
                for column in 0..column_count {
                    let nodes = column_nodes(&options, &state.read(cx).expanded, column);
                    let scroll = state
                        .read(cx)
                        .scrolls
                        .get(column)
                        .cloned()
                        .unwrap_or_default();
                    let mut list = div()
                        .id(ElementId::NamedChild(
                            Arc::new(id.clone()),
                            format!("column-{column}").into(),
                        ))
                        .role(gpui::Role::ListBox)
                        .w(px(160.))
                        .max_h(column_h)
                        .py(px(popup_metrics.popup_padding))
                        .overflow_y_scroll()
                        .track_scroll(&scroll)
                        .on_scroll(|_, _, cx| cx.stop_propagation());
                    let row_height = 34.;
                    let virtualize = nodes.len() > 40;
                    let (first, last) = if virtualize {
                        let viewport = f32::from(column_h);
                        let content = nodes.len() as f32 * row_height;
                        let max_offset = (content - viewport).max(0.);
                        let offset = (-f32::from(scroll.offset().y)).min(max_offset);
                        if -f32::from(scroll.offset().y) > max_offset {
                            scroll.set_offset(point(px(0.), px(-max_offset)));
                        }
                        let visible = (viewport / row_height).ceil() as usize + 2;
                        let first = (offset / row_height).floor().max(0.) as usize;
                        let first = first.saturating_sub(2).min(nodes.len().saturating_sub(1));
                        (first, (first + visible + 2).min(nodes.len()))
                    } else {
                        (0, nodes.len())
                    };
                    if virtualize && first > 0 {
                        list = list.child(div().flex_none().h(px(first as f32 * row_height)));
                    }
                    for (index, (path, node)) in nodes
                        .iter()
                        .cloned()
                        .enumerate()
                        .skip(first)
                        .take(last.saturating_sub(first))
                    {
                        let selected = selection_paths(&selection).iter().any(|selected| {
                            *selected == &path
                                || selected.starts_with(&path) && !node.children.is_empty()
                        });
                        let active = state.read(cx).active == (column, index);
                        let mut row = div()
                            .id(ElementId::NamedChild(
                                Arc::new(id.clone()),
                                format!("node-{column}-{index}").into(),
                            ))
                            .role(gpui::Role::ListBoxOption)
                            .aria_label(node.label.clone())
                            .aria_selected(selected)
                            .when(!node.children.is_empty() || (lazy && !node.leaf), |el| {
                                el.aria_expanded(
                                    state.read(cx).expanded.get(column) == Some(&node.value),
                                )
                            })
                            .flex_none()
                            .h(px(34.))
                            .mx(px(popup_metrics.item_inset))
                            .rounded(px(popup_metrics.item_radius))
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .px(px(popup_metrics.item_padding_x))
                            .text_size(px(14.))
                            .whitespace_nowrap()
                            .truncate()
                            .text_color(if node.disabled {
                                rgb(theme.disabled_text())
                            } else if selected {
                                theme.colors().brand.to_rgb()
                            } else {
                                rgb(theme.regular_text())
                            })
                            .when(active && !node.disabled, |el| {
                                el.bg(rgb(theme.fill(crate::theme::Fill::Light)))
                            })
                            .when(!node.disabled, |el| {
                                el.hover(|style| {
                                    style.bg(rgb(theme.fill(crate::theme::Fill::Light)))
                                })
                            })
                            .child(match option_render.as_ref() {
                                Some(render) => render(&node),
                                None => node.label.clone().into_any_element(),
                            });
                        if !node.children.is_empty() || (lazy && !node.leaf) {
                            row = row.child(div().flex_1()).child(
                                el_component_icon("arrow-right")
                                    .size(12.)
                                    .color(rgb(theme.secondary_text())),
                            );
                        } else if multiple && selected {
                            row = row.child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .justify_end()
                                    .child(el_component_icon("check").size(12.)),
                            );
                        }
                        row = row.on_click({
                            let state = state.clone();
                            let path = path.clone();
                            let node = node.clone();
                            move |_, window, cx| {
                                cx.stop_propagation();
                                state.update(cx, |state, cx| {
                                    state.activate_node(path.clone(), node.clone(), window, cx)
                                });
                                window.refresh();
                            }
                        });
                        list = list.child(row);
                    }
                    if virtualize && last < nodes.len() {
                        list = list.child(
                            div()
                                .flex_none()
                                .h(px((nodes.len() - last) as f32 * row_height)),
                        );
                    }
                    panel = panel.child(
                        crate::el_scrollbar()
                            .id((id.clone(), format!("column-scrollbar-{column}")))
                            .axis(gpui::Axis::Vertical)
                            .always(scrollbar_always)
                            .decorate(list, scroll),
                    );
                }
            } else {
                let paths = filtered_paths(
                    &options,
                    &query,
                    props.check_strictly,
                    props.filter_method.as_ref(),
                );
                let mut list = div()
                    .id(ElementId::NamedChild(
                        Arc::new(id.clone()),
                        "results".into(),
                    ))
                    .role(gpui::Role::ListBox)
                    .w(px(280.))
                    .py(px(popup_metrics.popup_padding));
                for (index, path) in paths.into_iter().enumerate() {
                    let labels = path_labels(&path, &options).join(separator.as_ref());
                    let active = state.read(cx).active.1 == index;
                    list = list.child(
                        div()
                            .id(ElementId::NamedChild(
                                Arc::new(id.clone()),
                                format!("result-{index}").into(),
                            ))
                            .role(gpui::Role::ListBoxOption)
                            .aria_label(labels.clone())
                            .aria_selected(selection_paths(&selection).contains(&&path))
                            .h(px(34.))
                            .mx(px(popup_metrics.item_inset))
                            .rounded(px(popup_metrics.item_radius))
                            .flex()
                            .items_center()
                            .px(px(popup_metrics.item_padding_x))
                            .text_size(px(14.))
                            .whitespace_nowrap()
                            .truncate()
                            .when(active, |el| {
                                el.bg(rgb(theme.fill(crate::theme::Fill::Light)))
                            })
                            .child(labels)
                            .on_click({
                                let state = state.clone();
                                let path = path.clone();
                                move |_, window, cx| {
                                    cx.stop_propagation();
                                    state.update(cx, |state, cx| {
                                        state.select_path(path.clone(), window, cx)
                                    });
                                    window.refresh();
                                }
                            }),
                    );
                }
                panel = panel.child(
                    div().w(px(280.)).child(
                        crate::el_scrollbar()
                            .id((id.clone(), "results-scrollbar"))
                            .always(scrollbar_always)
                            .axis(gpui::Axis::Vertical)
                            .keyboard(false)
                            .max_height(f32::from(list_max_height))
                            .child(list),
                    ),
                );
            }
            if let Some(footer) = footer {
                panel = panel.child(
                    div()
                        .px(px(spacing.small))
                        .py(px(spacing.small))
                        .border_t_1()
                        .child(footer),
                );
            }
            panel = panel.child(measure(state.clone(), true, None));
            root = root.child(
                deferred(
                    anchored()
                        .attach(target, gpui::Anchor::BottomLeft)
                        .offset(point(px(0.), px(4.)))
                        .snap_to_window_with_margin(px(4.))
                        .child(panel),
                )
                .with_priority(popup_layer),
            );
        } else {
            state.update(cx, |state, _| {
                state.popup_bounds = None;
                for scroll in &state.scrolls {
                    scroll.set_offset(point(px(0.), px(0.)));
                }
            });
        }
        root.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_option_content_is_optional() {
        let cascader =
            el_cascader().option_render(|option| option.label().clone().into_any_element());
        assert!(cascader.option_render.is_some());
    }

    #[test]
    fn lazy_loading_and_leaf_marking_are_configurable() {
        let option = CascaderOption::new("a", "A").leaf(true);
        assert!(option.leaf);
        let cascader = el_cascader().lazy(true).onload(|_, _, _| {});
        assert!(cascader.lazy);
        assert!(cascader.onload.is_some());
    }

    fn options() -> Vec<CascaderOption> {
        vec![CascaderOption::new("guide", "Guide").children([
            CascaderOption::new("components", "Components").children([
                CascaderOption::new("button", "Button"),
                CascaderOption::new("input", "Input"),
            ]),
            CascaderOption::new("layout", "Layout"),
        ])]
    }

    #[test]
    fn columns_follow_the_expanded_path() {
        let roots = column_nodes(&options(), &[], 0);
        assert_eq!(roots.len(), 1);
        assert_eq!(roots[0].1.label, "Guide");
        let children = column_nodes(&options(), &["guide".into()], 1);
        assert_eq!(children.len(), 2);
        assert_eq!(
            children[0].0,
            vec![
                SharedString::from("guide"),
                SharedString::from("components")
            ]
        );
        let leaves = column_nodes(&options(), &["guide".into(), "components".into()], 2);
        assert_eq!(leaves.len(), 2);
        assert_eq!(leaves[1].1.label, "Input");
    }

    #[test]
    fn filtering_matches_parent_labels_and_returns_leaf_paths() {
        assert_eq!(
            filtered_paths(&options(), "component", false, None),
            [
                vec![
                    SharedString::from("guide"),
                    SharedString::from("components"),
                    SharedString::from("button"),
                ],
                vec![
                    SharedString::from("guide"),
                    SharedString::from("components"),
                    SharedString::from("input"),
                ],
            ]
        );
        assert_eq!(
            filtered_paths(&options(), "input", false, None),
            [vec![
                SharedString::from("guide"),
                SharedString::from("components"),
                SharedString::from("input"),
            ]]
        );
    }

    #[test]
    fn path_labels_include_every_nested_level() {
        assert_eq!(
            path_labels(
                &["guide".into(), "components".into(), "input".into()],
                &options(),
            ),
            ["Guide", "Components", "Input"]
        );
    }

    #[test]
    fn strict_filtering_can_select_parents_and_use_custom_methods() {
        let strict = filtered_paths(&options(), "component", true, None);
        assert!(strict.contains(&vec!["guide".into(), "components".into()]));
        let method: FilterMethod = Rc::new(|node: &CascaderOption, query: &str| {
            node.value.as_ref() == "button" && query == "custom"
        });
        assert_eq!(
            filtered_paths(&options(), "custom", false, Some(&method)),
            [vec![
                SharedString::from("guide"),
                SharedString::from("components"),
                SharedString::from("button"),
            ]]
        );
    }

    #[gpui::test]
    fn leaf_selection_reports_the_full_path(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<CascaderState>,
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
                let state = cx.new(|_| CascaderState::default());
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
                state.activate_node(
                    vec!["guide".into(), "components".into(), "input".into()],
                    CascaderOption::new("input", "Input"),
                    window,
                    cx,
                )
            });
            assert!(!state.read(cx).open);
        });
        assert_eq!(
            *changes.borrow(),
            [CascaderSelection::Single(vec![
                "guide".into(),
                "components".into(),
                "input".into(),
            ])]
        );
    }

    #[test]
    fn filtering_skips_disabled_nodes_and_custom_rejections() {
        let mut root = CascaderOption::new("guide", "Guide");
        let mut disabled = CascaderOption::new("components", "Components").disabled(true);
        disabled.set_children(vec![CascaderOption::new("button", "Button")]);
        root.set_children(vec![disabled, CascaderOption::new("layout", "Layout")]);
        let tree = vec![root];
        // A disabled subtree never reaches the results, even when its label
        // matches the query.
        assert_eq!(
            filtered_paths(&tree, "components", false, None),
            Vec::<Vec<SharedString>>::new()
        );
        assert_eq!(
            filtered_paths(&tree, "button", false, None),
            Vec::<Vec<SharedString>>::new()
        );
        assert_eq!(
            filtered_paths(&tree, "layout", false, None),
            [vec![
                SharedString::from("guide"),
                SharedString::from("layout")
            ]]
        );
        // A host predicate alone decides: a label match must not resurrect a
        // node the predicate rejected.
        let method: FilterMethod = Rc::new(|_, _: &str| false);
        assert_eq!(
            filtered_paths(&options(), "input", false, Some(&method)),
            Vec::<Vec<SharedString>>::new()
        );
    }

    #[gpui::test]
    fn activation_guards_disabled_and_lazy_nodes(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;
        struct Harness {
            state: gpui::Entity<CascaderState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(RefCell::new(Vec::new()));
        let loads = Rc::new(RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            let loads = loads.clone();
            move |_, cx| {
                let state = cx.new(|_| CascaderState::default());
                state.update(cx, |state, _| {
                    let mut root = CascaderOption::new("guide", "Guide");
                    root.set_children(vec![
                        CascaderOption::new("components", "Components").children([
                            CascaderOption::new("button", "Button"),
                            CascaderOption::new("input", "Input").disabled(true),
                        ]),
                        CascaderOption::new("lazy", "Lazy"),
                    ]);
                    state.props.options = vec![root];
                    state.props.lazy = true;
                    state.handlers.onload = Some(Rc::new({
                        let loads = loads.clone();
                        move |path, _, _| loads.borrow_mut().push(path)
                    }));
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
                state.set_open(true, window, cx);
                // Right on the loaded root expands it.
                state.key("right", window, cx);
            });
            assert_eq!(state.read(cx).expanded, vec![SharedString::from("guide")]);
            state.update(cx, |state, cx| {
                // Enter on the lazy, unloaded parent requests children instead
                // of selecting it as a leaf.
                state.active = (1, 1);
                state.key("enter", window, cx);
            });
            assert_eq!(
                *loads.borrow(),
                [vec![
                    SharedString::from("guide"),
                    SharedString::from("lazy")
                ]]
            );
            assert!(changes.borrow().is_empty());
            state.update(cx, |state, cx| {
                // Right on the same unloaded parent also triggers the load.
                state.key("right", window, cx);
            });
            assert_eq!(
                *loads.borrow(),
                [
                    vec![SharedString::from("guide"), SharedString::from("lazy")],
                    vec![SharedString::from("guide"), SharedString::from("lazy")],
                ]
            );
            state.update(cx, |state, cx| {
                // Enter on the disabled leaf never reports a selection.
                state.expanded = vec!["guide".into(), "components".into()];
                state.active = (2, 1);
                state.key("enter", window, cx);
            });
            assert!(changes.borrow().is_empty());
            state.update(cx, |state, cx| {
                // The selection guard also blocks a direct call.
                state.select_path(
                    vec!["guide".into(), "components".into(), "input".into()],
                    window,
                    cx,
                )
            });
            assert!(changes.borrow().is_empty());
            // Search results exclude the disabled leaf, so Enter over the
            // filtered list cannot select it either.
            state.update(cx, |state, cx| {
                state.query = "input".into();
                state.active = (0, 0);
                state.key("enter", window, cx);
            });
            assert!(changes.borrow().is_empty());
        });
    }

    #[gpui::test]
    fn typing_reports_the_visible_change_once(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;
        struct Harness {
            state: gpui::Entity<CascaderState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let visible = Rc::new(RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let visible = visible.clone();
            move |_, cx| {
                let state = cx.new(|_| CascaderState::default());
                state.update(cx, |state, _| {
                    state.props.options = options();
                    state.props.filterable = true;
                    state.handlers.onvisiblechange = Some(Rc::new({
                        let visible = visible.clone();
                        move |open, _, _| visible.borrow_mut().push(open)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| {
                state.accept_input("comp".into(), window, cx);
            });
            assert!(state.read(cx).open);
            assert_eq!(*visible.borrow(), [true]);
            assert_eq!(state.read(cx).query, "comp");
            // Typing while already open does not re-announce the panel.
            state.update(cx, |state, cx| {
                state.accept_input("components".into(), window, cx);
            });
            assert_eq!(*visible.borrow(), [true]);
            assert_eq!(state.read(cx).query, "components");
        });
    }

    #[gpui::test]
    fn ten_thousand_nodes_build_only_the_visible_column_window(cx: &mut gpui::TestAppContext) {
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
                    el_cascader()
                        .id("virtual-cascader")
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
    }

    #[test]
    fn max_height_is_configurable() {
        let cascader = el_cascader().max_height(160.);
        assert_eq!(cascader.max_height, Some(160.));
        assert_eq!(el_cascader().max_height(-4.).max_height, Some(0.));
        assert_eq!(el_cascader().max_height(f32::NAN).max_height, Some(0.));
    }

    #[gpui::test]
    fn max_height_and_window_cap_the_cascader_panel(cx: &mut gpui::TestAppContext) {
        struct Harness {
            max_height: Option<f32>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mut cascader =
                    el_cascader()
                        .id("height-cascader")
                        .options((0..40).map(|index| {
                            CascaderOption::new(format!("v{index}"), format!("Option {index}"))
                        }));
                if let Some(height) = self.max_height {
                    cascader = cascader.max_height(height);
                }
                div().p(px(20.)).w(px(240.)).child(cascader)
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
            .debug_bounds("cascader-panel")
            .expect("cascader panel");
        assert!(
            panel.size.height <= px(122.),
            "configured max_height should cap the cascader columns, got {}",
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
            .debug_bounds("cascader-panel")
            .expect("cascader panel");
        assert!(
            panel.size.height <= px(208.),
            "unset max_height should clamp to the 220px window, got {}",
            panel.size.height
        );
        assert!(
            panel.size.height >= px(150.),
            "the window cap should still allow a usable panel, got {}",
            panel.size.height
        );
    }
}

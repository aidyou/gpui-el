//! Element Plus Tree, a native file/settings tree.
//!
//! The data model is [`TreeNode`] (the same node type used by Cascader and
//! TreeSelect), with expansion, single/multiple selection, cascading checkboxes,
//! lazy children, filtering, custom node content, native drag/drop reporting,
//! keyboard navigation, and viewport-only rendering for large visible sets.
//!
//! Accessibility: the surface is a list, each row is a list item with its
//! level and expanded state, and selection is exposed through `aria_selected`.

use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

use gpui::{
    AnyElement, App, Div, ElementId, Entity, FocusHandle, Hsla, IntoElement, KeyDownEvent,
    RenderOnce, SharedString, Window, div, prelude::*, px, rgb,
};

use crate::{CascaderOption, Locale, Theme, el_checkbox, el_input, tokens};

/// Public tree node alias. Build it with [`CascaderOption::new`].
pub type TreeNode = CascaderOption;

const ROW_HEIGHT: f32 = 28.;
const INDENT: f32 = 16.;

type SelectionHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type ExpandHandler = Rc<dyn Fn(&SharedString, bool, &mut Window, &mut App)>;
type NodeRender = Rc<dyn Fn(&TreeNode, bool) -> AnyElement>;
type LoadHandler = Rc<dyn Fn(&TreeNode, &mut Window, &mut App) -> Vec<TreeNode>>;
type MoveHandler = Rc<dyn Fn(&SharedString, &SharedString, &mut Window, &mut App)>;
type FilterMethod = Rc<dyn Fn(&TreeNode, &str) -> bool>;

struct TreeHint(SharedString);

impl gpui::Render for TreeHint {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.colors();
        div()
            .px(px(8.))
            .py(px(4.))
            .rounded(px(theme.radii().small_control))
            .bg(colors.inverse_surface)
            .text_color(colors.inverse_text)
            .text_size(px(tokens::font_size::SMALL))
            .child(self.0.clone())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CheckState {
    Unchecked,
    Indeterminate,
    Checked,
}

#[derive(Clone)]
struct VisibleRow {
    node: TreeNode,
    depth: usize,
    path: Vec<SharedString>,
    has_children: bool,
    parent: Option<SharedString>,
    /// For every level up to and including this row, whether that node is the
    /// last visible sibling. Drives the optional connector lines.
    last_flags: Vec<bool>,
}

#[derive(Clone)]
struct TreeProps {
    nodes: Vec<TreeNode>,
    multiple: bool,
    disabled: bool,
    filter_method: Option<FilterMethod>,
    lazy: bool,
    load: Option<LoadHandler>,
}

struct TreeState {
    props: TreeProps,
    expanded: BTreeSet<SharedString>,
    selected: BTreeSet<SharedString>,
    active: Option<SharedString>,
    focus: FocusHandle,
    scroll: gpui::ScrollHandle,
    initialized: bool,
    loaded: BTreeSet<SharedString>,
    loaded_children: BTreeMap<SharedString, Vec<TreeNode>>,
    loading: BTreeSet<SharedString>,
    query: String,
    typeahead: String,
}

impl TreeState {
    fn new(cx: &mut gpui::Context<Self>) -> Self {
        Self {
            props: TreeProps {
                nodes: Vec::new(),
                multiple: false,
                disabled: false,
                filter_method: None,
                lazy: false,
                load: None,
            },
            expanded: BTreeSet::new(),
            selected: BTreeSet::new(),
            active: None,
            focus: cx.focus_handle(),
            scroll: gpui::ScrollHandle::new(),
            initialized: false,
            loaded: BTreeSet::new(),
            loaded_children: BTreeMap::new(),
            loading: BTreeSet::new(),
            query: String::new(),
            typeahead: String::new(),
        }
    }

    fn visible_rows(&self) -> Vec<VisibleRow> {
        let mut rows = if self.query.trim().is_empty() {
            flatten_visible(&self.props.nodes, &self.expanded)
        } else {
            flatten_filtered(
                &self.props.nodes,
                &self.expanded,
                self.query.trim(),
                self.props.filter_method.as_ref(),
            )
        };
        if self.props.lazy {
            for row in &mut rows {
                if row.node.child_options().is_empty() && !row.node.is_leaf() {
                    row.has_children = true;
                }
            }
        }
        rows
    }

    fn enabled_rows(&self) -> Vec<VisibleRow> {
        self.visible_rows()
            .into_iter()
            .filter(|row| !row.node.is_disabled())
            .collect()
    }

    fn select(&mut self, key: SharedString) -> bool {
        if self.props.disabled {
            return false;
        }
        if self.props.multiple {
            if !self.selected.remove(&key) {
                self.selected.insert(key);
            }
        } else {
            self.selected.clear();
            self.selected.insert(key);
        }
        true
    }

    fn toggle_check(&mut self, key: SharedString) -> bool {
        if self.props.disabled {
            return false;
        }
        let Some(node) = find_node(&self.props.nodes, &key) else {
            return false;
        };
        if node.is_disabled() {
            return false;
        }
        if !self.props.multiple {
            return self.select(key);
        }
        let keys = subtree_keys(node);
        let all_selected = !keys.is_empty() && keys.iter().all(|key| self.selected.contains(key));
        for key in keys {
            if all_selected {
                self.selected.remove(&key);
            } else {
                self.selected.insert(key);
            }
        }
        true
    }

    fn step(&mut self, forward: bool) {
        let rows = self.enabled_rows();
        if rows.is_empty() {
            self.active = None;
            return;
        }
        let current = self
            .active
            .as_ref()
            .and_then(|key| rows.iter().position(|row| row.node.value() == key));
        let next = match (current, forward) {
            (Some(index), true) => (index + 1).min(rows.len() - 1),
            (Some(index), false) => index.saturating_sub(1),
            (None, true) => 0,
            (None, false) => rows.len() - 1,
        };
        if let Some(row) = rows.get(next) {
            self.active = Some(row.node.value().clone());
        }
    }

    fn home(&mut self, end: bool) {
        let rows = self.enabled_rows();
        self.active = rows
            .get(if end { rows.len().saturating_sub(1) } else { 0 })
            .map(|row| row.node.value().clone());
    }

    fn expand(&mut self, key: &SharedString, open: bool) -> bool {
        if open {
            self.expanded.insert(key.clone())
        } else {
            self.expanded.remove(key)
        }
    }

    fn toggle_branch(&mut self, key: &SharedString) -> (SharedString, bool) {
        let open = !self.expanded.contains(key);
        self.expand(key, open);
        self.active = Some(key.clone());
        (key.clone(), open)
    }

    fn key(
        &mut self,
        event: &KeyDownEvent,
        expand_on_activate: bool,
    ) -> (bool, Option<(SharedString, bool)>) {
        if self.props.disabled {
            return (false, None);
        }
        let rows = self.visible_rows();
        let current = self
            .active
            .as_ref()
            .and_then(|key| rows.iter().position(|row| row.node.value() == key));
        let mut expanded = None;
        match event.keystroke.key.as_ref() {
            "down" => self.step(true),
            "up" => self.step(false),
            "home" => self.home(false),
            "end" => self.home(true),
            "right" => {
                let Some(row) = current.and_then(|index| rows.get(index)) else {
                    return (false, None);
                };
                if row.has_children {
                    if self.expanded.contains(row.node.value()) {
                        let next = rows
                            .iter()
                            .skip(current.unwrap_or(0) + 1)
                            .find(|candidate| candidate.depth == row.depth + 1);
                        if let Some(next) = next {
                            self.active = Some(next.node.value().clone());
                        }
                    } else {
                        self.expanded.insert(row.node.value().clone());
                        expanded = Some((row.node.value().clone(), true));
                    }
                }
                return (true, expanded);
            }
            "left" => {
                let Some(row) = current.and_then(|index| rows.get(index)) else {
                    return (false, None);
                };
                if self.expanded.contains(row.node.value()) {
                    self.expanded.remove(row.node.value());
                    expanded = Some((row.node.value().clone(), false));
                } else if let Some(parent) = &row.parent {
                    self.active = Some(parent.clone());
                }
                return (true, expanded);
            }
            "enter" | "space" => {
                if expand_on_activate && event.is_held {
                    return (true, None);
                }
                let row = current.and_then(|index| rows.get(index)).or_else(|| {
                    if expand_on_activate {
                        rows.iter().find(|row| !row.node.is_disabled())
                    } else {
                        None
                    }
                });
                let Some(row) = row else {
                    return (false, None);
                };
                if row.node.is_disabled() {
                    return (false, None);
                }
                let key = row.node.value().clone();
                let activate_branch = expand_on_activate && row.has_children;
                self.active = Some(key.clone());
                self.select(key.clone());
                let expansion = activate_branch.then(|| self.toggle_branch(&key));
                return (true, expansion);
            }
            _ => {
                let Some(ch) = event.keystroke.key_char.as_deref().filter(|ch| {
                    ch.chars().count() == 1 && !ch.chars().next().is_some_and(char::is_control)
                }) else {
                    self.typeahead.clear();
                    return (false, None);
                };
                self.typeahead.push_str(ch);
                let needle = self.typeahead.to_lowercase();
                let target = rows.iter().find(|row| {
                    !row.node.is_disabled() && row.node.label().to_lowercase().starts_with(&needle)
                });
                let Some(target) = target else {
                    return (false, None);
                };
                self.active = Some(target.node.value().clone());
                return (true, None);
            }
        }
        (true, None)
    }
}

fn flatten_visible(nodes: &[TreeNode], expanded: &BTreeSet<SharedString>) -> Vec<VisibleRow> {
    #[allow(clippy::too_many_arguments)]
    fn walk(
        nodes: &[TreeNode],
        expanded: &BTreeSet<SharedString>,
        depth: usize,
        prefix: &[SharedString],
        parent: Option<&SharedString>,
        parent_flags: &[bool],
        out: &mut Vec<VisibleRow>,
    ) {
        for (index, node) in nodes.iter().enumerate() {
            let mut path = prefix.to_vec();
            path.push(node.value().clone());
            let mut flags = parent_flags.to_vec();
            flags.push(index + 1 == nodes.len());
            out.push(VisibleRow {
                node: node.clone(),
                depth,
                path: path.clone(),
                has_children: !node.child_options().is_empty(),
                parent: parent.cloned(),
                last_flags: flags.clone(),
            });
            if expanded.contains(node.value()) {
                walk(
                    node.child_options(),
                    expanded,
                    depth + 1,
                    &path,
                    Some(node.value()),
                    &flags,
                    out,
                );
            }
        }
    }
    let mut out = Vec::new();
    walk(nodes, expanded, 0, &[], None, &[], &mut out);
    out
}

/// Dashed geometry for the optional tree connectors: `│` through ancestors
/// that still have visible siblings, `├`/`└` into the row itself. The segments
/// are plain divs so they never join the text, hit testing, or clipboard.
fn connector_lines(row: &VisibleRow, color: Hsla) -> Div {
    let mut lines = div()
        .debug_selector({
            let key = row.node.value().clone();
            move || format!("tree-connector-{key}")
        })
        .absolute()
        .left(px(8.))
        .top_0()
        .h(px(ROW_HEIGHT))
        .w(px(row.depth as f32 * INDENT));
    let half = ROW_HEIGHT / 2.;
    for level in 0..row.depth {
        let x = level as f32 * INDENT + INDENT / 2.;
        let last = row.last_flags.get(level).copied().unwrap_or(true);
        if level + 1 == row.depth {
            let vertical = if last { half } else { ROW_HEIGHT };
            lines = lines
                .child(dashed_line(x, 0., 1., vertical, color))
                .child(dashed_line(x, half - 0.5, INDENT / 2., 1., color));
        } else if !last {
            lines = lines.child(dashed_line(x, 0., 1., ROW_HEIGHT, color));
        }
    }
    lines
}

/// One dashed 1 LP line: 2 LP ink, 2 LP gap, repeated along `length`.
fn dashed_line(x: f32, y: f32, width: f32, length: f32, color: Hsla) -> Div {
    let vertical = width <= 1.;
    let mut line = if vertical {
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(1.))
            .h(px(length))
    } else {
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(width))
            .h(px(1.))
    };
    line = line.flex().when(vertical, |el| el.flex_col());
    let mut offset = 0.;
    while offset < length {
        let ink = (length - offset).min(2.);
        let segment = if vertical {
            div().flex_none().w(px(1.)).h(px(ink))
        } else {
            div().flex_none().w(px(ink)).h(px(1.))
        };
        line = line.child(segment.bg(color));
        if offset + ink < length {
            line = line.child(if vertical {
                div().flex_none().w(px(1.)).h(px(2.))
            } else {
                div().flex_none().w(px(2.)).h(px(1.))
            });
        }
        offset += ink + 2.;
    }
    line
}

fn find_node<'a>(nodes: &'a [TreeNode], key: &SharedString) -> Option<&'a TreeNode> {
    for node in nodes {
        if node.value() == key {
            return Some(node);
        }
        if let Some(found) = find_node(node.child_options(), key) {
            return Some(found);
        }
    }
    None
}

fn set_node_children(nodes: &mut [TreeNode], key: &SharedString, children: Vec<TreeNode>) -> bool {
    for node in nodes {
        if node.value() == key {
            node.set_children(children);
            return true;
        }
        if set_node_children(node.child_options_mut(), key, children.clone()) {
            return true;
        }
    }
    false
}

fn subtree_keys(node: &TreeNode) -> Vec<SharedString> {
    fn walk(node: &TreeNode, out: &mut Vec<SharedString>) {
        if !node.is_disabled() {
            out.push(node.value().clone());
        }
        for child in node.child_options() {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    walk(node, &mut out);
    out
}

fn checkbox_state(node: &TreeNode, selected: &BTreeSet<SharedString>) -> CheckState {
    let keys = subtree_keys(node);
    let selected_count = keys.iter().filter(|key| selected.contains(*key)).count();
    if keys.is_empty() || selected_count == 0 {
        CheckState::Unchecked
    } else if selected_count == keys.len() {
        CheckState::Checked
    } else {
        CheckState::Indeterminate
    }
}

fn flatten_filtered(
    nodes: &[TreeNode],
    expanded: &BTreeSet<SharedString>,
    query: &str,
    matcher: Option<&FilterMethod>,
) -> Vec<VisibleRow> {
    let lowered = query.to_lowercase();
    fn matches(node: &TreeNode, raw: &str, lower: &str, matcher: Option<&FilterMethod>) -> bool {
        match matcher {
            // An explicit host predicate decides alone: a deliberate false must
            // not be overridden by the default label/value match.
            Some(matcher) => matcher(node, raw),
            None => {
                node.label().to_lowercase().contains(lower)
                    || node.value().to_lowercase().contains(lower)
            }
        }
    }
    /// Appends the visible rows in order and returns whether this subtree has
    /// a match. Descendants under a collapsed ancestor are collected too, so a
    /// deep match is reachable without mutating the user's expanded set.
    #[allow(clippy::too_many_arguments)]
    fn walk(
        nodes: &[TreeNode],
        expanded: &BTreeSet<SharedString>,
        raw: &str,
        lower: &str,
        matcher: Option<&FilterMethod>,
        depth: usize,
        prefix: &[SharedString],
        parent_flags: &[bool],
        out: &mut Vec<VisibleRow>,
    ) -> bool {
        // Collect each child's projected rows first: the last visible sibling
        // is only known after the whole sibling list is filtered.
        let mut entries: Vec<(bool, Vec<VisibleRow>)> = Vec::with_capacity(nodes.len());
        for node in nodes {
            let self_match = matches(node, raw, lower, matcher);
            let mut path = prefix.to_vec();
            path.push(node.value().clone());
            let mut flags = parent_flags.to_vec();
            // Patched to the real value once visible siblings are counted.
            flags.push(false);
            let mut child_rows = Vec::new();
            let child_match = walk(
                node.child_options(),
                expanded,
                raw,
                lower,
                matcher,
                depth + 1,
                &path,
                &flags,
                &mut child_rows,
            );
            let visible = self_match || child_match;
            let mut rows = Vec::new();
            if visible {
                rows.push(VisibleRow {
                    node: node.clone(),
                    depth,
                    path,
                    has_children: !node.child_options().is_empty(),
                    parent: prefix.last().cloned(),
                    last_flags: flags,
                });
                // A collapsed branch stays closed until the query is cleared,
                // but its matching path is shown while filtering.
                if expanded.contains(node.value()) || child_match {
                    rows.extend(child_rows);
                }
            }
            entries.push((visible, rows));
        }
        let last_visible = entries.iter().rposition(|(visible, _)| *visible);
        let mut any = false;
        for (index, (visible, rows)) in entries.into_iter().enumerate() {
            if !visible {
                continue;
            }
            any = true;
            let last = last_visible == Some(index);
            for mut row in rows {
                if let Some(slot) = row.last_flags.get_mut(depth) {
                    *slot = last;
                }
                out.push(row);
            }
        }
        any
    }
    let mut out = Vec::new();
    walk(
        nodes,
        expanded,
        query,
        &lowered,
        matcher,
        0,
        &[],
        &[],
        &mut out,
    );
    out
}

fn visible_window(rows_len: usize, offset: f32, max_height: f32) -> (usize, usize) {
    if rows_len == 0 {
        return (0, 0);
    }
    // Filtering can shrink the list under a stale scroll offset. Clamp to the
    // real content height, then to the last row, so the first painted frame
    // still shows rows instead of an empty placeholder.
    let content_height = rows_len as f32 * ROW_HEIGHT;
    let max_offset = (content_height - max_height).max(0.);
    let offset = offset.clamp(0., max_offset);
    let visible = (max_height / ROW_HEIGHT).ceil() as usize + 4;
    let first = ((offset / ROW_HEIGHT).floor() as usize)
        .saturating_sub(2)
        .min(rows_len - 1);
    (first, (first + visible).min(rows_len))
}

fn reveal_row(scroll: &gpui::ScrollHandle, index: usize, viewport: f32) {
    let top = index as f32 * ROW_HEIGHT;
    let current = -f32::from(scroll.offset().y);
    if top < current {
        scroll.set_offset(gpui::point(px(0.), px(-top)));
    } else if top + ROW_HEIGHT > current + viewport {
        scroll.set_offset(gpui::point(px(0.), px(-(top + ROW_HEIGHT - viewport))));
    }
}

fn can_move(nodes: &[TreeNode], dragged: &SharedString, target: &SharedString) -> bool {
    if dragged == target {
        return false;
    }
    find_node(nodes, dragged).is_some_and(|node| {
        find_node(node.child_options(), target).is_none() && find_node(nodes, target).is_some()
    })
}

fn ensure_children(
    state: &Entity<TreeState>,
    key: &SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    let (should_load, loader, node) = state.read_with(cx, |state, _| {
        let should_load = state.props.lazy
            && !state.loaded.contains(key)
            && !state.loading.contains(key)
            && find_node(&state.props.nodes, key)
                .is_some_and(|node| !node.is_leaf() && node.child_options().is_empty());
        (
            should_load,
            state.props.load.clone(),
            find_node(&state.props.nodes, key).cloned(),
        )
    });
    if should_load && let (Some(loader), Some(node)) = (loader, node) {
        state.update(cx, |state, _| {
            state.loading.insert(key.clone());
        });
        let children = loader(&node, window, cx);
        state.update(cx, |state, _| {
            set_node_children(&mut state.props.nodes, key, children.clone());
            state.loaded_children.insert(key.clone(), children);
            state.loaded.insert(key.clone());
            state.loading.remove(key);
        });
    }
}

fn dispatch_expansion(
    state: &Entity<TreeState>,
    key: &SharedString,
    open: bool,
    handler: Option<&ExpandHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    if open {
        ensure_children(state, key, window, cx);
    }
    if let Some(handler) = handler {
        handler(key, open, window, cx);
    }
}

struct DragPreview {
    label: SharedString,
}

impl gpui::Render for DragPreview {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.colors();
        div()
            .px(px(theme.spacing_tokens().default))
            .py(px(theme.spacing_tokens().tiny))
            .rounded(px(theme.radii().control))
            .bg(colors.inverse_surface)
            .text_color(colors.inverse_text)
            .child(self.label.clone())
    }
}
/// Creates an empty tree.
#[track_caller]
pub fn el_tree() -> Tree {
    Tree::default()
}

/// A native tree with expansion and selection.
#[derive(IntoElement)]
#[must_use]
pub struct Tree {
    scrollbar_always: bool,
    id: ElementId,
    nodes: Vec<TreeNode>,
    selected: Option<BTreeSet<SharedString>>,
    default_expanded: BTreeSet<SharedString>,
    multiple: bool,
    disabled: bool,
    show_checkbox: bool,
    show_expand_icon: bool,
    /// Draws dashed connector lines for the visible hierarchy; off by default.
    show_lines: bool,
    filterable: bool,
    filter: Option<String>,
    default_filter: String,
    filter_method: Option<FilterMethod>,
    lazy: bool,
    load: Option<LoadHandler>,
    draggable: bool,
    onmove: Option<MoveHandler>,
    accessibility_label: Option<SharedString>,
    height: Option<f32>,
    node_render: Option<NodeRender>,
    onselectionchange: Option<SelectionHandler>,
    onexpand: Option<ExpandHandler>,
}

impl Default for Tree {
    fn default() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            nodes: Vec::new(),
            selected: None,
            default_expanded: BTreeSet::new(),
            multiple: false,
            disabled: false,
            show_checkbox: false,
            show_expand_icon: true,
            show_lines: false,
            filterable: false,
            filter: None,
            default_filter: String::new(),
            filter_method: None,
            lazy: false,
            load: None,
            draggable: false,
            onmove: None,
            accessibility_label: None,
            height: None,
            node_render: None,
            onselectionchange: None,
            onexpand: None,
        }
    }
}

impl Tree {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn nodes(mut self, nodes: impl IntoIterator<Item = TreeNode>) -> Self {
        self.nodes = nodes.into_iter().collect();
        self
    }

    /// Sets the controlled selection keys.
    pub fn selected(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    pub fn default_expanded(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_expanded = keys.into_iter().map(Into::into).collect();
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Draws `│`, `├` and `└` connector lines for the projected hierarchy
    /// (filtered rows included). Off by default; lines never join selection,
    /// clipboard, or the accessibility tree.
    pub fn show_lines(mut self, show: bool) -> Self {
        self.show_lines = show;
        self
    }

    /// Shows a separate triangle for expanding or collapsing branches (default).
    ///
    /// When hidden, the icon column takes no space and activating a branch row
    /// by clicking it or pressing Enter/Space also toggles its expansion. Row
    /// selection, checkbox clicks, and Left/Right navigation still work.
    /// An active filter continues to reveal the ancestors of matching nodes.
    pub fn show_expand_icon(mut self, show: bool) -> Self {
        self.show_expand_icon = show;
        self
    }

    pub fn show_checkbox(mut self, show: bool) -> Self {
        self.show_checkbox = show;
        self
    }

    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }

    pub fn default_filter(mut self, filter: impl Into<String>) -> Self {
        self.default_filter = filter.into();
        self
    }

    pub fn filter_method(mut self, method: impl Fn(&TreeNode, &str) -> bool + 'static) -> Self {
        self.filter_method = Some(Rc::new(method));
        self
    }

    pub fn lazy(mut self, lazy: bool) -> Self {
        self.lazy = lazy;
        self
    }

    pub fn load(
        mut self,
        handler: impl Fn(&TreeNode, &mut Window, &mut App) -> Vec<TreeNode> + 'static,
    ) -> Self {
        self.load = Some(Rc::new(handler));
        self
    }

    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    pub fn onmove(
        mut self,
        handler: impl Fn(&SharedString, &SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onmove = Some(Rc::new(handler));
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = (height.is_finite() && height > 0.).then_some(height);
        self
    }

    pub fn node_render(self, render: impl Fn(&TreeNode) -> AnyElement + 'static) -> Self {
        self.node_render_with_expansion(move |node, _| render(node))
    }

    /// Replaces the label with content that can reflect whether the branch is
    /// open, including branches revealed by the active filter. Leaf nodes
    /// receive `false`. The last call to either node renderer wins.
    pub fn node_render_with_expansion(
        mut self,
        render: impl Fn(&TreeNode, bool) -> AnyElement + 'static,
    ) -> Self {
        self.node_render = Some(Rc::new(render));
        self
    }

    pub fn onselectionchange(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onselectionchange = Some(Rc::new(handler));
        self
    }

    pub fn onexpand(
        mut self,
        handler: impl Fn(&SharedString, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onexpand = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Tree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| TreeState::new(cx));
        state.update(cx, |state, _| {
            crate::sync_tab_stop(&mut state.focus, !self.disabled);
            state.props = TreeProps {
                nodes: self.nodes.clone(),
                multiple: self.multiple,
                disabled: self.disabled,
                filter_method: self.filter_method.clone(),
                lazy: self.lazy,
                load: self.load.clone(),
            };
            if !state.initialized {
                state.initialized = true;
                state.expanded = self.default_expanded.clone();
                state.query = self.default_filter.clone();
            }
            if let Some(filter) = &self.filter {
                state.query = filter.clone();
            }
            let loaded_children = state.loaded_children.clone();
            for (key, children) in loaded_children {
                set_node_children(&mut state.props.nodes, &key, children);
            }
            if let Some(selected) = &self.selected {
                state.selected = selected.clone();
            }
            if let Some(active) = &state.active
                && !state
                    .visible_rows()
                    .iter()
                    .any(|row| row.node.value() == active)
            {
                state.active = None;
            }
        });
        let rows = state.read(cx).visible_rows();
        let selected = state.read(cx).selected.clone();
        let expanded = state.read(cx).expanded.clone();
        let active = state.read(cx).active.clone();
        let focus = state.read(cx).focus.clone();
        let scroll = state.read(cx).scroll.clone();
        let theme = Theme::current(cx);
        let colors = theme.colors();
        let mac_inactive = cfg!(target_os = "macos") && !window.is_window_active();
        let selected_bg = if mac_inactive {
            rgb(theme.fill(crate::theme::Fill::Base))
        } else {
            rgb(theme.tint(colors.brand_u32(), 9))
        };
        let selected_text = if mac_inactive {
            colors.text_primary
        } else {
            colors.brand
        };
        let hover_bg = rgb(theme.fill(crate::theme::Fill::Light));
        let measured = f32::from(scroll.bounds().size.height);
        let max_height = self
            .height
            .unwrap_or_else(|| {
                if measured > 0. {
                    measured
                } else {
                    f32::from(window.viewport_size().height)
                }
            })
            .max(ROW_HEIGHT);
        let owner = window.current_view();
        let virtualize = rows.len() > 50;
        let (first, last) = if virtualize {
            visible_window(rows.len(), -f32::from(scroll.offset().y), max_height)
        } else {
            (0, rows.len())
        };
        let mut list = div()
            .id(ElementId::NamedChild(
                std::sync::Arc::new(self.id.clone()),
                "list".into(),
            ))
            .flex()
            .flex_col()
            .relative()
            .min_h_0()
            .flex_1()
            .debug_selector(|| "tree-list".into())
            .when_some(self.height, |el, height| el.h(px(height.max(ROW_HEIGHT))))
            .max_h(window.viewport_size().height)
            .when(self.height.is_none() && virtualize, |el| {
                el.child(
                    gpui::canvas(
                        move |bounds, window, cx| {
                            if (f32::from(bounds.size.height) - measured).abs() > 0.5 {
                                cx.notify(owner);
                                window.refresh();
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
            })
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .on_scroll(|_, _, cx| cx.stop_propagation());
        if virtualize && first > 0 {
            list = list.child(div().flex_none().h(px(first as f32 * ROW_HEIGHT)));
        }
        let expand_on_activate = !self.show_expand_icon;
        for (index, row) in rows
            .iter()
            .enumerate()
            .skip(first)
            .take(last.saturating_sub(first))
        {
            let key = row.node.value().clone();
            let is_selected = selected.contains(&key);
            let has_children = row.has_children;
            let is_open = has_children && expanded.contains(&key);
            let displays_children = rows
                .get(index + 1)
                .is_some_and(|next| next.depth > row.depth);
            let row_disabled = row.node.is_disabled();
            let is_active = active.as_ref() == Some(&key);
            let activate_branch = expand_on_activate && has_children;
            let row_focus = focus.clone();
            let row_key = key.clone();
            let row_state = state.clone();
            let toggle_state = state.clone();
            let selection = self.onselectionchange.clone();
            let row_expand_handler = self.onexpand.clone();
            let expand_handler = self.onexpand.clone();
            let node_render = self.node_render.clone();
            let mut item = div()
                .id(ElementId::NamedChild(
                    std::sync::Arc::new(self.id.clone()),
                    format!("row-{}", row.path.join("/")).into(),
                ))
                .debug_selector({
                    let key = key.to_string();
                    move || format!("tree-row-{key}")
                })
                .flex_none()
                .relative()
                .h(px(ROW_HEIGHT))
                .flex()
                .items_center()
                .gap(px(4.))
                .pl(px(8. + row.depth as f32 * INDENT))
                .pr(px(8.))
                .text_size(px(14.))
                .whitespace_nowrap()
                .truncate()
                .role(gpui::Role::TreeItem)
                .aria_label(row.node.label().clone())
                .aria_level(row.depth + 1)
                .aria_selected(is_selected)
                .when(has_children, |el| {
                    el.aria_expanded(is_open || displays_children)
                })
                .tooltip({
                    let label = row.node.label().clone();
                    move |_, cx| cx.new(|_| TreeHint(label.clone())).into()
                })
                .text_color(if row.node.is_disabled() {
                    rgb(theme.disabled_text())
                } else if is_selected {
                    selected_text.to_rgb()
                } else {
                    rgb(theme.regular_text())
                })
                .when(is_active && !row.node.is_disabled(), |el| el.bg(hover_bg))
                .when(is_selected, |el| el.bg(selected_bg))
                .when(!row.node.is_disabled(), |el| {
                    el.hover(move |style| style.bg(hover_bg))
                })
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    let (changed, expansion) = row_state.update(cx, |state, _| {
                        if state.props.disabled || (expand_on_activate && row_disabled) {
                            return (false, None);
                        }
                        state.active = Some(row_key.clone());
                        let changed = state.select(row_key.clone());
                        let expansion = activate_branch.then(|| state.toggle_branch(&row_key));
                        (changed, expansion)
                    });
                    if !changed {
                        return;
                    }
                    row_focus.focus(window, cx);
                    if let Some((key, open)) = expansion {
                        dispatch_expansion(
                            &row_state,
                            &key,
                            open,
                            row_expand_handler.as_ref(),
                            window,
                            cx,
                        );
                    }
                    if let Some(handler) = &selection {
                        let keys = row_state
                            .read(cx)
                            .selected
                            .iter()
                            .cloned()
                            .collect::<Vec<_>>();
                        handler(&keys, window, cx);
                    }
                    window.refresh();
                });
            if self.show_lines && row.depth > 0 {
                item = item.child(connector_lines(row, rgb(theme.border(false)).into()));
            }
            if self.show_checkbox {
                let check = checkbox_state(&row.node, &selected);
                let checkbox_key = key.clone();
                let checkbox_entity = state.clone();
                let selection = self.onselectionchange.clone();
                item = item.child(
                    div()
                        .id(ElementId::NamedChild(
                            std::sync::Arc::new(self.id.clone()),
                            format!("checkbox-{}", row.path.join("/")).into(),
                        ))
                        .debug_selector({
                            let key = key.to_string();
                            move || format!("tree-checkbox-{key}")
                        })
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            el_checkbox()
                                .id((self.id.clone(), format!("check-{}", row.path.join("/"))))
                                .checked(check == CheckState::Checked)
                                .indeterminate(check == CheckState::Indeterminate)
                                .disabled(row.node.is_disabled())
                                .accessibility_label(row.node.label().clone())
                                .onchange(move |_, window, cx| {
                                    let changed = checkbox_entity.update(cx, |state, _| {
                                        state.active = Some(checkbox_key.clone());
                                        state.toggle_check(checkbox_key.clone())
                                    });
                                    if changed && let Some(handler) = &selection {
                                        let keys = checkbox_entity
                                            .read(cx)
                                            .selected
                                            .iter()
                                            .cloned()
                                            .collect::<Vec<_>>();
                                        handler(&keys, window, cx);
                                    }
                                    window.refresh();
                                }),
                        ),
                );
            }
            if self.draggable && !row.node.is_disabled() {
                item = item.on_drag(key.clone(), |label, _, _, cx| {
                    cx.new(|_| DragPreview {
                        label: label.clone(),
                    })
                });
                let drop_key = key.clone();
                let drop_state = state.clone();
                let move_handler = self.onmove.clone();
                item = item.on_drop(move |dragged: &SharedString, window, cx| {
                    let allowed = can_move(&drop_state.read(cx).props.nodes, dragged, &drop_key);
                    if allowed && let Some(handler) = &move_handler {
                        handler(dragged, &drop_key, window, cx);
                    }
                });
            }
            if self.show_expand_icon && has_children {
                let toggle_key = key.clone();
                item = item.child(
                    div()
                        .id(ElementId::NamedChild(
                            std::sync::Arc::new(self.id.clone()),
                            format!("toggle-{}", row.path.join("/")).into(),
                        ))
                        .debug_selector({
                            let key = key.to_string();
                            move || format!("tree-toggle-{key}")
                        })
                        .size(px(16.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .role(gpui::Role::Button)
                        .aria_label(row.node.label().clone())
                        .aria_expanded(is_open)
                        .child(crate::el_component_icon("caret-right").size(12.).rotate(
                            if is_open {
                                std::f32::consts::FRAC_PI_2
                            } else {
                                0.
                            },
                        ))
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            let expansion = toggle_state.update(cx, |state, _| {
                                (!state.props.disabled).then(|| state.toggle_branch(&toggle_key))
                            });
                            if let Some((key, open)) = expansion {
                                dispatch_expansion(
                                    &toggle_state,
                                    &key,
                                    open,
                                    expand_handler.as_ref(),
                                    window,
                                    cx,
                                );
                                window.refresh();
                            }
                        }),
                );
            } else if self.show_expand_icon {
                item = item.child(div().w(px(16.)).flex_none());
            }
            item = item.child(match node_render.as_ref() {
                Some(render) => render(&row.node, is_open || displays_children),
                None => row.node.label().clone().into_any_element(),
            });
            list = list.child(item);
        }
        if virtualize && last < rows.len() {
            list = list.child(
                div()
                    .flex_none()
                    .h(px((rows.len() - last) as f32 * ROW_HEIGHT)),
            );
        }
        let mut body = div().flex().flex_col().flex_auto().min_h_0();
        if self.filterable {
            let state = state.clone();
            let query = state.read(cx).query.clone();
            body = body.child(
                div().debug_selector(|| "tree-filter".into()).child(
                    el_input()
                        .id((self.id.clone(), "filter"))
                        .value(query)
                        .placeholder(Locale::current(cx).tree_filter_placeholder())
                        .oninput(move |value, window, cx| {
                            state.update(cx, |state, _| state.query = value.to_string());
                            window.refresh();
                        }),
                ),
            );
        }
        body = body.child(
            crate::el_scrollbar()
                .id((self.id.clone(), "tree-scrollbar"))
                .axis(gpui::Axis::Vertical)
                .always(self.scrollbar_always)
                .decorate(list, scroll.clone()),
        );
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .flex_auto()
            .min_h_0()
            .w_full()
            .role(gpui::Role::Tree)
            .when_some(self.accessibility_label, |el, label| el.aria_label(label))
            .track_focus(&focus)
            .tab_stop(true)
            .focusable()
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .rounded(px(theme.radii().control))
            .when(self.disabled, |el| el.opacity(0.55))
            .when(expand_on_activate && !self.disabled, |el| {
                el.focus_visible(move |style| {
                    style.shadow(vec![gpui::BoxShadow {
                        color: colors.focus,
                        offset: gpui::point(px(0.), px(0.)),
                        blur_radius: px(0.),
                        spread_radius: px(1.),
                        inset: true,
                    }])
                })
            })
            .child(body)
            .on_key_down({
                let state = state.clone();
                let handler = self.onselectionchange;
                let expand_handler = self.onexpand;
                let scroll = scroll.clone();
                let viewport = max_height;
                move |event: &KeyDownEvent, window, cx| {
                    if !focus.is_focused(window) {
                        return;
                    }
                    let before = state.read(cx).selected.clone();
                    let (handled, expanded) =
                        state.update(cx, |state, _| state.key(event, expand_on_activate));
                    if !handled {
                        return;
                    }
                    if let Some(active) = state.read(cx).active.clone() {
                        let rows = state.read(cx).visible_rows();
                        if let Some(index) = rows.iter().position(|row| row.node.value() == &active)
                        {
                            reveal_row(&scroll, index, viewport);
                        }
                    }
                    if let Some((key, open)) = expanded {
                        dispatch_expansion(&state, &key, open, expand_handler.as_ref(), window, cx);
                    }
                    let selected = state.read(cx).selected.clone();
                    if selected != before
                        && let Some(handler) = &handler
                    {
                        let keys = selected.iter().cloned().collect::<Vec<_>>();
                        handler(&keys, window, cx);
                    }
                    cx.stop_propagation();
                    window.refresh();
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nodes() -> Vec<TreeNode> {
        vec![
            CascaderOption::new("src", "src").children([
                CascaderOption::new("main", "main.rs"),
                CascaderOption::new("lib", "lib.rs"),
            ]),
            CascaderOption::new("readme", "README.md"),
        ]
    }

    #[test]
    fn flattened_rows_follow_expansion_and_keep_parents() {
        let mut expanded = BTreeSet::new();
        let collapsed = flatten_visible(&nodes(), &expanded);
        assert_eq!(collapsed.len(), 2);
        expanded.insert(SharedString::from("src"));
        let open = flatten_visible(&nodes(), &expanded);
        assert_eq!(open.len(), 4);
        assert_eq!(open[0].node.value().as_ref(), "src");
        assert_eq!(open[1].depth, 1);
        assert_eq!(open[1].parent.as_deref(), Some("src"));
    }

    #[test]
    fn connector_flags_follow_visible_siblings() {
        let mut expanded = BTreeSet::new();
        expanded.insert(SharedString::from("src"));
        let rows = flatten_visible(&nodes(), &expanded);
        // src still has readme after it; main still has lib after it.
        assert_eq!(rows[1].last_flags, [false, false]);
        assert_eq!(rows[2].last_flags, [false, true]);
        assert_eq!(rows[3].last_flags, [true]);
        // Filtering projects only visible siblings: src and main are both last
        // in the filtered view even though readme/lib exist.
        let rows = flatten_filtered(&nodes(), &expanded, "main", None);
        assert_eq!(rows[1].last_flags, [true, true]);
        assert!(!el_tree().show_lines);
        assert!(el_tree().show_lines(true).show_lines);
    }

    #[test]
    fn filtering_defers_to_the_host_predicate_and_reveals_deep_matches() {
        let expanded = BTreeSet::new();
        // The default matcher matches labels; a host predicate that rejects
        // everything must win instead of the label match leaking through.
        let reject: FilterMethod = Rc::new(|_, _| false);
        let rows = flatten_filtered(&nodes(), &expanded, "main", Some(&reject));
        assert!(
            rows.is_empty(),
            "a host false must not fall back to the label match"
        );
        // A deep match is visible even though its ancestors are collapsed.
        let rows = flatten_filtered(&nodes(), &expanded, "main", None);
        let values: Vec<_> = rows
            .iter()
            .map(|row| row.node.value().to_string())
            .collect();
        assert_eq!(values, ["src", "main"]);
        assert_eq!(rows[1].depth, 1);
        assert_eq!(rows[1].parent.as_deref(), Some("src"));
        // The caller's expanded set is untouched, so clearing restores it.
        assert!(expanded.is_empty());
        let accept: FilterMethod = Rc::new(|node, query| node.value().as_ref() == query);
        let rows = flatten_filtered(&nodes(), &expanded, "lib", Some(&accept));
        let values: Vec<_> = rows
            .iter()
            .map(|row| row.node.value().to_string())
            .collect();
        assert_eq!(values, ["src", "lib"]);
    }

    #[test]
    fn virtual_window_clamps_a_stale_offset_after_filtering() {
        assert_eq!(visible_window(0, 500., 320.), (0, 0));
        let (first, last) = visible_window(60, 1_000_000., 320.);
        assert!(first < 60, "first {first} must address a real row");
        assert_eq!(last, 60);
        let (first, last) = visible_window(60, 0., 320.);
        assert_eq!(first, 0);
        assert!(last > first);
    }

    #[gpui::test]
    fn selection_respects_single_and_multiple_modes(cx: &mut gpui::TestAppContext) {
        let focus = cx.update(|cx| cx.focus_handle());
        let mut state = TreeState {
            props: TreeProps {
                nodes: nodes(),
                multiple: false,
                disabled: false,
                filter_method: None,
                lazy: false,
                load: None,
            },
            expanded: BTreeSet::new(),
            selected: BTreeSet::new(),
            active: None,
            focus,
            scroll: gpui::ScrollHandle::new(),
            initialized: true,
            loaded: BTreeSet::new(),
            loaded_children: BTreeMap::new(),
            loading: BTreeSet::new(),
            query: String::new(),
            typeahead: String::new(),
        };
        state.select(SharedString::from("src"));
        state.select(SharedString::from("readme"));
        assert_eq!(
            state.selected.iter().cloned().collect::<Vec<_>>(),
            [SharedString::from("readme")]
        );
        state.props.multiple = true;
        state.select(SharedString::from("src"));
        assert_eq!(state.selected.len(), 2);
        state.select(SharedString::from("src"));
        assert_eq!(
            state.selected.iter().cloned().collect::<Vec<_>>(),
            [SharedString::from("readme")]
        );
    }

    #[gpui::test]
    fn checkboxes_cascade_and_compute_indeterminate_state(cx: &mut gpui::TestAppContext) {
        let focus = cx.update(|cx| cx.focus_handle());
        let mut state = TreeState {
            props: TreeProps {
                nodes: nodes(),
                multiple: true,
                disabled: false,
                filter_method: None,
                lazy: false,
                load: None,
            },
            expanded: BTreeSet::new(),
            selected: BTreeSet::new(),
            active: None,
            focus,
            scroll: gpui::ScrollHandle::new(),
            initialized: true,
            loaded: BTreeSet::new(),
            loaded_children: BTreeMap::new(),
            loading: BTreeSet::new(),
            query: String::new(),
            typeahead: String::new(),
        };
        assert!(state.toggle_check(SharedString::from("src")));
        assert_eq!(state.selected.len(), 3);
        let src = find_node(&state.props.nodes, &SharedString::from("src"));
        assert!(src.is_some());
        if let Some(src) = src {
            assert_eq!(checkbox_state(src, &state.selected), CheckState::Checked);
        }
        assert!(state.toggle_check(SharedString::from("main")));
        let src = find_node(&state.props.nodes, &SharedString::from("src"));
        assert!(src.is_some());
        if let Some(src) = src {
            assert_eq!(
                checkbox_state(src, &state.selected),
                CheckState::Indeterminate
            );
        }
    }

    #[test]
    fn filtering_keeps_ancestors_and_virtual_window_is_bounded() {
        let mut expanded = BTreeSet::new();
        expanded.insert(SharedString::from("src"));
        let filtered = flatten_filtered(&nodes(), &expanded, "main", None);
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].node.value().as_ref(), "src");
        assert_eq!(filtered[1].node.value().as_ref(), "main");
        let (first, last) = visible_window(1_000, 2_800., 280.);
        assert!(first >= 98);
        assert!(last > first);
        assert!(last <= 1_000);
        assert!(last - first < 20);
    }

    #[test]
    fn drag_rejects_self_and_descendant_targets() {
        let nodes = nodes();
        assert!(!can_move(
            &nodes,
            &SharedString::from("src"),
            &SharedString::from("src")
        ));
        assert!(!can_move(
            &nodes,
            &SharedString::from("src"),
            &SharedString::from("main")
        ));
        assert!(can_move(
            &nodes,
            &SharedString::from("main"),
            &SharedString::from("readme")
        ));
        assert!(!can_move(
            &nodes,
            &SharedString::from("missing"),
            &SharedString::from("readme")
        ));
    }

    #[gpui::test]
    fn rendered_tree_expands_from_its_own_toggle(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .p(px(20.))
                    .child(el_tree().id("tree-test").nodes(nodes()))
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("tree-row-main").is_none());
        let toggle = view.debug_bounds("tree-toggle-src").expect("toggle");
        view.simulate_click(toggle.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("tree-row-main").is_some());
        assert!(view.debug_bounds("tree-row-lib").is_some());
    }

    #[gpui::test]
    fn hidden_expand_icon_uses_row_activation_and_reports_open_state(
        cx: &mut gpui::TestAppContext,
    ) {
        type Expansions = Rc<std::cell::RefCell<Vec<(SharedString, bool)>>>;
        struct Harness {
            expansions: Expansions,
            selected: Rc<std::cell::RefCell<Vec<SharedString>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let expansions = self.expansions.clone();
                let selected = self.selected.clone();
                let mut nodes = nodes();
                nodes.push(
                    CascaderOption::new("disabled", "Disabled")
                        .disabled(true)
                        .children([CascaderOption::new("unreachable", "Unreachable")]),
                );
                el_tree()
                    .id("tree-directory")
                    .nodes(nodes)
                    .show_expand_icon(false)
                    .node_render_with_expansion(|node, open| {
                        let key = node.value().clone();
                        div()
                            .debug_selector(move || format!("directory-{key}-{open}"))
                            .child(node.label().clone())
                            .into_any_element()
                    })
                    .onexpand(move |key, open, _, _| {
                        expansions.borrow_mut().push((key.clone(), open));
                    })
                    .onselectionchange(move |keys, _, _| {
                        *selected.borrow_mut() = keys.to_vec();
                    })
            }
        }
        let expansions = Expansions::default();
        let selected = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view(|_, _| Harness {
            expansions: expansions.clone(),
            selected: selected.clone(),
        });
        let draw = |view: &mut gpui::VisualTestContext| {
            view.update(|window, cx| window.draw(cx).clear(cx));
        };
        let press = |view: &mut gpui::VisualTestContext, key: &str, is_held| {
            let keystroke = view.update(|_, cx| {
                gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap()
            });
            view.simulate_event(KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held,
                prefer_character_input: false,
            });
            view.simulate_event(gpui::KeyUpEvent { keystroke });
            draw(view);
        };
        draw(view);
        let src = view.debug_bounds("tree-row-src").expect("root row");
        let label = view
            .debug_bounds("directory-src-false")
            .expect("closed label");
        assert_eq!(label.left(), src.left() + px(8.));
        assert!(view.debug_bounds("tree-toggle-src").is_none());
        assert!(view.debug_bounds("tree-row-main").is_none());

        view.simulate_click(src.center(), gpui::Modifiers::default());
        draw(view);
        assert!(view.debug_bounds("directory-src-true").is_some());
        assert!(view.debug_bounds("tree-row-main").is_some());
        assert_eq!(selected.borrow().as_slice(), &[SharedString::from("src")]);

        press(view, "enter", false);
        assert!(view.debug_bounds("tree-row-main").is_none());
        press(view, "space", false);
        assert!(view.debug_bounds("tree-row-main").is_some());
        press(view, "space", true);
        assert!(view.debug_bounds("tree-row-main").is_some());
        press(view, "left", false);
        assert!(view.debug_bounds("tree-row-main").is_none());
        press(view, "right", false);
        assert!(view.debug_bounds("tree-row-main").is_some());

        for selector in ["tree-row-readme", "tree-row-disabled"] {
            let bounds = view.debug_bounds(selector).expect("row");
            view.simulate_click(bounds.center(), gpui::Modifiers::default());
            draw(view);
        }
        assert!(view.debug_bounds("tree-row-unreachable").is_none());
        assert_eq!(
            selected.borrow().as_slice(),
            &[SharedString::from("readme")]
        );
        assert_eq!(
            expansions.borrow().as_slice(),
            &[
                ("src".into(), true),
                ("src".into(), false),
                ("src".into(), true),
                ("src".into(), false),
                ("src".into(), true)
            ],
        );
    }

    #[gpui::test]
    fn hidden_expand_icon_is_reachable_in_tab_order(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_tree()
                    .id("tree-directory-keyboard")
                    .nodes(nodes())
                    .show_expand_icon(false)
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.focus_next(cx);
            window.draw(cx).clear(cx);
            assert!(window.focused(cx).is_some());
        });
        assert!(view.debug_bounds("tree-row-main").is_none());
        let enter = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap()
        });
        view.simulate_event(KeyDownEvent {
            keystroke: enter.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.simulate_event(gpui::KeyUpEvent { keystroke: enter });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("tree-row-main").is_some());
    }

    #[gpui::test]
    fn connector_toggle_preserves_node_positions_and_expansion(cx: &mut gpui::TestAppContext) {
        struct Harness(bool);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_tree()
                    .id("tree-connectors")
                    .nodes([CascaderOption::new("src", "src").children([
                        CascaderOption::new("theme", "theme")
                            .children([CascaderOption::new("tokens", "tokens.rs")]),
                        CascaderOption::new("lib", "lib.rs"),
                    ])])
                    .default_expanded(["src", "theme"])
                    .show_lines(self.0)
            }
        }
        let (entity, view) = cx.add_window_view(|_, _| Harness(false));
        let draw = |view: &mut gpui::VisualTestContext| {
            view.update(|window, cx| window.draw(cx).clear(cx));
        };
        draw(view);
        let toggle = view
            .debug_bounds("tree-toggle-theme")
            .expect("folder toggle");
        let nested = view.debug_bounds("tree-row-tokens").expect("nested file");
        assert!(view.debug_bounds("tree-connector-tokens").is_none());

        view.update(|_, cx| {
            entity.update(cx, |state, cx| {
                state.0 = true;
                cx.notify();
            })
        });
        draw(view);
        assert_eq!(view.debug_bounds("tree-toggle-theme"), Some(toggle));
        assert_eq!(view.debug_bounds("tree-row-tokens"), Some(nested));
        assert!(view.debug_bounds("tree-connector-src").is_none());
        let lines = view
            .debug_bounds("tree-connector-tokens")
            .expect("nested connectors");
        assert_eq!(lines.size.width, px(2. * INDENT));
        assert_eq!(lines.top(), nested.top());
        assert_eq!(lines.left(), nested.left() + px(8.));

        view.simulate_click(toggle.center(), gpui::Modifiers::default());
        draw(view);
        assert!(view.debug_bounds("tree-row-tokens").is_none());
        assert!(view.debug_bounds("tree-connector-tokens").is_none());
    }

    #[gpui::test]
    fn lazy_children_load_once_and_survive_rerender(cx: &mut gpui::TestAppContext) {
        struct Harness {
            loads: Rc<std::cell::Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let loads = self.loads.clone();
                div().size_full().child(
                    el_tree()
                        .id("tree-lazy")
                        .nodes([CascaderOption::new("lazy", "Lazy")])
                        .lazy(true)
                        .load(move |_, _, _| {
                            loads.set(loads.get() + 1);
                            vec![CascaderOption::new("child", "Child")]
                        }),
                )
            }
        }
        let loads = Rc::new(std::cell::Cell::new(0));
        let (_, view) = cx.add_window_view({
            let loads = loads.clone();
            move |_, _| Harness { loads }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let toggle = view.debug_bounds("tree-toggle-lazy").expect("lazy toggle");
        view.simulate_click(toggle.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("tree-row-child").is_some());
        let toggle = view.debug_bounds("tree-toggle-lazy").expect("lazy toggle");
        view.simulate_click(toggle.center(), gpui::Modifiers::default());
        let toggle = view.debug_bounds("tree-toggle-lazy").expect("lazy toggle");
        view.simulate_click(toggle.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("tree-row-child").is_some());
        assert_eq!(loads.get(), 1);
    }

    #[gpui::test]
    fn checkbox_click_cascades_selection(cx: &mut gpui::TestAppContext) {
        struct Harness {
            changes: Rc<std::cell::Cell<usize>>,
            selected: Rc<std::cell::Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let changes = self.changes.clone();
                let selected = self.selected.clone();
                div().size_full().child(
                    el_tree()
                        .id("tree-checkbox")
                        .nodes(nodes())
                        .multiple(true)
                        .show_checkbox(true)
                        .onselectionchange(move |keys, _, _| {
                            changes.set(changes.get() + 1);
                            selected.set(keys.len());
                        }),
                )
            }
        }
        let changes = Rc::new(std::cell::Cell::new(0));
        let selected = Rc::new(std::cell::Cell::new(0));
        let (_, view) = cx.add_window_view({
            let changes = changes.clone();
            let selected = selected.clone();
            move |_, _| Harness { changes, selected }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let checkbox = view.debug_bounds("tree-checkbox-src").expect("checkbox");
        view.simulate_click(checkbox.center(), gpui::Modifiers::default());
        assert_eq!(changes.get(), 1);
        assert_eq!(selected.get(), 3);
    }
}

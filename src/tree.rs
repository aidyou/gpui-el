//! Element Plus Tree, a native file/settings tree.
//!
//! The data model is [`TreeNode`] (the same node type used by Cascader and
//! TreeSelect), with expansion, single/multiple selection, filtering-free
//! keyboard navigation, custom node content, and viewport-only rendering for
//! large visible sets. Checkboxes, drag/drop, and lazy children belong to a
//! later TreeSelect-style pass.
//!
//! Accessibility: the surface is a list, each row is a list item with its
//! level and expanded state, and selection is exposed through `aria_selected`.

use std::{collections::BTreeSet, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, FocusHandle, IntoElement, KeyDownEvent, RenderOnce, SharedString,
    Window, div, prelude::*, px, rgb,
};

use crate::{CascaderOption, Icon, Theme, tokens};

/// Public tree node alias. Build it with [`CascaderOption::new`].
pub type TreeNode = CascaderOption;

const ROW_HEIGHT: f32 = 28.;
const INDENT: f32 = 16.;

type SelectionHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type ExpandHandler = Rc<dyn Fn(&SharedString, bool, &mut Window, &mut App)>;
type NodeRender = Rc<dyn Fn(&TreeNode) -> AnyElement>;

#[derive(Clone)]
struct VisibleRow {
    node: TreeNode,
    depth: usize,
    path: Vec<SharedString>,
    has_children: bool,
    parent: Option<SharedString>,
}

#[derive(Clone)]
struct TreeProps {
    nodes: Vec<TreeNode>,
    multiple: bool,
    disabled: bool,
}

struct TreeState {
    props: TreeProps,
    expanded: BTreeSet<SharedString>,
    selected: BTreeSet<SharedString>,
    active: Option<SharedString>,
    focus: FocusHandle,
    scroll: gpui::ScrollHandle,
    initialized: bool,
}

impl TreeState {
    fn new(cx: &mut gpui::Context<Self>) -> Self {
        Self {
            props: TreeProps {
                nodes: Vec::new(),
                multiple: false,
                disabled: false,
            },
            expanded: BTreeSet::new(),
            selected: BTreeSet::new(),
            active: None,
            focus: cx.focus_handle(),
            scroll: gpui::ScrollHandle::new(),
            initialized: false,
        }
    }

    fn visible_rows(&self) -> Vec<VisibleRow> {
        flatten_visible(&self.props.nodes, &self.expanded)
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

    fn key(&mut self, event: &KeyDownEvent) -> (bool, Option<(SharedString, bool)>) {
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
                let Some(row) = current.and_then(|index| rows.get(index)).cloned() else {
                    return (false, None);
                };
                if row.node.is_disabled() {
                    return (false, None);
                }
                self.select(row.node.value().clone());
                return (true, None);
            }
            _ => return (false, None),
        }
        (true, None)
    }
}

fn flatten_visible(nodes: &[TreeNode], expanded: &BTreeSet<SharedString>) -> Vec<VisibleRow> {
    fn walk(
        nodes: &[TreeNode],
        expanded: &BTreeSet<SharedString>,
        depth: usize,
        prefix: &[SharedString],
        parent: Option<&SharedString>,
        out: &mut Vec<VisibleRow>,
    ) {
        for node in nodes {
            let mut path = prefix.to_vec();
            path.push(node.value().clone());
            out.push(VisibleRow {
                node: node.clone(),
                depth,
                path: path.clone(),
                has_children: !node.child_options().is_empty(),
                parent: parent.cloned(),
            });
            if expanded.contains(node.value()) {
                walk(
                    node.child_options(),
                    expanded,
                    depth + 1,
                    &path,
                    Some(node.value()),
                    out,
                );
            }
        }
    }
    let mut out = Vec::new();
    walk(nodes, expanded, 0, &[], None, &mut out);
    out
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
    id: ElementId,
    nodes: Vec<TreeNode>,
    selected: Option<BTreeSet<SharedString>>,
    default_expanded: BTreeSet<SharedString>,
    multiple: bool,
    disabled: bool,
    height: Option<f32>,
    node_render: Option<NodeRender>,
    onselectionchange: Option<SelectionHandler>,
    onexpand: Option<ExpandHandler>,
}

impl Default for Tree {
    fn default() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            nodes: Vec::new(),
            selected: None,
            default_expanded: BTreeSet::new(),
            multiple: false,
            disabled: false,
            height: None,
            node_render: None,
            onselectionchange: None,
            onexpand: None,
        }
    }
}

impl Tree {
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

    pub fn height(mut self, height: f32) -> Self {
        self.height = (height.is_finite() && height > 0.).then_some(height);
        self
    }

    pub fn node_render(mut self, render: impl Fn(&TreeNode) -> AnyElement + 'static) -> Self {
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
            state.props = TreeProps {
                nodes: self.nodes.clone(),
                multiple: self.multiple,
                disabled: self.disabled,
            };
            if !state.initialized {
                state.initialized = true;
                state.expanded = self.default_expanded.clone();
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
        let selected_bg = rgb(theme.tint(colors.brand_u32(), 9));
        let hover_bg = rgb(theme.fill(crate::theme::Fill::Light));
        let max_height = self.height.unwrap_or(320.).max(ROW_HEIGHT);
        let virtualize = rows.len() > 50;
        let (first, last) = if virtualize {
            let offset = -f32::from(scroll.offset().y);
            let visible = (max_height / ROW_HEIGHT).ceil() as usize + 4;
            let first = (offset / ROW_HEIGHT).floor().max(0.) as usize;
            let first = first.saturating_sub(2);
            (first, (first + visible).min(rows.len()))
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
            .max_h(px(max_height))
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .on_scroll(|_, _, cx| cx.stop_propagation());
        if virtualize && first > 0 {
            list = list.child(div().flex_none().h(px(first as f32 * ROW_HEIGHT)));
        }
        for row in rows.iter().skip(first).take(last.saturating_sub(first)) {
            let key = row.node.value().clone();
            let is_selected = selected.contains(&key);
            let is_open = expanded.contains(&key);
            let is_active = active.as_ref() == Some(&key);
            let has_children = row.has_children;
            let row_key = key.clone();
            let row_state = state.clone();
            let toggle_state = state.clone();
            let selection = self.onselectionchange.clone();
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
                .h(px(ROW_HEIGHT))
                .flex()
                .items_center()
                .gap(px(4.))
                .pl(px(8. + row.depth as f32 * INDENT))
                .pr(px(8.))
                .text_size(px(14.))
                .whitespace_nowrap()
                .truncate()
                .role(gpui::Role::ListItem)
                .aria_label(row.node.label().clone())
                .aria_level(row.depth + 1)
                .aria_selected(is_selected)
                .when(has_children, |el| el.aria_expanded(is_open))
                .text_color(if row.node.is_disabled() {
                    rgb(theme.disabled_text())
                } else if is_selected {
                    colors.brand.to_rgb()
                } else {
                    rgb(theme.regular_text())
                })
                .when(is_active && !row.node.is_disabled(), |el| el.bg(hover_bg))
                .when(is_selected, |el| el.bg(selected_bg))
                .when(!row.node.is_disabled(), |el| {
                    el.cursor_pointer().hover(move |style| style.bg(hover_bg))
                })
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    let enabled = row_state.read(cx).props.disabled;
                    if enabled {
                        return;
                    }
                    let mut changed = false;
                    row_state.update(cx, |state, _| {
                        state.active = Some(row_key.clone());
                        changed = state.select(row_key.clone());
                    });
                    if changed && let Some(handler) = &selection {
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
            if has_children {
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
                        .cursor_pointer()
                        .role(gpui::Role::Button)
                        .aria_label(row.node.label().clone())
                        .aria_expanded(is_open)
                        .child(Icon::named("caret-right").size(12.).rotate(if is_open {
                            std::f32::consts::FRAC_PI_2
                        } else {
                            0.
                        }))
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            let open = !toggle_state.read(cx).expanded.contains(&toggle_key);
                            toggle_state.update(cx, |state, _| {
                                state.expand(&toggle_key, open);
                                state.active = Some(toggle_key.clone());
                            });
                            if let Some(handler) = &expand_handler {
                                handler(&toggle_key, open, window, cx);
                            }
                            window.refresh();
                        }),
                );
            } else {
                item = item.child(div().w(px(16.)).flex_none());
            }
            item = item.child(match node_render.as_ref() {
                Some(render) => render(&row.node),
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
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .w_full()
            .role(gpui::Role::List)
            .track_focus(&focus)
            .tab_stop(true)
            .focusable()
            .rounded(px(tokens::radius::BASE))
            .when(self.disabled, |el| el.opacity(0.55))
            .child(list)
            .on_key_down({
                let state = state.clone();
                let handler = self.onselectionchange;
                let expand_handler = self.onexpand;
                move |event: &KeyDownEvent, window, cx| {
                    let before = state.read(cx).selected.clone();
                    let (handled, expanded) = state.update(cx, |state, _| state.key(event));
                    if !handled {
                        return;
                    }
                    if let Some((key, open)) = expanded
                        && let Some(handler) = &expand_handler
                    {
                        handler(&key, open, window, cx);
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

    #[gpui::test]
    fn selection_respects_single_and_multiple_modes(cx: &mut gpui::TestAppContext) {
        let focus = cx.update(|cx| cx.focus_handle());
        let mut state = TreeState {
            props: TreeProps {
                nodes: nodes(),
                multiple: false,
                disabled: false,
            },
            expanded: BTreeSet::new(),
            selected: BTreeSet::new(),
            active: None,
            focus,
            scroll: gpui::ScrollHandle::new(),
            initialized: true,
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
}

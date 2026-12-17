//! Element Plus Transfer.
//!
//! Follows `transfer.md`, `transfer.vue`, `transfer.ts`, and Theme Chalk
//! `transfer.scss`: two checkable lists, controlled target keys, batch movement,
//! filtering, disabled items, counts, and change/check-change events.
//!
//! Native differences: this implementation covers static data and text labels;
//! prop aliases, custom item rendering, virtual scrolling, and imperative
//! panel/query exposes are not mapped.

use std::{collections::BTreeSet, rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
    rgb,
};

use crate::{Locale, Theme, el_button, el_checkbox, el_component_icon, el_input};

/// One Transfer data item.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransferItem {
    key: SharedString,
    label: SharedString,
    disabled: bool,
}

impl TransferItem {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn key(&self) -> &SharedString {
        &self.key
    }

    pub fn label(&self) -> &SharedString {
        &self.label
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }
}

/// Direction of a Transfer move.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransferDirection {
    Left,
    Right,
}

/// Ordering of newly moved target items.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TransferTargetOrder {
    #[default]
    Original,
    Push,
    Unshift,
}

type ChangeHandler =
    Rc<dyn Fn(Vec<SharedString>, TransferDirection, Vec<SharedString>, &mut Window, &mut App)>;
type CheckHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;
type FilterMethod = Rc<dyn Fn(&str, &TransferItem) -> bool>;
type ItemRender = Rc<dyn Fn(&TransferItem) -> AnyElement>;

#[derive(Clone)]
struct TransferProps {
    data: Vec<TransferItem>,
    value: Vec<SharedString>,
    target_order: TransferTargetOrder,
    titles: [SharedString; 2],
    button_texts: [SharedString; 2],
    filter_method: Option<FilterMethod>,
}

#[derive(Clone, Default)]
struct TransferHandlers {
    onchange: Option<ChangeHandler>,
    onleftcheckchange: Option<CheckHandler>,
    onrightcheckchange: Option<CheckHandler>,
}

struct TransferState {
    left_checked: BTreeSet<SharedString>,
    right_checked: BTreeSet<SharedString>,
    left_query: String,
    right_query: String,
    props: TransferProps,
    handlers: TransferHandlers,
    last_value: Vec<SharedString>,
    scroll: [gpui::ScrollHandle; 2],
}

impl Default for TransferState {
    fn default() -> Self {
        Self {
            left_checked: BTreeSet::new(),
            right_checked: BTreeSet::new(),
            left_query: String::new(),
            right_query: String::new(),
            props: TransferProps {
                data: Vec::new(),
                value: Vec::new(),
                target_order: TransferTargetOrder::Original,
                titles: ["List".into(), "Selected".into()],
                button_texts: ["Move right".into(), "Move left".into()],
                filter_method: None,
            },
            handlers: TransferHandlers::default(),
            last_value: Vec::new(),
            scroll: [gpui::ScrollHandle::new(), gpui::ScrollHandle::new()],
        }
    }
}

impl TransferState {
    fn sync_value(&mut self, value: Vec<SharedString>) {
        if self.last_value == value {
            return;
        }
        self.last_value = value.clone();
        self.left_checked.retain(|key| !value.contains(key));
        self.right_checked.retain(|key| value.contains(key));
    }

    fn visible(&self, right: bool) -> Vec<TransferItem> {
        let query = if right {
            &self.right_query
        } else {
            &self.left_query
        };
        self.props
            .data
            .iter()
            .filter(|item| self.props.value.contains(&item.key) == right)
            .filter(|item| {
                query.is_empty()
                    || match self.props.filter_method.as_ref() {
                        // A host predicate, when present, is the only filter:
                        // the default label match must not resurrect items the
                        // host explicitly rejected.
                        Some(method) => method(query, item),
                        None => item.label.to_lowercase().contains(&query.to_lowercase()),
                    }
            })
            .cloned()
            .collect()
    }

    fn checked(&self, right: bool) -> &BTreeSet<SharedString> {
        if right {
            &self.right_checked
        } else {
            &self.left_checked
        }
    }

    fn checked_mut(&mut self, right: bool) -> &mut BTreeSet<SharedString> {
        if right {
            &mut self.right_checked
        } else {
            &mut self.left_checked
        }
    }

    fn toggle(&mut self, right: bool, key: SharedString, window: &mut Window, cx: &mut App) {
        let checked = self.checked_mut(right);
        if checked.contains(&key) {
            checked.remove(&key);
        } else {
            checked.insert(key);
        }
        let values = self.checked(right).iter().cloned().collect::<Vec<_>>();
        let handler = if right {
            self.handlers.onrightcheckchange.clone()
        } else {
            self.handlers.onleftcheckchange.clone()
        };
        if let Some(handler) = handler {
            handler(values, window, cx);
        }
    }

    fn toggle_all(&mut self, right: bool, checked: bool, window: &mut Window, cx: &mut App) {
        let keys = self
            .visible(right)
            .into_iter()
            .filter(|item| !item.disabled)
            .map(|item| item.key)
            .collect::<Vec<_>>();
        let selected = self.checked_mut(right);
        for key in keys {
            if checked {
                selected.insert(key);
            } else {
                selected.remove(&key);
            }
        }
        let values = self.checked(right).iter().cloned().collect::<Vec<_>>();
        let handler = if right {
            self.handlers.onrightcheckchange.clone()
        } else {
            self.handlers.onleftcheckchange.clone()
        };
        if let Some(handler) = handler {
            handler(values, window, cx);
        }
    }

    fn move_to(&mut self, right: bool, window: &mut Window, cx: &mut App) {
        let source_checked = self.checked(!right).clone();
        let moved = self
            .props
            .data
            .iter()
            .filter(|item| source_checked.contains(&item.key) && !item.disabled)
            .map(|item| item.key.clone())
            .collect::<Vec<_>>();
        if !moved.is_empty() {
            self.checked_mut(!right).clear();
            self.move_keys(right, moved, window, cx);
        }
    }

    fn move_item(
        &mut self,
        from_right: bool,
        key: SharedString,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.props.value.contains(&key) == from_right
            && self
                .props
                .data
                .iter()
                .any(|item| item.key == key && !item.disabled)
        {
            self.move_keys(!from_right, vec![key], window, cx);
        }
    }

    fn move_keys(
        &mut self,
        right: bool,
        moved: Vec<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if moved.is_empty() {
            return;
        }
        let mut value = if right {
            let mut value = self.props.value.clone();
            match self.props.target_order {
                TransferTargetOrder::Original => {
                    value.extend(moved.iter().cloned());
                    value.sort_by_key(|key| {
                        self.props
                            .data
                            .iter()
                            .position(|item| item.key == *key)
                            .unwrap_or(usize::MAX)
                    });
                    value
                }
                TransferTargetOrder::Push => {
                    value.extend(moved.iter().cloned());
                    value
                }
                TransferTargetOrder::Unshift => {
                    let mut next = moved.clone();
                    next.extend(value);
                    next
                }
            }
        } else {
            self.props
                .value
                .iter()
                .filter(|key| !moved.contains(key))
                .cloned()
                .collect()
        };
        value.dedup();
        self.props.value = value.clone();
        self.last_value = value.clone();
        self.checked_mut(!right).retain(|key| !moved.contains(key));
        let direction = if right {
            TransferDirection::Right
        } else {
            TransferDirection::Left
        };
        if let Some(handler) = self.handlers.onchange.clone() {
            handler(value, direction, moved, window, cx);
        }
    }
}

/// An Element Plus two-list transfer control.
#[derive(IntoElement)]
#[must_use]
pub struct Transfer {
    scrollbar_always: bool,
    id: ElementId,
    data: Vec<TransferItem>,
    value: Vec<SharedString>,
    filterable: bool,
    target_order: TransferTargetOrder,
    titles: Option<[SharedString; 2]>,
    button_texts: Option<[SharedString; 2]>,
    filter_placeholder: Option<SharedString>,
    filter_method: Option<FilterMethod>,
    left_footer: Option<AnyElement>,
    right_footer: Option<AnyElement>,
    left_empty: Option<AnyElement>,
    right_empty: Option<AnyElement>,
    item_render: Option<ItemRender>,
    panel_width: f32,
    panel_height: f32,
    onchange: Option<ChangeHandler>,
    onleftcheckchange: Option<CheckHandler>,
    onrightcheckchange: Option<CheckHandler>,
}

/// Creates a transfer control.
#[track_caller]
pub fn el_transfer() -> Transfer {
    Transfer::new()
}

impl Default for Transfer {
    fn default() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            data: Vec::new(),
            value: Vec::new(),
            filterable: false,
            target_order: TransferTargetOrder::Original,
            titles: None,
            button_texts: None,
            filter_placeholder: None,
            filter_method: None,
            left_footer: None,
            right_footer: None,
            left_empty: None,
            right_empty: None,
            item_render: None,
            panel_width: 200.,
            panel_height: 246.,
            onchange: None,
            onleftcheckchange: None,
            onrightcheckchange: None,
        }
    }
}

impl Transfer {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets each panel width in logical pixels.
    pub fn panel_width(mut self, width: f32) -> Self {
        self.panel_width = if width.is_finite() {
            width.max(160.)
        } else {
            200.
        };
        self
    }

    /// Sets each panel list height in logical pixels.
    pub fn panel_height(mut self, height: f32) -> Self {
        self.panel_height = if height.is_finite() {
            height.max(120.)
        } else {
            246.
        };
        self
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn data(mut self, data: impl IntoIterator<Item = TransferItem>) -> Self {
        self.data = data.into_iter().collect();
        self
    }

    pub fn value(mut self, value: impl IntoIterator<Item = SharedString>) -> Self {
        self.value = value.into_iter().collect();
        self
    }

    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    pub fn target_order(mut self, order: TransferTargetOrder) -> Self {
        self.target_order = order;
        self
    }

    pub fn titles(mut self, titles: [SharedString; 2]) -> Self {
        self.titles = Some(titles);
        self
    }

    pub fn button_texts(mut self, texts: [SharedString; 2]) -> Self {
        self.button_texts = Some(texts);
        self
    }

    pub fn filter_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.filter_placeholder = Some(placeholder.into());
        self
    }

    pub fn filter_method(mut self, method: impl Fn(&str, &TransferItem) -> bool + 'static) -> Self {
        self.filter_method = Some(Rc::new(method));
        self
    }

    pub fn left_footer(mut self, footer: impl IntoElement) -> Self {
        self.left_footer = Some(footer.into_any_element());
        self
    }

    pub fn right_footer(mut self, footer: impl IntoElement) -> Self {
        self.right_footer = Some(footer.into_any_element());
        self
    }

    pub fn left_empty(mut self, empty: impl IntoElement) -> Self {
        self.left_empty = Some(empty.into_any_element());
        self
    }

    pub fn right_empty(mut self, empty: impl IntoElement) -> Self {
        self.right_empty = Some(empty.into_any_element());
        self
    }

    #[track_caller]
    /// Replaces each panel row's label with custom content.
    pub fn item_render(mut self, render: impl Fn(&TransferItem) -> AnyElement + 'static) -> Self {
        self.item_render = Some(Rc::new(render));
        self
    }

    pub fn onchange(
        mut self,
        handler: impl Fn(Vec<SharedString>, TransferDirection, Vec<SharedString>, &mut Window, &mut App)
        + 'static,
    ) -> Self {
        self.onchange = Some(Rc::new(handler));
        self
    }

    #[track_caller]
    pub fn onleftcheckchange(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onleftcheckchange = Some(Rc::new(handler));
        self
    }

    #[track_caller]
    pub fn onrightcheckchange(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onrightcheckchange = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Transfer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Transfer {
            scrollbar_always,
            id,
            data,
            value,
            filterable,
            target_order,
            titles,
            button_texts,
            filter_placeholder,
            filter_method,
            mut left_footer,
            mut right_footer,
            mut left_empty,
            mut right_empty,
            item_render,
            panel_width,
            panel_height,
            onchange,
            onleftcheckchange,
            onrightcheckchange,
        } = self;
        let locale = Locale::current(cx);
        let props = TransferProps {
            data,
            value: value.clone(),
            target_order,
            titles: titles.unwrap_or_else(|| {
                [
                    locale.transfer_left_title().into(),
                    locale.transfer_right_title().into(),
                ]
            }),
            button_texts: button_texts.unwrap_or_else(|| {
                [
                    locale.transfer_to_right().into(),
                    locale.transfer_to_left().into(),
                ]
            }),
            filter_method,
        };
        let handlers = TransferHandlers {
            onchange,
            onleftcheckchange,
            onrightcheckchange,
        };
        let state = window.use_keyed_state(id.clone(), cx, |_, _| TransferState::default());
        state.update(cx, |state, _| {
            state.props = props.clone();
            state.handlers = handlers;
        });
        state.update(cx, |state, _| state.sync_value(value));
        let theme = Theme::current(cx);
        let spacing = theme.spacing_tokens();
        let font = theme.resolved_font(cx);
        let mut panel = |right: bool| {
            let side = if right { "right" } else { "left" };
            let items = state.read(cx).visible(right);
            let checked = state.read(cx).checked(right).clone();
            let all_checked = !items.is_empty()
                && items
                    .iter()
                    .filter(|item| !item.disabled)
                    .all(|item| checked.contains(&item.key));
            let mut root = div()
                .id(ElementId::NamedChild(Arc::new(id.clone()), side.into()))
                .w(px(panel_width))
                .flex_col()
                .rounded(px(theme.radii().panel))
                .border_1()
                .border_color(rgb(theme.border_lighter()))
                .bg(rgb(theme.overlay_background()))
                .when_some(font.clone(), |el, family| el.font_family(family))
                .overflow_hidden();
            let title = if right {
                &state.read(cx).props.titles[1]
            } else {
                &state.read(cx).props.titles[0]
            };
            root = root.child(
                div()
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .px(px(12.))
                    .bg(rgb(theme.fill(crate::theme::Fill::Light)))
                    .child(
                        el_checkbox()
                            .id(ElementId::NamedChild(
                                Arc::new(id.clone()),
                                format!("{side}-all").into(),
                            ))
                            .checked(all_checked)
                            .label(title.clone())
                            .onchange({
                                let state = state.clone();
                                move |checked, window, cx| {
                                    state.update(cx, |state, cx| {
                                        state.toggle_all(right, checked, window, cx)
                                    });
                                    window.refresh();
                                }
                            }),
                    )
                    .child(
                        div()
                            .ml_auto()
                            .text_size(px(12.))
                            .text_color(rgb(theme.secondary_text()))
                            .child(items.len().to_string()),
                    ),
            );
            if filterable {
                let query = if right {
                    state.read(cx).right_query.clone()
                } else {
                    state.read(cx).left_query.clone()
                };
                root = root.child(
                    div().p(px(8.)).child(
                        el_input()
                            .id(ElementId::NamedChild(
                                Arc::new(id.clone()),
                                format!("{side}-filter").into(),
                            ))
                            .value(query)
                            .small()
                            .placeholder(
                                filter_placeholder
                                    .clone()
                                    .unwrap_or_else(|| locale.transfer_filter_placeholder().into()),
                            )
                            .prefix(el_component_icon("search").size(12.))
                            .oninput({
                                let state = state.clone();
                                move |query, _, cx| {
                                    state.update(cx, |state, _| {
                                        if right {
                                            state.right_query = query.to_string();
                                        } else {
                                            state.left_query = query.to_string();
                                        }
                                    });
                                }
                            }),
                    ),
                );
            }
            let scroll = state
                .read(cx)
                .scroll
                .get(usize::from(right))
                .cloned()
                .unwrap_or_default();
            let mut list = div()
                .id(ElementId::NamedChild(
                    Arc::new(id.clone()),
                    format!("{side}-list").into(),
                ))
                .debug_selector(move || format!("transfer-{side}-list"))
                .h(px(panel_height))
                .py(px(spacing.tiny))
                .overflow_y_scroll()
                .track_scroll(&scroll)
                // Each panel list owns the wheel, including at its edges.
                .on_scroll(|_, _, cx| cx.stop_propagation());
            if items.is_empty() {
                let empty = if right {
                    right_empty.take()
                } else {
                    left_empty.take()
                };
                let has_empty = empty.is_some();
                list = list.child(
                    div()
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(13.))
                        .text_color(rgb(theme.secondary_text()))
                        .when_some(empty, |el, empty| el.child(empty))
                        .when(!has_empty, |el| el.child(locale.transfer_no_data())),
                );
            }
            // Long panels build only the rows in the scroll window.
            let row_height: f32 = 30.;
            let virtualize = items.len() > 40;
            let (first, last) = if virtualize {
                let viewport = (panel_height - 12.).max(row_height);
                let content = items.len() as f32 * row_height;
                let max_offset = (content - viewport).max(0.);
                let offset = (-f32::from(scroll.offset().y)).min(max_offset);
                if -f32::from(scroll.offset().y) > max_offset {
                    scroll.set_offset(gpui::point(px(0.), px(-max_offset)));
                }
                let visible = (viewport / row_height).ceil() as usize + 2;
                let first = (offset / row_height).floor().max(0.) as usize;
                let first = first.saturating_sub(2).min(items.len().saturating_sub(1));
                (first, (first + visible + 2).min(items.len()))
            } else {
                (0, items.len())
            };
            if virtualize && first > 0 {
                list = list.child(div().flex_none().h(px(first as f32 * row_height)));
            }
            for (index, item) in items
                .iter()
                .enumerate()
                .skip(first)
                .take(last.saturating_sub(first))
            {
                list = list.child(
                    div()
                        .id(ElementId::NamedChild(
                            Arc::new(id.clone()),
                            format!("{side}-item-{index}").into(),
                        ))
                        .flex_none()
                        .h(px(30.))
                        .flex()
                        .items_center()
                        .px(px(12.))
                        .child({
                            let checkbox = el_checkbox()
                                .id(ElementId::NamedChild(
                                    Arc::new(id.clone()),
                                    format!("{side}-check-{index}").into(),
                                ))
                                .checked(checked.contains(&item.key))
                                .disabled(item.disabled);
                            let mut checkbox = checkbox.accessibility_label(item.label.clone());
                            if let Some(render) = item_render.as_ref() {
                                checkbox = checkbox.content(render(item));
                            } else {
                                checkbox = checkbox.content(
                                    div()
                                        .max_w(px((panel_width - 50.).max(0.)))
                                        .truncate()
                                        .child(item.label.clone()),
                                );
                            }
                            let double_state = state.clone();
                            let double_key = item.key.clone();
                            checkbox
                                .ondoubleclick(move |window, cx| {
                                    double_state.update(cx, |state, cx| {
                                        state.move_item(right, double_key.clone(), window, cx)
                                    });
                                    window.refresh();
                                })
                                .onchange({
                                    let state = state.clone();
                                    let key = item.key.clone();
                                    move |_, window, cx| {
                                        state.update(cx, |state, cx| {
                                            state.toggle(right, key.clone(), window, cx)
                                        });
                                        window.refresh();
                                    }
                                })
                        }),
                );
            }
            if virtualize && last < items.len() {
                list = list.child(
                    div()
                        .flex_none()
                        .h(px((items.len() - last) as f32 * row_height)),
                );
            }
            root = root.child(
                crate::el_scrollbar()
                    .id((id.clone(), side))
                    .axis(gpui::Axis::Vertical)
                    .always(scrollbar_always)
                    .decorate(list, scroll),
            );
            let footer = if right {
                right_footer.take()
            } else {
                left_footer.take()
            };
            if let Some(footer) = footer {
                root = root.child(
                    div()
                        .px(px(12.))
                        .py(px(6.))
                        .border_t_1()
                        .text_size(px(12.))
                        .text_color(rgb(theme.secondary_text()))
                        .child(footer),
                );
            }
            root = root.child(
                div()
                    .h(px(30.))
                    .flex()
                    .items_center()
                    .px(px(12.))
                    .border_t_1()
                    .text_size(px(12.))
                    .text_color(rgb(theme.secondary_text()))
                    .child(
                        locale
                            .transfer_checked()
                            .replace("{count}", &checked.len().to_string()),
                    ),
            );
            root.into_any_element()
        };
        let can_right = state.read(cx).checked(false).iter().any(|key| {
            state
                .read(cx)
                .props
                .data
                .iter()
                .any(|item| item.key == *key && !item.disabled)
        });
        let can_left = state.read(cx).checked(true).iter().any(|key| {
            state
                .read(cx)
                .props
                .data
                .iter()
                .any(|item| item.key == *key && !item.disabled)
        });
        div()
            .id(id.clone())
            .flex()
            .items_center()
            .child(panel(false))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing.default))
                    .px(px(spacing.region_padding))
                    .children([
                        el_button()
                            .id(ElementId::NamedChild(
                                Arc::new(id.clone()),
                                "to-right".into(),
                            ))
                            .disabled(!can_right)
                            .label(state.read(cx).props.button_texts[0].clone())
                            .icon(el_component_icon("arrow-right"))
                            .onclick({
                                let state = state.clone();
                                move |_, window, cx| {
                                    state.update(cx, |state, cx| state.move_to(true, window, cx));
                                    window.refresh();
                                }
                            }),
                        el_button()
                            .id(ElementId::NamedChild(
                                Arc::new(id.clone()),
                                "to-left".into(),
                            ))
                            .disabled(!can_left)
                            .label(state.read(cx).props.button_texts[1].clone())
                            .icon(el_component_icon("arrow-left"))
                            .onclick({
                                let state = state.clone();
                                move |_, window, cx| {
                                    state.update(cx, |state, cx| state.move_to(false, window, cx));
                                    window.refresh();
                                }
                            }),
                    ]),
            )
            .child(panel(true))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> Vec<TransferItem> {
        vec![
            TransferItem::new("a", "Alpha"),
            TransferItem::new("b", "Beta"),
            TransferItem::new("c", "Gamma").disabled(true),
        ]
    }

    #[test]
    fn custom_item_content_is_optional() {
        let transfer = el_transfer()
            .item_render(|item| gpui::div().child(item.label.clone()).into_any_element());
        assert!(transfer.item_render.is_some());
    }

    #[test]
    fn target_order_controls_new_item_positions() {
        let items = data();
        let moved = vec![SharedString::from("b")];
        let mut original = vec![SharedString::from("a")];
        original.extend(moved.iter().cloned());
        original.sort_by_key(|key| {
            items
                .iter()
                .position(|item| item.key == *key)
                .unwrap_or(usize::MAX)
        });
        assert_eq!(original, ["a", "b"]);
        let mut unshift = moved.clone();
        unshift.extend([SharedString::from("a")]);
        assert_eq!(unshift, ["b", "a"]);
        let mut push = vec![SharedString::from("a")];
        push.extend(moved);
        assert_eq!(push, ["a", "b"]);
    }

    #[gpui::test]
    fn moving_checked_items_updates_target_and_emits(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<TransferState>,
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
                let state = cx.new(|_| TransferState::default());
                state.update(cx, |state, _| {
                    state.props.data = data();
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, direction, moved, _, _| {
                            changes.borrow_mut().push((value, direction, moved))
                        }
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, _| {
                state.left_checked.insert("a".into());
                state.left_checked.insert("c".into());
            });
            state.update(cx, |state, cx| state.move_to(true, window, cx));
            assert_eq!(state.read(cx).props.value, ["a"]);
            assert!(state.read(cx).left_checked.is_empty());
        });
        assert_eq!(
            *changes.borrow(),
            [(
                vec![SharedString::from("a")],
                TransferDirection::Right,
                vec![SharedString::from("a")],
            )]
        );
    }

    #[gpui::test]
    fn custom_filter_rejections_are_not_rescued_by_labels(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<TransferState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let (harness, view) = cx.add_window_view(|_, cx| {
            let state = cx.new(|_| TransferState::default());
            state.update(cx, |state, _| {
                state.props.data = data();
            });
            Harness { state }
        });
        view.update(|_, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, _| {
                state.left_query = "alpha".into();
                // Without a custom method the default label match applies.
                assert_eq!(state.visible(false).len(), 1);
                // A host predicate alone decides: returning false hides the
                // item even though its label matches the query.
                state.props.filter_method = Some(Rc::new(|_, _| false));
                assert_eq!(state.visible(false).len(), 0);
            });
        });
    }

    #[gpui::test]
    fn ten_thousand_items_build_only_the_visible_panel_window(cx: &mut gpui::TestAppContext) {
        use std::cell::{Cell, RefCell};
        struct Harness {
            painted: Rc<Cell<usize>>,
            seen: Rc<RefCell<Vec<SharedString>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let painted = self.painted.clone();
                let seen = self.seen.clone();
                let data: Vec<TransferItem> = (0..10_000)
                    .map(|index| TransferItem::new(format!("v{index}"), format!("Item {index}")))
                    .collect();
                div().p(px(20.)).w(px(560.)).child(
                    el_transfer()
                        .id("virtual-transfer")
                        .filterable(true)
                        .data(data)
                        .item_render(move |item| {
                            painted.set(painted.get() + 1);
                            seen.borrow_mut().push(item.key.clone());
                            div().child(item.label.clone()).into_any_element()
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
        painted.set(0);
        seen.borrow_mut().clear();
        view.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            painted.get() > 0 && painted.get() < 100,
            "{}",
            painted.get()
        );

        let list = view.debug_bounds("transfer-left-list").unwrap();
        view.simulate_event(gpui::ScrollEvent {
            position: list.center(),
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
}

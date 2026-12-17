//! A macOS-style settings list for desktop preference panes.
//!
//! One quiet grouping surface holds rows with a leading visual, a title and
//! description, and trailing controls. Rows may additionally expand to reveal
//! details. Reordering is opt-in: supplying [`SettingsList::onreorder`] adds a
//! drag handle to every row and makes the row itself a keyboard handle (Up and
//! Down report an adjacent source/target pair). The host owns the data and
//! applies the move; this component only reports keys.
//!
//! The component is intentionally additive and does not change any existing
//! Element Plus component defaults.
//!
//! Accessibility: the surface is a list, each row a list item with its
//! position, an optional expanded state, and a keyboard shortcut hint. The
//! disclosure caret is named by the localized expand/collapse message, the
//! reorder handle by the localized move message, and the focused row paints a
//! visible inset focus ring.
//!
//! Native differences from the Vue reference screens: there is no Vue
//! controlled/uncontrolled prop split beyond [`SettingsItem::expanded`], no
//! CSS class or slot API, and disclosure content mounts immediately rather than
//! playing a web transition. Caller-supplied actions are not inspected, so
//! their individual enabled states remain the host's responsibility.

use std::{
    collections::HashSet,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

use gpui::{
    AnyElement, App, BoxShadow, CursorStyle, ElementId, Entity, FocusHandle, Hsla, IntoElement,
    KeyDownEvent, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use crate::{Locale, SemanticColors, Theme, el_component_icon, sync_tab_stop, tokens};

#[cfg(test)]
use gpui::Div;

const ROW_PADDING_X: f32 = 12.;
const ROW_PADDING_Y: f32 = 10.;
const ROW_GAP: f32 = 8.;
const DISCLOSURE_SIZE: f32 = 16.;
const HANDLE_SIZE: f32 = 20.;
const COPY_MIN_WIDTH: f32 = 140.;

type RowFactory = Rc<dyn Fn(usize, &App) -> Option<SettingsItem>>;

struct VirtualRows {
    keys: Vec<SharedString>,
    row: RowFactory,
}

type ReorderHandler = Rc<dyn Fn(&SharedString, &SharedString, &mut Window, &mut App)>;
type ExpandHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type ToggleHandler = Rc<dyn Fn(&mut Window, &mut App)>;

static NEXT_LIST_TOKEN: AtomicU64 = AtomicU64::new(1);

fn next_list_token() -> SharedString {
    let id = NEXT_LIST_TOKEN.fetch_add(1, Ordering::Relaxed);
    format!("gpui-el-settings-list-{id}").into()
}

/// The typed drag payload. The list token makes a drop from another settings
/// list (including one with the same row keys) invalid.
#[derive(Clone)]
struct SettingsDrag {
    list: SharedString,
    key: SharedString,
}

struct SettingsDragPreview {
    label: SharedString,
}

impl gpui::Render for SettingsDragPreview {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.colors();
        div()
            .px(px(theme.spacing_tokens().small))
            .py(px(theme.spacing_tokens().tiny))
            .rounded(px(theme.radii().control))
            .bg(colors.inverse_surface)
            .text_color(colors.inverse_text)
            .text_size(px(tokens::font_size::SMALL))
            .whitespace_nowrap()
            .child(self.label.clone())
    }
}

struct SettingsListState {
    /// Unique per live list instance; stable while the list id is mounted.
    token: SharedString,
    /// Uncontrolled expansion, keyed by the explicit row key.
    expanded: HashSet<SharedString>,
}

/// Creates a settings list with a stable call-site ID.
#[track_caller]
pub fn el_settings_list() -> SettingsList {
    SettingsList::new()
}

/// An opt-in macOS-style settings list.
#[derive(IntoElement)]
#[must_use]
pub struct SettingsList {
    scrollbar_always: bool,
    id: ElementId,
    title: Option<SharedString>,
    header_action: Option<AnyElement>,
    items: Vec<SettingsItem>,
    virtual_rows: Option<VirtualRows>,
    fit_content: bool,
    outside_scrollbar: bool,
    onreorder: Option<ReorderHandler>,
    reorder_icon: Option<Rc<dyn Fn() -> AnyElement>>,
    font_size: Option<f32>,
    description_font_size: Option<f32>,
    radius: Option<f32>,
    background: Option<Hsla>,
    hover: Option<Hsla>,
    border: Option<Hsla>,
}

impl Default for SettingsList {
    fn default() -> Self {
        Self::new()
    }
}

impl SettingsList {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    /// Creates a list with no header and no reordering.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            title: None,
            header_action: None,
            items: Vec::new(),
            virtual_rows: None,
            fit_content: false,
            outside_scrollbar: false,
            onreorder: None,
            reorder_icon: None,
            font_size: None,
            description_font_size: None,
            radius: None,
            background: None,
            hover: None,
            border: None,
        }
    }

    /// Sets the stable list ID. Row state is scoped by this ID and each row key.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the visible section title and the list's accessible name.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Overrides the row label size; descriptions follow one pixel smaller.
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = (size.is_finite() && size > 0.).then_some(size);
        self
    }

    /// Replaces the built-in reorder handle glyph. The icon must inherit the
    /// handle's text color so disabled rows keep the muted state.
    pub fn reorder_icon(mut self, icon: impl Fn() -> AnyElement + 'static) -> Self {
        self.reorder_icon = Some(Rc::new(icon));
        self
    }

    /// Overrides the row description size; it defaults to one pixel under the
    /// title size.
    pub fn description_font_size(mut self, size: f32) -> Self {
        self.description_font_size = (size.is_finite() && size > 0.).then_some(size);
        self
    }

    /// Overrides the card corner radius.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = (radius.is_finite() && radius >= 0.).then_some(radius);
        self
    }

    /// Overrides the list surface. Hosts that place lists on an elevated page
    /// use a fill step rather than the default white surface.
    pub fn background_color(mut self, color: impl Into<Hsla>) -> Self {
        self.background = Some(color.into());
        self
    }

    /// Overrides the row hover and drag-target fill. It must stay visible
    /// against a custom [`Self::background_color`].
    pub fn hover_color(mut self, color: impl Into<Hsla>) -> Self {
        self.hover = Some(color.into());
        self
    }

    /// Overrides the list border, its header divider, and its row dividers.
    pub fn border_color(mut self, color: impl Into<Hsla>) -> Self {
        self.border = Some(color.into());
        self
    }

    /// Places a control at the trailing edge of the section title.
    pub fn header_action(mut self, action: impl IntoElement) -> Self {
        self.header_action = Some(action.into_any_element());
        self
    }

    pub fn item(mut self, item: SettingsItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = SettingsItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Uses a bounded, uniform-height viewport and builds only visible rows.
    /// Supply stable keys in display order, including rows outside the viewport,
    /// so reordering and accessibility work across the entire list. The parent
    /// must give the list a definite height. This replaces eagerly supplied items.
    pub fn virtual_rows(
        mut self,
        keys: Vec<SharedString>,
        row: impl Fn(usize, &App) -> Option<SettingsItem> + 'static,
    ) -> Self {
        self.virtual_rows = Some(VirtualRows {
            keys,
            row: Rc::new(row),
        });
        self
    }

    /// Fits virtual rows to their content, shrinking within a bounded flex column.
    pub fn fit_content(mut self, fit: bool) -> Self {
        self.fit_content = fit;
        self
    }

    /// Places the virtual list's scrollbar in the caller's trailing gutter,
    /// outside the card. Leave at least 16 logical pixels clear to the right.
    /// Has no effect on lists that do not use [`Self::virtual_rows`].
    pub fn outside_scrollbar(mut self, outside: bool) -> Self {
        self.outside_scrollbar = outside;
        self
    }

    /// Enables reordering and reports the dragged row key and the target row
    /// key. The host resolves the target's index, removes the source, and
    /// inserts there. Supplying this callback adds a handle and makes each row
    /// a keyboard handle (Up/Down moves by one adjacent row).
    pub fn onreorder(
        mut self,
        handler: impl Fn(&SharedString, &SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onreorder = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SettingsList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = Locale::current(cx);
        let theme = Theme::current(cx);
        let colors = theme.colors();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| SettingsListState {
            token: next_list_token(),
            expanded: HashSet::new(),
        });
        let token = state.read(cx).token.clone();
        let list_id = self.id.clone();
        let title = self.title;
        let header_action = self.header_action;
        let onreorder = self.onreorder;
        let reorder_enabled = onreorder.is_some();
        let reorder_icon = self.reorder_icon.clone();
        let background = self.background;
        let row_hover = self.hover.unwrap_or(colors.surface_muted);
        let border = self.border.unwrap_or(colors.border_light);
        let (order, row_factory) = if let Some(VirtualRows { keys, row }) = self.virtual_rows {
            (Rc::new(keys), Some(row))
        } else {
            (
                Rc::new(self.items.iter().map(|item| item.key.clone()).collect()),
                None,
            )
        };
        let accessible_name = title
            .clone()
            .unwrap_or_else(|| locale.settings_list_label().into());

        let mut root = div()
            .id((list_id.clone(), "root"))
            .debug_selector(|| "settings-list-root".into())
            .role(gpui::Role::Group)
            .aria_label(accessible_name.clone())
            .w_full()
            .rounded(px(self.radius.unwrap_or_else(|| theme.radii().panel)))
            .border_1()
            .border_color(border)
            .bg(background.unwrap_or(colors.surface))
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .overflow_hidden();

        if title.is_some() || header_action.is_some() {
            let mut header = div()
                .debug_selector(|| "settings-list-header".into())
                .flex()
                .items_center()
                .gap(px(ROW_GAP))
                .px(px(ROW_PADDING_X))
                .py(px(8.))
                .border_b_1()
                .border_color(border);
            header = match title {
                Some(title) => header.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(tokens::font_size::MEDIUM))
                        .font_weight(tokens::FONT_WEIGHT_PRIMARY)
                        .text_color(colors.text_primary)
                        .whitespace_normal()
                        .child(title),
                ),
                None => header.child(div().flex_1()),
            };
            if let Some(action) = header_action {
                header = header.child(div().flex_none().child(action));
            }
            root = root.child(header);
        }

        let mut list = div()
            .id((list_id.clone(), "list"))
            .debug_selector(|| "settings-list".into())
            .role(gpui::Role::List)
            .aria_label(accessible_name)
            .w_full()
            .flex()
            .flex_col();
        let count = self.items.len();
        let font_size = self.font_size.unwrap_or(tokens::font_size::BASE);
        let description_font_size = self
            .description_font_size
            .unwrap_or((font_size - 1.).max(10.));
        if let Some(row_factory) = row_factory {
            let scroll = window
                .use_keyed_state((list_id.clone(), "virtual-scroll"), cx, |_, _| {
                    gpui::UniformListScrollHandle::new()
                })
                .read(cx)
                .clone();
            let base = scroll.0.borrow().base_handle.clone();
            let count = order.len();
            let viewport = gpui::uniform_list(
                (list_id.clone(), "rows"),
                count,
                move |range, window, cx| {
                    range
                        .filter_map(|index| {
                            let mut item = row_factory(index, cx)?;
                            item.key = order.get(index)?.clone();
                            let expanded = item
                                .expanded
                                .unwrap_or_else(|| state.read(cx).expanded.contains(&item.key));
                            // Keep the overlay's track out of row hit targets without
                            // shrinking the viewport or shifting rows when it hides.
                            Some(
                                div()
                                    .w_full()
                                    .min_w_0()
                                    .px(crate::scrollbar::TRACK_SIZE)
                                    .child(render_row(
                                        &list_id,
                                        &token,
                                        item,
                                        expanded,
                                        index,
                                        count,
                                        &order,
                                        &state,
                                        reorder_enabled,
                                        onreorder.as_ref(),
                                        reorder_icon.as_ref(),
                                        locale,
                                        colors,
                                        row_hover,
                                        border,
                                        font_size,
                                        description_font_size,
                                        window,
                                        cx,
                                    )),
                            )
                        })
                        .collect()
                },
            )
            .track_scroll(&scroll)
            .w_full()
            .min_h_0()
            .scrollbar_width(px(0.))
            .on_scroll(|_, _, cx| cx.stop_propagation());
            let fit = self.fit_content;
            let viewport = if fit {
                viewport.with_sizing_behavior(gpui::ListSizingBehavior::Infer)
            } else {
                viewport.flex_1()
            };
            let list = list.min_h_0().when(!fit, |el| el.flex_1());
            let root = root
                .flex()
                .flex_col()
                .min_h_0()
                .when(!fit, |el| el.h_full());
            let chrome = crate::el_scrollbar()
                .id((self.id.clone(), "chrome"))
                .axis(gpui::Axis::Vertical)
                .always(self.scrollbar_always);
            if self.outside_scrollbar {
                // Align the separate hit region with the list body, not the
                // card header. Keep the card's clipping and viewport intact.
                let height = base.bounds().size.height;
                return div()
                    .id((self.id, "outside-scrollbar"))
                    .relative()
                    .w_full()
                    .when(!fit, |el| el.h_full())
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(root.child(list.child(viewport)))
                    .child(
                        div()
                            .absolute()
                            .right(-crate::scrollbar::TRACK_SIZE)
                            .bottom(px(1.))
                            .w(crate::scrollbar::TRACK_SIZE)
                            .h(height)
                            .child(chrome.overlay(base)),
                    );
            }
            return root
                .child(list.child(chrome.decorate(viewport, base).flex().flex_col().flex_1()));
        }
        for (index, item) in self.items.into_iter().enumerate() {
            let key = item.key.clone();
            let expanded = item
                .expanded
                .unwrap_or_else(|| state.read(cx).expanded.contains(&key));
            list = list.child(render_row(
                &list_id,
                &token,
                item,
                expanded,
                index,
                count,
                &order,
                &state,
                reorder_enabled,
                onreorder.as_ref(),
                reorder_icon.as_ref(),
                locale,
                colors,
                row_hover,
                border,
                font_size,
                description_font_size,
                window,
                cx,
            ));
        }

        root.child(list)
    }
}

#[allow(clippy::too_many_arguments)]
fn render_row(
    list_id: &ElementId,
    token: &SharedString,
    item: SettingsItem,
    expanded: bool,
    index: usize,
    count: usize,
    order: &Rc<Vec<SharedString>>,
    state: &Entity<SettingsListState>,
    reorder_enabled: bool,
    onreorder: Option<&ReorderHandler>,
    reorder_icon: Option<&Rc<dyn Fn() -> AnyElement>>,
    locale: Locale,
    colors: SemanticColors,
    row_hover: Hsla,
    row_border: Hsla,
    font_size: f32,
    description_font_size: f32,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let corner_radius = Theme::current(cx).radii().small_control;
    let SettingsItem {
        key,
        title,
        title_content,
        description,
        description_content,
        leading,
        action,
        details,
        expanded: controlled,
        onexpand,
        disabled,
    } = item;
    let has_details = details.is_some();
    let focusable = !disabled && (has_details || reorder_enabled);
    let description_label = description.clone();
    let row_id: ElementId = (list_id.clone(), key.clone()).into();
    let mut focus: FocusHandle = window
        .use_keyed_state((row_id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    sync_tab_stop(&mut focus, focusable);

    let toggle: Option<ToggleHandler> = has_details.then(|| {
        let state = state.clone();
        let key = key.clone();
        let uncontrolled = controlled.is_none();
        Rc::new(move |window: &mut Window, cx: &mut App| {
            let next = !expanded;
            if uncontrolled {
                state.update(cx, |state, _| {
                    if next {
                        state.expanded.insert(key.clone());
                    } else {
                        state.expanded.remove(&key);
                    }
                });
            }
            if let Some(handler) = &onexpand {
                handler(next, window, cx);
            }
            window.refresh();
        }) as Rc<dyn Fn(&mut Window, &mut App)>
    });

    let mut header = div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_end()
        .gap(px(ROW_GAP))
        .px(px(ROW_PADDING_X))
        .py(px(ROW_PADDING_Y))
        .min_h(px(tokens::control_height::LARGE));

    if has_details {
        let label = if expanded {
            locale.settings_list_collapse(&title)
        } else {
            locale.settings_list_expand(&title)
        };
        let debug_key = key.to_string();
        let mut caret = div()
            .id((row_id.clone(), "disclosure"))
            .debug_selector(move || format!("settings-disclosure-{debug_key}"))
            .role(gpui::Role::Button)
            .aria_label(label)
            .aria_expanded(expanded)
            .flex_none()
            .size(px(DISCLOSURE_SIZE))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(corner_radius))
            .text_color(if disabled {
                colors.text_disabled
            } else {
                colors.text_secondary
            })
            .when(!disabled, |el| el.cursor(CursorStyle::PointingHand))
            .child(
                el_component_icon("caret-right")
                    .size(12.)
                    .rotate(if expanded {
                        std::f32::consts::FRAC_PI_2
                    } else {
                        0.
                    }),
            );
        if !disabled && let Some(toggle) = toggle.clone() {
            caret = caret.on_click(move |_, window, cx| {
                cx.stop_propagation();
                toggle(window, cx);
            });
        }
        header = header.child(caret);
    }

    if let Some(leading) = leading {
        header = header.child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(leading),
        );
    }

    let mut copy = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(COPY_MIN_WIDTH))
        .gap(px(2.));
    let custom_title = title_content.is_some();
    copy = copy.child(
        div()
            .debug_selector({
                let key = key.to_string();
                move || format!("settings-title-{key}")
            })
            .min_w_0()
            .text_size(px(font_size))
            .font_weight(tokens::FONT_WEIGHT_PRIMARY)
            .text_color(if disabled {
                colors.text_disabled
            } else {
                colors.text_primary
            })
            .whitespace_normal()
            .when_some(title_content, |el, content| el.child(content))
            .when(!custom_title, |el| el.child(title.clone())),
    );
    if let Some(description) = description {
        copy = copy.child(
            div()
                .min_w_0()
                .text_size(px(description_font_size))
                .text_color(if disabled {
                    colors.text_disabled
                } else {
                    colors.text_secondary
                })
                .whitespace_normal()
                .child(description),
        );
    }
    if let Some(content) = description_content {
        copy = copy.child(div().min_w_0().child(content));
    }
    header = header.child(copy);

    if reorder_enabled || action.is_some() {
        let mut trailing = div()
            .flex_none()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap(px(ROW_GAP));

        if reorder_enabled {
            let debug_key = key.to_string();
            let mut handle = div()
                .id((row_id.clone(), "handle"))
                .debug_selector(move || format!("settings-handle-{debug_key}"))
                .role(gpui::Role::Button)
                .aria_label(locale.settings_list_move(&title))
                .aria_keyshortcuts("ArrowUp ArrowDown")
                .flex_none()
                .size(px(HANDLE_SIZE))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(corner_radius))
                .text_color(if disabled {
                    colors.text_disabled
                } else {
                    colors.text_secondary
                })
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(reorder_icon.map_or_else(
                    || el_component_icon("rank").size(14.).into_any_element(),
                    |icon| icon(),
                ));
            if !disabled {
                let drag_key = key.clone();
                let drag_token = token.clone();
                let preview = title.clone();
                handle = handle
                    .cursor(CursorStyle::OpenHand)
                    .hover(move |style| style.bg(row_hover))
                    .on_drag(
                        SettingsDrag {
                            list: drag_token,
                            key: drag_key,
                        },
                        move |_, _, _, cx| {
                            cx.new(|_| SettingsDragPreview {
                                label: preview.clone(),
                            })
                        },
                    );
            }
            trailing = trailing.child(handle);
        }

        if let Some(action) = action {
            let debug_key = key.to_string();
            trailing = trailing.child(
                div()
                    .id((row_id.clone(), "action"))
                    .debug_selector(move || format!("settings-action-{debug_key}"))
                    .flex_none()
                    .flex()
                    .items_center()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        |_: &gpui::MouseDownEvent, _: &mut Window, cx: &mut App| {
                            cx.stop_propagation()
                        },
                    )
                    .child(action),
            );
        }
        header = header.child(trailing);
    }

    let mut row = div()
        .id(row_id.clone())
        .debug_selector({
            let key = key.to_string();
            move || format!("settings-row-{key}")
        })
        .role(gpui::Role::ListItem)
        .aria_label(title.clone())
        .when_some(description_label, |el, description| {
            el.aria_description(description)
        })
        .aria_position_in_set(index.saturating_add(1))
        .aria_size_of_set(count)
        .when(has_details, |el| el.aria_expanded(expanded))
        .when(reorder_enabled && !disabled, |el| {
            el.aria_keyshortcuts("ArrowUp ArrowDown")
        })
        .track_focus(&focus)
        .tab_stop(focusable)
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .border_b_1()
        .border_color(row_border)
        .when(index.saturating_add(1) >= count, |el| el.border_b_0())
        .when(!disabled, |el| el.hover(move |style| style.bg(row_hover)))
        .when(focusable, |el| {
            el.focus_visible(move |style| {
                style.bg(row_hover).shadow(vec![BoxShadow {
                    color: colors.focus,
                    offset: gpui::point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(1.),
                    inset: true,
                }])
            })
        })
        .child(header);

    if let Some(toggle) = toggle.as_ref()
        && !disabled
    {
        let toggle = toggle.clone();
        row = row.on_click(move |_, window, cx| {
            cx.stop_propagation();
            toggle(window, cx);
        });
    }

    if let Some(onreorder) = onreorder
        && !disabled
    {
        let reorder = onreorder.clone();
        let order = order.clone();
        let row_key = key.clone();
        row = row.on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.is_held || event.keystroke.modifiers.modified() {
                return;
            }
            let step = match event.keystroke.key.as_str() {
                "up" => -1isize,
                "down" => 1,
                _ => return,
            };
            let Some(source) = order.iter().position(|candidate| candidate == &row_key) else {
                return;
            };
            let target = if step < 0 {
                source.checked_sub(1)
            } else {
                source.checked_add(1).filter(|next| *next < order.len())
            };
            let Some(target_key) = target.and_then(|target| order.get(target)) else {
                return;
            };
            reorder(&row_key, target_key, window, cx);
            cx.stop_propagation();
            window.refresh();
        });
    }

    if reorder_enabled && !disabled {
        let token = token.clone();
        let row_key = key.clone();
        let order = order.clone();
        row = row
            .can_drop({
                let token = token.clone();
                move |value, _, _| {
                    value
                        .downcast_ref::<SettingsDrag>()
                        .is_some_and(|drag| drag.list == token)
                }
            })
            .on_drop({
                let token = token.clone();
                let row_key = row_key.clone();
                let onreorder = onreorder.cloned();
                move |drag: &SettingsDrag, window, cx| {
                    if drag.list != token || drag.key == row_key {
                        return;
                    }
                    if let Some(handler) = &onreorder {
                        handler(&drag.key, &row_key, window, cx);
                    }
                }
            })
            .drag_over::<SettingsDrag>(move |style, drag, _, _| {
                if drag.list != token || drag.key == row_key {
                    return style;
                }
                let source = order.iter().position(|candidate| candidate == &drag.key);
                let target = order.iter().position(|candidate| candidate == &row_key);
                let after = source
                    .zip(target)
                    .is_some_and(|(source, target)| source < target);
                let style = style.bg(row_hover);
                let style = if after {
                    style.border_b_2()
                } else {
                    style.border_t_2()
                };
                style.border_color(colors.brand)
            });
    }

    if let (true, Some(details)) = (expanded, details) {
        let debug_key = key.to_string();
        row = row.child(
            div()
                .id((row_id, "details"))
                .debug_selector(move || format!("settings-details-{debug_key}"))
                .role(gpui::Role::Region)
                .aria_label(title)
                .w_full()
                .pl(px(ROW_PADDING_X + DISCLOSURE_SIZE + ROW_GAP))
                .pr(px(ROW_PADDING_X))
                .pb(px(ROW_PADDING_Y))
                .pt(px(2.))
                .on_click(|_, _, cx| cx.stop_propagation())
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    |_: &gpui::MouseDownEvent, _: &mut Window, cx: &mut App| cx.stop_propagation(),
                )
                .child(details),
        );
    }

    row.into_any_element()
}

/// One settings row.
#[must_use]
pub struct SettingsItem {
    key: SharedString,
    title: SharedString,
    title_content: Option<AnyElement>,
    description: Option<SharedString>,
    description_content: Option<AnyElement>,
    leading: Option<AnyElement>,
    action: Option<AnyElement>,
    details: Option<AnyElement>,
    expanded: Option<bool>,
    onexpand: Option<ExpandHandler>,
    disabled: bool,
}

impl SettingsItem {
    /// Creates a row with an explicit stable key and title.
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            title_content: None,
            description: None,
            description_content: None,
            leading: None,
            action: None,
            details: None,
            expanded: None,
            onexpand: None,
            disabled: false,
        }
    }

    /// Replaces the visible title while keeping the plain title for
    /// accessibility and the reorder announcement.
    pub fn title_content(mut self, content: impl IntoElement) -> Self {
        self.title_content = Some(content.into_any_element());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds an element below the row title and any plain-text description.
    /// Use `description` for supplementary text that should also label the row.
    pub fn description_content(mut self, content: impl IntoElement) -> Self {
        self.description_content = Some(content.into_any_element());
        self
    }

    /// Sets a leading visual such as a logo or avatar.
    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    /// Sets trailing controls. Their enabled state is the host's responsibility.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// Makes the row expandable and supplies the revealed content.
    pub fn details(mut self, details: impl IntoElement) -> Self {
        self.details = Some(details.into_any_element());
        self
    }

    /// Controls expansion from the host. Without this call, expansion is
    /// stored by the list under the explicit list ID and row key.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Reports the requested expansion state after a pointer or keyboard
    /// activation. For controlled rows the host renders the new value.
    pub fn onexpand(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.onexpand = Some(Rc::new(handler));
        self
    }

    /// Disables reordering and disclosure for this row. Trailing actions remain
    /// individually controlled by the host.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Builds a simple trailing text action used by the focused tests.
#[cfg(test)]
fn test_action(label: &'static str, width: f32) -> Div {
    div()
        .w(px(width))
        .h(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui::rgb(0xf0f2f5))
        .child(label)
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, cell::RefCell};

    use gpui::{Modifiers, MouseButton, VisualTestContext};

    use super::*;
    use crate::el_switch;

    fn draw(view: &mut VisualTestContext) {
        view.update(|window, cx| window.draw(cx).clear(cx));
    }

    fn click(view: &mut VisualTestContext, selector: &'static str) {
        let bounds = view
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("missing {selector}"));
        view.simulate_click(bounds.center(), Modifiers::default());
        draw(view);
    }

    fn press(view: &mut VisualTestContext, key: &str) {
        let keystroke = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os(key, cx.platform_info().os)
                .expect("test keystroke parses")
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.simulate_event(gpui::KeyUpEvent { keystroke });
        draw(view);
    }

    #[gpui::test]
    fn virtual_rows_build_only_the_viewport_and_scroll_to_far_rows(cx: &mut gpui::TestAppContext) {
        struct Probe(Rc<Cell<usize>>);
        impl gpui::Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let builds = self.0.clone();
                div().w(px(420.)).h(px(180.)).child(
                    el_settings_list().id("large-list").virtual_rows(
                        (0..2_000).map(|ix| format!("model-{ix}").into()).collect(),
                        move |ix, _| {
                            builds.set(builds.get() + 1);
                            Some(SettingsItem::new("unused", format!("Model {ix}")))
                        },
                    ),
                )
            }
        }

        let builds = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view(|_, cx| {
            cx.set_reduce_motion(true);
            Probe(builds.clone())
        });
        draw(view);
        draw(view);
        assert!(view.debug_bounds("scrollbar-track-v").is_none());
        assert!(view.debug_bounds("settings-row-model-0").is_some());
        assert!(view.debug_bounds("settings-row-model-1999").is_none());
        assert!(
            builds.get() < 50,
            "initial layout built {} rows",
            builds.get()
        );
        let viewport = view.debug_bounds("settings-list-root").unwrap();
        assert_eq!(viewport.size.height, px(180.));
        let region = view.debug_bounds("scrollbar-region-v").unwrap();
        let row = view.debug_bounds("settings-row-model-0").unwrap();
        assert_eq!(region.right() - row.right(), crate::scrollbar::TRACK_SIZE);
        assert_eq!(row.left() - viewport.left(), viewport.right() - row.right());

        builds.set(0);
        view.simulate_event(gpui::ScrollEvent {
            position: viewport.center(),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-120_000.))),
            modifiers: Default::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        draw(view);
        draw(view);
        assert!(view.debug_bounds("settings-row-model-1999").is_some());
        assert!(builds.get() < 50, "scrolling built {} rows", builds.get());
        assert!(view.debug_bounds("scrollbar-track-v").is_some());

        view.executor()
            .advance_clock(std::time::Duration::from_millis(1499));
        view.run_until_parked();
        draw(view);
        assert!(view.debug_bounds("scrollbar-track-v").is_some());
        view.executor()
            .advance_clock(std::time::Duration::from_millis(1));
        view.run_until_parked();
        draw(view);
        assert!(view.debug_bounds("scrollbar-track-v").is_none());

        let edge = view.debug_bounds("scrollbar-region-v").unwrap().center();
        view.simulate_mouse_move(edge, None, Default::default());
        draw(view);
        assert!(view.debug_bounds("scrollbar-track-v").is_some());
        view.simulate_mouse_move(viewport.center(), None, Default::default());
        draw(view);
        assert!(view.debug_bounds("scrollbar-track-v").is_none());
    }

    #[gpui::test]
    fn virtual_fit_content_shrinks_short_lists_and_bounds_long_lists(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Probe(usize);
        impl gpui::Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .flex_col()
                    .w(px(420.))
                    .h(px(180.))
                    .child(div().flex_none().h(px(30.)))
                    .child(
                        el_settings_list()
                            .id("fit-list")
                            .fit_content(true)
                            .outside_scrollbar(true)
                            .virtual_rows(
                                (0..self.0).map(|ix| format!("fit-{ix}").into()).collect(),
                                |ix, _| Some(SettingsItem::new("unused", format!("Row {ix}"))),
                            ),
                    )
            }
        }
        for count in [1, 100] {
            let (_, view) = cx.add_window_view(|_, _| Probe(count));
            draw(view);
            draw(view);
            let viewport = view.debug_bounds("settings-list-root").unwrap();
            if count == 1 {
                let row = view.debug_bounds("settings-row-fit-0").unwrap();
                assert_eq!(viewport.size.height, row.size.height + px(2.));
                assert!(view.debug_bounds("scrollbar-region-v").is_none());
            } else {
                assert_eq!(viewport.size.height, px(150.));
                assert!(view.debug_bounds("settings-row-fit-99").is_none());
                assert!(view.debug_bounds("scrollbar-region-v").is_some());
            }
        }
    }

    #[gpui::test]
    fn outside_scrollbar_controls_the_rows_without_overlapping_the_card(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Probe;
        impl gpui::Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .w(px(420.))
                    .h(px(180.))
                    .pr(crate::scrollbar::TRACK_SIZE)
                    .child(
                        el_settings_list()
                            .id("outside-list")
                            .title("Models")
                            .outside_scrollbar(true)
                            .virtual_rows(
                                (0..100).map(|ix| format!("model-{ix}").into()).collect(),
                                |ix, _| Some(SettingsItem::new("unused", format!("Model {ix}"))),
                            ),
                    )
            }
        }

        let (_, view) = cx.add_window_view(|_, cx| {
            cx.set_reduce_motion(true);
            Probe
        });
        draw(view);
        draw(view);
        let card = view.debug_bounds("settings-list-root").unwrap();
        let header = view.debug_bounds("settings-list-header").unwrap();
        let region = view.debug_bounds("scrollbar-region-v").unwrap();
        assert_eq!(region.left(), card.right());
        assert_eq!(region.top(), header.bottom());
        assert_eq!(region.bottom(), card.bottom() - px(1.));
        assert!(view.debug_bounds("settings-row-model-0").is_some());

        view.simulate_mouse_move(region.center(), None, Default::default());
        draw(view);
        let thumb = view.debug_bounds("scrollbar-thumb-v").unwrap().center();
        let end = gpui::point(thumb.x, region.bottom() - px(1.));
        view.simulate_mouse_down(thumb, gpui::MouseButton::Left, Default::default());
        view.simulate_mouse_move(end, Some(gpui::MouseButton::Left), Default::default());
        view.simulate_mouse_up(end, gpui::MouseButton::Left, Default::default());
        draw(view);
        assert!(view.debug_bounds("settings-row-model-99").is_some());
        assert_eq!(view.debug_bounds("settings-list-header"), Some(header));

        view.simulate_event(gpui::ScrollEvent {
            position: card.center(),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(120_000.))),
            modifiers: Default::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        draw(view);
        assert!(view.debug_bounds("settings-row-model-0").is_some());
    }

    #[test]
    fn item_builders_are_independent() {
        let item = SettingsItem::new("theme", "Theme")
            .title_content(test_action("T", 40.))
            .description("Light or dark")
            .description_content(test_action("Help", 40.))
            .leading(test_action("L", 16.))
            .action(test_action("A", 40.))
            .details(test_action("D", 100.))
            .expanded(true)
            .disabled(true)
            .onexpand(|_, _, _| {});
        assert_eq!(item.key.as_ref(), "theme");
        assert_eq!(item.title.as_ref(), "Theme");
        assert!(item.title_content.is_some());
        assert_eq!(item.description.as_deref(), Some("Light or dark"));
        assert!(item.description_content.is_some());
        assert!(item.leading.is_some());
        assert!(item.action.is_some());
        assert!(item.details.is_some());
        assert_eq!(item.expanded, Some(true));
        assert!(item.onexpand.is_some());
        assert!(item.disabled);
    }

    #[test]
    fn surface_and_hover_overrides_are_opt_in() {
        let default = SettingsList::new();
        assert!(default.background.is_none());
        assert!(default.hover.is_none());
        assert!(default.border.is_none());
        assert!(default.description_font_size.is_none());
        assert!(default.reorder_icon.is_none());
        assert_eq!(default.radius, None);

        let custom = SettingsList::new()
            .background_color(gpui::rgb(0xe7e7e6))
            .hover_color(gpui::rgb(0xefefef))
            .border_color(gpui::rgb(0xe2e2e0))
            .description_font_size(10.)
            .reorder_icon(|| gpui::div().into_any_element())
            .radius(8.);
        assert!(custom.background.is_some());
        assert!(custom.hover.is_some());
        assert!(custom.border.is_some());
        assert_eq!(custom.description_font_size, Some(10.));
        assert!(custom.reorder_icon.is_some());
        assert_eq!(custom.radius, Some(8.));
        assert_eq!(SettingsList::new().radius(f32::NAN).radius, None);
    }

    #[test]
    fn drag_payloads_are_scoped_to_one_list_token() {
        let first = SettingsDrag {
            list: "list-a".into(),
            key: "row".into(),
        };
        let second = SettingsDrag {
            list: "list-b".into(),
            key: "row".into(),
        };
        assert_eq!(first.list, "list-a");
        assert_ne!(first.list, second.list);
        assert_eq!(first.key, second.key);
    }

    struct ExpandHarness {
        events: Rc<RefCell<Vec<bool>>>,
    }

    impl gpui::Render for ExpandHarness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let events = self.events.clone();
            div().size_full().p(px(20.)).child(
                el_settings_list()
                    .id("settings-expand")
                    .title("General")
                    .item(
                        SettingsItem::new("general", "General")
                            .description("Interface preferences")
                            .details(div().child("Expanded details"))
                            .onexpand(move |open, _, _| events.borrow_mut().push(open)),
                    ),
            )
        }
    }

    #[gpui::test]
    fn expansion_click_and_keyboard_toggle_once(cx: &mut gpui::TestAppContext) {
        let events = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let events = events.clone();
            move |_, _| ExpandHarness { events }
        });
        draw(view);
        assert!(view.debug_bounds("settings-details-general").is_none());

        click(view, "settings-title-general");
        assert_eq!(*events.borrow(), vec![true]);
        assert!(view.debug_bounds("settings-details-general").is_some());

        press(view, "enter");
        assert_eq!(*events.borrow(), vec![true, false]);
        assert!(view.debug_bounds("settings-details-general").is_none());

        click(view, "settings-disclosure-general");
        assert_eq!(*events.borrow(), vec![true, false, true]);
        assert!(view.debug_bounds("settings-details-general").is_some());
    }

    struct ControlledHarness {
        events: Rc<RefCell<Vec<bool>>>,
    }

    impl gpui::Render for ControlledHarness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let events = self.events.clone();
            div().size_full().p(px(20.)).child(
                el_settings_list().id("settings-controlled").item(
                    SettingsItem::new("fixed", "Fixed")
                        .expanded(false)
                        .details(div().child("Hidden"))
                        .onexpand(move |open, _, _| events.borrow_mut().push(open)),
                ),
            )
        }
    }

    #[gpui::test]
    fn controlled_expansion_reports_without_opening(cx: &mut gpui::TestAppContext) {
        let events = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let events = events.clone();
            move |_, _| ControlledHarness { events }
        });
        draw(view);
        click(view, "settings-title-fixed");
        assert_eq!(*events.borrow(), vec![true]);
        assert!(view.debug_bounds("settings-details-fixed").is_none());
    }

    struct NestedHarness {
        expands: Rc<RefCell<Vec<bool>>>,
        switches: Rc<Cell<usize>>,
    }

    impl gpui::Render for NestedHarness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let expands = self.expands.clone();
            let switches = self.switches.clone();
            div().size_full().p(px(20.)).child(
                el_settings_list().id("settings-nested").item(
                    SettingsItem::new("nested", "Nested")
                        .details(div().child("Details"))
                        .action(
                            el_switch()
                                .id("nested-switch")
                                .onchange(move |_, _, _| switches.set(switches.get() + 1)),
                        )
                        .onexpand(move |open, _, _| expands.borrow_mut().push(open)),
                ),
            )
        }
    }

    #[gpui::test]
    fn nested_action_does_not_expand_or_steal_the_row_click(cx: &mut gpui::TestAppContext) {
        let expands = Rc::new(RefCell::new(Vec::new()));
        let switches = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view({
            let expands = expands.clone();
            let switches = switches.clone();
            move |_, _| NestedHarness { expands, switches }
        });
        draw(view);

        click(view, "settings-action-nested");
        assert_eq!(switches.get(), 1);
        assert!(expands.borrow().is_empty());
        assert!(view.debug_bounds("settings-details-nested").is_none());

        click(view, "settings-title-nested");
        assert_eq!(switches.get(), 1);
        assert_eq!(*expands.borrow(), vec![true]);
        assert!(view.debug_bounds("settings-details-nested").is_some());
    }

    struct ReorderHarness {
        moves: Rc<RefCell<Vec<(SharedString, SharedString)>>>,
    }

    impl gpui::Render for ReorderHarness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let moves = self.moves.clone();
            div().size_full().p(px(20.)).child(
                el_settings_list()
                    .id("settings-reorder")
                    .title("Models")
                    .items([
                        SettingsItem::new("a", "A").action(test_action("A", 20.)),
                        SettingsItem::new("b", "B").action(test_action("B", 20.)),
                        SettingsItem::new("c", "C").action(test_action("C", 20.)),
                    ])
                    .onreorder(move |source, target, _, _| {
                        moves.borrow_mut().push((source.clone(), target.clone()));
                    }),
            )
        }
    }

    fn pair(source: &str, target: &str) -> (SharedString, SharedString) {
        (source.into(), target.into())
    }

    #[gpui::test]
    fn keyboard_reorder_reports_each_edge_once(cx: &mut gpui::TestAppContext) {
        let moves = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let moves = moves.clone();
            move |_, _| ReorderHarness { moves }
        });
        draw(view);

        click(view, "settings-row-a");
        press(view, "up");
        assert!(moves.borrow().is_empty());

        press(view, "down");
        assert_eq!(*moves.borrow(), vec![pair("a", "b")]);
        press(view, "down");
        assert_eq!(*moves.borrow(), vec![pair("a", "b"), pair("a", "b")]);

        click(view, "settings-row-c");
        press(view, "down");
        assert_eq!(moves.borrow().len(), 2);
    }

    struct DragHarness {
        moves: Rc<RefCell<Vec<(SharedString, SharedString)>>>,
    }

    impl gpui::Render for DragHarness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let moves = self.moves.clone();
            div().size_full().p(px(20.)).child(
                el_settings_list()
                    .id("settings-drag")
                    .items([
                        SettingsItem::new("a", "A"),
                        SettingsItem::new("b", "B"),
                        SettingsItem::new("c", "C"),
                    ])
                    .onreorder(move |source, target, _, _| {
                        moves.borrow_mut().push((source.clone(), target.clone()));
                    }),
            )
        }
    }

    fn drag(view: &mut VisualTestContext, handle: &'static str, target: &'static str) {
        let handle = view
            .debug_bounds(handle)
            .unwrap_or_else(|| panic!("missing {handle}"));
        let target = view
            .debug_bounds(target)
            .unwrap_or_else(|| panic!("missing {target}"));
        view.simulate_mouse_down(handle.center(), MouseButton::Left, Modifiers::default());
        view.simulate_mouse_move(
            handle.center() + gpui::point(px(0.), px(20.)),
            Some(MouseButton::Left),
            Modifiers::default(),
        );
        view.simulate_mouse_move(
            target.center(),
            Some(MouseButton::Left),
            Modifiers::default(),
        );
        view.simulate_mouse_up(target.center(), MouseButton::Left, Modifiers::default());
        draw(view);
    }

    #[gpui::test]
    fn typed_handle_drag_reorders_and_rejects_another_list(cx: &mut gpui::TestAppContext) {
        let moves = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let moves = moves.clone();
            move |_, _| DragHarness { moves }
        });
        draw(view);
        drag(view, "settings-handle-a", "settings-row-b");
        assert_eq!(*moves.borrow(), vec![pair("a", "b")]);

        struct TwoLists {
            moves: Rc<RefCell<Vec<(SharedString, SharedString)>>>,
        }
        impl gpui::Render for TwoLists {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let moves = self.moves.clone();
                let other = moves.clone();
                div()
                    .size_full()
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .child(
                        el_settings_list()
                            .id("settings-list-one")
                            .item(SettingsItem::new("a", "A"))
                            .onreorder(move |source, target, _, _| {
                                moves.borrow_mut().push((source.clone(), target.clone()));
                            }),
                    )
                    .child(
                        el_settings_list()
                            .id("settings-list-two")
                            .item(SettingsItem::new("z", "Z"))
                            .onreorder(move |source, target, _, _| {
                                other.borrow_mut().push((source.clone(), target.clone()));
                            }),
                    )
            }
        }

        let moves = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let moves = moves.clone();
            move |_, _| TwoLists { moves }
        });
        draw(view);
        drag(view, "settings-handle-a", "settings-row-z");
        assert!(moves.borrow().is_empty());
    }

    struct DisabledHarness {
        events: Rc<RefCell<Vec<bool>>>,
        moves: Rc<RefCell<Vec<(SharedString, SharedString)>>>,
    }

    impl gpui::Render for DisabledHarness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let events = self.events.clone();
            let moves = self.moves.clone();
            div().size_full().p(px(20.)).child(
                el_settings_list()
                    .id("settings-disabled")
                    .items([
                        SettingsItem::new("a", "Disabled")
                            .disabled(true)
                            .details(div().child("Hidden"))
                            .onexpand(move |open, _, _| events.borrow_mut().push(open)),
                        SettingsItem::new("b", "Enabled"),
                    ])
                    .onreorder(move |source, target, _, _| {
                        moves.borrow_mut().push((source.clone(), target.clone()));
                    }),
            )
        }
    }

    #[gpui::test]
    fn disabled_row_ignores_expansion_and_keyboard(cx: &mut gpui::TestAppContext) {
        let events = Rc::new(RefCell::new(Vec::new()));
        let moves = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let events = events.clone();
            let moves = moves.clone();
            move |_, _| DisabledHarness { events, moves }
        });
        draw(view);

        click(view, "settings-title-a");
        assert!(events.borrow().is_empty());
        assert!(view.debug_bounds("settings-details-a").is_none());

        click(view, "settings-row-a");
        press(view, "down");
        assert!(moves.borrow().is_empty());
    }

    struct NarrowHarness;

    impl gpui::Render for NarrowHarness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().p(px(20.)).child(
                el_settings_list().id("settings-narrow").item(
                    SettingsItem::new("long", "A long preference label")
                        .description("A description that can wrap onto more than one line.")
                        .action(test_action("Control", 120.)),
                ),
            )
        }
    }

    #[gpui::test]
    fn narrow_row_wraps_the_trailing_control_below_the_copy(cx: &mut gpui::TestAppContext) {
        let (_, view) = cx.add_window_view(|_, _| NarrowHarness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        draw(view);
        let wide_title = view
            .debug_bounds("settings-title-long")
            .expect("wide title");
        let wide_action = view
            .debug_bounds("settings-action-long")
            .expect("wide action");
        assert!(wide_action.top() < wide_title.bottom());

        view.simulate_resize(gpui::size(px(240.), px(600.)));
        draw(view);
        let narrow_title = view
            .debug_bounds("settings-title-long")
            .expect("narrow title");
        let narrow_action = view
            .debug_bounds("settings-action-long")
            .expect("narrow action");
        assert!(narrow_action.top() > narrow_title.bottom());
    }
}

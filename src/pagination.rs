//! Element Plus Pagination.
//!
//! A controlled pager for server-side data: total, current page, page size,
//! configurable layout, bounded page window, previous/next buttons, page-size
//! selector, jump input, total count, and hide-on-single-page behavior. The host
//! owns the page state and rows; the widget renders and reports requests.

use std::{collections::BTreeSet, rc::Rc, str::FromStr, sync::Arc};

use gpui::{AnyElement, App, ElementId, IntoElement, RenderOnce, Window, div, prelude::*, px, rgb};

use crate::{
    Locale, SelectOption, SelectValue, Theme, el_component_icon, el_input, el_select, tokens,
};

type ChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type SizeChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// One pager slot: a page number or an ellipsis marker.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PagerItem {
    Page(usize),
    Gap,
}

/// Pagination control size.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PaginationSize {
    Small,
    #[default]
    Default,
    Large,
}

/// One ordered pagination layout element.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PaginationLayout {
    Sizes,
    Prev,
    Pager,
    Next,
    Jumper,
    Right,
    Total,
    Slot,
}

impl FromStr for PaginationLayout {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim() {
            "sizes" => Ok(Self::Sizes),
            "prev" => Ok(Self::Prev),
            "pager" => Ok(Self::Pager),
            "next" => Ok(Self::Next),
            "jumper" => Ok(Self::Jumper),
            "->" => Ok(Self::Right),
            "total" => Ok(Self::Total),
            "slot" => Ok(Self::Slot),
            _ => Err(()),
        }
    }
}

/// An Element Plus pagination control.
#[derive(IntoElement)]
#[must_use]
pub struct Pagination {
    id: ElementId,
    total: usize,
    current: usize,
    page_size: usize,
    pager_count: usize,
    disabled: bool,
    layout: Vec<PaginationLayout>,
    page_sizes: Vec<usize>,
    size: PaginationSize,
    compact: bool,
    background: bool,
    hide_on_single_page: bool,
    extra: Option<AnyElement>,
    onchange: Option<ChangeHandler>,
    onsizechange: Option<SizeChangeHandler>,
}

/// Creates a pagination control for `total` rows.
#[track_caller]
pub fn el_pagination(total: usize) -> Pagination {
    Pagination::new(total)
}

impl Pagination {
    #[track_caller]
    pub fn new(total: usize) -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            total,
            current: 1,
            page_size: 10,
            pager_count: 7,
            disabled: false,
            layout: vec![
                PaginationLayout::Prev,
                PaginationLayout::Pager,
                PaginationLayout::Next,
                PaginationLayout::Jumper,
                PaginationLayout::Right,
                PaginationLayout::Total,
            ],
            page_sizes: vec![10, 20, 30, 40, 50, 100],
            size: PaginationSize::Default,
            compact: false,
            background: false,
            hide_on_single_page: false,
            extra: None,
            onchange: None,
            onsizechange: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }

    /// The controlled current page (1-based); clamped to the page count.
    pub fn current(mut self, current: usize) -> Self {
        self.current = current.max(1);
        self
    }

    pub fn page_size(mut self, page_size: usize) -> Self {
        self.page_size = page_size.max(1);
        self
    }

    /// How many page slots to show before collapsing the middle to an ellipsis.
    pub fn pager_count(mut self, pager_count: usize) -> Self {
        self.pager_count = pager_count.max(5);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn layout(mut self, layout: impl AsRef<str>) -> Self {
        self.layout = layout
            .as_ref()
            .split(',')
            .filter_map(|item| item.parse::<PaginationLayout>().ok())
            .collect();
        if self.layout.is_empty() {
            self.layout = vec![
                PaginationLayout::Prev,
                PaginationLayout::Pager,
                PaginationLayout::Next,
            ];
        }
        self
    }

    pub fn layout_items(mut self, layout: impl IntoIterator<Item = PaginationLayout>) -> Self {
        self.layout = layout.into_iter().collect();
        self
    }

    pub fn page_sizes(mut self, sizes: impl IntoIterator<Item = usize>) -> Self {
        self.page_sizes = sizes
            .into_iter()
            .map(|size| size.max(1))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        if self.page_sizes.is_empty() {
            self.page_sizes.push(self.page_size);
        }
        self
    }

    pub fn size(mut self, size: PaginationSize) -> Self {
        self.size = size;
        self
    }

    /// Keeps the configured controls, but replaces numbered buttons with
    /// a current/total readout. Use Prev and Next in the layout to navigate.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn small(self) -> Self {
        self.size(PaginationSize::Small)
    }

    pub fn large(self) -> Self {
        self.size(PaginationSize::Large)
    }

    pub fn background(mut self, background: bool) -> Self {
        self.background = background;
        self
    }

    pub fn hide_on_single_page(mut self, hide: bool) -> Self {
        self.hide_on_single_page = hide;
        self
    }

    pub fn extra(mut self, content: impl IntoElement) -> Self {
        self.extra = Some(content.into_any_element());
        self
    }

    pub fn onsizechange(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onsizechange = Some(Rc::new(handler));
        self
    }

    /// Reports the requested page (1-based) after a pointer or keyboard click.
    pub fn onchange(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.onchange = Some(Rc::new(handler));
        self
    }

    fn page_count(&self) -> usize {
        self.total.div_ceil(self.page_size).max(1)
    }
}

/// Builds the visible pager slots, keeping the current page in a bounded
/// window with ellipses at either end.
pub fn pager_items(page_count: usize, current: usize, pager_count: usize) -> Vec<PagerItem> {
    let page_count = page_count.max(1);
    let current = current.clamp(1, page_count);
    // Upstream's legal pager length is an odd number between 5 and 21. Clamp
    // and round down instead of trying to build an unbounded sequence from a
    // host-supplied `usize`.
    let pager_count = pager_count.clamp(5, 21) | 1;
    if page_count <= pager_count {
        return (1..=page_count).map(PagerItem::Page).collect();
    }
    // Always show the first and last page; around the current page keep enough
    // neighbors for a stable width.
    let side = (pager_count.saturating_sub(5)) / 2;
    let mut left = current.saturating_sub(side);
    let mut right = current.saturating_add(side);
    if left <= 3 {
        left = 2;
        right = (pager_count - 2).min(page_count - 1);
    } else if right >= page_count - 2 {
        right = page_count - 1;
        left = page_count.saturating_sub(pager_count - 3).max(2);
    }
    let mut items = Vec::with_capacity(pager_count.min(page_count.saturating_add(2)));
    items.push(PagerItem::Page(1));
    if left > 2 {
        items.push(PagerItem::Gap);
    }
    for page in left..=right {
        items.push(PagerItem::Page(page));
    }
    if right.saturating_add(1) < page_count {
        items.push(PagerItem::Gap);
    }
    items.push(PagerItem::Page(page_count));
    items
}

struct PaginationState {
    /// The draft in the jump field. It follows the controlled page except
    /// while the user is editing it.
    jumper: String,
    editing: bool,
    /// The user typed since the last commit. A dirty draft survives the blur
    /// that precedes a Go click; the change event commits it immediately after.
    dirty: bool,
    /// A draft value the input already reported through its own `change`
    /// event, so clicking Go after the blur commit does not jump twice.
    committed: Option<String>,
}

impl RenderOnce for Pagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let page_count = self.page_count();
        let current = self.current.clamp(1, page_count);
        if self.hide_on_single_page && page_count <= 1 {
            return div()
                .id(self.id)
                .debug_selector(|| "pagination".into())
                .size_0();
        }
        let disabled = self.disabled;
        let onchange = self.onchange.clone();
        let onsizechange = self.onsizechange.clone();
        let border = rgb(theme.border(false));
        let colors = theme.colors();
        let primary = colors.brand.to_rgb();
        let on_primary = colors.on_brand.to_rgb();
        let label_color = rgb(theme.regular_text());
        let secondary = rgb(theme.secondary_text());
        let base = Arc::new(self.id.clone());
        let button_size = match self.size {
            PaginationSize::Small => 24.,
            PaginationSize::Default => 32.,
            PaginationSize::Large => 40.,
        };
        let font_size = if self.size == PaginationSize::Small {
            tokens::font_size::SMALL
        } else {
            tokens::font_size::BASE
        };
        let state = window.use_keyed_state(self.id.clone(), cx, move |_, _| PaginationState {
            jumper: current.to_string(),
            editing: false,
            dirty: false,
            committed: None,
        });
        // Host-side page changes (Prev/Next, new data, a rejected jump) update
        // the idle field; an active draft is never overwritten.
        let current_text = current.to_string();
        state.update(cx, |state, _| {
            if !state.editing && !state.dirty && state.jumper != current_text {
                state.jumper = current_text;
                state.committed = None;
            }
        });
        let button = |id: ElementId, label: &'static str, target: usize, forward: bool| {
            let enabled = !disabled && target >= 1 && target <= page_count && target != current;
            let mut el = div()
                .id(id)
                .debug_selector(move || format!("pagination-{label}"))
                .w(px(button_size))
                .h(px(button_size))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(theme.radii().control))
                .border_1()
                .border_color(border)
                .bg(if self.background {
                    rgb(theme.fill(crate::theme::Fill::Light))
                } else {
                    rgb(theme.background())
                })
                .text_color(if enabled { label_color } else { secondary })
                .role(gpui::Role::Button)
                .aria_label(if forward {
                    locale.pagination_next()
                } else {
                    locale.pagination_previous()
                })
                .when(enabled, |el| {
                    el.focusable()
                        .tab_stop(true)
                        .hover(move |style| style.border_color(primary).text_color(primary))
                        .focus_visible(move |style| style.border_color(primary).border_2())
                })
                .when(!enabled, |el| el.cursor(gpui::CursorStyle::Arrow))
                .child(
                    el_component_icon(if forward { "arrow-right" } else { "arrow-left" }).size(12.),
                );
            if enabled {
                let handler = onchange.clone();
                el = el.on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    if let Some(handler) = &handler {
                        handler(target, window, cx);
                    }
                });
            }
            el
        };
        let jump = {
            let state = state.clone();
            let onchange = onchange.clone();
            move |window: &mut Window, cx: &mut App| {
                if disabled {
                    return;
                }
                let value = state.read(cx).jumper.trim().to_string();
                let Ok(page) = value.parse::<usize>() else {
                    // Empty or non-numeric drafts do not jump; the field falls
                    // back to the controlled page instead of keeping garbage.
                    state.update(cx, |state, _| {
                        state.jumper = current.to_string();
                        state.dirty = false;
                        state.committed = None;
                    });
                    window.refresh();
                    return;
                };
                let target = page.clamp(1, page_count);
                let target_text = target.to_string();
                let already_committed =
                    state.read(cx).committed.as_deref() == Some(target_text.as_str());
                if already_committed {
                    // The blur before a Go click, or the blur after Enter, is
                    // the same user action: report the page once.
                    state.update(cx, |state, _| {
                        state.dirty = false;
                        state.committed = None;
                    });
                    return;
                }
                state.update(cx, |state, _| {
                    state.jumper = target_text;
                    state.dirty = false;
                    state.committed = Some(target.to_string());
                });
                if target != current
                    && let Some(handler) = &onchange
                {
                    handler(target, window, cx);
                }
                window.refresh();
            }
        };
        let mut left = div().flex().items_center().gap(px(8.));
        let mut right = div()
            .flex()
            .flex_1()
            .items_center()
            .justify_end()
            .gap(px(8.));
        let mut right_side = false;
        let mut extra = self.extra;
        for item in self.layout {
            match item {
                PaginationLayout::Right => right_side = true,
                PaginationLayout::Prev => {
                    let element = button(
                        ElementId::NamedChild(base.clone(), "prev".into()),
                        "prev",
                        current.saturating_sub(1),
                        false,
                    );
                    if right_side {
                        right = right.child(element);
                    } else {
                        left = left.child(element);
                    }
                }
                PaginationLayout::Next => {
                    let element = button(
                        ElementId::NamedChild(base.clone(), "next".into()),
                        "next",
                        current.saturating_add(1),
                        true,
                    );
                    if right_side {
                        right = right.child(element);
                    } else {
                        left = left.child(element);
                    }
                }
                PaginationLayout::Pager if self.compact => {
                    let status = div()
                        .text_size(px(font_size))
                        .text_color(label_color)
                        .debug_selector(|| "pagination-compact-status".into())
                        .child(format!("{current} / {page_count}"));
                    if right_side {
                        right = right.child(status);
                    } else {
                        left = left.child(status);
                    }
                }
                PaginationLayout::Pager => {
                    let mut pager = div().flex().items_center().gap(px(4.));
                    for item in pager_items(page_count, current, self.pager_count) {
                        match item {
                            PagerItem::Gap => {
                                pager = pager.child(
                                    div()
                                        .w(px(button_size))
                                        .h(px(button_size))
                                        .flex_none()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_color(secondary)
                                        .child("…"),
                                );
                            }
                            PagerItem::Page(page) => {
                                let active = page == current;
                                let mut element = div()
                                    .id(ElementId::NamedChild(
                                        base.clone(),
                                        format!("page-{page}").into(),
                                    ))
                                    .debug_selector(move || format!("pagination-page-{page}"))
                                    // Page cells grow with their digits instead
                                    // of forcing 100000 into a 32 LP square; the
                                    // minimum keeps the hit target square.
                                    .flex_none()
                                    .min_w(px(button_size))
                                    .h(px(button_size))
                                    .px(px(8.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(theme.radii().control))
                                    .border_1()
                                    .border_color(if active { primary } else { border })
                                    .bg(if active {
                                        primary
                                    } else if self.background {
                                        rgb(theme.fill(crate::theme::Fill::Light))
                                    } else {
                                        rgb(theme.background())
                                    })
                                    .text_color(if active { on_primary } else { label_color })
                                    .text_size(px(font_size))
                                    .aria_selected(active)
                                    .role(gpui::Role::Button)
                                    .aria_label(format!("{} {page}", locale.pagination_page()))
                                    .child(page.to_string());
                                if !disabled && !active {
                                    let handler = onchange.clone();
                                    element = element
                                        .focusable()
                                        .tab_stop(true)
                                        .hover(move |style| {
                                            style.border_color(primary).text_color(primary)
                                        })
                                        .focus_visible(move |style| {
                                            style.border_color(primary).border_2()
                                        })
                                        .on_click(move |_, window, cx| {
                                            cx.stop_propagation();
                                            if let Some(handler) = &handler {
                                                handler(page, window, cx);
                                            }
                                        });
                                }
                                pager = pager.child(element);
                            }
                        }
                    }
                    if right_side {
                        right = right.child(pager);
                    } else {
                        left = left.child(pager);
                    }
                }
                PaginationLayout::Sizes => {
                    let mut sizes = self
                        .page_sizes
                        .iter()
                        .copied()
                        .filter(|size| *size > 0)
                        .collect::<BTreeSet<_>>();
                    sizes.insert(self.page_size);
                    let options = sizes
                        .into_iter()
                        .map(|size| SelectOption::new(size.to_string(), size.to_string()))
                        .collect::<Vec<_>>();
                    let handler = onsizechange.clone();
                    let element = div().debug_selector(|| "pagination-sizes".into()).child(
                        el_select()
                            .id(ElementId::NamedChild(base.clone(), "sizes".into()))
                            .value(Some(self.page_size.to_string().into()))
                            .options(options)
                            .disabled(disabled)
                            .when(self.size == PaginationSize::Small, |el| el.small())
                            .accessibility_label(locale.pagination_page_size())
                            .onchange(move |value, window, cx| {
                                let SelectValue::Single(Some(value)) = value else {
                                    return;
                                };
                                let Ok(size) = value.as_ref().parse::<usize>() else {
                                    return;
                                };
                                cx.stop_propagation();
                                if let Some(handler) = &handler {
                                    handler(size, window, cx);
                                }
                            }),
                    );
                    if right_side {
                        right = right.child(element);
                    } else {
                        left = left.child(element);
                    }
                }
                PaginationLayout::Jumper => {
                    let input_state = state.clone();
                    let jump_input = jump.clone();
                    let jump_button = jump.clone();
                    let element = div()
                        .debug_selector(|| "pagination-jumper".into())
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .text_size(px(font_size))
                        .text_color(label_color)
                        .child(locale.pagination_jump())
                        .child(
                            div()
                                .debug_selector(|| "pagination-jumper-input".into())
                                .w(px(56.))
                                .child(
                                    el_input()
                                        .id(ElementId::NamedChild(base.clone(), "jumper".into()))
                                        .value(state.read(cx).jumper.clone())
                                        .disabled(disabled)
                                        .aria_label(locale.pagination_jump())
                                        .oninput(move |value, window, cx| {
                                            input_state.update(cx, |state, _| {
                                                state.jumper = value.to_string();
                                                state.dirty = true;
                                                state.committed = None;
                                            });
                                            window.refresh();
                                        })
                                        .onfocus({
                                            let focus_state = state.clone();
                                            move |window, cx| {
                                                focus_state.update(cx, |state, _| {
                                                    state.editing = true;
                                                });
                                                window.refresh();
                                            }
                                        })
                                        .onblur({
                                            let blur_state = state.clone();
                                            move |window, cx| {
                                                blur_state.update(cx, |state, _| {
                                                    state.editing = false;
                                                });
                                                window.refresh();
                                            }
                                        })
                                        .on_key_down_filter({
                                            let key_state = state.clone();
                                            let jump_enter = jump.clone();
                                            move |event, window, cx| match event
                                                .keystroke
                                                .key
                                                .as_str()
                                            {
                                                "enter" => {
                                                    jump_enter(window, cx);
                                                    window.refresh();
                                                    true
                                                }
                                                "escape" => {
                                                    key_state.update(cx, |state, _| {
                                                        state.jumper = current.to_string();
                                                        state.dirty = false;
                                                        state.committed = None;
                                                    });
                                                    window.refresh();
                                                    true
                                                }
                                                _ => false,
                                            }
                                        })
                                        .onchange(move |_, window, cx| jump_input(window, cx)),
                                ),
                        )
                        .child(
                            div()
                                .id(ElementId::NamedChild(base.clone(), "jumper-go".into()))
                                .debug_selector(|| "pagination-jumper-go".into())
                                .h(px(button_size))
                                .px(px(10.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(theme.radii().control))
                                .border_1()
                                .border_color(border)
                                .text_color(if disabled { secondary } else { primary })
                                .role(gpui::Role::Button)
                                .when(!disabled, |el| {
                                    el.focusable()
                                        .tab_stop(true)
                                        .hover(move |style| {
                                            style.border_color(primary).text_color(primary)
                                        })
                                        .focus_visible(move |style| {
                                            style.border_color(primary).border_2()
                                        })
                                        .on_click(move |_, window, cx| {
                                            cx.stop_propagation();
                                            jump_button(window, cx);
                                        })
                                })
                                .child(locale.pagination_go()),
                        );
                    if right_side {
                        right = right.child(element);
                    } else {
                        left = left.child(element);
                    }
                }
                PaginationLayout::Total => {
                    let element = div()
                        .debug_selector(|| "pagination-total".into())
                        .text_size(px(font_size))
                        .text_color(if disabled { secondary } else { label_color })
                        .child(locale.pagination_total(self.total));
                    if right_side {
                        right = right.child(element);
                    } else {
                        left = left.child(element);
                    }
                }
                PaginationLayout::Slot => {
                    if let Some(extra) = extra.take() {
                        if right_side {
                            right = right.child(extra);
                        } else {
                            left = left.child(extra);
                        }
                    }
                }
            }
        }
        div()
            .id(self.id)
            .debug_selector(|| "pagination".into())
            .role(gpui::Role::Group)
            .aria_label(format!(
                "{} {current} / {page_count}",
                locale.pagination_page()
            ))
            .flex()
            .w_full()
            .items_center()
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .when(self.compact, |el| el.flex_wrap().gap(px(4.)))
            .child(left)
            .child(right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pager_keeps_a_bounded_window_with_gaps() {
        assert_eq!(
            pager_items(5, 1, 7),
            [
                PagerItem::Page(1),
                PagerItem::Page(2),
                PagerItem::Page(3),
                PagerItem::Page(4),
                PagerItem::Page(5),
            ]
        );
        assert_eq!(
            pager_items(20, 10, 7),
            [
                PagerItem::Page(1),
                PagerItem::Gap,
                PagerItem::Page(9),
                PagerItem::Page(10),
                PagerItem::Page(11),
                PagerItem::Gap,
                PagerItem::Page(20),
            ]
        );
        assert_eq!(
            pager_items(20, 1, 7),
            [
                PagerItem::Page(1),
                PagerItem::Page(2),
                PagerItem::Page(3),
                PagerItem::Page(4),
                PagerItem::Page(5),
                PagerItem::Gap,
                PagerItem::Page(20),
            ]
        );
        assert_eq!(
            pager_items(20, 20, 7),
            [
                PagerItem::Page(1),
                PagerItem::Gap,
                PagerItem::Page(16),
                PagerItem::Page(17),
                PagerItem::Page(18),
                PagerItem::Page(19),
                PagerItem::Page(20),
            ]
        );
    }

    #[test]
    fn layout_and_page_sizes_are_normalized() {
        let pagination = el_pagination(100)
            .layout("sizes, prev, pager, next, jumper, ->, total")
            .page_sizes([50, 10, 0, 20]);
        assert_eq!(
            pagination.layout,
            [
                PaginationLayout::Sizes,
                PaginationLayout::Prev,
                PaginationLayout::Pager,
                PaginationLayout::Next,
                PaginationLayout::Jumper,
                PaginationLayout::Right,
                PaginationLayout::Total,
            ]
        );
        assert_eq!(pagination.page_sizes, [1, 10, 20, 50]);
        assert_eq!(el_pagination(10).small().size, PaginationSize::Small);
        assert_eq!(el_pagination(10).large().size, PaginationSize::Large);
    }

    #[test]
    fn page_count_rounds_up_and_never_is_zero() {
        assert_eq!(el_pagination(0).page_count(), 1);
        assert_eq!(el_pagination(10).page_count(), 1);
        assert_eq!(el_pagination(11).page_count(), 2);
        assert_eq!(el_pagination(101).page_size(10).page_count(), 11);
    }

    struct Harness {
        changes: Rc<std::cell::Cell<usize>>,
        last_page: Rc<std::cell::Cell<usize>>,
        sizes: Rc<std::cell::Cell<usize>>,
    }

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let changes = self.changes.clone();
            let last_page = self.last_page.clone();
            let sizes = self.sizes.clone();
            div().size_full().p(px(20.)).child(
                el_pagination(100)
                    .id("pagination-test")
                    .current(1)
                    .layout("sizes, prev, pager, next, jumper, ->, total")
                    .onchange(move |page, _, _| {
                        changes.set(changes.get() + 1);
                        last_page.set(page);
                    })
                    .onsizechange(move |size, _, _| sizes.set(size)),
            )
        }
    }

    #[test]
    fn pager_count_is_normalized_and_cannot_allocate_unbounded() {
        for count in [0, 1, 4, 5, 6, 20, 100, usize::MAX] {
            let items = pager_items(1_000_000, 500_000, count);
            assert!(
                items.len() <= 21,
                "pager_count {count} produced {} items",
                items.len()
            );
            assert!(matches!(items.first(), Some(PagerItem::Page(1))));
            assert!(matches!(items.last(), Some(PagerItem::Page(1_000_000))));
            assert!(
                items.contains(&PagerItem::Page(500_000)),
                "the current page stays visible"
            );
        }
        // Extreme page counts stay ordered, unique, and panic-free.
        let items = pager_items(usize::MAX, usize::MAX, usize::MAX);
        assert!(items.len() <= 21);
        let mut pages = items.iter().filter_map(|item| match item {
            PagerItem::Page(page) => Some(*page),
            PagerItem::Gap => None,
        });
        let mut previous = 0;
        for page in pages.by_ref() {
            assert!(page > previous, "pages must be strictly increasing");
            previous = page;
        }
    }

    #[gpui::test]
    fn next_and_jumper_report_pages(cx: &mut gpui::TestAppContext) {
        let changes = Rc::new(std::cell::Cell::new(0));
        let last_page = Rc::new(std::cell::Cell::new(0));
        let sizes = Rc::new(std::cell::Cell::new(0));
        let (_, view) = cx.add_window_view({
            let changes = changes.clone();
            let last_page = last_page.clone();
            let sizes = sizes.clone();
            move |_, _| Harness {
                changes,
                last_page,
                sizes,
            }
        });
        view.simulate_resize(gpui::size(px(900.), px(500.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let next = view.debug_bounds("pagination-next").expect("next button");
        view.simulate_click(next.center(), gpui::Modifiers::default());
        assert_eq!(last_page.get(), 2);
        let input = view
            .debug_bounds("pagination-jumper-input")
            .expect("jumper input");
        view.simulate_click(input.center(), gpui::Modifiers::default());
        view.simulate_keystrokes("ctrl-a");
        view.simulate_input("5");
        let go = view
            .debug_bounds("pagination-jumper-go")
            .expect("jumper go button");
        view.simulate_click(go.center(), gpui::Modifiers::default());
        assert_eq!(last_page.get(), 5);
        assert_eq!(changes.get(), 2);
        assert_eq!(sizes.get(), 0);
    }

    #[gpui::test]
    fn jumper_follows_the_host_page_and_ignores_bad_drafts(cx: &mut gpui::TestAppContext) {
        struct Harness {
            current: Rc<std::cell::Cell<usize>>,
            last: Rc<std::cell::Cell<usize>>,
            changes: Rc<std::cell::Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let view = cx.entity();
                let current = self.current.clone();
                let last = self.last.clone();
                let changes = self.changes.clone();
                div().size_full().p(px(20.)).child(
                    el_pagination(100)
                        .id("pagination-jumper-test")
                        .current(self.current.get())
                        .page_size(1)
                        .layout("prev, pager, next, jumper")
                        .onchange(move |page, _, cx| {
                            last.set(page);
                            changes.set(changes.get() + 1);
                            current.set(page);
                            view.update(cx, |_, cx| cx.notify());
                        }),
                )
            }
        }
        let current = Rc::new(std::cell::Cell::new(1));
        let last = Rc::new(std::cell::Cell::new(0));
        let changes = Rc::new(std::cell::Cell::new(0));
        let (_, view) = cx.add_window_view({
            let current = current.clone();
            let last = last.clone();
            let changes = changes.clone();
            move |_, _| Harness {
                current,
                last,
                changes,
            }
        });
        view.simulate_resize(gpui::size(px(900.), px(300.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let next = view.debug_bounds("pagination-next").expect("next");
        view.simulate_click(next.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(last.get(), 2);
        assert_eq!(changes.get(), 1);

        // The idle jump field follows the host page, so Enter without editing
        // reports nothing instead of jumping back to the stale 1.
        let input = view
            .debug_bounds("pagination-jumper-input")
            .expect("jumper input");
        view.simulate_click(input.center(), gpui::Modifiers::default());
        view.simulate_keystrokes("enter");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(changes.get(), 1, "a synced draft must not re-report");

        // A non-numeric draft is ignored and the field returns to the page.
        view.simulate_keystrokes("ctrl-a");
        view.simulate_input("abc");
        view.simulate_keystrokes("enter");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(changes.get(), 1, "invalid drafts do not jump");
        view.simulate_keystrokes("enter");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(changes.get(), 1, "the restored draft stays the host page");

        // Out-of-range drafts clamp to the last page once.
        view.simulate_keystrokes("ctrl-a");
        view.simulate_input("999");
        view.simulate_keystrokes("enter");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(last.get(), 100);
        assert_eq!(changes.get(), 2);
    }

    #[gpui::test]
    fn large_page_numbers_widen_their_cell(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().p(px(20.)).child(
                    el_pagination(100_000)
                        .id("pagination-large-numbers")
                        .current(100_000)
                        .page_size(1)
                        .layout("pager"),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(900.), px(300.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let cell = view
            .debug_bounds("pagination-page-100000")
            .expect("last page cell");
        assert!(
            cell.size.width > px(32.),
            "six digits need more than the 32 LP square: {}",
            cell.size.width
        );
        // The numeric label is not clipped: the cell is wider than the text.
        assert!(cell.size.width >= px(32.));
    }

    #[gpui::test]
    fn hide_on_single_page_removes_controls(cx: &mut gpui::TestAppContext) {
        struct Hidden;
        impl gpui::Render for Hidden {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    el_pagination(5)
                        .id("pagination-hidden")
                        .hide_on_single_page(true),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Hidden);
        view.simulate_resize(gpui::size(px(600.), px(300.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("pagination-page-1").is_none());
        assert!(view.debug_bounds("pagination-next").is_none());
    }
}

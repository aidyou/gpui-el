//! Element Plus Pagination.
//!
//! A controlled pager for server-side data: total, current page, page size, a
//! bounded page window with ellipses, previous/next buttons, and an
//! `onchange` callback. The host owns the page state and the rows; the widget
//! only renders and reports the requested page.

use std::{rc::Rc, sync::Arc};

use gpui::{App, ElementId, IntoElement, RenderOnce, Window, div, prelude::*, px, rgb};

use crate::{Theme, el_icon};

type ChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// One pager slot: a page number or an ellipsis marker.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PagerItem {
    Page(usize),
    Gap,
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
    onchange: Option<ChangeHandler>,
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
            onchange: None,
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
    let pager_count = pager_count.max(5);
    if page_count <= pager_count {
        return (1..=page_count).map(PagerItem::Page).collect();
    }
    // Always show the first and last page; around the current page keep enough
    // neighbors for a stable width.
    let side = (pager_count.saturating_sub(5)) / 2;
    let mut left = current.saturating_sub(side);
    let mut right = current + side;
    if left <= 3 {
        left = 2;
        right = (pager_count - 2).min(page_count - 1);
    } else if right >= page_count - 2 {
        right = page_count - 1;
        left = page_count.saturating_sub(pager_count - 3).max(2);
    }
    let mut items = Vec::with_capacity(pager_count);
    items.push(PagerItem::Page(1));
    if left > 2 {
        items.push(PagerItem::Gap);
    }
    for page in left..=right {
        items.push(PagerItem::Page(page));
    }
    if right + 1 < page_count {
        items.push(PagerItem::Gap);
    }
    items.push(PagerItem::Page(page_count));
    items
}

impl RenderOnce for Pagination {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let page_count = self.page_count();
        let current = self.current.clamp(1, page_count);
        let disabled = self.disabled;
        let onchange = self.onchange;
        let border = rgb(theme.border(false));
        let primary = rgb(crate::theme::PRIMARY);
        let label_color = rgb(theme.regular_text());
        let secondary = rgb(theme.secondary_text());
        let base = Arc::new(self.id.clone());
        let button = |id: ElementId, label: &'static str, target: usize, forward: bool| {
            let enabled = !disabled && target >= 1 && target <= page_count && target != current;
            let mut el = div()
                .id(id)
                .debug_selector(move || format!("pagination-{label}"))
                .w(px(32.))
                .h(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(crate::tokens::radius::BASE))
                .border_1()
                .border_color(border)
                .text_color(if enabled { label_color } else { secondary })
                .when(enabled, |el| {
                    el.cursor_pointer()
                        .focusable()
                        .tab_stop(true)
                        .hover(move |style| style.border_color(primary).text_color(primary))
                })
                .child(el_icon(if forward { "arrow-right" } else { "arrow-left" }).size(12.));
            if enabled {
                let handler = onchange.clone();
                el = el.on_click(move |_, window, cx| {
                    if let Some(handler) = &handler {
                        handler(target, window, cx);
                    }
                });
            }
            el
        };
        let mut pager = div()
            .id(self.id)
            .role(gpui::Role::Group)
            .aria_label(format!("Page {current} of {page_count}"))
            .flex()
            .items_center()
            .gap(px(4.))
            .child(button(
                ElementId::NamedChild(base.clone(), "prev".into()),
                "prev",
                current.saturating_sub(1),
                false,
            ));
        for item in pager_items(page_count, current, self.pager_count) {
            match item {
                PagerItem::Gap => {
                    pager = pager.child(
                        div()
                            .w(px(32.))
                            .h(px(32.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(secondary)
                            .child("…"),
                    );
                }
                PagerItem::Page(page) => {
                    let active = page == current;
                    let mut el = div()
                        .id(ElementId::NamedChild(
                            base.clone(),
                            format!("page-{page}").into(),
                        ))
                        .debug_selector(move || format!("pagination-page-{page}"))
                        .w(px(32.))
                        .h(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(crate::tokens::radius::BASE))
                        .border_1()
                        .border_color(if active { primary } else { border })
                        .bg(if active {
                            primary
                        } else {
                            rgb(theme.background())
                        })
                        .text_color(if active {
                            rgb(crate::theme::WHITE)
                        } else {
                            label_color
                        })
                        .text_size(px(crate::tokens::font_size::BASE))
                        .aria_selected(active)
                        .role(gpui::Role::Button);
                    if !disabled && !active {
                        let handler = onchange.clone();
                        el = el
                            .cursor_pointer()
                            .focusable()
                            .tab_stop(true)
                            .hover(move |style| style.border_color(primary).text_color(primary))
                            .on_click(move |_, window, cx| {
                                if let Some(handler) = &handler {
                                    handler(page, window, cx);
                                }
                            });
                    }
                    pager = pager.child(el);
                }
            }
        }
        pager.child(button(
            ElementId::NamedChild(base.clone(), "next".into()),
            "next",
            current + 1,
            true,
        ))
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
    fn page_count_rounds_up_and_never_is_zero() {
        assert_eq!(el_pagination(0).page_count(), 1);
        assert_eq!(el_pagination(10).page_count(), 1);
        assert_eq!(el_pagination(11).page_count(), 2);
        assert_eq!(el_pagination(101).page_size(10).page_count(), 11);
    }
}

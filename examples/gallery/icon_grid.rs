use std::{ops::Range, rc::Rc};

use gpui::{App, ElementId, FocusHandle, IntoElement, RenderOnce, Window, div, prelude::*, px};
use gpui_el::{Icon, IconPack, Theme};

#[derive(Clone, Copy)]
pub(crate) struct GridMetrics {
    columns: usize,
    row_height: f32,
    label_size: f32,
}

impl GridMetrics {
    pub(crate) fn for_viewport(width: f32) -> Self {
        // Element Plus docs/.vitepress/vitepress/components/globals/icons.vue.
        let (columns, row_height, label_size) = match width {
            w if w <= 480. => (2, 80., 12.),
            w if w <= 768. => (3, 80., 12.),
            w if w <= 992. => (4, 90., 13.),
            w if w <= 1200. => (6, 90., 13.),
            _ => (7, 90., 13.),
        };
        Self {
            columns,
            row_height,
            label_size,
        }
    }

    pub(crate) fn page_size(self) -> usize {
        self.columns * 5
    }
}

type Activate = dyn Fn(&'static str, &mut Window, &mut App);

/// A grid of actual icons, not a scroll container. The caller controls the
/// subset that is shown and owns the response to activation.
#[derive(IntoElement)]
pub(crate) struct IconGrid {
    id: &'static str,
    pack: IconPack,
    names: Rc<[&'static str]>,
    range: Range<usize>,
    metrics: GridMetrics,
    on_activate: Rc<Activate>,
}

impl IconGrid {
    pub(crate) fn new(
        id: &'static str,
        pack: IconPack,
        names: Rc<[&'static str]>,
        range: Range<usize>,
        metrics: GridMetrics,
        on_activate: impl Fn(&'static str, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            pack,
            names,
            range,
            metrics,
            on_activate: Rc::new(on_activate),
        }
    }
}

fn adjacent(key: &str, index: usize, columns: usize, len: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    Some(match key {
        "left" => index.saturating_sub(1),
        "right" => (index + 1).min(last),
        "up" => index.checked_sub(columns).unwrap_or(index),
        "down" if index / columns < last / columns => (index + columns).min(last),
        "down" => index,
        "home" => 0,
        "end" => last,
        _ => return None,
    })
}

impl RenderOnce for IconGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let names = self.names.get(self.range).unwrap_or_default();
        let root = div().id(self.id).w_full().flex().flex_col();
        if names.is_empty() {
            return root;
        }
        let len = names.len();
        let GridMetrics {
            columns,
            row_height,
            label_size,
        } = self.metrics;
        let focuses = window.use_keyed_state((ElementId::from(self.id), "focuses"), cx, |_, _| {
            Vec::<FocusHandle>::new()
        });
        focuses.update(cx, |handles, cx| {
            handles.resize_with(len, || cx.focus_handle());
        });
        let handles = focuses.read(cx).clone();
        let focused = handles.iter().position(|handle| handle.is_focused(window));
        let roving = focused.unwrap_or(0);
        let colors = cx
            .try_global::<Theme>()
            .cloned()
            .unwrap_or_default()
            .colors();
        root.text_color(colors.text_regular)
            .on_key_down(move |event, window, cx| {
                let Some(index) = handles.iter().position(|handle| handle.is_focused(window))
                else {
                    return;
                };
                let Some(next) = adjacent(&event.keystroke.key, index, columns, len) else {
                    return;
                };
                if let Some(handle) = handles.get(next) {
                    handle.focus(window, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                    window.refresh();
                }
            })
            .children(names.chunks(columns).enumerate().map(|(row, names)| {
                div()
                    .w_full()
                    .flex()
                    .flex_none()
                    .h(px(row_height))
                    .children(
                        names
                            .iter()
                            .copied()
                            .enumerate()
                            .filter_map(|(column, name)| {
                                let index = row * columns + column;
                                let focus = focuses.read(cx).get(index)?.clone();
                                let activate = Rc::clone(&self.on_activate);
                                Some(
                                    div()
                                        .id(name)
                                        .debug_selector(|| format!("icon-grid-cell-{name}"))
                                        .flex_none()
                                        .w(gpui::relative(1. / columns as f32))
                                        .min_w_0()
                                        .h_full()
                                        .overflow_hidden()
                                        .border_r_1()
                                        .border_b_1()
                                        .when(row == 0, |cell| cell.border_t_1())
                                        .when(column == 0, |cell| cell.border_l_1())
                                        .border_color(colors.border)
                                        .flex()
                                        .flex_col()
                                        .justify_center()
                                        .items_center()
                                        .gap(px(8.))
                                        .role(gpui::Role::Button)
                                        .aria_label(name)
                                        .cursor_pointer()
                                        .track_focus(&focus)
                                        .tab_stop(index == roving)
                                        .hover(move |style| {
                                            style.bg(colors.surface_muted).text_color(colors.brand)
                                        })
                                        .focus_visible(move |style| {
                                            style
                                                .bg(colors.surface_muted)
                                                .border_color(colors.focus)
                                                .text_color(colors.text_primary)
                                        })
                                        .child(Icon::from_pack(self.pack, name).size(20.))
                                        .child(
                                            div()
                                                .w_full()
                                                .px(px(8.))
                                                .truncate()
                                                .text_center()
                                                .text_size(px(label_size))
                                                .line_height(px(16.))
                                                .child(name),
                                        )
                                        .on_click(move |event, window, cx| {
                                            if event.standard_click() {
                                                focus.focus(window, cx);
                                                cx.stop_propagation();
                                                activate(name, window, cx);
                                            }
                                        }),
                                )
                            }),
                    )
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render};

    #[gpui::test]
    fn last_row_has_only_real_cells_with_the_same_width(cx: &mut gpui::TestAppContext) {
        const NAMES: &[&str] = &["arrow-big-down-line-filled", "x", "check", "plus"];
        struct Probe;
        impl Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().w(px(510.)).child(IconGrid::new(
                    "probe",
                    IconPack::ElementPlus,
                    Rc::from(NAMES),
                    0..4,
                    GridMetrics::for_viewport(768.),
                    |_, _, _| {},
                ))
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Probe);
        view.update(|window, cx| window.draw(cx).clear(cx));
        let first = view
            .debug_bounds("icon-grid-cell-arrow-big-down-line-filled")
            .unwrap();
        let last = view.debug_bounds("icon-grid-cell-plus").unwrap();
        assert_eq!(first.size.width, px(170.));
        assert_eq!(first.size, last.size);
        assert_eq!(
            view.debug_bounds("icon-grid-cell-x").unwrap().left(),
            first.right()
        );
        assert_eq!(last.left(), first.left());
        assert_eq!(last.top(), first.bottom());
    }

    #[test]
    fn arrow_navigation_respects_partial_rows() {
        assert_eq!(adjacent("down", 2, 3, 4), Some(3));
        assert_eq!(adjacent("down", 3, 3, 4), Some(3));
        assert_eq!(adjacent("up", 3, 3, 4), Some(0));
        assert_eq!(adjacent("end", 0, 3, 4), Some(3));
        assert_eq!(adjacent("tab", 0, 3, 4), None);
    }
}

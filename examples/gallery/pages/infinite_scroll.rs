use gpui::{Context, Div, div, prelude::*, px};
use gpui_el::{el_button, el_infinite_scroll};

use crate::{Gallery, copy::Copy};

#[derive(Default)]
pub(crate) struct State {
    items: Vec<usize>,
    loading: bool,
    finished: bool,
    disabled: bool,
}

impl State {
    fn load_more(&mut self) {
        if self.loading || self.finished || self.disabled {
            return;
        }
        self.loading = true;
        let start = self.items.len();
        self.items.extend((start + 1)..=start + 10);
        self.finished = self.items.len() >= 50;
        self.loading = false;
    }
}

impl Gallery {
    pub(crate) fn infinite_scrolls(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let view = cx.entity();
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        div().flex().flex_col().gap(px(16.)).child(section(
            "infinite-scroll-basic",
            &s.infinite_scroll_basic,
            r#"el_infinite_scroll()
    .height(240.)
    .distance(40.)
    .loading(loading)
    .finished(finished)
    .content(list)
    .onload(|_, _| load_more());"#,
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(
                            el_button()
                                .id("infinite-scroll-toggle")
                                .label(if self.infinite_scroll.disabled {
                                    s.infinite_scroll_enable.as_str()
                                } else {
                                    s.infinite_scroll_disable.as_str()
                                })
                                .onclick(cx.listener(|this, _, _, cx| {
                                    this.infinite_scroll.disabled = !this.infinite_scroll.disabled;
                                    cx.notify();
                                })),
                        )
                        .child(
                            el_button()
                                .id("infinite-scroll-reset")
                                .label(s.infinite_scroll_reset.as_str())
                                .onclick(cx.listener(|this, _, _, cx| {
                                    this.infinite_scroll.items = (1..=5).collect();
                                    this.infinite_scroll.loading = false;
                                    this.infinite_scroll.finished = false;
                                    cx.notify();
                                })),
                        )
                        .child(s.infinite_scroll_count.as_str()),
                )
                .child(
                    el_infinite_scroll()
                        .id("infinite-scroll-demo")
                        .height(240.)
                        .distance(40.)
                        .disabled(self.infinite_scroll.disabled)
                        .loading(self.infinite_scroll.loading)
                        .finished(self.infinite_scroll.finished)
                        .content(div().flex().flex_col().children(
                            self.infinite_scroll.items.iter().map(|item| {
                                div()
                                    .h(px(36.))
                                    .px(px(12.))
                                    .flex()
                                    .items_center()
                                    .border_b_1()
                                    .border_color(gpui::rgb(0xe4e7ed))
                                    .child(format!("Item {item}"))
                            }),
                        ))
                        .onload(move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.infinite_scroll.load_more();
                                cx.notify();
                            });
                        }),
                ),
        ))
    }
}

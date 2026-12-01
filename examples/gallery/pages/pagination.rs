use gpui::{Context, Div, div, prelude::*, px};
use gpui_el::el_pagination;

use crate::{Gallery, copy::Copy};

pub(crate) struct State {
    current: usize,
    page_size: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            current: 1,
            page_size: 10,
        }
    }
}

impl Gallery {
    pub(crate) fn paginations(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let view = cx.entity();
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(
                self.section(
                    cx,
                    "pagination-basic",
                    &s.pagination_basic,
                    || {
                        "el_pagination(100)\n\
                     .current(page)\n\
                     .page_size(10)\n\
                     .onchange(|page, _, cx| { /* load page */ });"
                            .into()
                    },
                    el_pagination(100)
                        .id("pagination-basic")
                        .current(self.pagination.current)
                        .page_size(10)
                        .onchange({
                            let view = view.clone();
                            move |page, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.pagination.current = page;
                                    cx.notify();
                                });
                            }
                        }),
                ),
            )
            .child(
                self.section(
                    cx,
                    "pagination-window",
                    &s.pagination_window,
                    || "el_pagination(300).current(12).page_size(10).pager_count(7);".into(),
                    el_pagination(300)
                        .id("pagination-window")
                        .current(12)
                        .page_size(10)
                        .pager_count(7),
                ),
            )
            .child(
                self.section(
                    cx,
                    "pagination-more",
                    &s.pagination_more,
                    || "el_pagination(250).layout(\"sizes, prev, pager, next, jumper, ->, total\");".into(),
                    el_pagination(250)
                        .id("pagination-more")
                        .current(self.pagination.current)
                        .page_size(self.pagination.page_size)
                        .layout("sizes, prev, pager, next, jumper, ->, total")
                        .onchange({
                            let view = view.clone();
                            move |page, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.pagination.current = page;
                                    cx.notify();
                                });
                            }
                        })
                        .onsizechange({
                            let view = view.clone();
                            move |size, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.pagination.page_size = size;
                                    this.pagination.current = 1;
                                    cx.notify();
                                });
                            }
                        }),
                ),
            )
            .child(
                self.section(
                    cx,
                    "pagination-small",
                    &s.pagination_small,
                    || "el_pagination(100).small().compact(true).background(true).layout(\"prev, pager, next\");".into(),
                    el_pagination(100)
                        .id("pagination-small")
                        .small()
                        .compact(true)
                        .background(true)
                        .layout("prev, pager, next"),
                ),
            )
    }
}

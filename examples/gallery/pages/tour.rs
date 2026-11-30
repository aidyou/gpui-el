use gpui::{AnyElement, Context, Div, div, prelude::*, px};
use gpui_el::{el_button, el_tour, el_tour_step};

use crate::{Gallery, copy::Copy};

#[derive(Default)]
pub(crate) struct State {
    open: bool,
    current: usize,
}

impl Gallery {
    pub(crate) fn tours(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        div().flex().flex_col().gap(px(16.)).child(
            self.section(
                cx,
                "tour-basic",
                &s.tour_basic,
                || {
                    "el_tour()\n\
                     .open(true)\n\
                     .step(el_tour_step(\"Welcome\").description(\"Start the guided tour.\"))\n\
                     .step(el_tour_step(\"Finish\").description(\"You are ready to continue.\"));"
                        .into()
                },
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        div().debug_selector(|| "tour-open".into()).child(
                            el_button()
                                .id("tour-open")
                                .primary()
                                .label(s.tour_open.as_str())
                                .onclick(cx.listener(|this, _, _, cx| {
                                    this.tour.open = true;
                                    this.tour.current = 0;
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(s.tour_help.as_str()),
            ),
        )
    }

    pub(crate) fn tour_overlay(&self, s: &'static Copy, cx: &Context<Self>) -> AnyElement {
        let view = cx.entity();
        let change = view.clone();
        let close = view.clone();
        let finish = view;
        el_tour()
            .id("tour-demo")
            .open(self.tour.open)
            .current(self.tour.current)
            .mask(true)
            .step(el_tour_step(s.tour_welcome.as_str()).description(s.tour_welcome_desc.as_str()))
            .step(el_tour_step(s.tour_ready.as_str()).description(s.tour_ready_desc.as_str()))
            .onchange(move |current, _, cx| {
                change.update(cx, |this, cx| {
                    this.tour.current = current;
                    cx.notify();
                });
            })
            .onclose(move |_, _, cx| {
                close.update(cx, |this, cx| {
                    this.tour.open = false;
                    cx.notify();
                });
            })
            .onfinish(move |_, cx| {
                finish.update(cx, |this, cx| {
                    this.tour.open = false;
                    cx.notify();
                });
            })
            .into_any_element()
    }
}

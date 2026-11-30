use gpui::{Context, Div, div, prelude::*, px, rgb};
use gpui_el::{
    CarouselArrow, CarouselDirection, CarouselIndicatorPosition, CarouselTrigger, el_carousel,
    el_carousel_item,
};

use crate::{Gallery, copy::Copy};

fn slide(title: &'static str, detail: &'static str, color: u32) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .bg(rgb(color))
        .text_color(rgb(0xffffff))
        .child(div().text_size(px(24.)).child(title))
        .child(div().text_size(px(14.)).child(detail))
}

impl Gallery {
    pub(crate) fn carousels(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(section(
                "carousel-basic",
                &s.carousel_basic,
                r#"el_carousel()
    .height(220.)
    .autoplay(false)
    .arrow(CarouselArrow::Always)
    .item(el_carousel_item("first").label("First").content(div().child("First slide")))
    .item(el_carousel_item("second").label("Second").content(div().child("Second slide")));"#,
                el_carousel()
                    .id("carousel-basic")
                    .height(220.)
                    .autoplay(false)
                    .arrow(CarouselArrow::Always)
                    .item(
                        el_carousel_item("first")
                            .id("carousel-first")
                            .label("First")
                            .content(slide("First", "Horizontal slide", 0x409eff)),
                    )
                    .item(
                        el_carousel_item("second")
                            .id("carousel-second")
                            .label("Second")
                            .content(slide("Second", "Use arrows or indicators", 0x67c23a)),
                    )
                    .item(
                        el_carousel_item("third")
                            .id("carousel-third")
                            .label("Third")
                            .content(slide("Third", "Loop returns to the first", 0xe6a23c)),
                    ),
            ))
            .child(section(
                "carousel-vertical",
                &s.carousel_vertical,
                r#"el_carousel()
    .height(240.)
    .direction(CarouselDirection::Vertical)
    .autoplay(false)
    .arrow(CarouselArrow::Always);"#,
                el_carousel()
                    .id("carousel-vertical")
                    .height(240.)
                    .direction(CarouselDirection::Vertical)
                    .autoplay(false)
                    .arrow(CarouselArrow::Always)
                    .item(el_carousel_item("top").id("carousel-top").content(slide(
                        "Top",
                        "Vertical direction",
                        0x626aef,
                    )))
                    .item(
                        el_carousel_item("bottom")
                            .id("carousel-bottom")
                            .content(slide("Bottom", "Keyboard-accessible arrows", 0xf56c6c)),
                    ),
            ))
            .child(section(
                "carousel-outside",
                &s.carousel_outside,
                r#"el_carousel()
    .height(200.)
    .autoplay(false)
    .indicator_position(CarouselIndicatorPosition::Outside)
    .trigger(CarouselTrigger::Click);"#,
                el_carousel()
                    .id("carousel-outside")
                    .height(200.)
                    .autoplay(false)
                    .indicator_position(CarouselIndicatorPosition::Outside)
                    .trigger(CarouselTrigger::Click)
                    .item(
                        el_carousel_item("one")
                            .id("carousel-one")
                            .label("One")
                            .content(slide("One", "Outside indicators", 0x303133)),
                    )
                    .item(
                        el_carousel_item("two")
                            .id("carousel-two")
                            .label("Two")
                            .content(slide("Two", "Click-only indicators", 0x909399)),
                    ),
            ))
    }
}

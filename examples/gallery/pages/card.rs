use gpui::{Context, div, prelude::*, px};
use gpui_el::{CardShadow, Space, el_button, el_card, el_col, el_row, el_text};

use crate::{
    Gallery,
    copy::Copy,
    demo::{row, stack},
};

impl Gallery {
    pub(crate) fn cards(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        stack(16.)
            .child(section(
                "card-basic",
                &s.card_basic,
                r#"el_card()
    .header_label("Project")
    .body(div().child("Card body"))
    .footer_label("Actions");"#,
                row().child(
                    div().w(px(360.)).max_w_full().child(
                        el_card()
                            .id("card-basic")
                            .header_label("Project")
                            .body(div().child("Card body"))
                            .footer_label("Actions"),
                    ),
                ),
            ))
            .child(section(
                "card-simple",
                &s.card_simple,
                r#"el_card().body(div().child("Simple card without a header"));"#,
                row().child(
                    div().w(px(360.)).max_w_full().child(
                        el_card()
                            .id("card-simple")
                            .body(div().child("Simple card without a header")),
                    ),
                ),
            ))
            .child(section(
                "card-shadow",
                &s.card_shadow,
                r#"el_card().always_shadow().body(div().child("Always"));
el_card().hover_shadow().body(div().child("Hover"));
el_card().never_shadow().body(div().child("Never"));"#,
                row().children(
                    [
                        (CardShadow::Always, "Always"),
                        (CardShadow::Hover, "Hover"),
                        (CardShadow::Never, "Never"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(index, (shadow, label))| {
                        div().w(px(180.)).child(
                            el_card()
                                .id(("card-shadow", index))
                                .shadow(shadow)
                                .body(div().child(label)),
                        )
                    }),
                ),
            ))
            .child(section(
                "card-custom",
                &s.card_custom,
                r#"el_card()
    .header(row().child("Custom header"))
    .body(div().child("Scrollable body"))
    .body_max_height(120.)
    .footer(el_button().primary().label("Save"));"#,
                row().child(
                    div().w(px(360.)).max_w_full().child(
                        el_card()
                            .id("card-custom")
                            .header(row().child("Custom header"))
                            .body(
                                div().child("Scrollable body").child(
                                    div()
                                        .h(px(160.))
                                        .child("Additional content stays inside the card body."),
                                ),
                            )
                            .body_max_height(120.)
                            .footer(el_button().id("card-save").primary().label("Save")),
                    ),
                ),
            ))
            .child(section(
                "card-details",
                &s.card_details,
                r#"// Descriptions is removed; a compact read-only detail block is a Card
// with ordinary rows, not a second table component.
el_card().header_label("Project").body(
    div().flex().flex_col().gap(8.)
        .child(el_row().gutter(8.)
            .col(el_col().span(8).child(el_text().small().info().label("Owner")))
            .col(el_col().span(16).child(el_text().label("Ada Lovelace"))))
        .child(el_row().gutter(8.)
            .col(el_col().span(8).child(el_text().small().info().label("Status")))
            .col(el_col().span(16).child(el_text().success().label("Active")))),
);"#,
                row().child(
                    div().w(px(360.)).max_w_full().child(
                        el_card()
                            .id("card-details")
                            .header_label(s.card_details.as_str())
                            .body(
                                div()
                                    .debug_selector(|| "card-detail-rows".into())
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.))
                                    .child(
                                        el_row()
                                            .gutter(8.)
                                            .col(
                                                el_col().span(8).child(
                                                    el_text()
                                                        .small()
                                                        .info()
                                                        .label(s.card_detail_owner.as_str()),
                                                ),
                                            )
                                            .col(
                                                el_col()
                                                    .span(16)
                                                    .child(el_text().label("Ada Lovelace")),
                                            ),
                                    )
                                    .child(
                                        el_row()
                                            .gutter(8.)
                                            .col(
                                                el_col().span(8).child(
                                                    el_text()
                                                        .small()
                                                        .info()
                                                        .label(s.card_detail_status.as_str()),
                                                ),
                                            )
                                            .col(
                                                el_col()
                                                    .span(16)
                                                    .child(el_text().success().label("Active")),
                                            ),
                                    )
                                    .child(
                                        el_row()
                                            .gutter(8.)
                                            .col(
                                                el_col().span(8).child(
                                                    el_text()
                                                        .small()
                                                        .info()
                                                        .label(s.card_detail_updated.as_str()),
                                                ),
                                            )
                                            .col(
                                                el_col()
                                                    .span(16)
                                                    .child(el_text().label("2026-12-02")),
                                            ),
                                    ),
                            ),
                    ),
                ),
            ))
    }
}

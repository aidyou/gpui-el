use gpui::{Context, Div, div, prelude::*, px, rgb};
use gpui_el::{el_card, el_statistic};

use crate::{Gallery, copy::Copy, demo::row};

impl Gallery {
    pub(crate) fn statistics(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(section(
                "statistic-basic",
                &s.statistic_basic,
                r#"el_statistic(1280.).title("Visitors");
el_statistic(64.).title("Orders");
el_statistic(98.6).precision(1).suffix("%").title("Satisfaction");"#,
                row()
                    .child(el_statistic(1280.).id("statistic-visitors").title("Visitors"))
                    .child(el_statistic(64.).id("statistic-orders").title("Orders"))
                    .child(
                        el_statistic(98.6)
                            .id("statistic-satisfaction")
                            .precision(1)
                            .suffix("%")
                            .title("Satisfaction"),
                    ),
            ))
            .child(section(
                "statistic-format",
                &s.statistic_format,
                r#"el_statistic(1234567.89)
    .precision(2)
    .group_separator("_")
    .decimal_separator(",");
el_statistic(12.345).formatter(|value| format!("~{value:.1}").into());"#,
                row()
                    .child(
                        el_statistic(1234567.89)
                            .id("statistic-separators")
                            .precision(2)
                            .group_separator("_")
                            .decimal_separator(","),
                    )
                    .child(
                        el_statistic(12.345)
                            .id("statistic-formatter")
                            .formatter(|value| format!("~{value:.1}").into()),
                    ),
            ))
            .child(section(
                "statistic-custom",
                &s.statistic_custom,
                r#"el_card().body(
    row()
        .child(el_statistic(42.).title("Revenue").prefix("$").suffix("USD"))
        .child(el_statistic(7.).title("Growth").prefix_content(el_icon("top")).value_color(rgb(0x67c23a))),
);"#,
                row().child(
                    div().w(px(520.)).child(
                        el_card().id("statistic-card").body(
                            row()
                                .child(
                                    el_statistic(42.)
                                        .id("statistic-revenue")
                                        .title("Revenue")
                                        .prefix("$")
                                        .suffix("USD"),
                                )
                                .child(
                                    el_statistic(7.)
                                        .id("statistic-growth")
                                        .title("Growth")
                                        .prefix_content(gpui_el::el_icon("top"))
                                        .value_color(rgb(0x67c23a)),
                                ),
                        ),
                    ),
                ),
            ))
    }
}

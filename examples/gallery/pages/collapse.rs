use gpui::{Context, Div, div, prelude::*, px};
use gpui_el::{CollapseIconPosition, el_collapse, el_collapse_item, el_icon};

use crate::{Gallery, copy::Copy};

impl Gallery {
    pub(crate) fn collapses(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(section(
                "collapse-basic",
                &s.collapse_basic,
                r#"el_collapse()
    .default_active(["basic".into()])
    .item(el_collapse_item("basic").title("Basic").content(div().child("Visible content")))
    .item(el_collapse_item("more").title("More").content(div().child("Additional content")));"#,
                el_collapse()
                    .id("collapse-basic")
                    .default_active(["basic".into()])
                    .item(
                        el_collapse_item("basic")
                            .id("collapse-basic-panel")
                            .title("Basic")
                            .content(div().child("Visible content")),
                    )
                    .item(
                        el_collapse_item("more")
                            .id("collapse-more-panel")
                            .title("More")
                            .content(div().child("Additional content")),
                    ),
            ))
            .child(section(
                "collapse-accordion",
                &s.collapse_accordion,
                r#"el_collapse()
    .accordion(true)
    .item(el_collapse_item("a").title("First").content(div().child("First content")))
    .item(el_collapse_item("b").title("Second").content(div().child("Second content")));"#,
                el_collapse()
                    .id("collapse-accordion")
                    .accordion(true)
                    .item(
                        el_collapse_item("a")
                            .id("collapse-accordion-a")
                            .title("First")
                            .content(div().child("First content")),
                    )
                    .item(
                        el_collapse_item("b")
                            .id("collapse-accordion-b")
                            .title("Second")
                            .content(div().child("Second content")),
                    ),
            ))
            .child(section(
                "collapse-custom",
                &s.collapse_custom,
                r#"el_collapse()
    .icon_position(CollapseIconPosition::Left)
    .item(el_collapse_item("custom").title_content(row().child("Custom title")).icon(el_icon("setting")).content(div().child("Custom content")))
    .item(el_collapse_item("disabled").title("Disabled").disabled(true).content(div().child("Unavailable")));"#,
                el_collapse()
                    .id("collapse-custom")
                    .icon_position(CollapseIconPosition::Left)
                    .item(
                        el_collapse_item("custom")
                            .id("collapse-custom-panel")
                            .title_content(div().child("Custom title"))
                            .icon(el_icon("setting"))
                            .content(div().child("Custom content")),
                    )
                    .item(
                        el_collapse_item("disabled")
                            .id("collapse-disabled-panel")
                            .title("Disabled")
                            .disabled(true)
                            .content(div().child("Unavailable")),
                    ),
            ))
    }
}

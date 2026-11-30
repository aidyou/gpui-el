use gpui::{Context, Div, div, prelude::*, px};
use gpui_el::{el_button, el_icon, el_result};

use crate::{Gallery, copy::Copy, demo::row};

impl Gallery {
    pub(crate) fn results(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(section(
                "result-success",
                &s.result_success,
                r#"el_result()
    .success()
    .title("Completed")
    .subtitle("Your changes were saved.")
    .extra(row().child(el_button().primary().label("Continue")));"#,
                div().border_1().border_color(gpui::rgb(0xebeef5)).child(
                    el_result()
                        .id("result-success")
                        .success()
                        .title("Completed")
                        .subtitle("Your changes were saved.")
                        .extra(
                            row().child(
                                el_button()
                                    .id("result-continue")
                                    .primary()
                                    .label("Continue"),
                            ),
                        ),
                ),
            ))
            .child(section(
                "result-types",
                &s.result_types,
                r#"el_result().warning().title("Check your input");
el_result().error().title("Something went wrong");
el_result().info().title("Information");"#,
                div()
                    .flex()
                    .flex_col()
                    .border_1()
                    .border_color(gpui::rgb(0xebeef5))
                    .child(
                        el_result()
                            .id("result-warning")
                            .warning()
                            .title("Check your input")
                            .subtitle("Review the highlighted fields."),
                    )
                    .child(
                        el_result()
                            .id("result-error")
                            .error()
                            .title("Something went wrong")
                            .subtitle("Try again in a moment."),
                    )
                    .child(
                        el_result()
                            .id("result-info")
                            .info()
                            .title("Information")
                            .subtitle("No action is required."),
                    ),
            ))
            .child(section(
                "result-custom",
                &s.result_custom,
                r#"el_result()
    .icon(el_icon("picture").size(64.))
    .title_content(div().child("Custom title"))
    .subtitle_content(div().child("Custom subtitle"))
    .extra(el_button().label("Back"));"#,
                div().border_1().border_color(gpui::rgb(0xebeef5)).child(
                    el_result()
                        .id("result-custom")
                        .icon(el_icon("picture").size(64.))
                        .title_content(div().child("Custom title"))
                        .subtitle_content(div().child("Custom subtitle"))
                        .extra(el_button().id("result-back").label("Back")),
                ),
            ))
    }
}

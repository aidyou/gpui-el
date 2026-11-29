use gpui::{Context, Div, div, prelude::*, px};
use gpui_el::{el_button, el_empty, el_icon};

use crate::{Gallery, copy::Copy};

impl Gallery {
    pub(crate) fn empties(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(
                self.section(
                    cx,
                    "empty-default",
                    &s.empty_default,
                    || "el_empty();".into(),
                    div()
                        .w(px(360.))
                        .border_1()
                        .border_color(gpui::rgb(0xebeef5))
                        .child(el_empty().id("empty-default")),
                ),
            )
            .child(
                self.section(
                    cx,
                    "empty-custom",
                    &s.empty_custom,
                    || {
                        "el_empty()\n\
                     .image(el_icon(\"folder\").size(48.))\n\
                     .description(\"No projects yet\")\n\
                     .action(el_button().primary().label(\"Create\"));"
                            .into()
                    },
                    div()
                        .w(px(360.))
                        .border_1()
                        .border_color(gpui::rgb(0xebeef5))
                        .child(
                            el_empty()
                                .id("empty-custom")
                                .image(el_icon("folder").size(48.))
                                .description("No projects yet")
                                .action(el_button().id("empty-create").primary().label("Create")),
                        ),
                ),
            )
    }
}

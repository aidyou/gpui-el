use gpui::{Context, prelude::*};
use gpui_el::{Space, el_button, el_empty, el_icon, el_result};

use crate::{Gallery, copy::Copy, demo::stack};

impl Gallery {
    pub(crate) fn empties(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        stack(16.)
            .child(self.section(
                cx,
                "empty-default",
                &s.empty_default,
                || "el_empty();".into(),
                el_empty().id("empty-default"),
            ))
            .child(self.section(
                cx,
                "empty-custom",
                &s.empty_custom,
                || {
                    format!(
                        "el_empty()\n    .image(el_icon(\"folder\").size(48.))\n    .description({:?})\n    .action(el_button().primary().label({:?}).onclick(|_, _, cx| refresh(cx)));",
                        s.empty_projects, s.empty_retry,
                    )
                },
                el_empty()
                    .id("empty-custom")
                    .image(el_icon("folder").size(48.))
                    .description(s.empty_projects.as_str())
                    .action(
                        el_button()
                            .id("empty-create")
                            .primary()
                            .label(s.empty_retry.as_str())
                            .onclick(cx.listener(|this, _, _, cx| {
                                this.empty_retried = true;
                                cx.notify();
                            })),
                    )
                    .when(self.empty_retried, |empty| {
                        empty.action(el_result().info().title(s.empty_retry_result.as_str()))
                    }),
            ))
            .child(self.section(
                cx,
                "empty-full",
                &s.empty_full,
                || "el_empty().image_size(160.);".into(),
                el_empty().id("empty-full").image_size(160.),
            ))
    }
}

use gpui::{Context, div, prelude::*, px};
use gpui_el::{ProgressStatus, Space, el_progress, el_space};

use crate::{Gallery, copy::Copy, demo::stack};

impl Gallery {
    pub(crate) fn progresses(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        stack(16.)
            .child(
                self.section(
                    cx,
                    "progress-line",
                    &s.progress_line,
                    || {
                        "el_progress(40.).stroke_width(6.);\n\
                     el_progress(70.).status(ProgressStatus::Warning);"
                            .into()
                    },
                    div()
                        .w(px(360.))
                        .max_w_full()
                        .flex()
                        .flex_col()
                        .gap(px(12.))
                        .child(el_progress(40.).id("progress-basic"))
                        .child(
                            el_progress(70.)
                                .id("progress-warning")
                                .status(ProgressStatus::Warning),
                        )
                        .child(
                            el_progress(100.)
                                .id("progress-success")
                                .status(ProgressStatus::Success),
                        ),
                ),
            )
            .child(
                self.section(
                    cx,
                    "progress-circle",
                    &s.progress_circle,
                    || "el_progress(65.).circle(100.).stroke_width(8.);".into(),
                    el_space()
                        .large()
                        .child(el_progress(65.).id("progress-circle").circle(100.))
                        .child(
                            el_progress(30.)
                                .id("progress-circle-exception")
                                .circle(100.)
                                .status(ProgressStatus::Exception),
                        ),
                ),
            )
            .child(
                self.section(
                    cx,
                    "progress-status",
                    &s.progress_status,
                    || "el_progress(80.).status(ProgressStatus::Exception);".into(),
                    div()
                        .w(px(360.))
                        .max_w_full()
                        .flex()
                        .flex_col()
                        .gap(px(12.))
                        .child(
                            el_progress(80.)
                                .id("progress-exception")
                                .status(ProgressStatus::Exception),
                        )
                        .child(el_progress(25.).id("progress-plain").show_text(false)),
                ),
            )
            .child(
                self.section(
                    cx,
                    "progress-indeterminate",
                    &s.progress_indeterminate,
                    || "el_progress(0.).indeterminate(true).duration(3.);".into(),
                    div().w(px(360.)).max_w_full().child(
                        el_progress(0.)
                            .id("progress-indeterminate")
                            .indeterminate(true),
                    ),
                ),
            )
            .child(
                self.section(
                    cx,
                    "progress-striped",
                    &s.progress_striped,
                    || "el_progress(60.).striped(true).striped_flow(true);".into(),
                    div()
                        .w(px(360.))
                        .max_w_full()
                        .flex()
                        .flex_col()
                        .gap(px(12.))
                        .child(el_progress(60.).id("progress-striped").striped(true))
                        .child(
                            el_progress(75.)
                                .id("progress-striped-flow")
                                .striped_flow(true),
                        ),
                ),
            )
            .child(
                self.section(
                    cx,
                    "progress-custom",
                    &s.progress_custom,
                    || "el_progress(55.).text(\"Half way\");".into(),
                    div()
                        .w(px(360.))
                        .child(el_progress(55.).id("progress-custom").text("Half way")),
                ),
            )
    }
}

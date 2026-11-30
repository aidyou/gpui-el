use gpui::{Context, Div, div, prelude::*, px, rgb};
use gpui_el::{
    TimelineMode, TimelineNodeSize, TimelineNodeType, TimelineTimestampPlacement, el_icon,
    el_timeline, el_timeline_item,
};

use crate::{Gallery, copy::Copy};

impl Gallery {
    pub(crate) fn timelines(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(section(
                "timeline-basic",
                &s.timeline_basic,
                r#"el_timeline()
    .item(el_timeline_item().timestamp("09:00").primary().content(div().child("Created")))
    .item(el_timeline_item().timestamp("10:00").success().content(div().child("Reviewed")))
    .item(el_timeline_item().timestamp("11:00").content(div().child("Published")));"#,
                div().child(
                    el_timeline()
                        .id("timeline-basic")
                    .item(
                        el_timeline_item()
                            .id("timeline-created")
                            .timestamp("09:00")
                            .primary()
                            .content(div().child("Created")),
                    )
                    .item(
                        el_timeline_item()
                            .id("timeline-reviewed")
                            .timestamp("10:00")
                            .success()
                            .content(div().child("Reviewed")),
                    )
                    .item(
                        el_timeline_item()
                            .id("timeline-published")
                            .timestamp("11:00")
                            .content(div().child("Published")),
                    ),
                ),
            ))
            .child(section(
                "timeline-modes",
                &s.timeline_modes,
                r#"el_timeline().mode(TimelineMode::Alternate).items([...]);
el_timeline().mode(TimelineMode::End).items([...]);"#,
                div()
                    .flex()
                    .flex_col()
                    .gap(px(24.))
                    .child(
                        el_timeline()
                            .id("timeline-alternate")
                            .mode(TimelineMode::Alternate)
                            .item(
                                el_timeline_item()
                                    .id("timeline-alt-0")
                                    .timestamp("Step 1")
                                    .content(div().child("Left")),
                            )
                            .item(
                                el_timeline_item()
                                    .id("timeline-alt-1")
                                    .timestamp("Step 2")
                                    .content(div().child("Right")),
                            )
                            .item(
                                el_timeline_item()
                                    .id("timeline-alt-2")
                                    .timestamp("Step 3")
                                    .content(div().child("Left")),
                            ),
                    )
                    .child(
                        el_timeline()
                            .id("timeline-end")
                            .mode(TimelineMode::End)
                            .item(
                                el_timeline_item()
                                    .id("timeline-end-0")
                                    .timestamp("Now")
                                    .content(div().child("Right aligned")),
                            ),
                    ),
            ))
            .child(section(
                "timeline-custom",
                &s.timeline_custom,
                r#"el_timeline()
    .item(el_timeline_item().large().icon(el_icon("check")).hollow(true).content(div().child("Done")))
    .item(el_timeline_item().node_type(TimelineNodeType::Warning).dot(div().size(px(16.)).rounded(px(4.)).bg(rgb(0xe6a23c))).content(div().child("Custom dot")));"#,
                div().child(
                    el_timeline()
                        .id("timeline-custom")
                    .item(
                        el_timeline_item()
                            .id("timeline-icon")
                            .large()
                            .icon(el_icon("check"))
                            .hollow(true)
                            .timestamp_placement(TimelineTimestampPlacement::Top)
                            .timestamp("Done")
                            .content(div().child("Icon node")),
                    )
                    .item(
                        el_timeline_item()
                            .id("timeline-dot")
                            .node_type(TimelineNodeType::Warning)
                            .node_size(TimelineNodeSize::Large)
                            .dot(
                                div()
                                    .size(px(16.))
                                    .rounded(px(4.))
                                    .bg(rgb(0xe6a23c)),
                            )
                            .timestamp("Custom")
                            .content(div().child("Custom dot")),
                    ),
                ),
            ))
            .child(section(
                "timeline-reverse",
                &s.timeline_reverse,
                r#"el_timeline().reverse(true).items([...]);"#,
                div().child(
                    el_timeline()
                        .id("timeline-reverse")
                    .reverse(true)
                    .item(
                        el_timeline_item()
                            .id("timeline-reverse-0")
                            .timestamp("First")
                            .content(div().child("Appears last")),
                    )
                    .item(
                        el_timeline_item()
                            .id("timeline-reverse-1")
                            .timestamp("Second")
                            .content(div().child("Appears first")),
                    ),
                ),
            ))
    }
}

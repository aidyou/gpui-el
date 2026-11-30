use gpui::{Context, Div, div, prelude::*, px, rgb};
use gpui_el::{BadgeType, el_badge, el_button, el_icon};

use crate::{Gallery, copy::Copy, demo::row};

impl Gallery {
    pub(crate) fn badges(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(section(
                "badge-basic",
                &s.badge_basic,
                r#"el_badge().value(5).child(el_button().label("Inbox"));
el_badge().value(120).max(99).child(el_button().label("Messages"));
el_badge().value("New").child(el_button().label("Updates"));"#,
                row()
                    .child(
                        el_badge()
                            .id("badge-five")
                            .value(5)
                            .child(el_button().id("badge-inbox").label("Inbox")),
                    )
                    .child(
                        el_badge()
                            .id("badge-max")
                            .value(120)
                            .max(99.)
                            .child(el_button().id("badge-messages").label("Messages")),
                    )
                    .child(
                        el_badge()
                            .id("badge-text")
                            .value("New")
                            .child(el_button().id("badge-updates").label("Updates")),
                    ),
            ))
            .child(section(
                "badge-types",
                &s.badge_types,
                r#"el_badge().primary().value(1).child(el_button().label("Primary"));
el_badge().success().value(2).child(el_button().label("Success"));
el_badge().warning().value(3).child(el_button().label("Warning"));
el_badge().info().value(4).child(el_button().label("Info"));
el_badge().danger().value(5).child(el_button().label("Danger"));"#,
                row().children(
                    [
                        (BadgeType::Primary, "Primary"),
                        (BadgeType::Success, "Success"),
                        (BadgeType::Warning, "Warning"),
                        (BadgeType::Info, "Info"),
                        (BadgeType::Danger, "Danger"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(index, (kind, label))| {
                        el_badge()
                            .id(("badge-type", index))
                            .kind(kind)
                            .value(index + 1)
                            .child(el_button().id(("badge-type-button", index)).label(label))
                    }),
                ),
            ))
            .child(section(
                "badge-dot",
                &s.badge_dot,
                r#"el_badge().dot(true).child(el_button().icon(el_icon("bell")));
el_badge().dot(true).offset(6., 4.).color(rgb(0x626aef)).child(el_icon("message"));"#,
                row()
                    .child(
                        el_badge().id("badge-dot").dot(true).child(
                            el_button()
                                .id("badge-bell")
                                .icon(el_icon("bell"))
                                .accessibility_label("Notifications"),
                        ),
                    )
                    .child(
                        el_badge()
                            .id("badge-dot-offset")
                            .dot(true)
                            .offset(6., 4.)
                            .color(rgb(0x626aef))
                            .child(el_icon("message").size(28.)),
                    ),
            ))
            .child(section(
                "badge-custom",
                &s.badge_custom,
                r#"el_badge()
    .content(div().px(px(8.)).child("NEW"))
    .child(el_button().primary().label("What's new"));"#,
                row().child(
                    el_badge()
                        .id("badge-custom")
                        .content(div().px(px(8.)).child("NEW"))
                        .child(
                            el_button()
                                .id("badge-whats-new")
                                .primary()
                                .label("What's new"),
                        ),
                ),
            ))
    }
}

use gpui::{Context, Div, div, prelude::*, px};
use gpui_el::{AvatarFit, AvatarShape, AvatarSize, el_avatar, el_avatar_group, el_icon};

use crate::{Gallery, copy::Copy, demo::row};

impl Gallery {
    pub(crate) fn avatars(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(section(
                "avatar-basic",
                &s.avatar_basic,
                r#"el_avatar().label("AB");
el_avatar().icon(el_icon("user"));
el_avatar().src("avatars/ada.svg").alt("Ada Lovelace");"#,
                row()
                    .child(
                        div()
                            .debug_selector(|| "avatar-character".into())
                            .child(el_avatar().id("avatar-character").label("AB")),
                    )
                    .child(el_avatar().id("avatar-icon").icon(el_icon("user")))
                    .child(
                        el_avatar()
                            .id("avatar-image")
                            .src("avatars/ada.svg")
                            .alt("Ada Lovelace")
                            .fallback(el_avatar().id("avatar-image-fallback").label("AL")),
                    ),
            ))
            .child(section(
                "avatar-text",
                &s.avatar_text,
                r#"el_avatar().text("Alice");
el_avatar().text("张三");
el_avatar().text("a b");"#,
                row()
                    .child(el_avatar().id("avatar-text-alice").large().text("Alice"))
                    .child(el_avatar().id("avatar-text-cjk").large().text("张三"))
                    .child(el_avatar().id("avatar-text-spaced").large().text("a b")),
            ))
            .child(section(
                "avatar-sizes",
                &s.avatar_sizes,
                r#"el_avatar().small().square().label("S");
el_avatar().label("M");
el_avatar().large().label("L");
el_avatar().diameter(64.).fit(AvatarFit::Contain).label("64");"#,
                row()
                    .child(el_avatar().id("avatar-small").small().square().label("S"))
                    .child(el_avatar().id("avatar-default").label("M"))
                    .child(el_avatar().id("avatar-large").large().label("L"))
                    .child(
                        el_avatar()
                            .id("avatar-custom")
                            .diameter(64.)
                            .fit(AvatarFit::Contain)
                            .label("64"),
                    ),
            ))
            .child(section(
                "avatar-group",
                &s.avatar_group,
                r#"el_avatar_group()
    .size(AvatarSize::Default)
    .shape(AvatarShape::Circle)
    .collapse(true)
    .max_collapse(2)
    .collapse_tooltip(true)
    .avatars([
        el_avatar().label("AB"),
        el_avatar().label("CD"),
        el_avatar().label("EF"),
        el_avatar().label("GH"),
    ]);"#,
                row().child(
                    div().debug_selector(|| "avatar-group".into()).child(
                        el_avatar_group()
                            .id("avatar-group")
                            .size(AvatarSize::Default)
                            .shape(AvatarShape::Circle)
                            .collapse(true)
                            .max_collapse(2)
                            .collapse_tooltip(true)
                            .avatars([
                                el_avatar().id("avatar-group-0").label("AB"),
                                el_avatar().id("avatar-group-1").label("CD"),
                                el_avatar().id("avatar-group-2").label("EF"),
                                el_avatar().id("avatar-group-3").label("GH"),
                            ]),
                    ),
                ),
            ))
    }
}

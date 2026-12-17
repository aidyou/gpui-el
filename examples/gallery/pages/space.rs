use gpui::{Context, div, prelude::*, px};
use gpui_el::{Space, SpaceSize, el_button, el_space, tokens::spacing};

use crate::{Gallery, copy::Copy, demo::stack};

impl Gallery {
    pub(crate) fn spaces(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let buttons = |space: Space, id: &'static str| {
            space.children(
                [s.default.as_str(), s.primary.as_str(), s.success.as_str()]
                    .into_iter()
                    .enumerate()
                    .map(|(i, label)| {
                        el_button()
                            .id((id, i))
                            .label(label)
                            .when(i == 1, |button| button.primary())
                    }),
            )
        };
        let presets = [
            ("implicit", format!("{} px", spacing::SMALL), el_space()),
            (
                "tiny",
                format!("{} px · tiny()", spacing::TINY),
                el_space().tiny(),
            ),
            (
                "small",
                format!("{} px · small()", spacing::SMALL),
                el_space().small(),
            ),
            (
                "default",
                format!("{} px", spacing::DEFAULT),
                el_space().size(SpaceSize::Default),
            ),
            (
                "large",
                format!("{} px", spacing::LARGE),
                el_space().large(),
            ),
        ];
        let presets_code = || {
            r#"let buttons = || [
    el_button().label("Default"),
    el_button().primary().label("Primary"),
    el_button().label("Success"),
];

el_space().children(buttons());
el_space().tiny().children(buttons());
el_space().small().children(buttons());
el_space().size(SpaceSize::Default).children(buttons());
el_space().large().children(buttons());"#
                .into()
        };
        stack(24.)
            .child(self.section(
                cx,
                "space-presets",
                &s.space_presets,
                presets_code,
                stack(spacing::LARGE).children(presets.map(|(id, label, space)| {
                    stack(spacing::SMALL).child(label).child(buttons(space, id))
                })),
            ))
            .child(
                self.section(
                    cx,
                    "space-wrap",
                    &s.space_title,
                    || {
                        r#"div().w(px(220.)).child(
    el_space().large().wrap(true).children([
        el_button().label("Default"),
        el_button().primary().label("Primary"),
        el_button().label("Success"),
    ]),
);"#
                        .into()
                    },
                    div()
                        .w(px(220.))
                        .max_w_full()
                        .child(buttons(el_space().large().wrap(true), "wrapped")),
                ),
            )
    }
}

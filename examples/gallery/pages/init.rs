use gpui::{Context, prelude::*};
use gpui_el::Space;

use crate::{Gallery, copy::Copy, demo::stack};

impl Gallery {
    pub(crate) fn initialization(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let standard =
            r#"el_init!(cx, locale: Locale::SimplifiedChinese, icons: IconPack::ElementPlus)?;"#;
        let custom = r#"el_init!(cx, locale: Locale::English, icons: IconPack::Tabler,
    fonts: [include_bytes!("assets/icons.ttf")])?;"#;
        self.section(
            cx,
            "init-example",
            &s.init_title,
            || format!("{standard}\n\n{custom}"),
            stack(12.)
                .child(s.init_intro.as_str())
                .child(s.init_fonts.as_str()),
        )
    }
}

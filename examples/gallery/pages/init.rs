use gpui::{Context, prelude::*};
use gpui_el::Space;

use crate::{Gallery, copy::Copy, demo::stack};

impl Gallery {
    pub(crate) fn initialization(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let standard =
            r#"el_init!(cx, locale: Locale::SimplifiedChinese, icons: IconPack::ElementPlus)?;"#;
        let custom = r#"el_init!(cx, locale: Locale::English, icons: IconPack::ElementPlus,
    fonts: [include_bytes!("assets/icons.ttf")])?;
// Generated SVG bundle:
register_icon_pack(APP_ICONS)?;
IconPack::Custom.set(cx);

// Named icon font from the same bytes:
register_icon_font_pack("App Icons", APP_GLYPHS)?;
IconPack::CustomFont.set(cx);"#;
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

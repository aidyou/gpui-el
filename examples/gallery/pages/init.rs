use gpui::{Context, prelude::*};
use gpui_el::Space;

use crate::{Gallery, copy::Copy, demo::stack};

impl Gallery {
    pub(crate) fn initialization(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let standard = r#"el_init!(cx, locale: Locale::SimplifiedChinese, icons: IconPack::ElementPlus)?;
// The complete Element Plus library pack is optional (feature: icons-element-plus).

// Platform presets: MacOs / Windows / LinuxKde / LinuxGnome. Defaults follow
// the current desktop; preset(...) selects one explicitly, then host overrides layer on top.
Theme::light()
    .preset(PlatformPreset::MacOs)
    .brand_color(rgb(0x007aff))
    .spacing(SpacingOverrides { default: Some(12.), ..Default::default() })
    .set(cx);"#;
        let custom = r#"// Register the generated SVG bundle before selecting it:
register_icon_pack(APP_ICONS)?;
el_init!(cx, locale: Locale::English, icons: IconPack::Custom,
    fonts: [include_bytes!("assets/icons.ttf")])?;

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

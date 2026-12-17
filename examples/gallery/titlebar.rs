use gpui::{Context, Div, div, prelude::*, px, rgb};
use gpui_el::{
    DropdownItem, DropdownTrigger, Icon, Locale, PlatformPreset, el_button, el_dropdown, el_space,
    el_titlebar, tokens,
};

use crate::{Gallery, catalog, copy::Copy, dark_shell};

impl Gallery {
    pub(crate) fn titlebar(&self, s: &'static Copy, cx: &Context<Self>, locale: Locale) -> Div {
        let icon_button = |id, name, label, show_tooltip| {
            el_button()
                .id(id)
                .text()
                .circle()
                .font_size(15.0)
                .icon(catalog::icon(name).size(16.))
                .accessibility_label(label)
                .when(show_tooltip, |el| el.tooltip(label))
        };
        let muted = rgb(if self.dark {
            dark_shell::MUTED
        } else {
            0x909399
        });
        let left = div()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .flex_none()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("gpui-el"),
            )
            .child(
                div()
                    .truncate()
                    .text_size(px(tokens::font_size::SMALL))
                    .text_color(muted)
                    .child(self.page.title(s)),
            );
        let view = cx.entity();
        let platform_picker = el_dropdown()
            .id("platform-preset")
            .trigger(DropdownTrigger::Click)
            .item(DropdownItem::new("macos", "macOS"))
            .item(DropdownItem::new("windows", "Windows"))
            .item(DropdownItem::new("linux-kde", "Linux KDE"))
            .item(DropdownItem::new("linux-gnome", "Linux GNOME"))
            .oncommand(move |command, _, cx| {
                let platform = match command.as_ref() {
                    "macos" => PlatformPreset::MacOs,
                    "windows" => PlatformPreset::Windows,
                    "linux-kde" => PlatformPreset::LinuxKde,
                    "linux-gnome" => PlatformPreset::LinuxGnome,
                    _ => return,
                };
                view.update(cx, |this, cx| {
                    this.platform = platform;
                    this.apply_theme(cx);
                    cx.notify();
                });
            })
            .child(
                el_button()
                    .id("platform-preset-button")
                    .small()
                    .text()
                    .label(format!("{} ▾", self.platform.label())),
            );
        let tools = el_space()
            .gap(4., 0.)
            .child(platform_picker)
            .child(
                // The translate glyph reads as a language switch at every size.
                el_button()
                    .id("language")
                    .text()
                    .circle()
                    .font_size(15.0)
                    .icon(Icon::from_svg(include_bytes!("assets/translate.svg")).size(16.))
                    .accessibility_label(s.language.as_str())
                    .tooltip(s.language.as_str())
                    .onclick(move |_, _, cx| {
                        if locale == Locale::SimplifiedChinese {
                            Locale::English
                        } else {
                            Locale::SimplifiedChinese
                        }
                        .set(cx);
                    }),
            )
            .child(
                icon_button(
                    "contrast",
                    if self.high_contrast { "Hide" } else { "View" },
                    if self.high_contrast {
                        s.normal_contrast.as_str()
                    } else {
                        s.high_contrast.as_str()
                    },
                    true,
                )
                .onclick(cx.listener(|this, _, _, cx| {
                    this.high_contrast = !this.high_contrast;
                    this.apply_theme(cx);
                    cx.notify();
                })),
            )
            .child(
                icon_button(
                    "theme",
                    if self.dark { "Sunny" } else { "Moon" },
                    if self.dark {
                        s.light.as_str()
                    } else {
                        s.dark.as_str()
                    },
                    true,
                )
                .onclick(cx.listener(|this, _, _, cx| {
                    this.dark = !this.dark;
                    this.apply_theme(cx);
                    cx.notify();
                })),
            )
            .child(
                // Pause while motion runs; a close glyph once it is disabled,
                // so the icon states what is on rather than what clicking does.
                icon_button(
                    "motion",
                    if self.reduced_motion {
                        "Close"
                    } else {
                        "VideoPause"
                    },
                    if self.reduced_motion {
                        s.restore_motion.as_str()
                    } else {
                        s.reduce_motion.as_str()
                    },
                    true,
                )
                .onclick(cx.listener(|this, _, _, cx| {
                    this.reduced_motion = !this.reduced_motion;
                    this.apply_theme(cx);
                    cx.notify();
                })),
            );
        let bar = el_titlebar()
            .id("gallery-titlebar")
            .bottom_shadow(true)
            .left(left)
            .right(tools)
            .onclose(|_, window, _| window.remove_window());
        let bar = if self.dark {
            bar.background(rgb(dark_shell::TITLEBAR).into())
                .border_color(rgb(dark_shell::TITLEBAR_BORDER).into())
        } else {
            bar
        };
        div().flex_shrink_0().child(bar)
    }
}

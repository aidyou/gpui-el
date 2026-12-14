use gpui::{Context, SharedString, div, prelude::*, px};
use gpui_el::{
    AvatarSize, SelectOption, SelectValue, SettingsItem, Space, el_avatar, el_input, el_select,
    el_settings_list, el_switch, el_tag, el_text,
};

use crate::{Gallery, copy::Copy, demo::stack};

pub(crate) struct State {
    notifications: bool,
    name: SharedString,
    appearance: Option<SharedString>,
    models: [(&'static str, bool); 3],
}

impl Default for State {
    fn default() -> Self {
        Self {
            notifications: true,
            name: "Alex".into(),
            appearance: Some("system".into()),
            models: [("Aurora", true), ("Boreal", false), ("Cirrus", true)],
        }
    }
}

impl Gallery {
    pub(crate) fn settings_lists(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let owner = cx.entity();
        let general = el_settings_list()
            .id("settings-general")
            .title(s.settings_general.as_str())
            .font_size(14.)
            .radius(10.)
            .item(
                SettingsItem::new("notifications", s.settings_notifications.as_str())
                    .description(s.settings_notifications_desc.as_str())
                    .action(
                        el_switch()
                            .id("settings-notifications")
                            .accessibility_label(s.settings_notifications.as_str())
                            .checked(self.settings_list.notifications)
                            .onchange({
                                let owner = owner.clone();
                                move |checked, _, cx| {
                                    owner.update(cx, |this, cx| {
                                        this.settings_list.notifications = checked;
                                        cx.notify();
                                    })
                                }
                            }),
                    ),
            )
            .item(
                SettingsItem::new("display-name", s.settings_display_name.as_str())
                    .description(s.settings_display_name_desc.as_str())
                    .action(
                        div().w(px(144.)).max_w_full().child(
                            el_input()
                                .id("settings-display-name")
                                .accessibility_label(s.settings_display_name.as_str())
                                .placeholder(s.settings_display_name.as_str())
                                .value(self.settings_list.name.clone())
                                .oninput({
                                    let owner = owner.clone();
                                    move |text, _, cx| {
                                        owner.update(cx, |this, cx| {
                                            this.settings_list.name = text;
                                            cx.notify();
                                        })
                                    }
                                }),
                        ),
                    ),
            )
            .item(
                SettingsItem::new("appearance", s.settings_appearance.as_str())
                    .description(s.settings_appearance_desc.as_str())
                    .action(
                        div().w(px(144.)).max_w_full().child(
                            el_select()
                                .id("settings-appearance")
                                .accessibility_label(s.settings_appearance.as_str())
                                .value(self.settings_list.appearance.clone())
                                .options([
                                    SelectOption::new("system", s.settings_system.as_str()),
                                    SelectOption::new("light", s.settings_light.as_str()),
                                    SelectOption::new("dark", s.settings_dark.as_str()),
                                ])
                                .onchange({
                                    let owner = owner.clone();
                                    move |value, _, cx| {
                                        if let SelectValue::Single(value) = value {
                                            owner.update(cx, |this, cx| {
                                                this.settings_list.appearance = value;
                                                cx.notify();
                                            });
                                        }
                                    }
                                }),
                        ),
                    ),
            );
        let entries = self.settings_list.models;
        let row_owner = owner.clone();
        let models = el_settings_list()
            .id("settings-models")
            .title(s.settings_models.as_str())
            .outside_scrollbar(true)
            .virtual_rows(
                entries.iter().map(|&(name, _)| name.into()).collect(),
                move |index, _| {
                    let &(name, enabled) = entries.get(index)?;
                    let owner = row_owner.clone();
                    Some(
                        SettingsItem::new(name, name)
                            .description(s.settings_models_desc.as_str())
                            .leading(el_avatar().size(AvatarSize::Small).text(name))
                            .action(
                                el_switch()
                                    .id(format!("settings-model-{name}"))
                                    .accessibility_label(format!(
                                        "{}: {name}",
                                        s.settings_model_toggle
                                    ))
                                    .checked(enabled)
                                    .onchange(move |value, _, cx| {
                                        owner.update(cx, |this, cx| {
                                            if let Some((_, enabled)) = this
                                                .settings_list
                                                .models
                                                .iter_mut()
                                                .find(|(key, _)| *key == name)
                                            {
                                                *enabled = value;
                                                cx.notify();
                                            }
                                        });
                                    }),
                            ),
                    )
                },
            )
            .onreorder(move |source, target, _, cx| {
                owner.update(cx, |this, cx| {
                    let models = &mut this.settings_list.models;
                    if let (Some(from), Some(to)) = (
                        models.iter().position(|(key, _)| *key == source.as_ref()),
                        models.iter().position(|(key, _)| *key == target.as_ref()),
                    ) {
                        if from < to {
                            models[from..=to].rotate_left(1);
                        } else {
                            models[to..=from].rotate_right(1);
                        }
                        cx.notify();
                    }
                });
            });
        let details = el_settings_list()
            .id("settings-details")
            .title(s.settings_details.as_str())
            .item(
                SettingsItem::new("workspace", s.settings_details_item.as_str())
                    .description(s.settings_detail_desc.as_str())
                    .action(el_tag().label("2"))
                    .details(
                        stack(6.)
                            .child(el_text().label("workspace.read"))
                            .child(el_text().label("workspace.search")),
                    ),
            );

        stack(16.)
            .child(self.section(
                cx,
                "settings-general",
                &s.settings_general,
                || {
                    r#"el_settings_list().id("general").item(
    SettingsItem::new("notifications", "Notifications")
        .description("Notify me when background work completes.")
        .action(el_switch().checked(enabled).onchange(update_notifications)),
);"#
                    .into()
                },
                general,
            ))
            .child(self.section(
                cx,
                "settings-models",
                &s.settings_models,
                || {
                    r#"el_settings_list().id("models")
    .outside_scrollbar(true)
    .virtual_rows(keys, |index, cx| build_model_row(index, cx))
    .onreorder(|source, target, _, cx| move_model(source, target, cx));"#
                        .into()
                },
                div().h(px(128.)).pr(px(16.)).child(models),
            ))
            .child(self.section(
                cx,
                "settings-details",
                &s.settings_details,
                || {
                    r#"el_settings_list().id("tools").item(
    SettingsItem::new("workspace", "Workspace tools")
        .description("Inspect the tools available in this workspace.")
        .details(el_text().label("workspace.read")),
);"#
                    .into()
                },
                details,
            ))
    }
}

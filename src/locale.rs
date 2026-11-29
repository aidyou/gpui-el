use std::sync::OnceLock;

use gpui::{App, Global};
use serde::Deserialize;

/// Language for text supplied by the library. Caller-provided labels are unaffected.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum Locale {
    #[default]
    English,
    SimplifiedChinese,
}

impl Global for Locale {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Messages {
    button: ButtonMessages,
    menu: MenuMessages,
    navigation: NavigationMessages,
    scrollbar: ScrollbarMessages,
    tag: TagMessages,
    table: TableMessages,
    input_number: InputNumberMessages,
    select: SelectMessages,
    auto_complete: AutoCompleteMessages,
    color_picker: ColorPickerMessages,
    time_picker: TimePickerMessages,
    date_picker: DatePickerMessages,
    cascader: CascaderMessages,
    tree_select: TreeSelectMessages,
    transfer: TransferMessages,
    popconfirm: PopconfirmMessages,
    form: FormMessages,
    empty: EmptyMessages,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MenuMessages {
    more: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NavigationMessages {
    breadcrumb: String,
    dropdown_toggle: String,
    tabs_add: String,
    tabs_close: String,
    tabs_scroll_left: String,
    tabs_scroll_right: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EmptyMessages {
    description: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScrollbarMessages {
    label: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ButtonMessages {
    loading: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TagMessages {
    close: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TableMessages {
    copy: String,
    copied: String,
    pub(crate) empty: String,
    pub(crate) export: String,
    pub(crate) exporting: String,
    pub(crate) exported: String,
    pub(crate) export_failed: String,
    pub(crate) too_large: String,
    pub(crate) cancel_export: String,
    pub(crate) sort_none: String,
    pub(crate) sort_ascending: String,
    pub(crate) sort_descending: String,
    pub(crate) sorting: String,
    pub(crate) sort_needs_snapshot: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InputNumberMessages {
    increase: String,
    decrease: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SelectMessages {
    loading: String,
    no_data: String,
    no_match: String,
    clear: String,
    remove: String,
    placeholder: String,
    create: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AutoCompleteMessages {
    loading: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ColorPickerMessages {
    clear: String,
    confirm: String,
    default_label: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TimePickerMessages {
    confirm: String,
    cancel: String,
    placeholder: String,
    start_placeholder: String,
    end_placeholder: String,
    start_time: String,
    end_time: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DatePickerMessages {
    placeholder: String,
    start_placeholder: String,
    end_placeholder: String,
    weekdays: Vec<String>,
    months: Vec<String>,
    now: String,
    confirm: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CascaderMessages {
    placeholder: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TreeSelectMessages {
    placeholder: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TransferMessages {
    left_title: String,
    right_title: String,
    to_right: String,
    to_left: String,
    filter_placeholder: String,
    no_data: String,
    checked: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PopconfirmMessages {
    confirm: String,
    cancel: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FormMessages {
    submit: String,
    reset: String,
    required: String,
    min: String,
    max: String,
}

impl Messages {
    /// Fallback for a broken embedded locale file. The values mirror
    /// `i18n/en.yml`, and a unit test fails when the two drift apart, so a
    /// malformed resource degrades to English instead of panicking.
    fn fallback() -> Self {
        Self {
            navigation: NavigationMessages {
                breadcrumb: "Breadcrumb".into(),
                dropdown_toggle: "Toggle dropdown".into(),
                tabs_add: "Add tab".into(),
                tabs_close: "Close tab".into(),
                tabs_scroll_left: "Scroll tabs left".into(),
                tabs_scroll_right: "Scroll tabs right".into(),
            },
            scrollbar: ScrollbarMessages {
                label: "Scrollable area".into(),
            },
            button: ButtonMessages {
                loading: "Loading".into(),
            },
            menu: MenuMessages {
                more: "More".into(),
            },
            tag: TagMessages {
                close: "Close".into(),
            },
            table: TableMessages {
                copy: "Copy as markdown".into(),
                copied: "Copied".into(),
                empty: "No data".into(),
                export: "Save Markdown…".into(),
                exporting: "Exporting…".into(),
                exported: "File saved".into(),
                export_failed: "Could not save the file".into(),
                too_large: "Too large to copy. Save it as a file instead.".into(),
                cancel_export: "Cancel export".into(),
                sort_none: "Not sorted".into(),
                sort_ascending: "Sorted ascending".into(),
                sort_descending: "Sorted descending".into(),
                sorting: "Sorting…".into(),
                sort_needs_snapshot: "Local sorting requires shared rows for this table".into(),
            },
            input_number: InputNumberMessages {
                increase: "Increase".into(),
                decrease: "Decrease".into(),
            },
            select: SelectMessages {
                loading: "Loading".into(),
                no_data: "No data".into(),
                no_match: "No matching data".into(),
                clear: "Clear selection".into(),
                remove: "Remove".into(),
                placeholder: "Select".into(),
                create: "Create \"{value}\"".into(),
            },
            auto_complete: AutoCompleteMessages {
                loading: "Loading".into(),
            },
            color_picker: ColorPickerMessages {
                clear: "Clear".into(),
                confirm: "Confirm".into(),
                default_label: "Color picker".into(),
            },
            time_picker: TimePickerMessages {
                confirm: "Confirm".into(),
                cancel: "Cancel".into(),
                placeholder: "Select time".into(),
                start_placeholder: "Start time".into(),
                end_placeholder: "End time".into(),
                start_time: "Start time".into(),
                end_time: "End time".into(),
            },
            date_picker: DatePickerMessages {
                placeholder: "Select date".into(),
                start_placeholder: "Start date".into(),
                end_placeholder: "End date".into(),
                weekdays: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
                months: [
                    "January",
                    "February",
                    "March",
                    "April",
                    "May",
                    "June",
                    "July",
                    "August",
                    "September",
                    "October",
                    "November",
                    "December",
                ]
                .into_iter()
                .map(str::to_owned)
                .collect(),
                now: "Now".into(),
                confirm: "Confirm".into(),
            },
            cascader: CascaderMessages {
                placeholder: "Select".into(),
            },
            tree_select: TreeSelectMessages {
                placeholder: "Select".into(),
            },
            transfer: TransferMessages {
                left_title: "List".into(),
                right_title: "Selected".into(),
                to_right: "Move right".into(),
                to_left: "Move left".into(),
                filter_placeholder: "Search".into(),
                no_data: "No data".into(),
                checked: "{count} selected".into(),
            },
            popconfirm: PopconfirmMessages {
                confirm: "Confirm".into(),
                cancel: "Cancel".into(),
            },
            form: FormMessages {
                submit: "Submit".into(),
                reset: "Reset".into(),
                required: "{label} is required".into(),
                min: "{label} must be at least {min} characters".into(),
                max: "{label} must be at most {max} characters".into(),
            },
            empty: EmptyMessages {
                description: "No data".into(),
            },
        }
    }
}

impl Locale {
    /// Sets the application-wide locale and refreshes open windows.
    pub fn set(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }

    /// Returns the current locale, defaulting to English.
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }

    pub(crate) fn button_loading(self) -> &'static str {
        &self.messages().button.loading
    }
    pub(crate) fn menu_more(self) -> &'static str {
        &self.messages().menu.more
    }
    pub(crate) fn breadcrumb_label(self) -> &'static str {
        &self.messages().navigation.breadcrumb
    }
    pub(crate) fn dropdown_toggle(self) -> &'static str {
        &self.messages().navigation.dropdown_toggle
    }
    pub(crate) fn tabs_add(self) -> &'static str {
        &self.messages().navigation.tabs_add
    }
    pub(crate) fn tabs_close(self) -> &'static str {
        &self.messages().navigation.tabs_close
    }
    pub(crate) fn tabs_scroll_left(self) -> &'static str {
        &self.messages().navigation.tabs_scroll_left
    }
    pub(crate) fn tabs_scroll_right(self) -> &'static str {
        &self.messages().navigation.tabs_scroll_right
    }
    pub(crate) fn scrollbar_label(self) -> &'static str {
        &self.messages().scrollbar.label
    }
    pub(crate) fn tag_close(self) -> &'static str {
        &self.messages().tag.close
    }
    pub(crate) fn empty_description(self) -> &'static str {
        &self.messages().empty.description
    }

    pub(crate) fn table_messages(self) -> &'static TableMessages {
        &self.messages().table
    }
    pub(crate) fn table_copy(self) -> &'static str {
        &self.messages().table.copy
    }
    pub(crate) fn table_copied(self) -> &'static str {
        &self.messages().table.copied
    }
    pub(crate) fn input_number_increase(self) -> &'static str {
        &self.messages().input_number.increase
    }
    pub(crate) fn input_number_decrease(self) -> &'static str {
        &self.messages().input_number.decrease
    }
    pub(crate) fn select_loading(self) -> &'static str {
        &self.messages().select.loading
    }
    pub(crate) fn select_remove(self) -> &'static str {
        &self.messages().select.remove
    }

    pub(crate) fn select_no_data(self) -> &'static str {
        &self.messages().select.no_data
    }
    pub(crate) fn select_no_match(self) -> &'static str {
        &self.messages().select.no_match
    }
    pub(crate) fn select_clear(self) -> &'static str {
        &self.messages().select.clear
    }
    pub(crate) fn select_placeholder(self) -> &'static str {
        &self.messages().select.placeholder
    }
    pub(crate) fn select_create(self, value: &str) -> String {
        self.messages().select.create.replace("{value}", value)
    }
    pub(crate) fn auto_complete_loading(self) -> &'static str {
        &self.messages().auto_complete.loading
    }
    pub(crate) fn color_picker_clear(self) -> &'static str {
        &self.messages().color_picker.clear
    }
    pub(crate) fn color_picker_confirm(self) -> &'static str {
        &self.messages().color_picker.confirm
    }
    pub(crate) fn color_picker_default_label(self) -> &'static str {
        &self.messages().color_picker.default_label
    }
    pub(crate) fn time_picker_confirm(self) -> &'static str {
        &self.messages().time_picker.confirm
    }
    pub(crate) fn time_picker_cancel(self) -> &'static str {
        &self.messages().time_picker.cancel
    }
    pub(crate) fn time_picker_placeholder(self) -> &'static str {
        &self.messages().time_picker.placeholder
    }
    pub(crate) fn time_picker_start_placeholder(self) -> &'static str {
        &self.messages().time_picker.start_placeholder
    }
    pub(crate) fn time_picker_end_placeholder(self) -> &'static str {
        &self.messages().time_picker.end_placeholder
    }
    pub(crate) fn time_picker_start_time(self) -> &'static str {
        &self.messages().time_picker.start_time
    }
    pub(crate) fn time_picker_end_time(self) -> &'static str {
        &self.messages().time_picker.end_time
    }
    pub(crate) fn date_picker_placeholder(self) -> &'static str {
        &self.messages().date_picker.placeholder
    }
    pub(crate) fn date_picker_start_placeholder(self) -> &'static str {
        &self.messages().date_picker.start_placeholder
    }
    pub(crate) fn date_picker_end_placeholder(self) -> &'static str {
        &self.messages().date_picker.end_placeholder
    }
    pub(crate) fn date_picker_weekdays(self) -> &'static [String] {
        &self.messages().date_picker.weekdays
    }
    pub(crate) fn date_picker_months(self) -> &'static [String] {
        &self.messages().date_picker.months
    }
    pub(crate) fn date_picker_now(self) -> &'static str {
        &self.messages().date_picker.now
    }
    pub(crate) fn date_picker_confirm(self) -> &'static str {
        &self.messages().date_picker.confirm
    }
    pub(crate) fn cascader_placeholder(self) -> &'static str {
        &self.messages().cascader.placeholder
    }
    pub(crate) fn tree_select_placeholder(self) -> &'static str {
        &self.messages().tree_select.placeholder
    }
    pub(crate) fn transfer_left_title(self) -> &'static str {
        &self.messages().transfer.left_title
    }
    pub(crate) fn transfer_right_title(self) -> &'static str {
        &self.messages().transfer.right_title
    }
    pub(crate) fn transfer_to_right(self) -> &'static str {
        &self.messages().transfer.to_right
    }
    pub(crate) fn transfer_to_left(self) -> &'static str {
        &self.messages().transfer.to_left
    }
    pub(crate) fn transfer_filter_placeholder(self) -> &'static str {
        &self.messages().transfer.filter_placeholder
    }
    pub(crate) fn transfer_no_data(self) -> &'static str {
        &self.messages().transfer.no_data
    }
    pub(crate) fn transfer_checked(self) -> &'static str {
        &self.messages().transfer.checked
    }
    pub(crate) fn popconfirm_confirm(self) -> &'static str {
        &self.messages().popconfirm.confirm
    }
    pub(crate) fn popconfirm_cancel(self) -> &'static str {
        &self.messages().popconfirm.cancel
    }
    pub(crate) fn form_submit(self) -> &'static str {
        &self.messages().form.submit
    }
    pub(crate) fn form_reset(self) -> &'static str {
        &self.messages().form.reset
    }
    pub(crate) fn form_required(self) -> &'static str {
        &self.messages().form.required
    }
    pub(crate) fn form_min(self) -> &'static str {
        &self.messages().form.min
    }
    pub(crate) fn form_max(self) -> &'static str {
        &self.messages().form.max
    }

    fn messages(self) -> &'static Messages {
        static ENGLISH: OnceLock<Messages> = OnceLock::new();
        static CHINESE: OnceLock<Messages> = OnceLock::new();
        let (cache, source) = match self {
            Self::English => (&ENGLISH, include_str!("../i18n/en.yml")),
            Self::SimplifiedChinese => (&CHINESE, include_str!("../i18n/zh-Hans.yml")),
        };
        cache.get_or_init(|| {
            serde_yaml_ng::from_str(source).unwrap_or_else(|_| Messages::fallback())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_built_in_locales_define_loading() {
        assert_eq!(Locale::default().button_loading(), "Loading");
        assert_eq!(Locale::SimplifiedChinese.button_loading(), "加载中");
        assert_eq!(Locale::default().tag_close(), "Close");
        assert_eq!(Locale::SimplifiedChinese.tag_close(), "关闭");
        assert_eq!(Locale::default().scrollbar_label(), "Scrollable area");
        assert_eq!(Locale::SimplifiedChinese.scrollbar_label(), "可滚动区域");
        assert_eq!(Locale::default().table_copy(), "Copy as markdown");
        assert_eq!(Locale::SimplifiedChinese.table_copy(), "复制为 Markdown");
        assert_eq!(Locale::default().table_copied(), "Copied");
        assert_eq!(Locale::SimplifiedChinese.table_copied(), "复制成功");
        assert_eq!(Locale::default().input_number_increase(), "Increase");
        assert_eq!(Locale::SimplifiedChinese.input_number_increase(), "增加");
        assert_eq!(Locale::default().input_number_decrease(), "Decrease");
        assert_eq!(Locale::SimplifiedChinese.input_number_decrease(), "减少");
        assert_eq!(Locale::default().select_loading(), "Loading");
        assert_eq!(Locale::SimplifiedChinese.select_loading(), "加载中");
        assert_eq!(Locale::default().select_no_data(), "No data");
        assert_eq!(Locale::SimplifiedChinese.select_no_data(), "暂无数据");
        assert_eq!(Locale::default().select_no_match(), "No matching data");
        assert_eq!(Locale::SimplifiedChinese.select_no_match(), "无匹配数据");
        assert_eq!(Locale::default().select_clear(), "Clear selection");
        assert_eq!(Locale::SimplifiedChinese.select_clear(), "清空选择");
        assert_eq!(Locale::default().select_placeholder(), "Select");
        assert_eq!(Locale::SimplifiedChinese.select_placeholder(), "请选择");
        assert_eq!(Locale::default().auto_complete_loading(), "Loading");
        assert_eq!(Locale::SimplifiedChinese.auto_complete_loading(), "加载中");
        assert_eq!(Locale::default().color_picker_clear(), "Clear");
        assert_eq!(Locale::SimplifiedChinese.color_picker_clear(), "清空");
        assert_eq!(Locale::default().color_picker_confirm(), "Confirm");
        assert_eq!(Locale::SimplifiedChinese.color_picker_confirm(), "确定");
        assert_eq!(
            Locale::default().color_picker_default_label(),
            "Color picker"
        );
        assert_eq!(
            Locale::SimplifiedChinese.color_picker_default_label(),
            "颜色选择器"
        );
        assert_eq!(Locale::default().time_picker_confirm(), "Confirm");
        assert_eq!(Locale::SimplifiedChinese.time_picker_confirm(), "确定");
        assert_eq!(Locale::default().time_picker_cancel(), "Cancel");
        assert_eq!(Locale::SimplifiedChinese.time_picker_cancel(), "取消");
        assert_eq!(Locale::default().time_picker_placeholder(), "Select time");
        assert_eq!(
            Locale::SimplifiedChinese.time_picker_placeholder(),
            "选择时间"
        );
        assert_eq!(
            Locale::default().time_picker_start_placeholder(),
            "Start time"
        );
        assert_eq!(
            Locale::SimplifiedChinese.time_picker_end_placeholder(),
            "结束时间"
        );
        assert_eq!(Locale::default().time_picker_start_time(), "Start time");
        assert_eq!(Locale::SimplifiedChinese.time_picker_end_time(), "结束时间");
        assert_eq!(Locale::default().date_picker_placeholder(), "Select date");
        assert_eq!(
            Locale::SimplifiedChinese.date_picker_placeholder(),
            "选择日期"
        );
        assert_eq!(Locale::default().date_picker_weekdays()[0], "Su");
        assert_eq!(Locale::SimplifiedChinese.date_picker_weekdays()[0], "日");
        assert_eq!(Locale::default().cascader_placeholder(), "Select");
        assert_eq!(Locale::SimplifiedChinese.cascader_placeholder(), "请选择");
        assert_eq!(Locale::default().tree_select_placeholder(), "Select");
        assert_eq!(
            Locale::SimplifiedChinese.tree_select_placeholder(),
            "请选择"
        );
        assert_eq!(Locale::default().transfer_left_title(), "List");
        assert_eq!(Locale::SimplifiedChinese.transfer_left_title(), "列表");
        assert_eq!(Locale::default().transfer_to_right(), "Move right");
        assert_eq!(Locale::SimplifiedChinese.transfer_to_left(), "向左移动");
        assert_eq!(Locale::default().breadcrumb_label(), "Breadcrumb");
        assert_eq!(Locale::SimplifiedChinese.breadcrumb_label(), "面包屑");
        assert_eq!(Locale::default().dropdown_toggle(), "Toggle dropdown");
        assert_eq!(Locale::SimplifiedChinese.dropdown_toggle(), "切换下拉菜单");
        assert_eq!(Locale::default().tabs_add(), "Add tab");
        assert_eq!(Locale::SimplifiedChinese.tabs_add(), "添加标签页");
        assert_eq!(Locale::default().tabs_close(), "Close tab");
        assert_eq!(Locale::SimplifiedChinese.tabs_close(), "关闭标签页");
        assert_eq!(Locale::default().tabs_scroll_left(), "Scroll tabs left");
        assert_eq!(
            Locale::SimplifiedChinese.tabs_scroll_right(),
            "向右滚动标签页"
        );
        assert_eq!(Locale::default().popconfirm_confirm(), "Confirm");
        assert_eq!(Locale::SimplifiedChinese.popconfirm_confirm(), "确定");
        assert_eq!(Locale::default().popconfirm_cancel(), "Cancel");
        assert_eq!(Locale::SimplifiedChinese.popconfirm_cancel(), "取消");
        assert_eq!(Locale::default().form_submit(), "Submit");
        assert_eq!(Locale::SimplifiedChinese.form_reset(), "重置");
        assert_eq!(Locale::default().form_required(), "{label} is required");
        assert_eq!(
            Locale::SimplifiedChinese.form_min(),
            "{label}至少需要 {min} 个字符"
        );
        assert_eq!(Locale::default().empty_description(), "No data");
        assert_eq!(Locale::SimplifiedChinese.empty_description(), "暂无数据");
    }

    #[test]
    fn fallback_matches_embedded_english() {
        let embedded = serde_yaml_ng::from_str::<Messages>(include_str!("../i18n/en.yml"))
            .expect("embedded English locale parses in tests");
        let fallback = Messages::fallback();
        assert_eq!(fallback.button.loading, embedded.button.loading);
        assert_eq!(fallback.menu.more, embedded.menu.more);
        assert_eq!(
            fallback.navigation.breadcrumb,
            embedded.navigation.breadcrumb
        );
        assert_eq!(
            fallback.navigation.dropdown_toggle,
            embedded.navigation.dropdown_toggle
        );
        assert_eq!(fallback.navigation.tabs_add, embedded.navigation.tabs_add);
        assert_eq!(
            fallback.navigation.tabs_close,
            embedded.navigation.tabs_close
        );
        assert_eq!(fallback.tag.close, embedded.tag.close);
        assert_eq!(fallback.table.copy, embedded.table.copy);
        assert_eq!(fallback.table.copied, embedded.table.copied);
        assert_eq!(
            fallback.input_number.increase,
            embedded.input_number.increase
        );
        assert_eq!(
            fallback.input_number.decrease,
            embedded.input_number.decrease
        );
        assert_eq!(fallback.select.loading, embedded.select.loading);
        assert_eq!(fallback.select.no_data, embedded.select.no_data);
        assert_eq!(fallback.select.no_match, embedded.select.no_match);
        assert_eq!(fallback.select.clear, embedded.select.clear);
        assert_eq!(fallback.select.placeholder, embedded.select.placeholder);
        assert_eq!(
            fallback.auto_complete.loading,
            embedded.auto_complete.loading
        );
        assert_eq!(fallback.color_picker.clear, embedded.color_picker.clear);
        assert_eq!(fallback.color_picker.confirm, embedded.color_picker.confirm);
        assert_eq!(
            fallback.color_picker.default_label,
            embedded.color_picker.default_label
        );
        assert_eq!(fallback.time_picker.confirm, embedded.time_picker.confirm);
        assert_eq!(fallback.time_picker.cancel, embedded.time_picker.cancel);
        assert_eq!(
            fallback.time_picker.placeholder,
            embedded.time_picker.placeholder
        );
        assert_eq!(
            fallback.date_picker.placeholder,
            embedded.date_picker.placeholder
        );
        assert_eq!(fallback.date_picker.weekdays, embedded.date_picker.weekdays);
        assert_eq!(fallback.cascader.placeholder, embedded.cascader.placeholder);
        assert_eq!(
            fallback.tree_select.placeholder,
            embedded.tree_select.placeholder
        );
        assert_eq!(fallback.transfer.left_title, embedded.transfer.left_title);
        assert_eq!(fallback.transfer.right_title, embedded.transfer.right_title);
        assert_eq!(fallback.transfer.to_right, embedded.transfer.to_right);
        assert_eq!(fallback.transfer.to_left, embedded.transfer.to_left);
        assert_eq!(
            fallback.transfer.filter_placeholder,
            embedded.transfer.filter_placeholder
        );
        assert_eq!(fallback.transfer.no_data, embedded.transfer.no_data);
        assert_eq!(fallback.transfer.checked, embedded.transfer.checked);
        assert_eq!(fallback.popconfirm.confirm, embedded.popconfirm.confirm);
        assert_eq!(fallback.popconfirm.cancel, embedded.popconfirm.cancel);
        assert_eq!(fallback.form.submit, embedded.form.submit);
        assert_eq!(fallback.form.reset, embedded.form.reset);
        assert_eq!(fallback.form.required, embedded.form.required);
        assert_eq!(fallback.form.min, embedded.form.min);
        assert_eq!(fallback.form.max, embedded.form.max);
        assert_eq!(fallback.scrollbar.label, embedded.scrollbar.label);
    }
}

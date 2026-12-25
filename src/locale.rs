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
    switch: SwitchMessages,
    navigation: NavigationMessages,
    scrollbar: ScrollbarMessages,
    tag: TagMessages,
    table: TableMessages,
    pagination: PaginationMessages,
    input: InputMessages,
    input_number: InputNumberMessages,
    select: SelectMessages,
    auto_complete: AutoCompleteMessages,
    rate: RateMessages,
    color_picker: ColorPickerMessages,
    time_picker: TimePickerMessages,
    date_picker: DatePickerMessages,
    cascader: CascaderMessages,
    tree_select: TreeSelectMessages,
    tree: TreeMessages,
    transfer: TransferMessages,
    popconfirm: PopconfirmMessages,
    form: FormMessages,
    empty: EmptyMessages,
    avatar: AvatarMessages,
    file_picker: FilePickerMessages,
    badge: BadgeMessages,
    card: CardMessages,
    statistic: StatisticMessages,
    progress: ProgressMessages,
    skeleton: SkeletonMessages,
    timeline: TimelineMessages,
    result: ResultMessages,
    collapse: CollapseMessages,
    image: ImageMessages,
    carousel: CarouselMessages,
    calendar: CalendarMessages,
    tour: TourMessages,
    infinite_scroll: InfiniteScrollMessages,
    titlebar: TitlebarMessages,
    settings_list: SettingsListMessages,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MenuMessages {
    more: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SwitchMessages {
    on: String,
    off: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NavigationMessages {
    breadcrumb: String,
    breadcrumb_current: String,
    dropdown_toggle: String,
    dropdown_actions: String,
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
struct FilePickerMessages {
    open_file: String,
    open_directory: String,
    title_file: String,
    title_directory: String,
    up: String,
    select: String,
    cancel: String,
    empty: String,
    error: String,
    search: String,
    places: String,
    home: String,
    desktop: String,
    documents: String,
    downloads: String,
    pictures: String,
    music: String,
    videos: String,
    computer: String,
    loading: String,
    new_folder: String,
    folder_name: String,
    create: String,
    name_required: String,
    name_invalid: String,
    name_exists: String,
    create_error: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AvatarMessages {
    label: String,
    group_label: String,
    collapsed: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BadgeMessages {
    label: String,
    value: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CardMessages {
    label: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StatisticMessages {
    label: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProgressMessages {
    indeterminate: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SkeletonMessages {
    loading: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TimelineMessages {
    label: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResultMessages {
    label: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CollapseMessages {
    label: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImageMessages {
    label: String,
    error: String,
    preview: String,
    previous: String,
    next: String,
    zoom_in: String,
    zoom_out: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CarouselMessages {
    label: String,
    previous: String,
    next: String,
    indicator: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CalendarMessages {
    label: String,
    previous_month: String,
    next_month: String,
    today: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TourMessages {
    label: String,
    previous: String,
    next: String,
    finish: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InfiniteScrollMessages {
    label: String,
    loading: String,
    finished: String,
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
    pub(crate) resize_column: String,
    pub(crate) move_column: String,
    pub(crate) row_details: String,
    pub(crate) child_rows: String,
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
struct PaginationMessages {
    previous: String,
    next: String,
    page: String,
    page_size: String,
    jump: String,
    go: String,
    total: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InputMessages {
    clear: String,
    show_password: String,
    hide_password: String,
    edit_menu: String,
    cut: String,
    copy: String,
    paste: String,
    select_all: String,
}

#[derive(Deserialize)]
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
struct RateMessages {
    default_label: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ColorPickerMessages {
    system_panel: String,
    eyedropper: String,
    clear: String,
    confirm: String,
    default_label: String,
    saturation: String,
    hue: String,
    alpha: String,
    invalid: String,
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
    hour: String,
    minute: String,
    second: String,
    increase: String,
    decrease: String,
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
struct TreeMessages {
    filter_placeholder: String,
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
struct TitlebarMessages {
    minimize: String,
    maximize: String,
    restore: String,
    close: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SettingsListMessages {
    label: String,
    expand: String,
    collapse: String,
    #[serde(rename = "move")]
    reorder: String,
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
                breadcrumb_current: "Current page".into(),
                dropdown_toggle: "Toggle dropdown".into(),
                dropdown_actions: "Actions".into(),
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
            switch: SwitchMessages {
                on: "On".into(),
                off: "Off".into(),
            },
            tag: TagMessages {
                close: "Close".into(),
            },
            table: TableMessages {
                resize_column: "Resize column".into(),
                move_column: "Move column".into(),
                row_details: "Row details".into(),
                child_rows: "Child rows".into(),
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
            pagination: PaginationMessages {
                previous: "Previous page".into(),
                next: "Next page".into(),
                page: "Page".into(),
                page_size: "Items per page".into(),
                jump: "Go to".into(),
                go: "Go".into(),
                total: "Total {total}".into(),
            },
            input: InputMessages {
                clear: "Clear input".into(),
                show_password: "Show password".into(),
                hide_password: "Hide password".into(),
                edit_menu: "Edit text".into(),
                cut: "Cut".into(),
                copy: "Copy".into(),
                paste: "Paste".into(),
                select_all: "Select All".into(),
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
            rate: RateMessages {
                default_label: "Rating".into(),
            },
            color_picker: ColorPickerMessages {
                system_panel: "System Colors…".into(),
                eyedropper: "Sample Screen Color…".into(),
                clear: "Clear".into(),
                confirm: "Confirm".into(),
                default_label: "Color picker".into(),
                saturation: "Saturation and brightness".into(),
                hue: "Hue".into(),
                alpha: "Opacity".into(),
                invalid: "Enter a valid color".into(),
            },
            time_picker: TimePickerMessages {
                confirm: "Confirm".into(),
                cancel: "Cancel".into(),
                placeholder: "Select time".into(),
                start_placeholder: "Start time".into(),
                end_placeholder: "End time".into(),
                start_time: "Start time".into(),
                end_time: "End time".into(),
                hour: "Hour".into(),
                minute: "Minute".into(),
                second: "Second".into(),
                increase: "Increase".into(),
                decrease: "Decrease".into(),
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
            tree: TreeMessages {
                filter_placeholder: "Filter nodes".into(),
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
            file_picker: FilePickerMessages {
                open_file: "Choose file".into(),
                open_directory: "Choose folder".into(),
                title_file: "Select a file".into(),
                title_directory: "Select a folder".into(),
                up: "Up".into(),
                select: "Select".into(),
                cancel: "Cancel".into(),
                empty: "No matching files".into(),
                error: "Cannot read this folder".into(),
                search: "Search this folder".into(),
                places: "Places".into(),
                home: "Home".into(),
                desktop: "Desktop".into(),
                documents: "Documents".into(),
                downloads: "Downloads".into(),
                pictures: "Pictures".into(),
                music: "Music".into(),
                videos: "Videos".into(),
                computer: "Computer".into(),
                loading: "Loading…".into(),
                new_folder: "New folder".into(),
                folder_name: "Folder name".into(),
                create: "Create".into(),
                name_required: "Enter a folder name".into(),
                name_invalid: "Enter a valid folder name".into(),
                name_exists: "A file or folder with this name already exists".into(),
                create_error: "Cannot create this folder".into(),
            },
            avatar: AvatarMessages {
                label: "Avatar".into(),
                group_label: "Avatar group".into(),
                collapsed: "{count} more avatars".into(),
            },
            badge: BadgeMessages {
                label: "Badge".into(),
                value: "Badge: {value}".into(),
            },
            card: CardMessages {
                label: "Card".into(),
            },
            statistic: StatisticMessages {
                label: "Statistic".into(),
            },
            progress: ProgressMessages {
                indeterminate: "Loading…".into(),
            },
            skeleton: SkeletonMessages {
                loading: "Loading content".into(),
            },
            timeline: TimelineMessages {
                label: "Timeline".into(),
            },
            result: ResultMessages {
                label: "Result".into(),
            },
            collapse: CollapseMessages {
                label: "Collapse".into(),
            },
            image: ImageMessages {
                label: "Image".into(),
                error: "Failed to load image".into(),
                preview: "Image preview".into(),
                previous: "Previous".into(),
                next: "Next".into(),
                zoom_in: "Zoom in".into(),
                zoom_out: "Zoom out".into(),
            },
            carousel: CarouselMessages {
                label: "Carousel".into(),
                previous: "Previous slide".into(),
                next: "Next slide".into(),
                indicator: "Slide {index}".into(),
            },
            calendar: CalendarMessages {
                label: "Calendar".into(),
                previous_month: "Previous month".into(),
                next_month: "Next month".into(),
                today: "Today".into(),
            },
            tour: TourMessages {
                label: "Tour".into(),
                previous: "Previous".into(),
                next: "Next".into(),
                finish: "Finish".into(),
            },
            infinite_scroll: InfiniteScrollMessages {
                label: "Infinite scroll".into(),
                loading: "Loading more…".into(),
                finished: "No more data".into(),
            },
            titlebar: TitlebarMessages {
                minimize: "Minimize window".into(),
                maximize: "Maximize window".into(),
                restore: "Restore window".into(),
                close: "Close window".into(),
            },
            settings_list: SettingsListMessages {
                label: "Settings".into(),
                expand: "Expand {title}".into(),
                collapse: "Collapse {title}".into(),
                reorder: "Reorder {title}".into(),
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

    pub(crate) fn switch_on(self) -> &'static str {
        &self.messages().switch.on
    }

    pub(crate) fn switch_off(self) -> &'static str {
        &self.messages().switch.off
    }
    pub(crate) fn breadcrumb_label(self) -> &'static str {
        &self.messages().navigation.breadcrumb
    }
    pub(crate) fn breadcrumb_current(self) -> &'static str {
        &self.messages().navigation.breadcrumb_current
    }
    pub(crate) fn dropdown_toggle(self) -> &'static str {
        &self.messages().navigation.dropdown_toggle
    }
    pub(crate) fn dropdown_actions(self) -> &'static str {
        &self.messages().navigation.dropdown_actions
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
    pub(crate) fn file_picker_open_file(self) -> &'static str {
        &self.messages().file_picker.open_file
    }
    pub(crate) fn file_picker_open_directory(self) -> &'static str {
        &self.messages().file_picker.open_directory
    }
    pub(crate) fn file_picker_title_file(self) -> &'static str {
        &self.messages().file_picker.title_file
    }
    pub(crate) fn file_picker_title_directory(self) -> &'static str {
        &self.messages().file_picker.title_directory
    }
    pub(crate) fn file_picker_up(self) -> &'static str {
        &self.messages().file_picker.up
    }
    pub(crate) fn file_picker_select(self) -> &'static str {
        &self.messages().file_picker.select
    }
    pub(crate) fn file_picker_cancel(self) -> &'static str {
        &self.messages().file_picker.cancel
    }
    pub(crate) fn file_picker_empty(self) -> &'static str {
        &self.messages().file_picker.empty
    }
    pub(crate) fn file_picker_error(self) -> &'static str {
        &self.messages().file_picker.error
    }
    pub(crate) fn file_picker_search(self) -> &'static str {
        &self.messages().file_picker.search
    }
    pub(crate) fn file_picker_places(self) -> &'static str {
        &self.messages().file_picker.places
    }
    pub(crate) fn file_picker_home(self) -> &'static str {
        &self.messages().file_picker.home
    }
    pub(crate) fn file_picker_desktop(self) -> &'static str {
        &self.messages().file_picker.desktop
    }
    pub(crate) fn file_picker_documents(self) -> &'static str {
        &self.messages().file_picker.documents
    }
    pub(crate) fn file_picker_downloads(self) -> &'static str {
        &self.messages().file_picker.downloads
    }
    pub(crate) fn file_picker_pictures(self) -> &'static str {
        &self.messages().file_picker.pictures
    }
    pub(crate) fn file_picker_music(self) -> &'static str {
        &self.messages().file_picker.music
    }
    pub(crate) fn file_picker_videos(self) -> &'static str {
        &self.messages().file_picker.videos
    }
    pub(crate) fn file_picker_computer(self) -> &'static str {
        &self.messages().file_picker.computer
    }
    pub(crate) fn file_picker_loading(self) -> &'static str {
        &self.messages().file_picker.loading
    }
    pub(crate) fn file_picker_new_folder(self) -> &'static str {
        &self.messages().file_picker.new_folder
    }
    pub(crate) fn file_picker_folder_name(self) -> &'static str {
        &self.messages().file_picker.folder_name
    }
    pub(crate) fn file_picker_create(self) -> &'static str {
        &self.messages().file_picker.create
    }
    pub(crate) fn file_picker_name_required(self) -> &'static str {
        &self.messages().file_picker.name_required
    }
    pub(crate) fn file_picker_name_invalid(self) -> &'static str {
        &self.messages().file_picker.name_invalid
    }
    pub(crate) fn file_picker_name_exists(self) -> &'static str {
        &self.messages().file_picker.name_exists
    }
    pub(crate) fn file_picker_create_error(self) -> &'static str {
        &self.messages().file_picker.create_error
    }
    pub(crate) fn avatar_label(self) -> &'static str {
        &self.messages().avatar.label
    }
    pub(crate) fn avatar_group_label(self) -> &'static str {
        &self.messages().avatar.group_label
    }
    pub(crate) fn avatar_collapsed(self, count: usize) -> String {
        self.messages()
            .avatar
            .collapsed
            .replace("{count}", &count.to_string())
    }
    pub(crate) fn badge_label(self) -> &'static str {
        &self.messages().badge.label
    }
    pub(crate) fn badge_value(self, value: &str) -> String {
        self.messages().badge.value.replace("{value}", value)
    }
    pub(crate) fn card_label(self) -> &'static str {
        &self.messages().card.label
    }
    pub(crate) fn statistic_label(self) -> &'static str {
        &self.messages().statistic.label
    }
    pub(crate) fn progress_indeterminate(self) -> &'static str {
        &self.messages().progress.indeterminate
    }
    pub(crate) fn skeleton_loading(self) -> &'static str {
        &self.messages().skeleton.loading
    }
    pub(crate) fn timeline_label(self) -> &'static str {
        &self.messages().timeline.label
    }
    pub(crate) fn result_label(self) -> &'static str {
        &self.messages().result.label
    }
    pub(crate) fn collapse_label(self) -> &'static str {
        &self.messages().collapse.label
    }
    pub(crate) fn image_label(self) -> &'static str {
        &self.messages().image.label
    }
    pub(crate) fn image_error(self) -> &'static str {
        &self.messages().image.error
    }
    pub(crate) fn image_preview(self) -> &'static str {
        &self.messages().image.preview
    }
    pub(crate) fn image_previous(self) -> &'static str {
        &self.messages().image.previous
    }
    pub(crate) fn image_next(self) -> &'static str {
        &self.messages().image.next
    }
    pub(crate) fn image_zoom_in(self) -> &'static str {
        &self.messages().image.zoom_in
    }
    pub(crate) fn image_zoom_out(self) -> &'static str {
        &self.messages().image.zoom_out
    }
    pub(crate) fn carousel_label(self) -> &'static str {
        &self.messages().carousel.label
    }
    pub(crate) fn carousel_previous(self) -> &'static str {
        &self.messages().carousel.previous
    }
    pub(crate) fn carousel_next(self) -> &'static str {
        &self.messages().carousel.next
    }
    pub(crate) fn carousel_indicator(self, index: usize) -> String {
        self.messages()
            .carousel
            .indicator
            .replace("{index}", &index.to_string())
    }
    pub(crate) fn calendar_label(self) -> &'static str {
        &self.messages().calendar.label
    }
    pub(crate) fn calendar_previous_month(self) -> &'static str {
        &self.messages().calendar.previous_month
    }
    pub(crate) fn calendar_next_month(self) -> &'static str {
        &self.messages().calendar.next_month
    }
    pub(crate) fn calendar_today(self) -> &'static str {
        &self.messages().calendar.today
    }
    pub(crate) fn tour_label(self) -> &'static str {
        &self.messages().tour.label
    }
    pub(crate) fn tour_previous(self) -> &'static str {
        &self.messages().tour.previous
    }
    pub(crate) fn tour_next(self) -> &'static str {
        &self.messages().tour.next
    }
    pub(crate) fn tour_finish(self) -> &'static str {
        &self.messages().tour.finish
    }
    pub(crate) fn infinite_scroll_label(self) -> &'static str {
        &self.messages().infinite_scroll.label
    }
    pub(crate) fn infinite_scroll_loading(self) -> &'static str {
        &self.messages().infinite_scroll.loading
    }
    pub(crate) fn infinite_scroll_finished(self) -> &'static str {
        &self.messages().infinite_scroll.finished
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
    pub(crate) fn pagination_previous(self) -> &'static str {
        &self.messages().pagination.previous
    }
    pub(crate) fn pagination_next(self) -> &'static str {
        &self.messages().pagination.next
    }
    pub(crate) fn pagination_page(self) -> &'static str {
        &self.messages().pagination.page
    }
    pub(crate) fn pagination_page_size(self) -> &'static str {
        &self.messages().pagination.page_size
    }
    pub(crate) fn pagination_jump(self) -> &'static str {
        &self.messages().pagination.jump
    }
    pub(crate) fn pagination_go(self) -> &'static str {
        &self.messages().pagination.go
    }
    pub(crate) fn pagination_total(self, total: usize) -> String {
        self.messages()
            .pagination
            .total
            .replace("{total}", &total.to_string())
    }
    pub(crate) fn input_clear(self) -> &'static str {
        &self.messages().input.clear
    }
    pub(crate) fn input_show_password(self) -> &'static str {
        &self.messages().input.show_password
    }
    pub(crate) fn input_edit_menu(self) -> (&'static str, [&'static str; 4]) {
        let input = &self.messages().input;
        (
            &input.edit_menu,
            [&input.cut, &input.copy, &input.paste, &input.select_all],
        )
    }
    pub(crate) fn input_hide_password(self) -> &'static str {
        &self.messages().input.hide_password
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
    pub(crate) fn color_picker_sources(self) -> (&'static str, &'static str) {
        let picker = &self.messages().color_picker;
        (&picker.system_panel, &picker.eyedropper)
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
    pub(crate) fn rate_default_label(self) -> &'static str {
        &self.messages().rate.default_label
    }
    pub(crate) fn color_picker_saturation(self) -> &'static str {
        &self.messages().color_picker.saturation
    }
    pub(crate) fn color_picker_hue(self) -> &'static str {
        &self.messages().color_picker.hue
    }
    pub(crate) fn color_picker_alpha(self) -> &'static str {
        &self.messages().color_picker.alpha
    }
    pub(crate) fn color_picker_invalid(self) -> &'static str {
        &self.messages().color_picker.invalid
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
    pub(crate) fn time_step_labels(self) -> ([&'static str; 3], [&'static str; 2]) {
        let labels = &self.messages().time_picker;
        (
            [&labels.hour, &labels.minute, &labels.second],
            [&labels.increase, &labels.decrease],
        )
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
    pub(crate) fn tree_filter_placeholder(self) -> &'static str {
        &self.messages().tree.filter_placeholder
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
    pub(crate) fn titlebar_minimize(self) -> &'static str {
        &self.messages().titlebar.minimize
    }
    pub(crate) fn titlebar_maximize(self) -> &'static str {
        &self.messages().titlebar.maximize
    }
    pub(crate) fn titlebar_restore(self) -> &'static str {
        &self.messages().titlebar.restore
    }
    pub(crate) fn titlebar_close(self) -> &'static str {
        &self.messages().titlebar.close
    }
    pub(crate) fn settings_list_label(self) -> &'static str {
        &self.messages().settings_list.label
    }
    pub(crate) fn settings_list_expand(self, title: &str) -> String {
        self.messages()
            .settings_list
            .expand
            .replace("{title}", title)
    }
    pub(crate) fn settings_list_collapse(self, title: &str) -> String {
        self.messages()
            .settings_list
            .collapse
            .replace("{title}", title)
    }
    pub(crate) fn settings_list_move(self, title: &str) -> String {
        self.messages()
            .settings_list
            .reorder
            .replace("{title}", title)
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
        assert_eq!(Locale::default().switch_on(), "On");
        assert_eq!(Locale::SimplifiedChinese.switch_on(), "开");
        assert_eq!(Locale::default().switch_off(), "Off");
        assert_eq!(Locale::SimplifiedChinese.switch_off(), "关");
        assert_eq!(Locale::default().file_picker_new_folder(), "New folder");
        assert_eq!(
            Locale::SimplifiedChinese.file_picker_new_folder(),
            "新建目录"
        );
        assert_eq!(Locale::default().file_picker_folder_name(), "Folder name");
        assert_eq!(
            Locale::SimplifiedChinese.file_picker_folder_name(),
            "目录名称"
        );
        assert_eq!(Locale::default().file_picker_create(), "Create");
        assert_eq!(Locale::SimplifiedChinese.file_picker_create(), "创建");
        assert_eq!(
            Locale::default().file_picker_name_required(),
            "Enter a folder name"
        );
        assert_eq!(
            Locale::SimplifiedChinese.file_picker_name_required(),
            "请输入目录名称"
        );
        assert_eq!(
            Locale::default().file_picker_name_invalid(),
            "Enter a valid folder name"
        );
        assert_eq!(
            Locale::SimplifiedChinese.file_picker_name_invalid(),
            "请输入有效的目录名称"
        );
        assert_eq!(
            Locale::default().file_picker_name_exists(),
            "A file or folder with this name already exists"
        );
        assert_eq!(
            Locale::SimplifiedChinese.file_picker_name_exists(),
            "同名文件或目录已存在"
        );
        assert_eq!(
            Locale::default().file_picker_create_error(),
            "Cannot create this folder"
        );
        assert_eq!(
            Locale::SimplifiedChinese.file_picker_create_error(),
            "无法创建该目录"
        );
        assert_eq!(Locale::default().tag_close(), "Close");
        assert_eq!(Locale::SimplifiedChinese.tag_close(), "关闭");
        assert_eq!(Locale::default().scrollbar_label(), "Scrollable area");
        assert_eq!(Locale::SimplifiedChinese.scrollbar_label(), "可滚动区域");
        assert_eq!(Locale::default().table_copy(), "Copy as markdown");
        assert_eq!(Locale::SimplifiedChinese.table_copy(), "复制为 Markdown");
        assert_eq!(Locale::default().table_copied(), "Copied");
        assert_eq!(Locale::SimplifiedChinese.table_copied(), "复制成功");
        assert_eq!(Locale::default().pagination_previous(), "Previous page");
        assert_eq!(Locale::SimplifiedChinese.pagination_previous(), "上一页");
        assert_eq!(Locale::default().pagination_next(), "Next page");
        assert_eq!(Locale::SimplifiedChinese.pagination_next(), "下一页");
        assert_eq!(Locale::default().pagination_page(), "Page");
        assert_eq!(Locale::SimplifiedChinese.pagination_page(), "页");
        assert_eq!(Locale::default().pagination_page_size(), "Items per page");
        assert_eq!(Locale::SimplifiedChinese.pagination_page_size(), "每页条数");
        assert_eq!(Locale::default().pagination_jump(), "Go to");
        assert_eq!(Locale::SimplifiedChinese.pagination_jump(), "前往");
        assert_eq!(Locale::default().pagination_go(), "Go");
        assert_eq!(Locale::SimplifiedChinese.pagination_go(), "跳转");
        assert_eq!(Locale::default().pagination_total(42), "Total 42");
        assert_eq!(Locale::SimplifiedChinese.pagination_total(42), "共 42 条");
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
        assert_eq!(Locale::default().rate_default_label(), "Rating");
        assert_eq!(Locale::SimplifiedChinese.rate_default_label(), "评分");
        assert_eq!(
            Locale::default().color_picker_saturation(),
            "Saturation and brightness"
        );
        assert_eq!(
            Locale::SimplifiedChinese.color_picker_saturation(),
            "饱和度与亮度"
        );
        assert_eq!(Locale::default().color_picker_hue(), "Hue");
        assert_eq!(Locale::SimplifiedChinese.color_picker_hue(), "色相");
        assert_eq!(Locale::default().color_picker_alpha(), "Opacity");
        assert_eq!(Locale::SimplifiedChinese.color_picker_alpha(), "不透明度");
        assert_eq!(
            Locale::default().color_picker_invalid(),
            "Enter a valid color"
        );
        assert_eq!(
            Locale::SimplifiedChinese.color_picker_invalid(),
            "请输入有效的颜色"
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
        assert_eq!(Locale::default().tree_filter_placeholder(), "Filter nodes");
        assert_eq!(
            Locale::SimplifiedChinese.tree_filter_placeholder(),
            "筛选节点"
        );
        assert_eq!(Locale::default().transfer_left_title(), "List");
        assert_eq!(Locale::SimplifiedChinese.transfer_left_title(), "列表");
        assert_eq!(Locale::default().transfer_to_right(), "Move right");
        assert_eq!(Locale::SimplifiedChinese.transfer_to_left(), "向左移动");
        assert_eq!(Locale::default().breadcrumb_label(), "Breadcrumb");
        assert_eq!(Locale::SimplifiedChinese.breadcrumb_label(), "面包屑");
        assert_eq!(Locale::default().dropdown_toggle(), "Toggle dropdown");
        assert_eq!(Locale::SimplifiedChinese.dropdown_toggle(), "切换下拉菜单");
        assert_eq!(Locale::default().dropdown_actions(), "Actions");
        assert_eq!(Locale::SimplifiedChinese.dropdown_actions(), "操作");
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
        assert_eq!(Locale::default().titlebar_close(), "Close window");
        assert_eq!(Locale::SimplifiedChinese.titlebar_close(), "关闭窗口");
        assert_eq!(Locale::default().settings_list_label(), "Settings");
        assert_eq!(Locale::SimplifiedChinese.settings_list_label(), "设置");
        assert_eq!(
            Locale::default().settings_list_expand("Theme"),
            "Expand Theme"
        );
        assert_eq!(
            Locale::SimplifiedChinese.settings_list_collapse("主题"),
            "收起主题"
        );
        assert_eq!(
            Locale::default().settings_list_move("Theme"),
            "Reorder Theme"
        );
        assert_eq!(
            Locale::SimplifiedChinese.settings_list_move("主题"),
            "调整主题的顺序"
        );
        assert_eq!(Locale::default().form_submit(), "Submit");
        assert_eq!(Locale::SimplifiedChinese.form_reset(), "重置");
        assert_eq!(Locale::default().form_required(), "{label} is required");
        assert_eq!(
            Locale::SimplifiedChinese.form_min(),
            "{label}至少需要 {min} 个字符"
        );
        assert_eq!(Locale::default().empty_description(), "No data");
        assert_eq!(Locale::SimplifiedChinese.empty_description(), "暂无数据");
        assert_eq!(Locale::default().avatar_label(), "Avatar");
        assert_eq!(Locale::SimplifiedChinese.avatar_label(), "头像");
        assert_eq!(Locale::default().avatar_group_label(), "Avatar group");
        assert_eq!(Locale::SimplifiedChinese.avatar_group_label(), "头像组");
        assert_eq!(Locale::default().avatar_collapsed(3), "3 more avatars");
        assert_eq!(
            Locale::SimplifiedChinese.avatar_collapsed(3),
            "另有 3 个头像"
        );
        assert_eq!(Locale::default().badge_label(), "Badge");
        assert_eq!(Locale::SimplifiedChinese.badge_label(), "徽标");
        assert_eq!(Locale::default().badge_value("12"), "Badge: 12");
        assert_eq!(Locale::SimplifiedChinese.badge_value("12"), "徽标：12");
        assert_eq!(Locale::default().card_label(), "Card");
        assert_eq!(Locale::SimplifiedChinese.card_label(), "卡片");
        assert_eq!(Locale::default().statistic_label(), "Statistic");
        assert_eq!(Locale::SimplifiedChinese.statistic_label(), "统计值");
        assert_eq!(Locale::default().progress_indeterminate(), "Loading…");
        assert_eq!(
            Locale::SimplifiedChinese.progress_indeterminate(),
            "加载中…"
        );
        assert_eq!(Locale::default().skeleton_loading(), "Loading content");
        assert_eq!(Locale::SimplifiedChinese.skeleton_loading(), "正在加载内容");
        assert_eq!(Locale::default().timeline_label(), "Timeline");
        assert_eq!(Locale::SimplifiedChinese.timeline_label(), "时间线");
        assert_eq!(Locale::default().result_label(), "Result");
        assert_eq!(Locale::SimplifiedChinese.result_label(), "结果");
        assert_eq!(Locale::default().collapse_label(), "Collapse");
        assert_eq!(Locale::SimplifiedChinese.collapse_label(), "折叠面板");
        assert_eq!(Locale::default().image_label(), "Image");
        assert_eq!(Locale::SimplifiedChinese.image_label(), "图像");
        assert_eq!(Locale::default().image_error(), "Failed to load image");
        assert_eq!(Locale::SimplifiedChinese.image_error(), "图像加载失败");
        assert_eq!(Locale::default().image_preview(), "Image preview");
        assert_eq!(Locale::SimplifiedChinese.image_preview(), "图像预览");
        assert_eq!(Locale::default().image_previous(), "Previous");
        assert_eq!(Locale::SimplifiedChinese.image_previous(), "上一张");
        assert_eq!(Locale::default().image_next(), "Next");
        assert_eq!(Locale::SimplifiedChinese.image_next(), "下一张");
        assert_eq!(Locale::default().image_zoom_in(), "Zoom in");
        assert_eq!(Locale::SimplifiedChinese.image_zoom_in(), "放大");
        assert_eq!(Locale::default().image_zoom_out(), "Zoom out");
        assert_eq!(Locale::SimplifiedChinese.image_zoom_out(), "缩小");
        assert_eq!(Locale::default().carousel_label(), "Carousel");
        assert_eq!(Locale::SimplifiedChinese.carousel_label(), "轮播图");
        assert_eq!(Locale::default().carousel_previous(), "Previous slide");
        assert_eq!(Locale::SimplifiedChinese.carousel_previous(), "上一张");
        assert_eq!(Locale::default().carousel_next(), "Next slide");
        assert_eq!(Locale::SimplifiedChinese.carousel_next(), "下一张");
        assert_eq!(Locale::default().carousel_indicator(2), "Slide 2");
        assert_eq!(Locale::SimplifiedChinese.carousel_indicator(2), "第 2 张");
        assert_eq!(Locale::default().calendar_label(), "Calendar");
        assert_eq!(Locale::SimplifiedChinese.calendar_label(), "日历");
        assert_eq!(
            Locale::default().calendar_previous_month(),
            "Previous month"
        );
        assert_eq!(
            Locale::SimplifiedChinese.calendar_previous_month(),
            "上个月"
        );
        assert_eq!(Locale::default().calendar_next_month(), "Next month");
        assert_eq!(Locale::SimplifiedChinese.calendar_next_month(), "下个月");
        assert_eq!(Locale::default().calendar_today(), "Today");
        assert_eq!(Locale::SimplifiedChinese.calendar_today(), "今天");
        assert_eq!(Locale::default().tour_label(), "Tour");
        assert_eq!(Locale::SimplifiedChinese.tour_label(), "引导");
        assert_eq!(Locale::default().tour_previous(), "Previous");
        assert_eq!(Locale::SimplifiedChinese.tour_previous(), "上一步");
        assert_eq!(Locale::default().tour_next(), "Next");
        assert_eq!(Locale::SimplifiedChinese.tour_next(), "下一步");
        assert_eq!(Locale::default().tour_finish(), "Finish");
        assert_eq!(Locale::SimplifiedChinese.tour_finish(), "完成");
        assert_eq!(Locale::default().infinite_scroll_label(), "Infinite scroll");
        assert_eq!(
            Locale::SimplifiedChinese.infinite_scroll_label(),
            "无限滚动"
        );
        assert_eq!(Locale::default().infinite_scroll_loading(), "Loading more…");
        assert_eq!(
            Locale::SimplifiedChinese.infinite_scroll_loading(),
            "正在加载更多…"
        );
        assert_eq!(Locale::default().infinite_scroll_finished(), "No more data");
        assert_eq!(
            Locale::SimplifiedChinese.infinite_scroll_finished(),
            "没有更多数据了"
        );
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
        assert_eq!(
            fallback.navigation.dropdown_actions,
            embedded.navigation.dropdown_actions
        );
        assert_eq!(fallback.navigation.tabs_add, embedded.navigation.tabs_add);
        assert_eq!(
            fallback.navigation.tabs_close,
            embedded.navigation.tabs_close
        );
        assert_eq!(fallback.tag.close, embedded.tag.close);
        assert_eq!(fallback.avatar.label, embedded.avatar.label);
        assert_eq!(fallback.avatar.group_label, embedded.avatar.group_label);
        assert_eq!(fallback.avatar.collapsed, embedded.avatar.collapsed);
        assert_eq!(fallback.badge.label, embedded.badge.label);
        assert_eq!(fallback.badge.value, embedded.badge.value);
        assert_eq!(fallback.card.label, embedded.card.label);
        assert_eq!(fallback.statistic.label, embedded.statistic.label);
        assert_eq!(
            fallback.progress.indeterminate,
            embedded.progress.indeterminate
        );
        assert_eq!(fallback.skeleton.loading, embedded.skeleton.loading);
        assert_eq!(fallback.timeline.label, embedded.timeline.label);
        assert_eq!(fallback.result.label, embedded.result.label);
        assert_eq!(fallback.collapse.label, embedded.collapse.label);
        assert_eq!(fallback.image.label, embedded.image.label);
        assert_eq!(fallback.image.error, embedded.image.error);
        assert_eq!(fallback.image.preview, embedded.image.preview);
        assert_eq!(fallback.image.previous, embedded.image.previous);
        assert_eq!(fallback.image.next, embedded.image.next);
        assert_eq!(fallback.image.zoom_in, embedded.image.zoom_in);
        assert_eq!(fallback.image.zoom_out, embedded.image.zoom_out);
        assert_eq!(fallback.carousel.label, embedded.carousel.label);
        assert_eq!(fallback.carousel.previous, embedded.carousel.previous);
        assert_eq!(fallback.carousel.next, embedded.carousel.next);
        assert_eq!(fallback.carousel.indicator, embedded.carousel.indicator);
        assert_eq!(fallback.calendar.label, embedded.calendar.label);
        assert_eq!(
            fallback.calendar.previous_month,
            embedded.calendar.previous_month
        );
        assert_eq!(fallback.calendar.next_month, embedded.calendar.next_month);
        assert_eq!(fallback.calendar.today, embedded.calendar.today);
        assert_eq!(fallback.tour.label, embedded.tour.label);
        assert_eq!(fallback.tour.previous, embedded.tour.previous);
        assert_eq!(fallback.tour.next, embedded.tour.next);
        assert_eq!(fallback.tour.finish, embedded.tour.finish);
        assert_eq!(
            fallback.infinite_scroll.label,
            embedded.infinite_scroll.label
        );
        assert_eq!(
            fallback.infinite_scroll.loading,
            embedded.infinite_scroll.loading
        );
        assert_eq!(
            fallback.infinite_scroll.finished,
            embedded.infinite_scroll.finished
        );
        assert_eq!(fallback.table.copy, embedded.table.copy);
        assert_eq!(fallback.table.copied, embedded.table.copied);
        assert_eq!(fallback.pagination.previous, embedded.pagination.previous);
        assert_eq!(fallback.pagination.next, embedded.pagination.next);
        assert_eq!(fallback.pagination.page, embedded.pagination.page);
        assert_eq!(fallback.pagination.page_size, embedded.pagination.page_size);
        assert_eq!(fallback.pagination.jump, embedded.pagination.jump);
        assert_eq!(fallback.pagination.go, embedded.pagination.go);
        assert_eq!(fallback.pagination.total, embedded.pagination.total);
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
        assert_eq!(
            fallback.tree.filter_placeholder,
            embedded.tree.filter_placeholder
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
        assert_eq!(fallback.settings_list.label, embedded.settings_list.label);
        assert_eq!(fallback.settings_list.expand, embedded.settings_list.expand);
        assert_eq!(
            fallback.settings_list.collapse,
            embedded.settings_list.collapse
        );
        assert_eq!(
            fallback.settings_list.reorder,
            embedded.settings_list.reorder
        );
        assert_eq!(fallback.switch.on, embedded.switch.on);
        assert_eq!(fallback.switch.off, embedded.switch.off);
        assert_eq!(
            fallback.file_picker.new_folder,
            embedded.file_picker.new_folder
        );
        assert_eq!(
            fallback.file_picker.folder_name,
            embedded.file_picker.folder_name
        );
        assert_eq!(fallback.file_picker.create, embedded.file_picker.create);
        assert_eq!(
            fallback.file_picker.name_required,
            embedded.file_picker.name_required
        );
        assert_eq!(
            fallback.file_picker.name_invalid,
            embedded.file_picker.name_invalid
        );
        assert_eq!(
            fallback.file_picker.name_exists,
            embedded.file_picker.name_exists
        );
        assert_eq!(
            fallback.file_picker.create_error,
            embedded.file_picker.create_error
        );
        assert_eq!(fallback.scrollbar.label, embedded.scrollbar.label);
    }
}

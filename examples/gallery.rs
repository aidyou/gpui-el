use std::{borrow::Cow, collections::HashSet};

use gpui::{
    AnyElement, App, AppContext, Bounds, Context, Div, Entity, FocusHandle, IntoElement,
    KeyBinding, KeyDownEvent, MouseButton, Render, ResizeEdge, Stateful, TitlebarOptions, Window,
    WindowAppearance, WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowOptions,
    div, prelude::*, px, rgb, size,
};
use gpui_el::{
    Direction, Locale, MenuEvent, MenuMode, MenuTrigger, MessageState, NotificationState,
    PlatformPreset, Theme, el_container, el_icon, el_init, el_input, el_menu, el_menu_item,
    el_scrollbar, el_splitter, el_splitter_panel, el_sub_menu, el_tag, el_text, el_window_frame,
    tokens,
};

#[path = "gallery/api.rs"]
mod api;
#[path = "gallery/catalog.rs"]
mod catalog;
#[path = "gallery/copy.rs"]
mod copy;
#[path = "gallery/demo.rs"]
mod demo;
#[path = "gallery/icon_grid.rs"]
mod icon_grid;
#[path = "gallery/pages/mod.rs"]
mod pages;
#[cfg(test)]
#[path = "gallery/perf.rs"]
mod perf;
#[path = "gallery/row.rs"]
mod row;
#[path = "gallery/search.rs"]
mod search;
#[path = "gallery/syntax.rs"]
mod syntax;
#[path = "gallery/titlebar.rs"]
mod titlebar;

use copy::{Copy, strings};

mod command_palette {
    use gpui::actions;

    actions!(command_palette, [Open]);
}

/// Dark window chrome used by the gallery.
pub(crate) mod dark_shell {
    pub const BACKGROUND: u32 = 0x202122;
    pub const SIDEBAR: u32 = 0x242426;
    pub const TITLEBAR: u32 = 0x21221e;
    pub const TITLEBAR_BORDER: u32 = 0x111111;
    pub const HOVER: u32 = 0x2e2f2c;
    pub const ACTIVE: u32 = 0x2f3234;
    pub const FOREGROUND: u32 = 0xe2e2e2;
    pub const MUTED: u32 = 0x848586;
    pub const ACCENT: u32 = 0x41b555;
}

#[derive(Default)]
struct Gallery {
    dark: bool,
    high_contrast: bool,
    reduced_motion: bool,
    platform: PlatformPreset,
    page: Page,
    expanded: HashSet<&'static str>,
    empty_retried: bool,
    button: pages::button::State,
    auto_complete: pages::auto_complete::State,
    capsule: pages::capsule::State,
    cascader: pages::cascader::State,
    select: pages::select::State,
    icon: pages::icon::State,
    link: pages::link::State,
    loading: pages::loading::State,
    component_search: String,
    command_palette_open: bool,
    command_selected: usize,
    focus: Option<FocusHandle>,
    dialog: pages::dialog::State,
    drawer: pages::drawer::State,
    message: Option<Entity<MessageState>>,
    notification: Option<Entity<NotificationState>>,
    menu: pages::menu::State,
    scrollbar: pages::scrollbar::State,
    splitter: pages::splitter::State,
    tag: pages::tag::State,
    infinite_scroll: pages::infinite_scroll::State,
    switch: pages::switch::State,
    checkbox: pages::checkbox::State,
    color_picker: pages::color_picker::State,
    time_picker: pages::time_picker::State,
    date_picker: pages::date_picker::State,
    tree: pages::tree::State,
    tree_select: pages::tree_select::State,
    message_box: pages::message_box::State,
    popconfirm: pages::popconfirm::State,
    popover: pages::popover::State,
    tour: pages::tour::State,
    scenario: pages::scenario::State,
    transfer: pages::transfer::State,
    form: pages::form::State,
    file_picker: pages::file_picker::State,
    radio: pages::radio::State,
    rate: pages::rate::State,
    slider: pages::slider::State,
    input: pages::input::State,
    input_number: pages::input_number::State,
    pagination: pages::pagination::State,
    settings_list: pages::settings_list::State,
    skeleton: pages::skeleton::State,
    tabs: pages::tabs::State,
}

impl Gallery {
    fn apply_theme(&self, cx: &mut App) {
        let mut theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        }
        .preset(self.platform);
        theme.high_contrast = self.high_contrast;
        theme.reduced_motion = self.reduced_motion;
        theme.set(cx);
    }

    fn command_results(&self, s: &'static Copy) -> Vec<Page> {
        search_pages(self.component_search.trim(), s)
    }

    fn open_command_palette(&mut self, cx: &mut Context<Self>) {
        self.component_search.clear();
        self.command_selected = 0;
        self.command_palette_open = true;
        cx.notify();
    }

    fn close_command_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.command_palette_open = false;
        self.command_selected = 0;
        if let Some(focus) = self.focus.clone() {
            window.focus(&focus, cx);
        }
        cx.notify();
    }

    fn select_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.page = page;
        self.command_palette_open = false;
        self.component_search.clear();
        self.command_selected = 0;
        if let Some(focus) = self.focus.clone() {
            window.focus(&focus, cx);
        }
        cx.notify();
    }

    fn move_command_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let results = self.command_results(strings(Locale::current(cx)));
        if results.is_empty() {
            self.command_selected = 0;
            cx.notify();
            return;
        }
        let last = results.len() - 1;
        let current = self.command_selected.min(last);
        self.command_selected = if delta < 0 {
            current.saturating_sub(delta.unsigned_abs())
        } else {
            (current + delta as usize).min(last)
        };
        cx.notify();
    }

    fn confirm_command_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let results = self.command_results(strings(Locale::current(cx)));
        if let Some(page) = results.get(self.command_selected).copied() {
            self.select_page(page, window, cx);
        }
    }
}

/// Catalog icons: thin Element Plus outlines of comparable ink weight, so the
/// group rows read as one family instead of mixing solid and line glyphs.
mod nav_icon {
    pub const INIT: &str = "guide";
    pub const BASICS: &str = "collection";
    pub const ANIMATION: &str = "loading";
    pub const DATA: &str = "pie-chart";
    pub const NAVIGATION: &str = "compass";
    pub const FEEDBACK: &str = "chat-line-round";
    pub const FORM: &str = "edit-pen";
}

/// Pin the navigation to the gallery's embedded icon pack.
fn nav_glyph(name: &'static str) -> gpui_el::Icon {
    catalog::icon(name)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Button,
    Calendar,
    Icon,
    Init,
    Container,
    Empty,
    Layout,
    Link,
    Text,
    Marquee,
    Scrollbar,
    Splitter,
    Space,
    Avatar,
    Badge,
    Card,
    SettingsList,
    Carousel,
    Statistic,
    Chart,
    Skeleton,
    Timeline,
    Tour,
    Result,
    Collapse,
    Image,
    InfiniteScroll,
    Table,
    Tag,
    Menu,
    TitleBar,
    Breadcrumb,
    Dropdown,
    Pagination,
    Steps,
    Tabs,
    Loading,
    Alert,
    Dialog,
    Drawer,
    Message,
    Notification,
    Tooltip,
    Popover,
    Popconfirm,
    Progress,
    Switch,
    Checkbox,
    Radio,
    Rate,
    Slider,
    Input,
    InputNumber,
    Capsule,
    Select,
    AutoComplete,
    ColorPicker,
    TimePicker,
    DatePicker,
    Cascader,
    Tree,
    TreeSelect,
    Transfer,
    MessageBox,
    Form,
    FilePicker,
    ScenarioForm,
    ScenarioTable,
}

impl Page {
    const ANIMATION: [Self; 5] = [
        Self::Loading,
        Self::Skeleton,
        Self::Progress,
        Self::Carousel,
        Self::Marquee,
    ];

    const ALL: [Self; 68] = [
        Self::Init,
        Self::Button,
        Self::Calendar,
        Self::Icon,
        Self::Container,
        Self::Empty,
        Self::Layout,
        Self::Link,
        Self::Text,
        Self::Marquee,
        Self::Scrollbar,
        Self::Splitter,
        Self::Space,
        Self::Avatar,
        Self::Badge,
        Self::Card,
        Self::SettingsList,
        Self::Carousel,
        Self::Statistic,
        Self::Chart,
        Self::Skeleton,
        Self::Timeline,
        Self::Tour,
        Self::Result,
        Self::Collapse,
        Self::Image,
        Self::InfiniteScroll,
        Self::Table,
        Self::Tag,
        Self::Menu,
        Self::TitleBar,
        Self::Breadcrumb,
        Self::Dropdown,
        Self::Pagination,
        Self::Steps,
        Self::Tabs,
        Self::Loading,
        Self::Alert,
        Self::Dialog,
        Self::Drawer,
        Self::Message,
        Self::Notification,
        Self::Tooltip,
        Self::Popover,
        Self::Popconfirm,
        Self::Progress,
        Self::Switch,
        Self::Checkbox,
        Self::Radio,
        Self::Rate,
        Self::Slider,
        Self::Input,
        Self::InputNumber,
        Self::Capsule,
        Self::Select,
        Self::AutoComplete,
        Self::ColorPicker,
        Self::TimePicker,
        Self::DatePicker,
        Self::Cascader,
        Self::Tree,
        Self::TreeSelect,
        Self::Transfer,
        Self::MessageBox,
        Self::Form,
        Self::FilePicker,
        Self::ScenarioForm,
        Self::ScenarioTable,
    ];

    fn description(self, s: &'static Copy) -> &'static str {
        match self {
            Self::Button => &s.button_intro,
            Self::Calendar => &s.calendar_intro,
            Self::Icon => &s.icon_intro,
            Self::Init => &s.init_intro,
            Self::Container => &s.container_intro,
            Self::Empty => &s.empty_intro,
            Self::Layout => &s.layout_intro,
            Self::Link => &s.link_intro,
            Self::Text => &s.text_intro,
            Self::Marquee => &s.marquee_intro,
            Self::Scrollbar => &s.scrollbar_intro,
            Self::Splitter => &s.splitter_intro,
            Self::Space => &s.space_intro,
            Self::Avatar => &s.avatar_intro,
            Self::Badge => &s.badge_intro,
            Self::Card => &s.card_intro,
            Self::SettingsList => &s.settings_list_intro,
            Self::Carousel => &s.carousel_intro,
            Self::Statistic => &s.statistic_intro,
            Self::Chart => &s.chart_intro,
            Self::Skeleton => &s.skeleton_intro,
            Self::Timeline => &s.timeline_intro,
            Self::Tour => &s.tour_intro,
            Self::Result => &s.result_intro,
            Self::Collapse => &s.collapse_intro,
            Self::Image => &s.image_intro,
            Self::InfiniteScroll => &s.infinite_scroll_intro,
            Self::Table => &s.table_intro,
            Self::Tag => &s.tag_intro,
            Self::Menu => &s.menu_intro,
            Self::TitleBar => &s.titlebar_intro,
            Self::Breadcrumb => &s.breadcrumb_intro,
            Self::Dropdown => &s.dropdown_intro,
            Self::Pagination => &s.pagination_intro,
            Self::Steps => &s.steps_intro,
            Self::Tabs => &s.tabs_intro,
            Self::Loading => &s.loading_intro,
            Self::Alert => &s.alert_intro,
            Self::Dialog => &s.dialog_intro,
            Self::Drawer => &s.drawer_intro,
            Self::Message => &s.message_intro,
            Self::Notification => &s.notification_intro,
            Self::Tooltip => &s.tooltip_intro,
            Self::Popover => &s.popover_intro,
            Self::Popconfirm => &s.popconfirm_intro,
            Self::Progress => &s.progress_intro,
            Self::Switch => &s.switch_intro,
            Self::Checkbox => &s.checkbox_intro,
            Self::Radio => &s.radio_intro,
            Self::Rate => &s.rate_intro,
            Self::Slider => &s.slider_intro,
            Self::Input => &s.input_intro,
            Self::InputNumber => &s.input_number_intro,
            Self::Capsule => &s.capsule_intro,
            Self::Select => &s.select_intro,
            Self::AutoComplete => &s.auto_complete_intro,
            Self::ColorPicker => &s.color_picker_intro,
            Self::TimePicker => &s.time_picker_intro,
            Self::DatePicker => &s.date_picker_intro,
            Self::Cascader => &s.cascader_intro,
            Self::Tree => &s.tree_intro,
            Self::MessageBox => &s.message_box_intro,
            Self::ScenarioForm => &s.scenario_form_intro,
            Self::ScenarioTable => &s.scenario_table_intro,
            Self::TreeSelect => &s.tree_select_intro,
            Self::Transfer => &s.transfer_intro,
            Self::Form => &s.form_intro,
            Self::FilePicker => &s.file_picker_intro,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Calendar => "calendar",
            Self::Icon => "icon",
            Self::Init => "init",
            Self::Container => "container",
            Self::Empty => "empty",
            Self::Layout => "layout",
            Self::Link => "link",
            Self::Text => "text",
            Self::Marquee => "marquee",
            Self::Scrollbar => "scrollbar",
            Self::Splitter => "splitter",
            Self::Space => "space",
            Self::Avatar => "avatar",
            Self::Badge => "badge",
            Self::Card => "card",
            Self::SettingsList => "settings-list",
            Self::Carousel => "carousel",
            Self::Statistic => "statistic",
            Self::Chart => "chart",
            Self::Skeleton => "skeleton",
            Self::Timeline => "timeline",
            Self::Tour => "tour",
            Self::Result => "result",
            Self::Collapse => "collapse",
            Self::Image => "image",
            Self::InfiniteScroll => "infinite-scroll",
            Self::Table => "table",
            Self::Tag => "tag",
            Self::Menu => "menu",
            Self::TitleBar => "titlebar",
            Self::Breadcrumb => "breadcrumb",
            Self::Dropdown => "dropdown",
            Self::Pagination => "pagination",
            Self::Steps => "steps",
            Self::Tabs => "tabs",
            Self::Loading => "loading",
            Self::Alert => "alert",
            Self::Dialog => "dialog",
            Self::Drawer => "drawer",
            Self::Message => "message",
            Self::Notification => "notification",
            Self::Tooltip => "tooltip",
            Self::Popover => "popover",
            Self::Popconfirm => "popconfirm",
            Self::Progress => "progress",
            Self::Switch => "switch",
            Self::Checkbox => "checkbox",
            Self::Radio => "radio",
            Self::Rate => "rate",
            Self::Slider => "slider",
            Self::Input => "input",
            Self::InputNumber => "input-number",
            Self::Capsule => "capsule",
            Self::Select => "select",
            Self::AutoComplete => "auto-complete",
            Self::ColorPicker => "color-picker",
            Self::TimePicker => "time-picker",
            Self::DatePicker => "date-picker",
            Self::Cascader => "cascader",
            Self::Tree => "tree",
            Self::MessageBox => "message-box",
            Self::ScenarioForm => "scenario-form",
            Self::ScenarioTable => "scenario-table",
            Self::TreeSelect => "tree-select",
            Self::Transfer => "transfer",
            Self::Form => "form",
            Self::FilePicker => "file-picker",
        }
    }

    fn title(self, s: &'static Copy) -> &'static str {
        match self {
            Self::Button => &s.button_page,
            Self::Calendar => &s.calendar_page,
            Self::Icon => &s.icon_page,
            Self::Init => &s.init_title,
            Self::Container => &s.container_page,
            Self::Empty => &s.empty_page,
            Self::Layout => &s.layout_page,
            Self::Link => &s.link_page,
            Self::Text => &s.text_page,
            Self::Marquee => &s.marquee_page,
            Self::Scrollbar => &s.scrollbar_page,
            Self::Splitter => &s.splitter_page,
            Self::Space => &s.space_page,
            Self::Avatar => &s.avatar_page,
            Self::Badge => &s.badge_page,
            Self::Card => &s.card_page,
            Self::SettingsList => &s.settings_list_page,
            Self::Carousel => &s.carousel_page,
            Self::Statistic => &s.statistic_page,
            Self::Chart => &s.chart_page,
            Self::Skeleton => &s.skeleton_page,
            Self::Timeline => &s.timeline_page,
            Self::Tour => &s.tour_page,
            Self::Result => &s.result_page,
            Self::Collapse => &s.collapse_page,
            Self::Image => &s.image_page,
            Self::InfiniteScroll => &s.infinite_scroll_page,
            Self::Table => &s.table_page,
            Self::Tag => &s.tag_page,
            Self::Menu => &s.menu_page,
            Self::TitleBar => &s.titlebar_page,
            Self::Breadcrumb => &s.breadcrumb_page,
            Self::Dropdown => &s.dropdown_page,
            Self::Pagination => &s.pagination_page,
            Self::Steps => &s.steps_page,
            Self::Tabs => &s.tabs_page,
            Self::Loading => &s.loading_page,
            Self::Alert => &s.alert_page,
            Self::Dialog => &s.dialog_page,
            Self::Drawer => &s.drawer_page,
            Self::Message => &s.message_page,
            Self::Notification => &s.notification_page,
            Self::Tooltip => &s.tooltip_page,
            Self::Popover => &s.popover_page,
            Self::Popconfirm => &s.popconfirm_page,
            Self::Progress => &s.progress_page,
            Self::Switch => &s.switch_page,
            Self::Checkbox => &s.checkbox_page,
            Self::Radio => &s.radio_page,
            Self::Rate => &s.rate_page,
            Self::Slider => &s.slider_page,
            Self::Input => &s.input_page,
            Self::InputNumber => &s.input_number_page,
            Self::Capsule => &s.capsule_page,
            Self::Select => &s.select_page,
            Self::AutoComplete => &s.auto_complete_page,
            Self::ColorPicker => &s.color_picker_page,
            Self::TimePicker => &s.time_picker_page,
            Self::DatePicker => &s.date_picker_page,
            Self::Cascader => &s.cascader_page,
            Self::Tree => &s.tree_page,
            Self::MessageBox => &s.message_box_page,
            Self::ScenarioForm => &s.scenario_form_page,
            Self::ScenarioTable => &s.scenario_table_page,
            Self::TreeSelect => &s.tree_select_page,
            Self::Transfer => &s.transfer_page,
            Self::Form => &s.form_page,
            Self::FilePicker => &s.file_picker_page,
        }
    }

    fn upstream_names(self) -> &'static [&'static str] {
        match self {
            Self::Init => &[],
            Self::Button => &["el-button", "el-button-group"],
            Self::Calendar => &["el-calendar"],
            Self::Icon => &["el-icon"],
            Self::Container => &[
                "el-container",
                "el-header",
                "el-aside",
                "el-main",
                "el-footer",
            ],
            Self::Empty => &["el-empty"],
            Self::Layout => &["el-row", "el-col"],
            Self::Link => &["el-link"],
            Self::Text => &["el-text"],
            Self::Marquee => &[],
            Self::Scrollbar => &["el-scrollbar"],
            Self::Splitter => &["el-splitter", "el-splitter-panel"],
            Self::Space => &["el-space"],
            Self::Avatar => &["el-avatar", "el-avatar-group"],
            Self::Badge => &["el-badge"],
            Self::Card => &["el-card"],
            Self::SettingsList => &["el-settings-list", "settings-item"],
            Self::Carousel => &["el-carousel", "el-carousel-item"],
            Self::Statistic => &["el-statistic"],
            Self::Chart => &["el-line-chart", "el-bar-chart", "el-pie-chart"],
            Self::Skeleton => &["el-skeleton", "el-skeleton-item"],
            Self::Timeline => &["el-timeline", "el-timeline-item"],
            Self::Tour => &["el-tour", "el-tour-step"],
            Self::Result => &["el-result"],
            Self::Collapse => &["el-collapse", "el-collapse-item"],
            Self::Image => &["el-image"],
            Self::InfiniteScroll => &["v-infinite-scroll"],
            Self::Table => &["el-table", "el-table-column"],
            Self::Tag => &["el-tag", "el-check-tag"],
            Self::Menu => &[
                "el-menu",
                "el-sub-menu",
                "el-menu-item",
                "el-menu-item-group",
            ],
            Self::TitleBar => &[],
            Self::Breadcrumb => &["el-breadcrumb", "el-breadcrumb-item"],
            Self::Dropdown => &["el-dropdown"],
            Self::Pagination => &["el-pagination"],
            Self::Steps => &["el-steps", "el-step"],
            Self::Tabs => &["el-tabs", "el-tab-pane"],
            Self::Loading => &["v-loading"],
            Self::Alert => &["el-alert"],
            Self::Dialog => &["el-dialog"],
            Self::Drawer => &["el-drawer"],
            Self::Message => &["ElMessage"],
            Self::Notification => &["ElNotification"],
            Self::Tooltip => &["el-tooltip"],
            Self::Popover => &["el-popover"],
            Self::Popconfirm => &["el-popconfirm"],
            Self::Progress => &["el-progress"],
            Self::Switch => &["el-switch"],
            Self::Checkbox => &["el-checkbox", "el-checkbox-group"],
            Self::Radio => &["el-radio", "el-radio-group"],
            Self::Rate => &["el-rate"],
            Self::Slider => &["el-slider"],
            Self::Input => &["el-input"],
            Self::InputNumber => &["el-input-number"],
            Self::Capsule => &[],
            Self::Select => &["el-select", "el-option"],
            Self::AutoComplete => &["el-autocomplete"],
            Self::ColorPicker => &["el-color-picker"],
            Self::TimePicker => &["el-time-picker"],
            Self::DatePicker => &["el-date-picker"],
            Self::Cascader => &["el-cascader"],
            Self::Tree => &["el-tree"],
            Self::MessageBox => &["ElMessageBox"],
            Self::ScenarioForm => &["el-dialog", "el-form"],
            Self::ScenarioTable => &["el-table"],
            Self::TreeSelect => &["el-tree-select"],
            Self::Transfer => &["el-transfer"],
            Self::Form => &["el-form", "el-form-item"],
            Self::FilePicker => &[],
        }
    }
}

fn normalized_search_text(text: &str) -> String {
    text.to_lowercase().replace([' ', '-', '_'], "")
}

fn match_level(text: &str, query: &str, compact: &str) -> Option<u8> {
    let lower = text.to_lowercase();
    let normalized = normalized_search_text(&lower);
    if lower == query || (!compact.is_empty() && normalized == compact) {
        Some(3)
    } else if lower.starts_with(query) || (!compact.is_empty() && normalized.starts_with(compact)) {
        Some(2)
    } else if lower.contains(query) || (!compact.is_empty() && normalized.contains(compact)) {
        Some(1)
    } else {
        None
    }
}

fn page_score(page: Page, query: &str, s: &'static Copy) -> Option<u16> {
    let query = query.trim();
    if query.is_empty() {
        return Some(0);
    }
    let query = query.to_lowercase();
    let compact = normalized_search_text(&query);
    [
        (page.title(s), 600_u16),
        (page.key(), 400),
        (page.description(s), 200),
    ]
    .into_iter()
    .filter_map(|(text, base)| match_level(text, &query, &compact).map(|level| base + level as u16))
    .max()
}

#[cfg(test)]
fn page_matches(page: Page, query: &str, s: &'static Copy) -> bool {
    page_score(page, query, s).is_some()
}

fn search_pages(query: &str, s: &'static Copy) -> Vec<Page> {
    let mut ranked: Vec<(Page, u16, usize)> = Page::ALL
        .into_iter()
        .enumerate()
        .filter_map(|(index, page)| page_score(page, query, s).map(|score| (page, score, index)))
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.2.cmp(&b.2)));
    ranked.into_iter().map(|(page, _, _)| page).collect()
}

fn catalog_menu(
    menu: gpui_el::Menu,
    s: &'static Copy,
    item: impl Fn(Page) -> gpui_el::MenuItem + std::marker::Copy,
) -> gpui_el::Menu {
    menu.entry(item(Page::Init).icon(nav_glyph(nav_icon::INIT)))
        .entry(
            el_sub_menu("basics", s.basics.as_str())
                .icon(nav_glyph(nav_icon::BASICS))
                .entries(
                    [
                        Page::Button,
                        Page::Icon,
                        Page::Container,
                        Page::Layout,
                        Page::Link,
                        Page::Text,
                        Page::Scrollbar,
                        Page::Splitter,
                        Page::Space,
                    ]
                    .map(item),
                ),
        )
        .entry(
            el_sub_menu("animation", s.animation.as_str())
                .icon(nav_glyph(nav_icon::ANIMATION))
                .entries(Page::ANIMATION.map(item)),
        )
        .entry(
            el_sub_menu("data", s.data.as_str())
                .icon(nav_glyph(nav_icon::DATA))
                .entries(
                    [
                        Page::Avatar,
                        Page::Badge,
                        Page::Calendar,
                        Page::Card,
                        Page::SettingsList,
                        Page::Statistic,
                        Page::Chart,
                        Page::Timeline,
                        Page::Tour,
                        Page::Result,
                        Page::Collapse,
                        Page::Image,
                        Page::InfiniteScroll,
                        Page::Table,
                        Page::Tree,
                        Page::Tag,
                    ]
                    .map(item),
                ),
        )
        .entry(
            el_sub_menu("navigation", s.navigation.as_str())
                .icon(nav_glyph(nav_icon::NAVIGATION))
                .entry(item(Page::Menu))
                .entry(item(Page::TitleBar))
                .entry(item(Page::Breadcrumb))
                .entry(item(Page::Dropdown))
                .entry(item(Page::Pagination))
                .entry(item(Page::Steps))
                .entry(item(Page::Tabs)),
        )
        .entry(
            el_sub_menu("feedback", s.feedback.as_str())
                .icon(nav_glyph(nav_icon::FEEDBACK))
                .entry(item(Page::Alert))
                .entry(item(Page::Dialog))
                .entry(item(Page::Drawer))
                .entry(item(Page::Message))
                .entry(item(Page::MessageBox))
                .entry(item(Page::Notification))
                .entry(item(Page::Tooltip))
                .entry(item(Page::Popover))
                .entry(item(Page::Popconfirm)),
        )
        .entry(
            el_sub_menu("form", s.form.as_str())
                .icon(nav_glyph(nav_icon::FORM))
                .entry(item(Page::Switch))
                .entry(item(Page::Checkbox))
                .entry(item(Page::Radio))
                .entry(item(Page::Rate))
                .entry(item(Page::Slider))
                .entry(item(Page::Input))
                .entry(item(Page::InputNumber))
                .entry(item(Page::Capsule))
                .entry(item(Page::Select))
                .entry(item(Page::AutoComplete))
                .entry(item(Page::ColorPicker))
                .entry(item(Page::TimePicker))
                .entry(item(Page::DatePicker))
                .entry(item(Page::Cascader))
                .entry(item(Page::TreeSelect))
                .entry(item(Page::Transfer))
                .entry(item(Page::Form))
                .entry(item(Page::FilePicker))
                .entry(item(Page::ScenarioForm))
                .entry(item(Page::ScenarioTable)),
        )
}

impl Gallery {
    pub(crate) fn command_palette_overlay(
        &self,
        s: &'static Copy,
        cx: &Context<Self>,
    ) -> AnyElement {
        if !self.command_palette_open {
            return div().into_any_element();
        }
        let results = self.command_results(s);
        let selected = if results.is_empty() {
            0
        } else {
            self.command_selected.min(results.len() - 1)
        };
        let panel_bg = rgb(if self.dark { 0x242426 } else { 0xffffff });
        let border = rgb(if self.dark { 0x3c3c3f } else { 0xe4e7ed });
        let selected_bg = rgb(if self.dark { 0x2f3234 } else { 0xf0f2f5 });
        let hover_bg = rgb(if self.dark { 0x2e2f2c } else { 0xf5f7fa });
        let muted = if self.dark {
            rgb(0x848586)
        } else {
            rgb(0x909399)
        };
        let view = cx.entity();
        let input = el_input()
            .id("command-palette-input")
            .value(self.component_search.clone())
            .placeholder(s.component_search.as_str())
            .prefix(el_icon("search").size(14.))
            .clearable(true)
            .autofocus(true)
            .oninput({
                let view = view.clone();
                move |value, _, cx| {
                    view.update(cx, |this, cx| {
                        this.component_search = value.to_string();
                        this.command_selected = 0;
                        cx.notify();
                    });
                }
            })
            .onclear({
                let view = view.clone();
                move |_, _, cx| {
                    view.update(cx, |this, cx| {
                        this.component_search.clear();
                        this.command_selected = 0;
                        cx.notify();
                    });
                }
            });
        let rows = results.iter().enumerate().map(|(index, page)| {
            let page = *page;
            let row_view = view.clone();
            div()
                .id(("command-palette-result", index))
                .debug_selector(move || format!("command-palette-result-{index}"))
                .h(px(36.))
                .px(px(12.))
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .when(index == selected, |el| el.bg(selected_bg))
                .hover(move |style| style.bg(hover_bg))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(page.title(s)),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(11.))
                        .text_color(muted)
                        .child(page.key()),
                )
                .on_click(move |_, window, cx| {
                    row_view.update(cx, |this, cx| this.select_page(page, window, cx));
                })
        });
        let list = if results.is_empty() {
            div()
                .px(px(12.))
                .py(px(16.))
                .text_color(muted)
                .child(s.component_search_empty.as_str())
                .into_any_element()
        } else {
            div()
                .id("command-palette-results")
                .max_h(px(320.))
                .overflow_y_scroll()
                .children(rows)
                .into_any_element()
        };
        let palette = div()
            .id("command-palette")
            .debug_selector(|| "command-palette".into())
            .key_context("CommandPalette")
            .absolute()
            .top(px(72.))
            .left_0()
            .right_0()
            .mx_auto()
            .w(px(560.))
            .max_w_full()
            .bg(panel_bg)
            .border_1()
            .border_color(border)
            .rounded(px(8.))
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "escape" => this.close_command_palette(window, cx),
                    "up" => this.move_command_selection(-1, cx),
                    "down" => this.move_command_selection(1, cx),
                    "enter" => this.confirm_command_selection(window, cx),
                    _ => {}
                }
            }))
            .child(input)
            .child(div().h(px(1.)).bg(border))
            .child(list);
        let backdrop = div()
            .absolute()
            .inset_0()
            .bg(gpui::Hsla::from(rgb(0)).opacity(0.28))
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.close_command_palette(window, cx)),
            );
        div()
            .absolute()
            .inset_0()
            .child(backdrop)
            .child(palette)
            .into_any_element()
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.message.is_none() {
            self.message = Some(MessageState::new(cx));
        }
        if self.notification.is_none() {
            self.notification = Some(NotificationState::new(cx));
        }
        let locale = Locale::current(cx);
        let s = strings(locale);
        let page = self.page;
        let narrow = window.viewport_size().width < px(720.);
        let focus = self.focus.get_or_insert_with(|| cx.focus_handle()).clone();
        let item = |target: Page| el_menu_item(target.key(), target.title(s));
        let menu = el_menu()
            .id("catalog")
            .active_index(page.key())
            .mode(if narrow {
                MenuMode::Horizontal
            } else {
                MenuMode::Vertical
            })
            .menu_trigger(MenuTrigger::Click)
            .close_on_click_outside(true)
            // Accordion: opening one group folds the others shut.
            .unique_opened(true)
            .onselect(cx.listener(|this, event: &MenuEvent, _, cx| {
                if let Some(page) = Page::ALL
                    .into_iter()
                    .find(|page| page.key() == event.index.as_ref())
                {
                    this.page = page;
                    cx.notify();
                }
            }));
        let menu = catalog_menu(menu, s, item);
        let menu = if self.dark {
            menu.background_color(rgb(dark_shell::SIDEBAR))
                .text_color(rgb(dark_shell::FOREGROUND))
                .hover_color(rgb(dark_shell::HOVER))
                .active_background(rgb(dark_shell::ACTIVE))
                .active_color(rgb(dark_shell::ACCENT))
        } else {
            menu
        };
        let sidebar_border = rgb(if self.dark { 0x3c3c3f } else { 0xe4e7ed });
        let sidebar_muted = if self.dark {
            rgb(0x848586)
        } else {
            rgb(0x909399)
        };
        let sidebar_hover = rgb(if self.dark { 0x2e2f2c } else { 0xf5f7fa });
        let shortcut = if cfg!(target_os = "macos") {
            "⌘⇧P"
        } else {
            "Ctrl+Shift+P"
        };
        let search_trigger = div()
            .id("open-command-palette")
            .flex()
            .items_center()
            .gap(px(6.))
            .w_full()
            .h(px(32.))
            .px(px(8.))
            .border_1()
            .border_color(sidebar_border)
            .rounded(px(4.))
            .cursor_pointer()
            .hover(move |style| style.bg(sidebar_hover))
            .child(el_icon("search").size(14.).color(sidebar_muted))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_color(sidebar_muted)
                    .child(s.component_search.as_str()),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(px(11.))
                    .text_color(sidebar_muted)
                    .child(shortcut),
            )
            .on_click(cx.listener(|this, _, _, cx| this.open_command_palette(cx)));
        let nav = if narrow {
            div()
                .flex()
                .flex_col()
                .w_full()
                .p(px(12.))
                .gap(px(8.))
                .child(div().w_full().child(search_trigger))
                .child(menu)
                .into_any_element()
        } else {
            el_scrollbar()
                .id("catalog-scroll")
                .child(
                    demo::stack(8.)
                        .child(
                            // The sidebar heading is inset without changing the menu's hitboxes.
                            div().px(px(16.)).pt(px(12.)).child(
                                row::row()
                                    .child(el_text().bold(true).label("gpui-el"))
                                    .child(
                                        el_tag().small().info().label(env!("CARGO_PKG_VERSION")),
                                    ),
                            ),
                        )
                        .child(div().px(px(16.)).pt(px(8.)).child(search_trigger))
                        .child(menu.border(false)),
                )
                .into_any_element()
        };
        let nav = if self.dark {
            div()
                .size_full()
                .bg(rgb(dark_shell::SIDEBAR))
                .child(nav)
                .into_any_element()
        } else {
            nav
        };
        let content = match page {
            Page::Button => self.buttons(s, cx).into_any_element(),
            Page::Calendar => self.calendars(s, cx).into_any_element(),
            Page::Icon => self.icons(window, s, cx).into_any_element(),
            Page::Init => demo::stack(24.)
                .child(self.initialization(s, cx))
                .child(demo::font_weight_sample(s))
                .into_any_element(),
            Page::Container => self.containers(s, cx).into_any_element(),
            Page::Empty => self.empties(s, cx).into_any_element(),
            Page::Layout => self.grids(s, cx).into_any_element(),
            Page::Link => self.links(s, cx).into_any_element(),
            Page::Text => self.texts(s, cx).into_any_element(),
            Page::Marquee => self.marquees(s, cx).into_any_element(),
            Page::Scrollbar => self.scrollbars(s, cx).into_any_element(),
            Page::Splitter => self.splitters(s, cx).into_any_element(),
            Page::Space => self.spaces(s, cx).into_any_element(),
            Page::Avatar => self.avatars(s, cx).into_any_element(),
            Page::Badge => self.badges(s, cx).into_any_element(),
            Page::Card => self.cards(s, cx).into_any_element(),
            Page::SettingsList => self.settings_lists(s, cx).into_any_element(),
            Page::Carousel => self.carousels(s, cx).into_any_element(),
            Page::Statistic => self.statistics(s, cx).into_any_element(),
            Page::Chart => self.charts(s, cx).into_any_element(),
            Page::Skeleton => self.skeletons(s, cx).into_any_element(),
            Page::Timeline => self.timelines(s, cx).into_any_element(),
            Page::Tour => self.tours(s, cx).into_any_element(),
            Page::Result => self.results(s, cx).into_any_element(),
            Page::Collapse => self.collapses(s, cx).into_any_element(),
            Page::Image => self.images(s, cx).into_any_element(),
            Page::InfiniteScroll => self.infinite_scrolls(s, cx).into_any_element(),
            Page::Table => self.tables(s, cx).into_any_element(),
            Page::Tag => self.tags(s, cx).into_any_element(),
            Page::Menu => self.menus(s, cx).into_any_element(),
            Page::TitleBar => self.titlebars(s, cx).into_any_element(),
            Page::Breadcrumb => self.breadcrumbs(s, cx).into_any_element(),
            Page::Dropdown => self.dropdowns(s, cx).into_any_element(),
            Page::Pagination => self.paginations(s, cx).into_any_element(),
            Page::Steps => self.steps(s, cx).into_any_element(),
            Page::Tabs => self.tabs(s, cx).into_any_element(),
            Page::Loading => self.loading(s, cx).into_any_element(),
            Page::Alert => self.alerts(s, cx).into_any_element(),
            Page::Dialog => self.dialogs(s, cx).into_any_element(),
            Page::Drawer => self.drawers(s, cx).into_any_element(),
            Page::Message => self.messages(s, cx).into_any_element(),
            Page::Notification => self.notifications(s, cx).into_any_element(),
            Page::Tooltip => self.tooltips(s, cx).into_any_element(),
            Page::Popover => self.popovers(s, cx).into_any_element(),
            Page::Popconfirm => self.popconfirms(s, cx).into_any_element(),
            Page::Progress => self.progresses(s, cx).into_any_element(),
            Page::Switch => self.switches(s, cx).into_any_element(),
            Page::Checkbox => self.checkboxes(s, cx).into_any_element(),
            Page::Radio => self.radios(s, cx).into_any_element(),
            Page::Rate => self.rates(s, cx).into_any_element(),
            Page::Slider => self.sliders(s, cx).into_any_element(),
            Page::Input => self.inputs(s, cx).into_any_element(),
            Page::InputNumber => self.input_numbers(s, cx).into_any_element(),
            Page::Capsule => self.capsules(s, cx).into_any_element(),
            Page::Select => self.selects(s, cx).into_any_element(),
            Page::AutoComplete => self.auto_completes(s, cx).into_any_element(),
            Page::ColorPicker => self.color_pickers(s, cx).into_any_element(),
            Page::TimePicker => self.time_pickers(s, cx).into_any_element(),
            Page::DatePicker => self.date_pickers(s, cx).into_any_element(),
            Page::Cascader => self.cascaders(s, cx).into_any_element(),
            Page::Tree => self.trees(s, cx).into_any_element(),
            Page::TreeSelect => self.tree_selects(s, cx).into_any_element(),
            Page::Transfer => self.transfers(s, cx).into_any_element(),
            Page::MessageBox => self.message_boxes(s, cx).into_any_element(),
            Page::Form => self.forms(s, cx).into_any_element(),
            Page::FilePicker => self.file_pickers(s, cx).into_any_element(),
            Page::ScenarioForm => self.scenario_form(s, cx).into_any_element(),
            Page::ScenarioTable => self.scenario_table(s, cx).into_any_element(),
        };
        let heading = demo::stack(10.)
            .child(el_text().large().bold(true).label(page.title(s)))
            .when(!page.upstream_names().is_empty(), |heading| {
                heading.child(
                    row::row().gap(6., 6.).children(
                        page.upstream_names()
                            .iter()
                            .map(|name| el_tag().small().info().label(*name)),
                    ),
                )
            })
            .child(el_text().label(page.description(s)))
            .when(Page::ANIMATION.contains(&page), |heading| {
                let theme = Theme::current(cx);
                let notice = if cx.reduce_motion() {
                    Some(s.reduced_motion_system.as_str())
                } else if theme.reduced_motion {
                    Some(s.reduced_motion_gallery.as_str())
                } else {
                    None
                };
                heading.when_some(notice, |heading, notice| {
                    let colors = theme.colors();
                    heading.child(
                        div()
                            .id("gallery-reduced-motion-notice")
                            .debug_selector(|| "gallery-reduced-motion-notice".into())
                            .role(gpui::Role::Status)
                            .w_full()
                            .rounded(px(4.))
                            .border_1()
                            .border_color(colors.warning)
                            .bg(colors.warning.opacity(0.10))
                            .text_color(colors.text_primary)
                            .text_size(px(tokens::font_size::BASE))
                            .px(px(12.))
                            .py(px(8.))
                            .child(notice),
                    )
                })
            });
        let page_view = el_scrollbar().id(("gallery-page", page as u32)).child(
            // Constrain the reading width; Scrollbar and Space own scrolling and layout.
            div()
                .debug_selector(|| "gallery-page-content".into())
                .w_full()
                .max_w(px(832.))
                .mx_auto()
                .p(px(if narrow { 20. } else { 36. }))
                .child(
                    demo::stack(28.)
                        .child(heading)
                        .child(content)
                        .child(api::render(page, locale)),
                ),
        );
        let workspace = if narrow {
            el_container()
                .direction(Direction::Vertical)
                .child(nav)
                .child(div().flex_1().min_h_0().child(page_view))
                .into_any_element()
        } else {
            let splitter = el_splitter()
                .id("gallery-workspace")
                .panel(
                    el_splitter_panel()
                        .size(208.)
                        .min(156.)
                        .max(330.)
                        .child(nav),
                )
                .panel(el_splitter_panel().min(440.).child(page_view));
            let splitter = if self.dark {
                splitter.line_color(gpui::Hsla::from(rgb(0xffffff)).opacity(0.12))
            } else {
                splitter
            };
            splitter.into_any_element()
        };
        let theme_font = Theme::current(cx).resolved_font(cx);
        let gallery = div()
            .id("gallery")
            .track_focus(&focus)
            .focusable()
            .tab_stop(false)
            .key_context("Gallery")
            .on_action(cx.listener(|this, _: &command_palette::Open, _, cx| {
                this.open_command_palette(cx);
            }))
            .tab_group()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(if self.dark {
                dark_shell::BACKGROUND
            } else {
                0xffffff
            }))
            .text_color(rgb(if self.dark {
                dark_shell::FOREGROUND
            } else {
                0x303133
            }))
            .text_size(px(tokens::font_size::BASE))
            .when_some(theme_font, |el, family| el.font_family(family))
            .child(self.titlebar(s, cx, locale))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .bg(rgb(if self.dark {
                        dark_shell::BACKGROUND
                    } else {
                        0xffffff
                    }))
                    .child(workspace),
            )
            .child(self.dialog_overlay(s, cx))
            .child(self.drawer_overlay(s, cx))
            .child(self.message_box_overlay(s, cx))
            .child(self.tour_overlay(s, cx))
            .when(page == Page::ScenarioForm, |el| {
                el.child(self.scenario_overlay(s, cx))
            })
            .child(self.message_overlay(cx))
            .child(self.notification_overlay(cx))
            .children(resize_handles(window))
            .child(self.command_palette_overlay(s, cx));
        el_window_frame().child(gallery)
    }
}

/// Edge and corner strips that give the client-decorated window native
/// drag-to-resize behavior on every side.
fn resize_handles(window: &Window) -> Vec<AnyElement> {
    if window.is_maximized() || window.is_fullscreen() {
        return Vec::new();
    }
    fn handle(
        id: &'static str,
        edge: ResizeEdge,
        place: impl FnOnce(Stateful<Div>) -> Stateful<Div>,
        cursor: impl FnOnce(Stateful<Div>) -> Stateful<Div>,
    ) -> AnyElement {
        cursor(place(div().id(id).absolute().on_mouse_down(
            MouseButton::Left,
            move |_, window, _| {
                window.start_window_resize(edge);
            },
        )))
        .into_any_element()
    }
    vec![
        handle(
            "resize-top",
            ResizeEdge::Top,
            |el| el.top_0().left(px(10.)).right(px(10.)).h(px(5.)),
            |el| el.cursor_ns_resize(),
        ),
        handle(
            "resize-bottom",
            ResizeEdge::Bottom,
            |el| el.bottom_0().left(px(10.)).right(px(10.)).h(px(5.)),
            |el| el.cursor_ns_resize(),
        ),
        handle(
            "resize-left",
            ResizeEdge::Left,
            |el| el.left_0().top(px(10.)).bottom(px(10.)).w(px(5.)),
            |el| el.cursor_ew_resize(),
        ),
        handle(
            "resize-right",
            ResizeEdge::Right,
            |el| el.right_0().top(px(10.)).bottom(px(10.)).w(px(5.)),
            |el| el.cursor_ew_resize(),
        ),
        handle(
            "resize-top-left",
            ResizeEdge::TopLeft,
            |el| el.top_0().left_0().size(px(12.)),
            |el| el.cursor_nwse_resize(),
        ),
        handle(
            "resize-top-right",
            ResizeEdge::TopRight,
            |el| el.top_0().right_0().size(px(12.)),
            |el| el.cursor_nesw_resize(),
        ),
        handle(
            "resize-bottom-right",
            ResizeEdge::BottomRight,
            |el| el.bottom_0().right_0().size(px(12.)),
            |el| el.cursor_nwse_resize(),
        ),
        handle(
            "resize-bottom-left",
            ResizeEdge::BottomLeft,
            |el| el.bottom_0().left_0().size(px(12.)),
            |el| el.cursor_nesw_resize(),
        ),
    ]
}

struct GalleryAssets;

impl gpui::AssetSource for GalleryAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let bytes: &'static [u8] = match path {
            "avatars/ada.svg" => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect width="64" height="64" rx="32" fill="#409eff"/><circle cx="32" cy="24" r="11" fill="#fff"/><path d="M12 58c2-14 10-21 20-21s18 7 20 21" fill="#fff"/></svg>"##,
            "avatars/grace.svg" => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect width="64" height="64" rx="16" fill="#67c23a"/><circle cx="32" cy="24" r="11" fill="#fff"/><path d="M12 58c2-14 10-21 20-21s18 7 20 21" fill="#fff"/></svg>"##,
            "images/landscape.svg" => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><rect width="640" height="360" fill="#d9ecff"/><circle cx="500" cy="90" r="42" fill="#409eff"/><path d="M0 300L180 130l120 120 90-70 250 180v0H0z" fill="#67c23a"/><path d="M0 340l200-120 140 90 130-60 170 110v0H0z" fill="#303133"/></svg>"##,
            "images/detail.svg" => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><rect width="640" height="360" fill="#f5f7fa"/><rect x="70" y="60" width="500" height="240" rx="20" fill="#fff" stroke="#dcdfe6" stroke-width="2"/><circle cx="170" cy="150" r="50" fill="#e6a23c"/><rect x="260" y="120" width="240" height="20" rx="10" fill="#409eff"/><rect x="260" y="170" width="180" height="14" rx="7" fill="#909399"/><rect x="260" y="210" width="210" height="14" rx="7" fill="#c0c4cc"/></svg>"##,
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(bytes)))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok([
            "avatars/ada.svg",
            "avatars/grace.svg",
            "images/landscape.svg",
            "images/detail.svg",
        ]
        .into_iter()
        .filter(|candidate| candidate.starts_with(path))
        .map(gpui::SharedString::from)
        .collect())
    }
}

fn main() {
    gpui_platform::application()
        .with_assets(GalleryAssets)
        .with_quit_mode(gpui::QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            if let Err(error) = catalog::register()
                .and_then(|()| el_init!(cx, locale: Locale::English, icons: catalog::PACK))
            {
                eprintln!("Could not initialize the gallery: {error}");
                cx.quit();
                return;
            }
            search::bind(cx);
            demo::bind(cx);
            cx.bind_keys([KeyBinding::new(
                if cfg!(target_os = "macos") {
                    "cmd-shift-p"
                } else {
                    "ctrl-shift-p"
                },
                command_palette::Open,
                None,
            )]);
            let bounds = Bounds::centered(None, size(px(1040.), px(760.)), cx);
            let open = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(640.), px(480.))),
                    window_background: if cfg!(target_os = "linux") {
                        WindowBackgroundAppearance::Transparent
                    } else {
                        WindowBackgroundAppearance::Opaque
                    },
                    app_id: Some("gpui-el-gallery".into()),
                    titlebar: Some(TitlebarOptions {
                        title: Some("gpui-el component".into()),
                        appears_transparent: true,
                        traffic_light_position: Some(gpui::point(px(12.), px(14.))),
                    }),
                    window_decorations: if cfg!(target_os = "macos") {
                        None
                    } else {
                        Some(WindowDecorations::Client)
                    },
                    app_owns_titlebar_drag: true,
                    ..Default::default()
                },
                |window, cx| {
                    // Start in the system appearance; the toolbar still offers an
                    // explicit light/dark switch for reviewing the component set.
                    let dark = matches!(
                        window.appearance(),
                        WindowAppearance::Dark | WindowAppearance::VibrantDark
                    );
                    let gallery = Gallery {
                        dark,
                        ..Gallery::default()
                    };
                    gallery.apply_theme(cx);
                    let gallery = cx.new(|cx| {
                        let mut gallery = gallery;
                        gallery.focus = Some(cx.focus_handle());
                        gallery
                    });
                    if let Some(focus) = gallery.read(cx).focus.clone() {
                        window.focus(&focus, cx);
                    }
                    gallery
                },
            );
            cx.spawn(async move |cx| {
                let result = open.await;
                cx.update(|cx| match result {
                    Ok(_) => cx.activate(true),
                    Err(error) => {
                        eprintln!("Could not open the gallery window: {error}");
                        cx.quit();
                    }
                });
            })
            .detach();
        });
}

#[cfg(test)]
#[path = "gallery/tests.rs"]
mod tests;

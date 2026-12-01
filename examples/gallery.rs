use std::{borrow::Cow, collections::HashSet};

use gpui::{
    AnyElement, App, AppContext, Bounds, Context, Div, Entity, IntoElement, MouseButton, Render,
    ResizeEdge, Stateful, TitlebarOptions, Window, WindowAppearance, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowOptions, div, prelude::*, px, rgb, size,
};
use gpui_el::{
    Direction, IconPack, Locale, MenuEvent, MenuMode, MenuTrigger, MessageState, NotificationState,
    Theme, el_aside, el_container, el_init, el_main, el_menu, el_menu_item, el_sub_menu,
    el_window_frame, tokens,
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

#[derive(Default)]
struct Gallery {
    dark: bool,
    high_contrast: bool,
    reduced_motion: bool,
    page: Page,
    expanded: HashSet<&'static str>,
    button: pages::button::State,
    auto_complete: pages::auto_complete::State,
    capsule: pages::capsule::State,
    cascader: pages::cascader::State,
    select: pages::select::State,
    icon: pages::icon::State,
    link: pages::link::State,
    loading: pages::loading::State,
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
    radio: pages::radio::State,
    rate: pages::rate::State,
    slider: pages::slider::State,
    input: pages::input::State,
    input_number: pages::input_number::State,
    pagination: pages::pagination::State,
    skeleton: pages::skeleton::State,
    tabs: pages::tabs::State,
}

impl Gallery {
    fn apply_theme(&self, cx: &mut App) {
        let mut theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        theme.high_contrast = self.high_contrast;
        theme.reduced_motion = self.reduced_motion;
        theme.set(cx);
    }
}

/// Catalog icons: thin Element Plus outlines of comparable ink weight, so the
/// group rows read as one family instead of mixing solid and line glyphs.
mod nav_icon {
    pub const INIT: &str = "guide";
    pub const BASICS: &str = "collection";
    pub const DATA: &str = "pie-chart";
    pub const NAVIGATION: &str = "compass";
    pub const FEEDBACK: &str = "chat-line-round";
    pub const FORM: &str = "edit-pen";
}

/// The catalog chrome stays on one pack even when the icon page switches the
/// application preference, so the group icons never mix stroke and fill styles.
fn nav_glyph(name: &str) -> gpui_el::Icon {
    gpui_el::Icon::from_pack(IconPack::ElementPlus, name)
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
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
    Scrollbar,
    Splitter,
    Space,
    Avatar,
    Badge,
    Card,
    Carousel,
    Statistic,
    Skeleton,
    Timeline,
    Tour,
    Result,
    Descriptions,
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
    ScenarioForm,
    ScenarioTable,
}

impl Page {
    const ALL: [Self; 65] = [
        Self::Init,
        Self::Button,
        Self::Calendar,
        Self::Icon,
        Self::Container,
        Self::Empty,
        Self::Layout,
        Self::Link,
        Self::Text,
        Self::Scrollbar,
        Self::Splitter,
        Self::Space,
        Self::Avatar,
        Self::Badge,
        Self::Card,
        Self::Carousel,
        Self::Statistic,
        Self::Skeleton,
        Self::Timeline,
        Self::Tour,
        Self::Result,
        Self::Descriptions,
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
            Self::Scrollbar => &s.scrollbar_intro,
            Self::Splitter => &s.splitter_intro,
            Self::Space => &s.space_intro,
            Self::Avatar => &s.avatar_intro,
            Self::Badge => &s.badge_intro,
            Self::Card => &s.card_intro,
            Self::Carousel => &s.carousel_intro,
            Self::Statistic => &s.statistic_intro,
            Self::Skeleton => &s.skeleton_intro,
            Self::Timeline => &s.timeline_intro,
            Self::Tour => &s.tour_intro,
            Self::Result => &s.result_intro,
            Self::Descriptions => &s.descriptions_intro,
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
            Self::Scrollbar => "scrollbar",
            Self::Splitter => "splitter",
            Self::Space => "space",
            Self::Avatar => "avatar",
            Self::Badge => "badge",
            Self::Card => "card",
            Self::Carousel => "carousel",
            Self::Statistic => "statistic",
            Self::Skeleton => "skeleton",
            Self::Timeline => "timeline",
            Self::Tour => "tour",
            Self::Result => "result",
            Self::Descriptions => "descriptions",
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
            Self::Scrollbar => &s.scrollbar_page,
            Self::Splitter => &s.splitter_page,
            Self::Space => &s.space_page,
            Self::Avatar => &s.avatar_page,
            Self::Badge => &s.badge_page,
            Self::Card => &s.card_page,
            Self::Carousel => &s.carousel_page,
            Self::Statistic => &s.statistic_page,
            Self::Skeleton => &s.skeleton_page,
            Self::Timeline => &s.timeline_page,
            Self::Tour => &s.tour_page,
            Self::Result => &s.result_page,
            Self::Descriptions => &s.descriptions_page,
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
            Self::Scrollbar => &["el-scrollbar"],
            Self::Splitter => &["el-splitter", "el-splitter-panel"],
            Self::Space => &["el-space"],
            Self::Avatar => &["el-avatar", "el-avatar-group"],
            Self::Badge => &["el-badge"],
            Self::Card => &["el-card"],
            Self::Carousel => &["el-carousel", "el-carousel-item"],
            Self::Statistic => &["el-statistic"],
            Self::Skeleton => &["el-skeleton", "el-skeleton-item"],
            Self::Timeline => &["el-timeline", "el-timeline-item"],
            Self::Tour => &["el-tour", "el-tour-step"],
            Self::Result => &["el-result"],
            Self::Descriptions => &["el-descriptions", "el-descriptions-item"],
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
        }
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
        let item = |target: Page| el_menu_item(target.key(), target.title(s));
        let nav = el_menu()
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
        let nav = if narrow {
            nav.entries(Page::ALL.map(item)).into_any_element()
        } else {
            el_aside()
                .id("catalog-scroll")
                .width(208.)
                .background(rgb(if self.dark { 0x191a1b } else { 0xf7f8fa }))
                .end_border(rgb(if self.dark { 0x2a2b2c } else { 0xe4e7ed }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .h(px(44.))
                                .px(px(16.))
                                .child(
                                    div()
                                        .text_size(px(tokens::font_size::BASE))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .child("gpui-el"),
                                )
                                .child(
                                    div()
                                        .text_size(px(tokens::font_size::EXTRA_SMALL))
                                        .text_color(rgb(if self.dark {
                                            0x8d9095
                                        } else {
                                            0x909399
                                        }))
                                        .child(env!("CARGO_PKG_VERSION")),
                                ),
                        )
                        .child(
                            nav.border(false)
                                .entry(item(Page::Init).icon(nav_glyph(nav_icon::INIT)))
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
                                    el_sub_menu("data", s.data.as_str())
                                        .icon(nav_glyph(nav_icon::DATA))
                                        .entries(
                                            [
                                                Page::Avatar,
                                                Page::Badge,
                                                Page::Calendar,
                                                Page::Card,
                                                Page::Carousel,
                                                Page::Statistic,
                                                Page::Skeleton,
                                                Page::Timeline,
                                                Page::Tour,
                                                Page::Result,
                                                Page::Descriptions,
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
                                        .entry(item(Page::Loading))
                                        .entry(item(Page::Alert))
                                        .entry(item(Page::Dialog))
                                        .entry(item(Page::Drawer))
                                        .entry(item(Page::Message))
                                        .entry(item(Page::MessageBox))
                                        .entry(item(Page::Notification))
                                        .entry(item(Page::Tooltip))
                                        .entry(item(Page::Popover))
                                        .entry(item(Page::Popconfirm))
                                        .entry(item(Page::Progress)),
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
                                        .entry(item(Page::ScenarioForm))
                                        .entry(item(Page::ScenarioTable)),
                                ),
                        ),
                )
                .into_any_element()
        };
        let content = match page {
            Page::Button => self.buttons(s, cx),
            Page::Calendar => self.calendars(s, cx),
            Page::Icon => self.icons(window, s, cx),
            Page::Init => self.initialization(s, cx),
            Page::Container => self.containers(s, cx),
            Page::Empty => self.empties(s, cx),
            Page::Layout => self.grids(s, cx),
            Page::Link => self.links(s, cx),
            Page::Text => self.texts(s, cx),
            Page::Scrollbar => self.scrollbars(s, cx),
            Page::Splitter => self.splitters(s, cx),
            Page::Space => self.spaces(s, cx),
            Page::Avatar => self.avatars(s, cx),
            Page::Badge => self.badges(s, cx),
            Page::Card => self.cards(s, cx),
            Page::Carousel => self.carousels(s, cx),
            Page::Statistic => self.statistics(s, cx),
            Page::Skeleton => self.skeletons(s, cx),
            Page::Timeline => self.timelines(s, cx),
            Page::Tour => self.tours(s, cx),
            Page::Result => self.results(s, cx),
            Page::Descriptions => self.descriptions(s, cx),
            Page::Collapse => self.collapses(s, cx),
            Page::Image => self.images(s, cx),
            Page::InfiniteScroll => self.infinite_scrolls(s, cx),
            Page::Table => self.tables(s, cx),
            Page::Tag => self.tags(s, cx),
            Page::Menu => self.menus(s, cx),
            Page::TitleBar => self.titlebars(s, cx),
            Page::Breadcrumb => self.breadcrumbs(s, cx),
            Page::Dropdown => self.dropdowns(s, cx),
            Page::Pagination => self.paginations(s, cx),
            Page::Steps => self.steps(s, cx),
            Page::Tabs => self.tabs(s, cx),
            Page::Loading => self.loading(s, cx),
            Page::Alert => self.alerts(s, cx),
            Page::Dialog => self.dialogs(s, cx),
            Page::Drawer => self.drawers(s, cx),
            Page::Message => self.messages(s, cx),
            Page::Notification => self.notifications(s, cx),
            Page::Tooltip => self.tooltips(s, cx),
            Page::Popover => self.popovers(s, cx),
            Page::Popconfirm => self.popconfirms(s, cx),
            Page::Progress => self.progresses(s, cx),
            Page::Switch => self.switches(s, cx),
            Page::Checkbox => self.checkboxes(s, cx),
            Page::Radio => self.radios(s, cx),
            Page::Rate => self.rates(s, cx),
            Page::Slider => self.sliders(s, cx),
            Page::Input => self.inputs(s, cx),
            Page::InputNumber => self.input_numbers(s, cx),
            Page::Capsule => self.capsules(s, cx),
            Page::Select => self.selects(s, cx),
            Page::AutoComplete => self.auto_completes(s, cx),
            Page::ColorPicker => self.color_pickers(s, cx),
            Page::TimePicker => self.time_pickers(s, cx),
            Page::DatePicker => self.date_pickers(s, cx),
            Page::Cascader => self.cascaders(s, cx),
            Page::Tree => self.trees(s, cx),
            Page::TreeSelect => self.tree_selects(s, cx),
            Page::Transfer => self.transfers(s, cx),
            Page::MessageBox => self.message_boxes(s, cx),
            Page::Form => self.forms(s, cx),
            Page::ScenarioForm => self.scenario_form(s, cx),
            Page::ScenarioTable => self.scenario_table(s, cx),
        };
        let secondary = rgb(if self.dark { 0xa3a6ad } else { 0x606266 });
        let chip = rgb(if self.dark { 0x262727 } else { 0xf2f3f5 });
        let heading = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .text_size(px(28.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(page.title(s)),
            )
            .when(!page.upstream_names().is_empty(), |heading| {
                heading.child(div().flex().flex_wrap().gap(px(6.)).children(
                    page.upstream_names().iter().map(|name| {
                        div()
                            .px(px(6.))
                            .py(px(2.))
                            .rounded(px(tokens::radius::SMALL))
                            .bg(chip)
                            .font_family("monospace")
                            .text_size(px(tokens::font_size::EXTRA_SMALL))
                            .text_color(secondary)
                            .child(*name)
                    }),
                ))
            })
            .child(
                div()
                    .text_size(px(tokens::font_size::BASE + 1.))
                    .line_height(px(21.))
                    .text_color(secondary)
                    .child(page.description(s)),
            );
        let gallery = div()
            .id("gallery")
            .tab_group()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(if self.dark { 0x141414 } else { 0xffffff }))
            .text_color(rgb(if self.dark { 0xe5eaf3 } else { 0x303133 }))
            .text_size(px(tokens::font_size::BASE))
            .child(self.titlebar(s, cx, locale))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .bg(rgb(if self.dark { 0x141414 } else { 0xffffff }))
                    .child(
                        el_container()
                            .direction(if narrow {
                                Direction::Vertical
                            } else {
                                Direction::Horizontal
                            })
                            .child(nav)
                            .child(
                                el_main()
                                    .id(("gallery-page", page as u32))
                                    .padding(if narrow { 20. } else { 36. })
                                    .child(
                                        div()
                                            .w_full()
                                            .max_w(px(760.))
                                            .mx_auto()
                                            .flex()
                                            .flex_col()
                                            .gap(px(28.))
                                            .child(heading)
                                            .child(content)
                                            .child(api::render(page, locale)),
                                    ),
                            ),
                    ),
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
            .children(resize_handles(window));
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
        .run(|cx: &mut App| {
            if let Err(error) = el_init!(cx, locale: Locale::English, icons: IconPack::ElementPlus)
            {
                eprintln!("Could not initialize the gallery: {error}");
                cx.quit();
                return;
            }
            search::bind(cx);
            demo::bind(cx);
            let bounds = Bounds::centered(None, size(px(1040.), px(760.)), cx);
            if let Err(error) = cx.open_window(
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
                    cx.new(|_| gallery)
                },
            ) {
                eprintln!("Could not open the gallery window: {error}");
                cx.quit();
                return;
            }
            cx.activate(true);
        });
}

#[cfg(test)]
#[path = "gallery/tests.rs"]
mod tests;

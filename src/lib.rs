//! Native GPUI components following Element Plus defaults.
//!
//! `gpui-el` is in early development. The components are used in internal
//! projects, but not every component has been fully exercised or tested, and
//! platform acceptance is incomplete. Public APIs and defaults may still
//! change; pin the version and verify critical flows in the target environment
//! before production use.
//!
//! ```
//! use gpui_el::el_button;
//!
//! let default = el_button().label("Cancel");
//! let compact = el_button().label("Save").primary().round().small().font_size(13.0);
//! ```
//!
//! # Errors
//!
//! Component code never panics on widget input: an unknown icon name draws
//! nothing, malformed sizes fall back to defaults, and a locale that fails to
//! parse uses the embedded English messages. Setup calls return
//! [`Result`] with the library's own [`Error`]; whether a failure is fatal is
//! the application's decision. Library sources are compiled with `unwrap`,
//! `expect`, `panic!` and index slicing denied outside tests.
//!
//! This crate uses the crates.io `gpui-fast` package
//! (`>=0.1.22, <0.2`, tested baseline `0.1.22`, library name `gpui`). It is
//! API-compatible with upstream `gpui`, but Cargo treats them as distinct
//! packages: host applications must also depend on `gpui-fast`, and must not
//! mix upstream `gpui` with it in one build, or shared types such as `Window`
//! and `App` are incompatible. Cargo resolves one compatible version for the
//! host and the library. The gallery uses the matching `gpui-fast-platform`
//! desktop backend.
//!
//! From the package source, run `cargo run --example gallery`. The example
//! needs a graphical desktop session and GPUI's native libraries. On Linux,
//! this includes a working graphics backend, FreeType, and the X11/Wayland
//! libraries used by the selected backend.
//!
//! `el_icon("Plus").size(16.0)` uses the bundled Element Plus SVGs when the
//! `icons-element-plus` feature is enabled. Configure the locale, icon pack,
//! and optional font bytes once on startup:
//!
//! ```
//! use gpui_el::{IconPack, Locale, el_init};
//! # fn configure(cx: &mut gpui::App) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
//! el_init!(cx, locale: Locale::SimplifiedChinese, icons: IconPack::ElementPlus)?;
//! # Ok(())
//! # }
//! ```
//!
//! `Icon::from_pack` overrides the preference for one icon. Use
//! `register_icon_pack` with `IconPack::Custom` for an application SVG bundle,
//! `register_icon_font_pack` with `IconPack::CustomFont` for an application
//! icon font, and `register_icon_font` with `Icon::from_font` for one glyph.
//!
//! Built-in component glyphs (dropdown indicators, steppers, tree expanders)
//! always render from the bundled component pack, so they look the same with
//! or without the `icons-element-plus` feature and never change with the
//! application pack preference.
//!
//! A Link reports activation through `onclick` and optionally opens an URL
//! through the platform handler:
//!
//! ```
//! use gpui_el::{LinkUnderline, el_link};
//! let details = el_link().label("View details").primary();
//! let external = el_link()
//!     .label("Element Plus")
//!     .href("https://element-plus.org")
//!     .underline(LinkUnderline::Never);
//! ```
//!
//! GPUI dispatches input and focus; components translate that into callbacks.
//! Buttons expose `onclick`, while menus expose `onselect`, `onopen`, and
//! `onclose` with the original index path (not the visual overflow path):
//!
//! ```
//! use gpui_el::{el_menu, el_menu_item, el_sub_menu};
//! let menu = el_menu()
//!     .default_active("overview")
//!     .entry(el_menu_item("overview", "Overview"))
//!     .entry(el_sub_menu("settings", "Settings")
//!         .entry(el_menu_item("theme", "Theme")))
//!     .onselect(|event, _, _| println!("{:?}", event.index_path));
//! ```
//!
//! Tags mark content and forward their own removal; check tags toggle:
//!
//! ```
//! use gpui_el::{el_check_tag, el_tag};
//! let tag = el_tag().label("Tag 1").success().round(true).closable(true);
//! let check = el_check_tag().label("Toggle me").checked(true);
//! ```
//!
//! Menu follows the Element Plus `menu.md`, `components/menu/src`, and
//! Theme Chalk `menu.scss` baseline, with desktop-native presets:
//! [`MenuStyle::Element`] keeps the web metrics, while `Mac` (24 px rows, an
//! inset rounded accent fill, white hover text) and `Kde` (28 px flush gray
//! rows) are the compact defaults chosen per platform. `style`, `item_height`,
//! `item_radius`, `item_inset`, `hover_color`, and `popup_padding` tune
//! between them. Native differences: there is no Vue router, DOM teleport, CSS
//! class, or persistent DOM. `popup_style` overrides submenu surfaces via
//! GPUI; vertical submenu expand and collapse animate through [`Transition`]
//! like upstream's `ElCollapseTransition`, popups fade like
//! `el-zoom-in-center`, and the built-in chevron rotates in place instead of
//! swapping icons: 180° for an inline expand (∨ ↔ ∧) and 90° for a floating
//! submenu that opened beside its row (› ↔ ∨). Floating submenus nest beside
//! their parents to any depth, flipping at the window edge. Horizontal width
//! is measured from the menu itself and overflow is updated after layout.
//!
//! [`Transition`] collects Theme Chalk's `el-fade-in`, `el-fade-in-linear`,
//! `el-zoom-in-center`, `el-collapse-transition`, and
//! `horizontal-collapse-transition` into one declarative component that keeps
//! content mounted while it leaves. GPUI has no transform animation, so the
//! zoom effects reduce to their opacity channel. Motion curves and the
//! animation clock are shared with `Loading`, whose spinner turns use the
//! same easing and reduced-motion handling. Durations are the brief desktop
//! variants of Theme Chalk's web values, and [`MotionSpeed`] presets
//! (`Fast`, `Normal`, `Slow`, `Custom`) scale every animation: set it once on
//! the theme's `motion_speed` field, or per component through
//! ``fast()`/`slow()` on a component, or `Transition::speed`,
//! `Menu::speed`, and `Loading::speed` for an explicit preset.
//!
//! Alert, Dialog, Drawer, Message, and Notification follow their Element Plus
//! docs, component sources, and Theme Chalk styles. Alert is inline semantic
//! feedback; Dialog and Drawer are controlled root-level modal surfaces with
//! focus entry/restoration; Message and Notification use explicit native queue
//! handles with timers instead of a global Vue service.
//!
//! ```
//! use gpui_el::{FeedbackType, el_alert, el_dialog};
//! let alert = el_alert().title("Saved").kind(FeedbackType::Success).show_icon(true);
//! let dialog = el_dialog().open(true).title("Confirm").child("Review the details.");
//! ```
//!
//! Tooltip, Popover, and Popconfirm share twelve-way native popup placement,
//! boundary fallback, path arrows, delayed show/hide, and outside/Escape close.
//! Popover reuses Tooltip for titled rich content; Popconfirm uses click
//! activation and closes after confirm or cancel.
//!
//! ```
//! use gpui_el::{PopupPlacement, el_button, el_tooltip};
//! let tooltip = el_tooltip()
//!     .placement(PopupPlacement::TopStart)
//!     .content("Native tooltip")
//!     .child(el_button().label("Hover me"));
//! ```
//!
//! Breadcrumb, Dropdown, Steps, and Tabs cover the navigation group. Breadcrumb
//! renders ordered link/current levels; Dropdown reuses Tooltip for command
//! menus; Steps derives status and connector progress from the active index;
//! Tabs supports controlled/default selection and native pane content.
//!
//! ```
//! use gpui_el::{TabPane, el_tabs};
//! let tabs = el_tabs()
//!     .pane(TabPane::new("first", "First").content("First pane"))
//!     .pane(TabPane::new("second", "Second").content("Second pane"));
//! ```
//!
//! Table follows `table.md`, `components/table/src`, and Theme Chalk
//! `table.scss` for its basic subset: typed columns with fixed or distributed
//! widths, header and cell alignment, stripes, borders, three sizes, a fixed
//! header over a scrolling body, status row colors, row clicks, and an empty
//! state. Ordinary and virtual rows share header sorting, stable row keys, and
//! the Markdown copy/export order. Checkbox selection, fixed columns, tree data,
//! detail rows, summary rows, merged cells, and variable row heights are
//! supported; column virtualization is not mapped because the shared header and
//! fixed/flexible column geometry require the complete column set. The gallery's
//! API and event reference tables are built with it.
//!
//! Button styles were checked against Element Plus Theme Chalk's `button.scss`,
//! `mixins/_button.scss`, and light/dark variables. The native sample switches
//! pointer states immediately rather than reproducing the browser's 100 ms
//! color transition. HTML form attributes are not part of the API. The default
//! button loading indicator follows the upstream rotating spokes; the standalone
//! `Loading` uses a circular dash and a scoped mask, not a modal service.
//!
//! Tag and CheckTag follow `tag.md`, `check-tag.md`, `components/tag/src`,
//! `components/check-tag/src`, and Theme Chalk `tag.scss` / `check-tag.scss`.
//! Native differences: there is no Vue transition scope, so tags mount and
//! unmount immediately instead of playing `el-zoom-in-center`, and the
//! `disable-transitions` property is therefore not reproduced. `color` overrides
//! only the background, as upstream's inline style does. CheckTag is focusable
//! and keyboard activatable, which the upstream `span` is not.
//!
//! Link follows `link.md`, `components/link/src`, and Theme Chalk
//! `link.scss`. Native differences: `href` opens the URL through the platform
//! handler, `target` is omitted because a desktop application has no frames to
//! target, and the deprecated boolean form of `underline` is not reproduced.
//! The upstream anchor's `outline: none` is replaced by a visible focus ring
//! because the native link is keyboard-focusable.
//!
//! Text follows `text.md`, `components/text/src`, and Theme Chalk
//! `text.scss`. Native differences: the `tag` property has no GPUI equivalent,
//! `isTruncated` is a layout effect of `truncated` under a definite width
//! rather than a watched ref, and decorations come from GPUI's underline and
//! strikethrough instead of a CSS `text-decoration` shorthand.
//!
//! Splitter follows `splitter.md`, `components/splitter/src`, and Theme
//! Chalk `splitter.scss`. Panel sizes are logical pixels in the component
//! state, so a drag survives re-rendering, and the container is measured at
//! paint time. Native differences: the upstream pixel/percentage mix is not
//! reproduced, `lazy` moves only the divider line until release, the collapse
//! arrows stay visible at low opacity instead of appearing on hover, and the
//! dividers are keyboard-focusable, which the upstream `div` is not.
//!
//! Scrollbar follows `scrollbar.md`, `components/scrollbar/src`, and Theme
//! Chalk `scrollbar.scss`. GPUI overflow containers have no scrollbar chrome,
//! so the component draws the 6 px thumbs itself and reports DOM-like
//! positive scroll positions. The height or maximum height constrains the
//! scroll box itself, so a tall list never paints over the next section.
//! Native differences: content wider than the viewport must state a width
//! because GPUI has no inline-block wrapper, the gradient `mask` property,
//! `wrap`/`view` class and style hooks and `noresize` are not reproduced,
//! `setScrollTop`, `setScrollLeft` and `scrollTo` become a
//! [`gpui::ScrollHandle`] passed through `handle`, and thumbs show on hover
//! or with `always` without the upstream fade. The wheel is stopped at the
//! viewport like the other scroll containers.
//!
//! `SettingsList` is an additive, opt-in desktop preferences list modeled on
//! the macOS settings layouts used by the Vue Gallery references, not an
//! Element Plus component replacement. It renders one quiet grouped surface
//! with title, optional header action, and rows carrying a leading visual,
//! description, trailing controls, and optional disclosure details. Supplying
//! `onreorder` enables a typed drag handle and Up/Down keyboard reordering;
//! the host receives source and target keys and owns the data move. Expansion
//! is keyed by the explicit list ID and row key, is uncontrolled unless
//! `expanded` is supplied, and keeps nested actions from toggling the row.

#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::indexing_slicing,
    )
)]

mod alert;
mod auto_complete;
mod avatar;
mod badge;
mod breadcrumb;
mod button;
mod calendar;
mod capsule;
mod card;
mod carousel;
mod cascader;
mod chart;
mod checkbox;
mod collapse;
mod color_picker;
mod date_picker;
mod dialog;
mod dialog_window;
mod drawer;
mod dropdown;
mod empty;
mod error;
mod feedback;
mod file_picker;
mod form;
mod grid;
mod icon;
mod image;
mod infinite_scroll;
mod input;
mod input_number;
mod layers;
mod layout;
mod link;
mod loading;
mod locale;
mod marquee;
mod menu;
mod message;
mod message_box;
pub mod motion;
mod notification;
mod pagination;
mod popconfirm;
mod popover;
mod popup;
mod progress;
mod radio;
mod rate;
mod result;
mod scrollbar;
mod select;
mod selectable_text;
mod settings_list;
mod skeleton;
mod slider;
mod splitter;
mod statistic;
mod steps;
mod switch;
mod table;
mod tabs;
mod tag;
mod text;
mod theme;
mod time_picker;
mod timeline;
mod titlebar;
mod tooltip;
mod tour;
mod transfer;
mod transition;
mod tree;
mod tree_select;
mod window_frame;

pub use alert::{Alert, el_alert};
pub use auto_complete::{AutoComplete, AutoCompleteOption, el_auto_complete};
pub use avatar::{
    Avatar, AvatarFit, AvatarGroup, AvatarShape, AvatarSize, el_avatar, el_avatar_group,
};
pub use badge::{Badge, BadgeType, BadgeValue, el_badge};
pub use breadcrumb::{Breadcrumb, BreadcrumbItem, el_breadcrumb};
pub use button::{
    Button, ButtonGroup, ButtonShape, ButtonSize, ButtonType, ButtonVariant, el_button,
    el_button_group,
};
pub use calendar::{Calendar, CalendarCell, CalendarCellKind, el_calendar};
pub use capsule::{CapsuleOption, CapsuleSegments, CapsuleWidth, el_capsule_segments};
pub use card::{Card, CardShadow, el_card};
pub use carousel::{
    Carousel, CarouselArrow, CarouselDirection, CarouselIndicatorPosition, CarouselItem,
    CarouselTrigger, el_carousel, el_carousel_item,
};
pub use cascader::{Cascader, CascaderOption, CascaderSelection, el_cascader};
pub use chart::{
    BarLayout, Chart, ChartSeries, LegendAlign, LegendPosition, PieSort, el_bar_chart,
    el_line_chart, el_pie_chart,
};
pub use checkbox::{
    Checkbox, CheckboxGroup, CheckboxOption, CheckboxSize, el_checkbox, el_checkbox_button,
    el_checkbox_group,
};
pub use collapse::{Collapse, CollapseIconPosition, CollapseItem, el_collapse, el_collapse_item};
pub use color_picker::{ColorFormat, ColorPicker, ColorPickerSource, el_color_picker};
pub use date_picker::{
    DatePicker, DatePickerShortcut, DatePickerShortcutValue, DatePickerType, el_date_picker,
};
pub use dialog::{Dialog, DialogPresentation, el_dialog};
pub use dialog_window::{
    DialogWindow, DialogWindowResult, DialogWindowState, DialogWindowView, el_dialog_window,
};
pub use drawer::{Drawer, DrawerDirection, DrawerSize, el_drawer};
pub use dropdown::{Dropdown, DropdownItem, DropdownTrigger, el_dropdown};
pub use empty::{Empty, el_empty};
pub use error::{Error, Result};
pub use feedback::{FeedbackEffect, FeedbackType};
pub use file_picker::{FilePicker, FilePickerMode, el_file_picker};
pub use form::{
    Form, FormError, FormHandle, FormItem, FormLabelPosition, FormLayout, FormModel, FormRule,
    FormState, FormValidateTrigger, el_form, el_form_item,
};
pub use grid::{Col, ColSpec, Row, RowAlign, RowJustify, el_col, el_row};
pub(crate) use icon::el_component_icon;
pub use icon::{
    Icon, IconPack, el_icon, register_icon_font, register_icon_font_pack, register_icon_pack,
};
pub use image::{Image, ImageFit, el_image};
pub use infinite_scroll::{InfiniteScroll, el_infinite_scroll};
pub use input::{Input, InputRadius, InputSize, InputState, el_input};
pub use input_number::{InputNumber, InputNumberAlign, InputNumberValueOnClear, el_input_number};
pub use layers::has_active_modal;
pub use layout::{
    Aside, Container, Direction, Footer, Header, Main, Space, SpaceAlignment, SpaceSize, el_aside,
    el_container, el_footer, el_header, el_main, el_space,
};
pub use link::{Link, LinkType, LinkUnderline, el_link};
pub use loading::{Loading, LoadingMotion, LoadingSpinner, el_loading};
pub use locale::Locale;
pub use marquee::{TextMarquee, el_text_marquee};
pub use menu::{
    Menu, MenuEntry, MenuEvent, MenuItem, MenuItemGroup, MenuMode, MenuPopupTheme, MenuState,
    MenuStyle, MenuTrigger, SubMenu, el_menu, el_menu_item, el_menu_item_group, el_sub_menu,
};
pub use message::{MessageOptions, MessagePlacement, MessageStack, MessageState, el_message_stack};
pub use message_box::{MessageBox, MessageBoxKind, el_message_box};
pub use motion::MotionSpeed;
pub use notification::{
    NotificationOptions, NotificationPosition, NotificationRecord, NotificationStack,
    NotificationState, el_notification_stack,
};
pub use pagination::{
    PagerItem, Pagination, PaginationLayout, PaginationSize, el_pagination, pager_items,
};
pub use popconfirm::{Popconfirm, el_popconfirm};
pub use popover::{Popover, el_popover};
pub use popup::PopupPlacement;
pub use progress::{Progress, ProgressStatus, ProgressType, el_progress};
pub use radio::{
    Radio, RadioGroup, RadioOption, RadioSize, el_radio, el_radio_button, el_radio_group,
};
pub use rate::{Rate, RateSize, el_rate};
pub use result::{ResultType, ResultView, el_result};
pub use scrollbar::{Scrollbar, ScrollbarDirection, ScrollbarEvent, el_scrollbar};
pub use select::{Select, SelectOption, SelectOptionGroup, SelectValue, el_select};
pub use selectable_text::{SelectableText, SelectableTextWrap, el_selectable_text};
pub use settings_list::{SettingsItem, SettingsList, el_settings_list};
pub use skeleton::{Skeleton, SkeletonItem, SkeletonVariant, el_skeleton, el_skeleton_item};
pub use slider::{Slider, SliderMark, SliderSize, SliderValue, el_slider};
pub use splitter::{
    Splitter, SplitterCollapseEvent, SplitterLayout, SplitterPanel, SplitterResizeEvent,
    SplitterSide, SplitterSizes, el_splitter, el_splitter_panel,
};
pub use statistic::{Statistic, el_statistic};
pub use steps::{StepItem, StepStatus, Steps, StepsDirection, el_steps};
pub use switch::{Switch, SwitchLabelPosition, SwitchSize, el_switch};
pub use table::{
    CellSpan, Column, Table, TableAlign, TableFixed, TableRowSelection, TableSize, TableSort,
    TableSortOrder, el_table,
};
pub use tabs::{TabPane, TabValue, Tabs, TabsPosition, TabsType, el_tabs};
pub use tag::{CheckTag, Tag, TagEffect, TagSize, TagType, el_check_tag, el_tag};
pub use text::{Text, TextSize, TextType, el_text};
pub use theme::{
    CardOverrides, CardTokens, CornerRadii, DialogOverrides, DialogTokens, MenuOverrides,
    PlatformPreset, RadiusTokens, SemanticColors, SpacingOverrides, SpacingTokens, Theme, tokens,
};
pub use time_picker::{TimeFormat, TimePicker, el_time_picker};
pub use timeline::{
    Timeline, TimelineItem, TimelineMode, TimelineNodeSize, TimelineNodeType,
    TimelineTimestampPlacement, el_timeline, el_timeline_item,
};
pub use titlebar::{TitleBar, el_titlebar};
pub use tooltip::{Tooltip, TooltipEffect, TooltipTrigger, dismiss_popover, el_tooltip};
pub use tour::{Tour, TourStep, TourType, el_tour, el_tour_step};
pub use transfer::{Transfer, TransferDirection, TransferItem, TransferTargetOrder, el_transfer};
pub use transition::{Transition, TransitionEffect, el_transition};
pub use tree::{Tree, TreeNode, el_tree};
pub use tree_select::{TreeSelect, TreeSelectValue, el_tree_select};
pub use window_frame::{WINDOW_SHADOW_SIZE, WindowFrame, el_window_frame};

/// Keeps a `track_focus` handle's tab-stop flag in sync.
///
/// gpui-fast applies a div's `tab_stop` only to focus handles the div creates
/// itself; a handle passed to `track_focus` keeps its own flag, so a component
/// that tracks its own handle would never be reachable by Tab navigation.
/// Components call this each render so the flag follows the same condition as
/// the div. The handle keeps its `FocusId`, so focus state is unaffected.
pub(crate) fn sync_tab_stop(handle: &mut gpui::FocusHandle, tab_stop: bool) {
    if handle.tab_stop != tab_stop {
        *handle = handle.clone().tab_stop(tab_stop);
    }
}

/// Sets the defaults for one GPUI application. Individual controls may still
/// override their icon source. Register custom fonts before opening windows.
pub fn init(
    cx: &mut gpui::App,
    locale: Locale,
    icons: IconPack,
    fonts: &[&'static [u8]],
) -> Result<()> {
    if !fonts.is_empty() {
        cx.text_system()
            .add_fonts(
                fonts
                    .iter()
                    .copied()
                    .map(std::borrow::Cow::Borrowed)
                    .collect(),
            )
            .map_err(Error::font)?;
        icon::remember_fonts(fonts);
    }
    icons.set(cx);
    locale.set(cx);
    Ok(())
}

/// Configures the locale, default icon pack, and optional custom font bytes.
/// Call from `Application::run` and handle the returned [`Result`].
#[macro_export]
macro_rules! el_init {
    ($cx:expr, locale: $locale:expr, icons: $icons:expr $(, fonts: [$($font:expr),* $(,)?])? $(,)?) => {
        $crate::init($cx, $locale, $icons, &[$($($font),*)?])
    };
}

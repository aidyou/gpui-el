//! Element Plus DatePicker.
//!
//! Follows `date-picker.md`, `date-picker.tsx`, the date-picker-panel tables,
//! and Theme Chalk `date-picker.scss`/`date-table.scss`: an Input trigger,
//! linked calendar panels, date/month/year/quarter/date-time selection, range
//! selection, keyboard movement, disabled dates, and clearable values.
//!
//! Native differences: values are strings rather than JavaScript `Date`
//! objects. Popper options, DOM slots, Vue exposes, and web-only formatting
//! extensions are not mapped. `DatePickerType::DateTime` adds a bottom-left
//! [`crate::TimePicker`] and a bottom-right Now/Confirm bar; the date panel
//! stays open until Confirm. Datetime ranges are not provided yet.

use std::{rc::Rc, sync::Arc};

use chrono::{Datelike, Local, NaiveDate, Weekday};
use gpui::{
    AnyElement, App, Bounds, Div, ElementId, Hsla, IntoElement, MouseButton, Pixels, RenderOnce,
    SharedString, Stateful, Window, anchored, deferred, div, point, prelude::*, px, rgb,
};

use crate::{
    Icon, InputSize, Locale, Theme, TimeFormat, el_button, el_component_icon, el_input,
    el_time_picker, layers,
};

type ChangeHandler = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>;
type RangeChangeHandler =
    Rc<dyn Fn(Option<SharedString>, Option<SharedString>, &mut Window, &mut App)>;
type MultipleChangeHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;
type VisibleHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type FocusHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type DisabledDate = Rc<dyn Fn(NaiveDate) -> bool>;

/// Element Plus picker measurement.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum DatePickerType {
    #[default]
    Date,
    DateTime,
    DateRange,
    Month,
    MonthRange,
    Year,
    YearRange,
    Quarter,
    QuarterRange,
    Week,
    Dates,
    Months,
    Years,
    Quarters,
}

impl DatePickerType {
    fn is_range(self) -> bool {
        matches!(
            self,
            Self::DateRange | Self::MonthRange | Self::YearRange | Self::QuarterRange
        )
    }

    fn is_multiple(self) -> bool {
        matches!(
            self,
            Self::Dates | Self::Months | Self::Years | Self::Quarters
        )
    }

    fn unit(self) -> DateUnit {
        match self {
            Self::Month | Self::MonthRange | Self::Months => DateUnit::Month,
            Self::Year | Self::YearRange | Self::Years => DateUnit::Year,
            Self::Quarter | Self::QuarterRange | Self::Quarters => DateUnit::Quarter,
            _ => DateUnit::Day,
        }
    }

    fn initial_view(self) -> PanelView {
        match self.unit() {
            DateUnit::Day => PanelView::Date,
            DateUnit::Month => PanelView::Month,
            DateUnit::Year => PanelView::Year,
            DateUnit::Quarter => PanelView::Quarter,
        }
    }

    fn default_format(self) -> &'static str {
        match self {
            Self::Month | Self::MonthRange | Self::Months => "%Y-%m",
            Self::Year | Self::YearRange | Self::Years => "%Y",
            Self::Quarter | Self::QuarterRange | Self::Quarters => "%Y-Q%q",
            Self::Week => "%Y-W%V",
            Self::DateTime => "%Y-%m-%d %H:%M:%S",
            _ => "%Y-%m-%d",
        }
    }

    fn default_time_format(self) -> TimeFormat {
        if self == Self::DateTime {
            TimeFormat::HourMinuteSecond
        } else {
            TimeFormat::HourMinute
        }
    }
}

/// A quick date choice shown in the date picker sidebar.
#[derive(Clone, Debug)]
pub struct DatePickerShortcut {
    text: SharedString,
    value: DatePickerShortcutValue,
}

/// The date or range applied by a [`DatePickerShortcut`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DatePickerShortcutValue {
    /// A single date. Range and multiple pickers use it as both ends or as
    /// the only selected value.
    Date(NaiveDate),
    /// An inclusive start/end date range. Single pickers use the start date.
    Range(NaiveDate, NaiveDate),
}

impl DatePickerShortcut {
    /// Creates a shortcut with an explicit value.
    pub fn new(text: impl Into<SharedString>, value: DatePickerShortcutValue) -> Self {
        Self {
            text: text.into(),
            value,
        }
    }

    /// Creates a shortcut that selects one date.
    pub fn date(text: impl Into<SharedString>, date: NaiveDate) -> Self {
        Self::new(text, DatePickerShortcutValue::Date(date))
    }

    /// Creates a shortcut that selects an inclusive date range.
    pub fn range(text: impl Into<SharedString>, start: NaiveDate, end: NaiveDate) -> Self {
        Self::new(text, DatePickerShortcutValue::Range(start, end))
    }

    fn bounds(&self) -> (NaiveDate, NaiveDate) {
        match self.value {
            DatePickerShortcutValue::Date(date) => (date, date),
            DatePickerShortcutValue::Range(start, end) => {
                if start <= end {
                    (start, end)
                } else {
                    (end, start)
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DateUnit {
    Day,
    Month,
    Year,
    Quarter,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PanelView {
    Date,
    Month,
    Year,
    Quarter,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PanelSide {
    Left,
    Right,
}

impl PanelSide {
    fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum BoundValue {
    Single(Option<SharedString>),
    Range(Option<SharedString>, Option<SharedString>),
    Multiple(Vec<SharedString>),
}

#[derive(Clone)]
struct DatePickerProps {
    value: Option<SharedString>,
    range: (Option<SharedString>, Option<SharedString>),
    multiple: Vec<SharedString>,
    picker_type: DatePickerType,
    disabled: bool,
    readonly: bool,
    editable: bool,
    format: Option<String>,
    value_format: Option<String>,
    time_format: Option<TimeFormat>,
    shortcuts: Vec<DatePickerShortcut>,
    default_value: Option<SharedString>,
    start_placeholder: Option<SharedString>,
    end_placeholder: Option<SharedString>,
    range_separator: SharedString,
    unlink_panels: bool,
    single_panel: bool,
    disabled_date: Option<DisabledDate>,
    show_now: bool,
    show_confirm: bool,
    show_week_number: bool,
    active_color: Option<Hsla>,
}

impl Default for DatePickerProps {
    fn default() -> Self {
        Self {
            value: None,
            range: (None, None),
            multiple: Vec::new(),
            picker_type: DatePickerType::Date,
            disabled: false,
            readonly: false,
            editable: true,
            format: None,
            value_format: None,
            time_format: None,
            shortcuts: Vec::new(),
            default_value: None,
            start_placeholder: None,
            end_placeholder: None,
            range_separator: "-".into(),
            unlink_panels: false,
            single_panel: false,
            disabled_date: None,
            show_now: true,
            show_confirm: false,
            show_week_number: false,
            active_color: None,
        }
    }
}

impl DatePickerProps {
    fn effective_time_format(&self) -> TimeFormat {
        self.time_format.unwrap_or_else(|| {
            self.format
                .as_deref()
                .map(|pattern| {
                    if pattern_has_seconds(pattern) {
                        TimeFormat::HourMinuteSecond
                    } else if pattern_has_minutes(pattern) {
                        TimeFormat::HourMinute
                    } else {
                        self.picker_type.default_time_format()
                    }
                })
                .unwrap_or_else(|| self.picker_type.default_time_format())
        })
    }

    fn bound_value(&self) -> BoundValue {
        if self.picker_type.is_range() {
            BoundValue::Range(self.range.0.clone(), self.range.1.clone())
        } else if self.picker_type.is_multiple() {
            BoundValue::Multiple(self.multiple.clone())
        } else {
            BoundValue::Single(self.value.clone())
        }
    }

    fn disabled_on(&self, date: NaiveDate) -> bool {
        self.disabled_date
            .as_ref()
            .is_some_and(|disabled| disabled(date))
    }

    fn unit_disabled(&self, date: NaiveDate, unit: DateUnit) -> bool {
        if self.disabled_date.is_none() {
            return false;
        }
        let mut current = start_of_unit(date, unit);
        let end = match unit {
            DateUnit::Day => current,
            DateUnit::Month => shift_month(current, 1),
            DateUnit::Year => shift_year(current, 1),
            DateUnit::Quarter => shift_month(current, 3),
        };
        let mut all_disabled = true;
        while current < end {
            if !self.disabled_on(current) {
                all_disabled = false;
                break;
            }
            let Some(next) = current.checked_add_signed(chrono::Duration::days(1)) else {
                break;
            };
            current = next;
        }
        all_disabled
    }
}

#[derive(Clone, Default)]
struct DatePickerHandlers {
    onchange: Option<ChangeHandler>,
    onrangechange: Option<RangeChangeHandler>,
    onmultiplechange: Option<MultipleChangeHandler>,
    onvisiblechange: Option<VisibleHandler>,
    onclear: Option<FocusHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
}

struct DatePickerState {
    draft: Option<String>,
    /// Per-side edit buffers for the range control's two inputs.
    start_input: Option<String>,
    end_input: Option<String>,
    open: bool,
    left_date: NaiveDate,
    right_date: NaiveDate,
    left_view: PanelView,
    right_view: PanelView,
    /// Time part for `DatePickerType::DateTime`.
    time: chrono::NaiveTime,
    /// Whether the nested time-picker popup is open; its layer sits outside
    /// this popup's bounds, so outside clicks must not dismiss the date panel.
    time_popup_open: bool,
    range_start: Option<NaiveDate>,
    range_end: Option<NaiveDate>,
    range_hover: Option<NaiveDate>,
    selecting_end: bool,
    /// The highlighted cell in a month/year/quarter panel, so keyboard
    /// navigation keeps a visible selection after a page flip and Enter
    /// activates the same cell a pointer click would.
    unit_cursor: Option<NaiveDate>,
    bounds: Option<Bounds<Pixels>>,
    popup_bounds: Option<Bounds<Pixels>>,
    props: DatePickerProps,
    handlers: DatePickerHandlers,
    last_value: BoundValue,
    layer: std::cell::Cell<Option<layers::PopupTicket>>,
}

impl Default for DatePickerState {
    fn default() -> Self {
        let today = Local::now().date_naive();
        Self {
            draft: None,
            start_input: None,
            end_input: None,
            open: false,
            left_date: today,
            right_date: shift_month(today, 1),
            left_view: PanelView::Date,
            right_view: PanelView::Date,
            time: chrono::NaiveTime::from_hms_opt(0, 0, 0).unwrap_or(chrono::NaiveTime::MIN),
            time_popup_open: false,
            range_start: None,
            range_end: None,
            range_hover: None,
            selecting_end: false,
            unit_cursor: None,
            bounds: None,
            popup_bounds: None,
            props: DatePickerProps::default(),
            handlers: DatePickerHandlers::default(),
            last_value: BoundValue::Single(None),
            layer: Default::default(),
        }
    }
}

impl DatePickerState {
    fn sync_value(&mut self, value: BoundValue) {
        if self.last_value == value {
            return;
        }
        self.last_value = value;
        if !self.open {
            self.draft = None;
            self.sync_range_from_props();
        }
    }

    fn sync_range_from_props(&mut self) {
        self.range_start = self
            .props
            .range
            .0
            .as_deref()
            .and_then(|value| parse_bound_date_with(&self.props, value));
        self.range_end = self
            .props
            .range
            .1
            .as_deref()
            .and_then(|value| parse_bound_date_with(&self.props, value));
        self.range_hover = None;
        self.selecting_end = false;
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.props.readonly || self.open == open {
            return;
        }
        self.open = open;
        if open {
            let initial = self
                .props
                .default_value
                .as_deref()
                .and_then(|value| parse_bound_date_with(&self.props, value))
                .or_else(|| match self.props.bound_value() {
                    BoundValue::Single(value) => value
                        .as_deref()
                        .and_then(|value| parse_bound_date_with(&self.props, value)),
                    BoundValue::Range(start, _) => start
                        .as_deref()
                        .and_then(|value| parse_bound_date_with(&self.props, value)),
                    BoundValue::Multiple(values) => values
                        .first()
                        .and_then(|value| parse_bound_date_with(&self.props, value)),
                })
                .unwrap_or_else(|| Local::now().date_naive());
            self.left_date = initial;
            self.right_date = shift_by_unit(initial, 1, self.props.picker_type.unit());
            if self.props.picker_type == DatePickerType::DateTime {
                self.time = match self.props.bound_value() {
                    BoundValue::Single(value) => value
                        .as_deref()
                        .and_then(|value| parse_bound_time_with(&self.props, value))
                        .unwrap_or_else(|| {
                            chrono::NaiveTime::from_hms_opt(0, 0, 0)
                                .unwrap_or(chrono::NaiveTime::MIN)
                        }),
                    _ => chrono::NaiveTime::from_hms_opt(0, 0, 0).unwrap_or(chrono::NaiveTime::MIN),
                };
            }
            self.left_view = self.props.picker_type.initial_view();
            self.right_view = self.left_view;
            self.sync_range_from_props();
            self.draft = Some(self.display_value(Locale::current(cx)));
        } else {
            self.draft = None;
            self.start_input = None;
            self.end_input = None;
            self.range_hover = None;
            self.selecting_end = false;
            self.time_popup_open = false;
            self.unit_cursor = None;
        }
        if let Some(handler) = self.handlers.onvisiblechange.clone() {
            handler(open, window, cx);
        }
    }

    fn display_value(&self, locale: Locale) -> String {
        match self.props.bound_value() {
            BoundValue::Single(value) => value
                .as_deref()
                .and_then(|value| parse_bound_date_with(&self.props, value))
                .map(|date| self.format_display(date, locale).to_string())
                .unwrap_or_default(),
            BoundValue::Range(start, end) => {
                let start = start
                    .as_deref()
                    .and_then(|value| parse_bound_date_with(&self.props, value))
                    .map(|date| self.format_display(date, locale).to_string())
                    .unwrap_or_default();
                let end = end
                    .as_deref()
                    .and_then(|value| parse_bound_date_with(&self.props, value))
                    .map(|date| self.format_display(date, locale).to_string())
                    .unwrap_or_default();
                if start.is_empty() && end.is_empty() {
                    String::new()
                } else {
                    format!("{start}{}{end}", self.props.range_separator)
                }
            }
            BoundValue::Multiple(values) => values
                .iter()
                .filter_map(|value| parse_bound_date_with(&self.props, value))
                .map(|date| self.format_display(date, locale).to_string())
                .collect::<Vec<_>>()
                .join(", "),
        }
    }

    fn placeholder(&self, locale: Locale) -> SharedString {
        if self.props.picker_type.is_range() {
            let start = self
                .props
                .start_placeholder
                .clone()
                .unwrap_or_else(|| locale.date_picker_start_placeholder().into());
            let end = self
                .props
                .end_placeholder
                .clone()
                .unwrap_or_else(|| locale.date_picker_end_placeholder().into());
            format!("{start}{}{end}", self.props.range_separator).into()
        } else {
            self.props
                .start_placeholder
                .clone()
                .unwrap_or_else(|| locale.date_picker_placeholder().into())
        }
    }

    /// The text shown by one side of the range control: the typed buffer
    /// while editing, the pending pick while the panel is selecting, then the
    /// committed value.
    fn side_display(&self, is_end: bool, locale: Locale) -> Option<SharedString> {
        let typed = if is_end {
            &self.end_input
        } else {
            &self.start_input
        };
        if let Some(typed) = typed {
            return Some(typed.clone().into());
        }
        if self.open {
            let pending = if is_end {
                self.range_end
            } else {
                self.range_start
            };
            if let Some(date) = pending {
                return Some(self.format_display(date, locale));
            }
        }
        let bound = if is_end {
            self.props.range.1.as_deref()
        } else {
            self.props.range.0.as_deref()
        };
        bound
            .and_then(|value| parse_bound_date_with(&self.props, value))
            .map(|date| self.format_display(date, locale))
    }

    fn format_display(&self, date: NaiveDate, locale: Locale) -> SharedString {
        self.format_selected(date, self.props.format.as_deref(), locale)
    }

    fn format_bound(&self, date: NaiveDate) -> SharedString {
        self.format_selected(date, self.props.value_format.as_deref(), Locale::English)
    }

    fn format_selected(
        &self,
        date: NaiveDate,
        pattern: Option<&str>,
        locale: Locale,
    ) -> SharedString {
        if self.props.picker_type != DatePickerType::DateTime {
            let pattern = pattern.unwrap_or(self.props.picker_type.default_format());
            return format_date_pattern(date, pattern, locale).into();
        }

        let time_format = self.props.effective_time_format();
        if let Some(pattern) = pattern.filter(|pattern| pattern_has_time(pattern)) {
            return format_pattern(date, Some(self.time), pattern, locale).into();
        }
        let date = format_date_pattern(date, pattern.unwrap_or("%Y-%m-%d"), locale);
        format!("{date} {}", format_time(self.time, time_format)).into()
    }

    /// Updates the datetime time part without committing; the confirm action
    /// emits the combined value.
    fn set_time(&mut self, time: chrono::NaiveTime, _window: &mut Window, _cx: &mut App) {
        if self.props.disabled || self.props.readonly {
            return;
        }
        self.time = time;
        let date = self.selected_date().unwrap_or(self.left_date);
        self.draft = Some(self.format_bound(date).to_string());
    }

    fn accept_input(&mut self, value: SharedString) {
        if self.props.disabled || self.props.readonly || !self.props.editable {
            return;
        }
        self.draft = Some(value.to_string());
    }

    /// Buffers a typed value from one side of the range control without
    /// committing it, so the field keeps showing what the user typed.
    fn accept_side_input(&mut self, is_end: bool, value: SharedString) {
        if self.props.disabled || self.props.readonly || !self.props.editable {
            return;
        }
        if is_end {
            self.end_input = Some(value.to_string());
        } else {
            self.start_input = Some(value.to_string());
        }
    }

    /// Commits a typed value from one side of the range control, keeping the
    /// other side's committed value.
    fn commit_side_input(
        &mut self,
        is_end: bool,
        value: Option<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.props.disabled || self.props.readonly {
            return;
        }
        let (start, end) = match self.props.bound_value() {
            BoundValue::Range(start, end) => (start, end),
            _ => (None, None),
        };
        let Some(value) = value else {
            self.start_input = None;
            self.end_input = None;
            self.clear(window, cx);
            return;
        };
        let side = if value.is_empty() {
            None
        } else {
            parse_input_date_with(&self.props, &value).map(|date| self.format_bound(date))
        };
        let (start, end) = if is_end { (start, side) } else { (side, end) };
        if start.is_some() || end.is_some() {
            self.emit_range(start, end, window, cx);
        } else {
            self.clear(window, cx);
        }
        self.start_input = None;
        self.end_input = None;
    }

    /// Opens the panel with the given side of the range active, so clicking
    /// the end field picks the end date first.
    fn open_at_side(&mut self, is_end: bool, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.props.readonly {
            return;
        }
        if !self.open {
            self.set_open(true, window, cx);
        }
        self.selecting_end = is_end;
    }

    fn commit(&mut self, value: Option<SharedString>, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.props.readonly {
            return;
        }
        let Some(value) = value else {
            self.clear(window, cx);
            return;
        };
        if self.props.picker_type.is_range() {
            if let Some((start, end)) = self.parse_range_input(&value) {
                self.emit_range(start, end, window, cx);
            }
        } else if self.props.picker_type.is_multiple() {
            let values = value
                .split(',')
                .filter_map(|value| parse_input_date_with(&self.props, value.trim()))
                .map(|date| self.format_bound(date))
                .collect();
            self.emit_multiple(values, window, cx);
        } else if value.is_empty() {
            self.emit_single(None, window, cx);
        } else if let Some(date) = parse_input_date_with(&self.props, &value) {
            if self.props.picker_type == DatePickerType::DateTime
                && let Some(time) = parse_input_time_with(&self.props, &value)
            {
                self.time = time;
            }
            self.emit_single(Some(self.format_bound(date)), window, cx);
        }
        self.draft = None;
    }

    fn parse_range_input(
        &self,
        value: &str,
    ) -> Option<(Option<SharedString>, Option<SharedString>)> {
        let separator = self.props.range_separator.as_ref();
        if separator.is_empty() {
            return None;
        }
        for (index, _) in value.match_indices(separator) {
            let start = &value[..index];
            let end = &value[index + separator.len()..];
            let start = parse_input_date_with(&self.props, start.trim());
            let end = parse_input_date_with(&self.props, end.trim());
            if start.is_some() || end.is_some() {
                return Some((
                    start.map(|date| self.format_bound(date)),
                    end.map(|date| self.format_bound(date)),
                ));
            }
        }
        None
    }

    fn emit_single(&mut self, value: Option<SharedString>, window: &mut Window, cx: &mut App) {
        self.props.value = value.clone();
        self.last_value = BoundValue::Single(value.clone());
        if let Some(handler) = self.handlers.onchange.clone() {
            handler(value, window, cx);
        }
    }

    fn emit_range(
        &mut self,
        start: Option<SharedString>,
        end: Option<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.props.range = (start.clone(), end.clone());
        self.last_value = BoundValue::Range(start.clone(), end.clone());
        if let Some(handler) = self.handlers.onrangechange.clone() {
            handler(start, end, window, cx);
        }
    }

    fn emit_multiple(&mut self, values: Vec<SharedString>, window: &mut Window, cx: &mut App) {
        self.props.multiple = values.clone();
        self.last_value = BoundValue::Multiple(values.clone());
        if let Some(handler) = self.handlers.onmultiplechange.clone() {
            handler(values, window, cx);
        }
    }

    fn select_date(&mut self, date: NaiveDate, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.props.readonly || self.props.disabled_on(date) {
            return;
        }
        let date = start_of_unit(date, self.props.picker_type.unit());
        if self.props.picker_type.is_range() {
            if !self.selecting_end {
                self.range_start = Some(date);
                self.range_end = None;
                self.range_hover = None;
                self.selecting_end = true;
            } else {
                let start = self.range_start.unwrap_or(date);
                let (start, end) = if date < start {
                    (date, start)
                } else {
                    (start, date)
                };
                self.range_start = Some(start);
                self.range_end = Some(end);
                self.selecting_end = false;
                self.emit_range(
                    Some(self.format_bound(start)),
                    Some(self.format_bound(end)),
                    window,
                    cx,
                );
                self.set_open(false, window, cx);
            }
        } else if self.props.picker_type.is_multiple() {
            let value = self.format_bound(date);
            let mut values = self.props.multiple.clone();
            if let Some(index) = values.iter().position(|candidate| candidate == &value) {
                values.remove(index);
            } else {
                values.push(value);
            }
            self.emit_multiple(values, window, cx);
        } else if self.props.picker_type == DatePickerType::DateTime {
            self.left_date = date;
            self.draft = Some(self.format_bound(date).to_string());
        } else {
            self.emit_single(Some(self.format_bound(date)), window, cx);
            self.set_open(false, window, cx);
        }
    }

    fn select_header_date(
        &mut self,
        side: PanelSide,
        date: NaiveDate,
        next_view: PanelView,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.props.disabled || self.props.readonly {
            return;
        }
        match side {
            PanelSide::Left => {
                self.left_date = date;
                self.left_view = next_view;
                if !self.props.unlink_panels && self.props.picker_type.is_range() {
                    self.right_date = shift_by_unit(date, 1, self.props.picker_type.unit());
                    self.right_view = next_view;
                }
            }
            PanelSide::Right => {
                self.right_date = date;
                self.right_view = next_view;
                if !self.props.unlink_panels && self.props.picker_type.is_range() {
                    self.left_date = shift_by_unit(date, -1, self.props.picker_type.unit());
                    self.left_view = next_view;
                }
            }
        }
        if side == PanelSide::Left {
            // The cursor is meaningless in the date grid but must follow the
            // new page when drilling between unit views.
            if next_view == PanelView::Date {
                self.unit_cursor = None;
            } else {
                self.anchor_unit_cursor();
            }
        }
        if self.props.picker_type == DatePickerType::Date && !self.props.picker_type.is_range() {
            self.emit_single(Some(self.format_bound(date)), window, cx);
        }
    }

    fn shift_panel(&mut self, side: PanelSide, months: i32, years: i32) {
        if self.props.disabled || self.props.readonly {
            return;
        }
        let apply = |date: NaiveDate| {
            let date = if years == 0 {
                date
            } else {
                shift_year(date, years)
            };
            if months == 0 {
                date
            } else {
                shift_month(date, months)
            }
        };
        match side {
            PanelSide::Left => {
                self.left_date = apply(self.left_date);
                if !self.props.unlink_panels && self.props.picker_type.is_range() {
                    self.right_date = apply(self.right_date);
                }
            }
            PanelSide::Right => {
                self.right_date = apply(self.right_date);
                if !self.props.unlink_panels && self.props.picker_type.is_range() {
                    self.left_date = apply(self.left_date);
                }
            }
        }
    }

    /// Flips the panel by one page of the current view: a decade in the year
    /// grid, a year in the month/quarter grids, a month in the date grid.
    fn shift_unit_page(&mut self, side: PanelSide, direction: i32) {
        match self.panel_view(side) {
            PanelView::Year => self.shift_panel(side, 0, direction * 10),
            PanelView::Month | PanelView::Quarter => self.shift_panel(side, 0, direction),
            PanelView::Date => self.shift_panel(side, direction, 0),
        }
    }

    /// Moves the keyboard cursor in a month/year/quarter panel. The cursor
    /// keeps a highlighted cell on every page flip, so keyboard users always
    /// see which option Enter will activate.
    fn move_unit_cursor(&mut self, direction: i32) {
        let view = self.left_view;
        let unit = match view {
            PanelView::Month => DateUnit::Month,
            PanelView::Year => DateUnit::Year,
            PanelView::Quarter => DateUnit::Quarter,
            PanelView::Date => return,
        };
        let current = self
            .unit_cursor
            .or_else(|| self.selected_date())
            .map(|date| start_of_unit(date, unit))
            .unwrap_or_else(|| start_of_unit(self.left_date, unit));
        // Scan in the travel direction until an enabled unit is found; the
        // bound keeps a fully disabled calendar from trapping the cursor.
        let mut next = current;
        for _ in 0..24 {
            next = shift_by_unit(next, direction, unit);
            if !self.props.unit_disabled(next, unit) {
                break;
            }
        }
        if self.props.unit_disabled(next, unit) {
            return;
        }
        self.unit_cursor = Some(next);
        // Flip the page when the cursor leaves it, keeping linked range
        // panels in step like the header navigation does.
        if !unit_in_page(next, self.left_date, view) {
            let (months, years) = match view {
                PanelView::Month | PanelView::Quarter => {
                    ((next.year() - self.left_date.year()) * 12, 0)
                }
                PanelView::Year => (0, next.year() - self.left_date.year()),
                PanelView::Date => (0, 0),
            };
            self.left_date = next;
            if !self.props.unlink_panels && self.props.picker_type.is_range() {
                self.right_date = shift_month(shift_year(self.right_date, years), months);
            }
        }
    }

    /// Anchors the cursor to the current page after the page moved through
    /// the header buttons or page-up/page-down, so the next arrow press
    /// continues from a visible cell instead of pulling the page back.
    fn anchor_unit_cursor(&mut self) {
        let view = self.left_view;
        let unit = match view {
            PanelView::Month => DateUnit::Month,
            PanelView::Year => DateUnit::Year,
            PanelView::Quarter => DateUnit::Quarter,
            PanelView::Date => return,
        };
        let anchor = self
            .selected_date()
            .filter(|date| unit_in_page(*date, self.left_date, view))
            .unwrap_or(self.left_date);
        self.unit_cursor = Some(start_of_unit(anchor, unit));
    }

    /// Activates the highlighted unit cell exactly like a pointer click:
    /// date pickers drill into the next view, month/year/quarter pickers
    /// commit the unit.
    fn activate_unit_cursor(&mut self, window: &mut Window, cx: &mut App) {
        let Some(cursor) = self.unit_cursor else {
            return;
        };
        let view = self.left_view;
        if view == PanelView::Date {
            return;
        }
        let cell_date = start_of_unit(
            cursor,
            match view {
                PanelView::Month => DateUnit::Month,
                PanelView::Year => DateUnit::Year,
                PanelView::Quarter => DateUnit::Quarter,
                PanelView::Date => DateUnit::Day,
            },
        );
        if unit_cell_drills(self.props.picker_type) {
            let next_view = drill_view(self.props.picker_type, view);
            self.select_header_date(PanelSide::Left, cell_date, next_view, window, cx);
            if next_view == PanelView::Date {
                self.unit_cursor = None;
            }
        } else {
            self.select_date(cell_date, window, cx);
        }
    }

    fn move_selection(&mut self, days: i64, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.props.readonly {
            return;
        }
        let current = self
            .range_start
            .or_else(|| {
                self.props
                    .value
                    .as_deref()
                    .and_then(|value| parse_bound_date_with(&self.props, value))
            })
            .unwrap_or(self.left_date);
        let Some(mut next) = current.checked_add_signed(chrono::Duration::days(days)) else {
            return;
        };
        // Keyboard navigation never lands on a date the host disabled: keep
        // moving in the travel direction until an enabled date is found. The
        // scan is bounded so a fully disabled calendar cannot loop forever.
        let direction = if days >= 0 { 1 } else { -1 };
        for _ in 0..366 {
            if !self.props.disabled_on(next) {
                break;
            }
            let Some(candidate) = next.checked_add_signed(chrono::Duration::days(direction)) else {
                return;
            };
            next = candidate;
        }
        if self.props.disabled_on(next) {
            return;
        }
        self.left_date = next;
        self.right_date = shift_by_unit(next, 1, self.props.picker_type.unit());
        self.draft = Some(self.format_bound(next).to_string());
        if !self.props.picker_type.is_range() && !self.props.picker_type.is_multiple() {
            self.emit_single(Some(self.format_bound(next)), window, cx);
        }
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.props.readonly {
            return;
        }
        if self.props.picker_type.is_range() {
            if let (Some(start), Some(end)) = (self.range_start, self.range_end) {
                let (start, end) = if start <= end {
                    (start, end)
                } else {
                    (end, start)
                };
                self.emit_range(
                    Some(self.format_bound(start)),
                    Some(self.format_bound(end)),
                    window,
                    cx,
                );
                self.set_open(false, window, cx);
            }
        } else if self.props.picker_type.is_multiple() {
            self.emit_multiple(self.props.multiple.clone(), window, cx);
            self.set_open(false, window, cx);
        } else if self.props.picker_type == DatePickerType::DateTime {
            let date = self.selected_date().unwrap_or(self.left_date);
            // A typed draft can name a date the host disabled; confirm is a
            // commit entry point and shares the disabled rule.
            if self.props.disabled_on(date) {
                return;
            }
            self.emit_single(Some(self.format_bound(date)), window, cx);
            self.set_open(false, window, cx);
        } else if let Some(date) = self.selected_date() {
            self.select_date(date, window, cx);
        }
    }

    fn apply_shortcut(&mut self, shortcut: DatePickerShortcut, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.props.readonly {
            return;
        }
        let (start, end) = shortcut.bounds();
        if self
            .props
            .disabled_date
            .as_ref()
            .is_some_and(|disabled| disabled(start) || disabled(end))
        {
            return;
        }
        self.left_date = start;
        if self.props.picker_type.is_range() {
            self.range_start = Some(start);
            self.range_end = Some(end);
            self.selecting_end = false;
            self.emit_range(
                Some(self.format_bound(start)),
                Some(self.format_bound(end)),
                window,
                cx,
            );
        } else if self.props.picker_type.is_multiple() {
            let start = self.format_bound(start);
            let values = if start == self.format_bound(end) {
                vec![start]
            } else {
                vec![start, self.format_bound(end)]
            };
            self.emit_multiple(values, window, cx);
        } else {
            self.emit_single(Some(self.format_bound(start)), window, cx);
        }
        self.set_open(false, window, cx);
    }

    fn clear(&mut self, window: &mut Window, cx: &mut App) {
        if self.props.picker_type.is_range() {
            self.emit_range(None, None, window, cx);
        } else if self.props.picker_type.is_multiple() {
            self.emit_multiple(Vec::new(), window, cx);
        } else {
            self.emit_single(None, window, cx);
        }
        self.draft = None;
        if let Some(handler) = self.handlers.onclear.clone() {
            handler(window, cx);
        }
        self.set_open(false, window, cx);
    }

    fn key(&mut self, key: &str, window: &mut Window, cx: &mut App) -> bool {
        if self.props.disabled || self.props.readonly {
            return false;
        }
        match key {
            // While the panel is closed the input owns the caret and IME
            // composition; navigation keys must reach it instead of being
            // swallowed by the calendar.
            "left" | "right" | "up" | "down" | "page-up" | "page-down" if !self.open => false,
            "left" => {
                if self.left_view == PanelView::Date {
                    self.move_selection(-1, window, cx);
                } else {
                    self.move_unit_cursor(-1);
                }
                true
            }
            "right" => {
                if self.left_view == PanelView::Date {
                    self.move_selection(1, window, cx);
                } else {
                    self.move_unit_cursor(1);
                }
                true
            }
            "up" => {
                if self.left_view == PanelView::Date {
                    self.move_selection(-7, window, cx);
                } else {
                    self.move_unit_cursor(-4);
                }
                true
            }
            "down" => {
                if self.left_view == PanelView::Date {
                    self.move_selection(7, window, cx);
                } else {
                    self.move_unit_cursor(4);
                }
                true
            }
            "page-up" => {
                self.shift_unit_page(PanelSide::Left, -1);
                self.anchor_unit_cursor();
                true
            }
            "page-down" => {
                self.shift_unit_page(PanelSide::Left, 1);
                self.anchor_unit_cursor();
                true
            }
            "enter" => {
                if self.unit_cursor.is_some() && self.left_view != PanelView::Date {
                    self.activate_unit_cursor(window, cx);
                } else if self.props.picker_type == DatePickerType::DateTime && self.open {
                    // The datetime panel commits through Confirm; Enter is the
                    // keyboard equivalent of pressing the button.
                    self.confirm(window, cx);
                } else if let Some(date) = self.selected_date() {
                    self.select_date(date, window, cx);
                } else {
                    self.set_open(true, window, cx);
                }
                true
            }
            "escape" => {
                self.set_open(false, window, cx);
                true
            }
            _ => false,
        }
    }

    fn selected_date(&self) -> Option<NaiveDate> {
        self.draft
            .as_deref()
            .and_then(|value| parse_bound_date_with(&self.props, value))
            .or_else(|| {
                self.props
                    .value
                    .as_deref()
                    .and_then(|value| parse_bound_date_with(&self.props, value))
            })
            .or(self.range_start)
    }
}

/// An Element Plus date picker.
#[derive(IntoElement)]
#[must_use]
pub struct DatePicker {
    scrollbar_always: bool,
    id: ElementId,
    #[cfg(test)]
    state: Option<gpui::Entity<DatePickerState>>,
    value: Option<SharedString>,
    range: (Option<SharedString>, Option<SharedString>),
    multiple: Vec<SharedString>,
    picker_type: DatePickerType,
    size: InputSize,
    disabled: bool,
    readonly: bool,
    editable: bool,
    clearable: bool,
    placeholder: Option<SharedString>,
    start_placeholder: Option<SharedString>,
    end_placeholder: Option<SharedString>,
    range_separator: SharedString,
    accessibility_label: Option<SharedString>,
    prefix_icon: Option<Icon>,
    format: Option<String>,
    value_format: Option<String>,
    time_format: Option<TimeFormat>,
    shortcuts: Vec<DatePickerShortcut>,
    default_value: Option<SharedString>,
    unlink_panels: bool,
    single_panel: bool,
    disabled_date: Option<DisabledDate>,
    show_now: bool,
    show_confirm: bool,
    show_week_number: bool,
    active_color: Option<Hsla>,
    onchange: Option<ChangeHandler>,
    onrangechange: Option<RangeChangeHandler>,
    onmultiplechange: Option<MultipleChangeHandler>,
    onvisiblechange: Option<VisibleHandler>,
    onclear: Option<FocusHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
}

/// Creates a date picker.
#[track_caller]
pub fn el_date_picker() -> DatePicker {
    DatePicker::new()
}

impl Default for DatePicker {
    fn default() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            #[cfg(test)]
            state: None,
            value: None,
            range: (None, None),
            multiple: Vec::new(),
            picker_type: DatePickerType::Date,
            size: InputSize::Default,
            disabled: false,
            readonly: false,
            editable: true,
            clearable: true,
            placeholder: None,
            start_placeholder: None,
            end_placeholder: None,
            range_separator: "-".into(),
            accessibility_label: None,
            prefix_icon: None,
            format: None,
            value_format: None,
            time_format: None,
            shortcuts: Vec::new(),
            default_value: None,
            unlink_panels: false,
            single_panel: false,
            disabled_date: None,
            show_now: true,
            show_confirm: false,
            show_week_number: false,
            active_color: None,
            onchange: None,
            onrangechange: None,
            onmultiplechange: None,
            onvisiblechange: None,
            onclear: None,
            onfocus: None,
            onblur: None,
        }
    }
}

impl DatePicker {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    #[cfg(test)]
    fn state(mut self, state: gpui::Entity<DatePickerState>) -> Self {
        self.state = Some(state);
        self
    }

    pub fn value(mut self, value: Option<SharedString>) -> Self {
        self.value = value;
        self
    }

    pub fn value_range(mut self, start: Option<SharedString>, end: Option<SharedString>) -> Self {
        self.range = (start, end);
        self.picker_type = DatePickerType::DateRange;
        self
    }

    pub fn values(mut self, values: impl IntoIterator<Item = SharedString>) -> Self {
        self.multiple = values.into_iter().collect();
        self
    }

    pub fn picker_type(mut self, picker_type: DatePickerType) -> Self {
        self.picker_type = picker_type;
        self
    }

    pub fn range(mut self, range: bool) -> Self {
        if range {
            self.picker_type = DatePickerType::DateRange;
        }
        self
    }

    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    pub fn large(self) -> Self {
        self.size(InputSize::Large)
    }

    pub fn small(self) -> Self {
        self.size(InputSize::Small)
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn start_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.start_placeholder = Some(placeholder.into());
        self
    }

    pub fn end_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.end_placeholder = Some(placeholder.into());
        self
    }

    pub fn range_separator(mut self, separator: impl Into<SharedString>) -> Self {
        self.range_separator = separator.into();
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn prefix_icon(mut self, icon: Icon) -> Self {
        self.prefix_icon = Some(icon);
        self
    }

    /// Sets the display pattern using YYYY, YY, MM, DD, MMM, Q, WW, HH, mm,
    /// and ss tokens.
    ///
    /// For [`DatePickerType::DateTime`], the pattern may include both date and
    /// time tokens. If it only contains date tokens, the selected time is
    /// appended using [`time_format`](Self::time_format).
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Sets the bound-value pattern using the same tokens as
    /// [`format`](Self::format).
    pub fn value_format(mut self, format: impl Into<String>) -> Self {
        self.value_format = Some(format.into());
        self
    }

    /// Sets the precision used by the datetime time picker and for the time
    /// part appended to a date-only [`format`](Self::format) pattern.
    ///
    /// The default is `HH:mm:ss`. When `format` contains `HH:mm` or
    /// `HH:mm:ss`, the precision is inferred from it; an explicit
    /// `time_format` call wins over that inference.
    pub fn time_format(mut self, format: TimeFormat) -> Self {
        self.time_format = Some(format);
        self
    }

    /// Adds a quick date choice to the panel sidebar.
    pub fn shortcut(mut self, shortcut: DatePickerShortcut) -> Self {
        self.shortcuts.push(shortcut);
        self
    }

    /// Adds several quick date choices to the panel sidebar.
    pub fn shortcuts(mut self, shortcuts: impl IntoIterator<Item = DatePickerShortcut>) -> Self {
        self.shortcuts.extend(shortcuts);
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn unlink_panels(mut self, unlink: bool) -> Self {
        self.unlink_panels = unlink;
        self
    }

    /// Forces one panel for ranges, even when the window can fit two.
    /// Narrow windows automatically use one panel regardless of this flag.
    pub fn single_panel(mut self, single: bool) -> Self {
        self.single_panel = single;
        self
    }

    pub fn disabled_date(mut self, disabled: impl Fn(NaiveDate) -> bool + 'static) -> Self {
        self.disabled_date = Some(Rc::new(disabled));
        self
    }

    pub fn show_now(mut self, show: bool) -> Self {
        self.show_now = show;
        self
    }

    pub fn show_confirm(mut self, show: bool) -> Self {
        self.show_confirm = show;
        self
    }

    pub fn show_week_number(mut self, show: bool) -> Self {
        self.show_week_number = show;
        self
    }

    #[track_caller]
    /// Overrides the selected day, today marker, and header hover accent.
    pub fn active_color(mut self, color: impl Into<Hsla>) -> Self {
        self.active_color = Some(color.into());
        self
    }

    pub fn onchange(
        mut self,
        handler: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onchange = Some(Rc::new(handler));
        self
    }

    #[track_caller]
    pub fn onrangechange(
        mut self,
        handler: impl Fn(Option<SharedString>, Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onrangechange = Some(Rc::new(handler));
        self
    }

    #[track_caller]
    pub fn onmultiplechange(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onmultiplechange = Some(Rc::new(handler));
        self
    }

    #[track_caller]
    pub fn onvisiblechange(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onvisiblechange = Some(Rc::new(handler));
        self
    }

    #[track_caller]
    pub fn onclear(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onclear = Some(Rc::new(handler));
        self
    }

    pub fn onfocus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onfocus = Some(Rc::new(handler));
        self
    }

    pub fn onblur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onblur = Some(Rc::new(handler));
        self
    }
}

fn measure(
    state: gpui::Entity<DatePickerState>,
    popup: bool,
    control_height: Option<f32>,
) -> AnyElement {
    let canvas = gpui::canvas(
        move |bounds: Bounds<Pixels>, _, cx: &mut App| {
            let bounds = if let Some(height) = control_height {
                gpui::Bounds::new(bounds.origin, gpui::size(bounds.size.width, px(height)))
            } else {
                bounds
            };
            state.update(cx, |state, _| {
                if popup {
                    state.popup_bounds = Some(bounds);
                } else {
                    state.bounds = Some(bounds);
                }
            });
        },
        |_, _, _, _| {},
    );
    if popup {
        canvas.absolute().inset_0().into_any_element()
    } else {
        canvas.w_full().h(px(0.)).into_any_element()
    }
}

/// Renders one field of the range control; the container supplies the shared
/// border and background.
#[allow(clippy::too_many_arguments)]
fn render_range_field(
    state: gpui::Entity<DatePickerState>,
    id: Arc<ElementId>,
    size: InputSize,
    disabled: bool,
    readonly: bool,
    is_end: bool,
    placeholder: SharedString,
    value: SharedString,
    prefix: Option<Icon>,
    suffix: Option<Div>,
    accessibility_label: Option<SharedString>,
) -> Div {
    let mut input = el_input()
        .id(ElementId::NamedChild(
            id,
            if is_end { "end-input" } else { "start-input" }.into(),
        ))
        .value(value)
        .placeholder(placeholder)
        .size(size)
        .borderless(true)
        .disabled(disabled)
        .readonly(readonly)
        .onmousedown({
            let state = state.clone();
            move |_, window, cx| {
                // Input consumes the click after placing its caret. Open here,
                // but let it continue processing text selection and focus.
                state.update(cx, |state, cx| state.open_at_side(is_end, window, cx));
                window.refresh();
                false
            }
        })
        .when_some(prefix, |el, prefix| el.prefix(prefix))
        .when_some(suffix, |el, suffix| el.suffix(suffix))
        .oninput({
            let state = state.clone();
            move |reported, _, cx| {
                state.update(cx, |state, _| state.accept_side_input(is_end, reported))
            }
        })
        .onchange({
            let state = state.clone();
            move |reported, window, cx| {
                state.update(cx, |state, cx| {
                    state.commit_side_input(is_end, Some(reported), window, cx)
                });
            }
        })
        .onfocus({
            let state = state.clone();
            move |window, cx| {
                state.update(cx, |state, cx| {
                    if let Some(handler) = state.handlers.onfocus.clone() {
                        handler(window, cx);
                    }
                });
                window.refresh();
            }
        })
        .onblur({
            let state = state.clone();
            move |window, cx| {
                state.update(cx, |state, cx| {
                    if let Some(handler) = state.handlers.onblur.clone() {
                        handler(window, cx);
                    }
                });
            }
        })
        .on_key_down_filter({
            let state = state.clone();
            move |event, window, cx| {
                let handled =
                    state.update(cx, |state, cx| state.key(&event.keystroke.key, window, cx));
                if handled {
                    window.refresh();
                }
                handled
            }
        });
    if let Some(label) = accessibility_label {
        input = input.aria_label(label);
    }
    let wrapper = div().flex_1().min_w_0().debug_selector(move || {
        if is_end {
            "date-picker-range-end"
        } else {
            "date-picker-range-start"
        }
        .into()
    });
    // Text clicks are handled by the Input filter above. This also covers
    // the end half's surrounding space without opening the start side.
    let wrapper = if is_end {
        wrapper.on_mouse_down(MouseButton::Left, {
            let state = state.clone();
            move |_, window, cx| {
                if !disabled && !readonly {
                    state.update(cx, |state, cx| state.open_at_side(true, window, cx));
                    window.refresh();
                }
                cx.stop_propagation();
            }
        })
    } else {
        wrapper
    };
    wrapper.child(input)
}

/// Renders the range picker as start and end fields sharing one container,
/// like upstream's two input boxes with a separator between them.
#[allow(clippy::too_many_arguments)]
fn render_range_control(
    state: gpui::Entity<DatePickerState>,
    id: ElementId,
    props: DatePickerProps,
    size: InputSize,
    theme: Theme,
    locale: Locale,
    prefix: Icon,
    open: bool,
    clearable: bool,
    accessibility_label: Option<SharedString>,
    cx: &App,
) -> Div {
    let disabled = props.disabled;
    let readonly = props.readonly || !props.editable;
    let accent = props.active_color.unwrap_or(theme.colors().brand).to_rgb();
    let border = if disabled {
        rgb(theme.border(true))
    } else if open {
        accent
    } else {
        rgb(theme.border(false))
    };
    let hover_border = rgb(if theme.dark {
        crate::theme::mix(theme.background(), 0xf5f8ff, 40)
    } else {
        0xc0c4cc
    });
    let bg = if disabled {
        rgb(theme.fill(crate::theme::Fill::Light))
    } else {
        rgb(theme.control_background())
    };
    let start_placeholder = props
        .start_placeholder
        .clone()
        .unwrap_or_else(|| locale.date_picker_start_placeholder().into());
    let end_placeholder = props
        .end_placeholder
        .clone()
        .unwrap_or_else(|| locale.date_picker_end_placeholder().into());
    let separator = props.range_separator.clone();
    let start_value = state
        .read(cx)
        .side_display(false, locale)
        .unwrap_or_default();
    let end_value = state
        .read(cx)
        .side_display(true, locale)
        .unwrap_or_default();
    let show_clear = clearable && (!start_value.is_empty() || !end_value.is_empty());

    let suffix = div()
        .flex()
        .items_center()
        .gap(px(4.))
        .child(
            div()
                .id(ElementId::NamedChild(Arc::new(id.clone()), "clear".into()))
                .w(px(20.))
                .h(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .role(gpui::Role::Button)
                .aria_label(locale.input_clear())
                .child(el_component_icon("circle-close").size(size.font_size()))
                .text_color(rgb(theme.disabled_text()))
                .hover(|style| style.text_color(rgb(theme.secondary_text())))
                .when(!show_clear, |el| el.opacity(0.))
                .on_mouse_down(MouseButton::Left, {
                    let state = state.clone();
                    move |_, window, cx| {
                        cx.stop_propagation();
                        state.update(cx, |state, cx| state.clear(window, cx));
                        window.refresh();
                    }
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .text_color(rgb(theme.disabled_text()))
                .child(
                    el_component_icon("arrow-down")
                        .size(size.font_size())
                        .rotate(if open { std::f32::consts::PI } else { 0. }),
                ),
        );

    div()
        .flex()
        .items_center()
        .w_full()
        .h(px(size.height()))
        .rounded(px(if size == InputSize::Small {
            theme.radii().small_control
        } else {
            theme.radii().control
        }))
        .border_1()
        .border_color(border)
        .bg(bg)
        .when(!disabled && !open, |el| {
            el.hover(|style| style.border_color(hover_border))
        })
        // A click anywhere in the control (border, separator, arrow) opens the
        // start side; the end half consumes its own click first.
        .on_mouse_down(MouseButton::Left, {
            let state = state.clone();
            move |_, window, cx| {
                if !disabled && !readonly {
                    state.update(cx, |state, cx| state.open_at_side(false, window, cx));
                    window.refresh();
                }
            }
        })
        .child(render_range_field(
            state.clone(),
            Arc::new(id.clone()),
            size,
            disabled,
            readonly,
            false,
            start_placeholder,
            start_value,
            Some(prefix),
            None,
            accessibility_label.clone(),
        ))
        .child(
            div()
                .px(px(4.))
                .text_size(px(size.font_size()))
                .text_color(rgb(theme.disabled_text()))
                .child(separator),
        )
        .child(render_range_field(
            state,
            Arc::new(id),
            size,
            disabled,
            readonly,
            true,
            end_placeholder,
            end_value,
            None,
            Some(suffix),
            accessibility_label,
        ))
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let DatePicker {
            scrollbar_always,
            id,
            #[cfg(test)]
                state: provided_state,
            value,
            range,
            multiple,
            picker_type,
            size,
            disabled,
            readonly,
            editable,
            clearable,
            placeholder,
            start_placeholder,
            end_placeholder,
            range_separator,
            accessibility_label,
            prefix_icon,
            format,
            value_format,
            time_format,
            shortcuts,
            default_value,
            unlink_panels,
            single_panel,
            disabled_date,
            show_now,
            show_confirm,
            show_week_number,
            active_color,
            onchange,
            onrangechange,
            onmultiplechange,
            onvisiblechange,
            onclear,
            onfocus,
            onblur,
        } = self;
        let props = DatePickerProps {
            value: value.clone(),
            range: range.clone(),
            multiple: multiple.clone(),
            picker_type,
            disabled,
            readonly,
            editable,
            format,
            value_format,
            time_format,
            shortcuts,
            default_value,
            start_placeholder,
            end_placeholder,
            range_separator,
            unlink_panels,
            single_panel,
            disabled_date,
            show_now,
            show_confirm,
            show_week_number,
            active_color,
        };
        let handlers = DatePickerHandlers {
            onchange,
            onrangechange,
            onmultiplechange,
            onvisiblechange,
            onclear,
            onfocus,
            onblur,
        };
        #[cfg(test)]
        let state = provided_state.unwrap_or_else(|| {
            window.use_keyed_state(id.clone(), cx, |_, _| DatePickerState::default())
        });
        #[cfg(not(test))]
        let state = window.use_keyed_state(id.clone(), cx, |_, _| DatePickerState::default());
        state.update(cx, |state, _| {
            state.props = props.clone();
            state.handlers = handlers;
        });
        state.update(cx, |state, _| state.sync_value(props.bound_value()));
        let locale = Locale::current(cx);
        let open = state.read(cx).open && !disabled && !readonly;
        let popup_layer = layers::sync(window, cx, open, &state, |state| &state.layer);
        let display = state
            .read(cx)
            .draft
            .clone()
            .unwrap_or_else(|| state.read(cx).display_value(locale));
        let theme = Theme::current(cx);
        let placeholder = placeholder.unwrap_or_else(|| state.read(cx).placeholder(locale));
        let prefix = prefix_icon.unwrap_or_else(|| el_component_icon("calendar"));
        let mut input = el_input()
            .id(ElementId::NamedChild(Arc::new(id.clone()), "input".into()))
            .value(display)
            .placeholder(placeholder)
            .size(size)
            .radius(crate::InputRadius::themed_or(
                &theme,
                size,
                crate::InputRadius::Small,
            ))
            .disabled(disabled)
            .readonly(readonly || !editable)
            .clearable(clearable)
            .prefix(prefix.clone().size(size.font_size()))
            .suffix(
                div()
                    .flex()
                    .items_center()
                    .text_color(rgb(theme.disabled_text()))
                    .child(
                        el_component_icon("arrow-down")
                            .size(size.font_size())
                            .rotate(if open { std::f32::consts::PI } else { 0. }),
                    ),
            )
            .oninput({
                let state = state.clone();
                move |reported, _, cx| state.update(cx, |state, _| state.accept_input(reported))
            })
            .onmousedown({
                let state = state.clone();
                move |_, window, cx| {
                    if !disabled && !readonly {
                        let open = !state.read(cx).open;
                        state.update(cx, |state, cx| state.set_open(open, window, cx));
                        window.refresh();
                    }
                    false
                }
            })
            .onchange({
                let state = state.clone();
                move |reported, window, cx| {
                    state.update(cx, |state, cx| state.commit(Some(reported), window, cx));
                }
            })
            .onfocus({
                let state = state.clone();
                move |window, cx| {
                    state.update(cx, |state, cx| {
                        if let Some(handler) = state.handlers.onfocus.clone() {
                            handler(window, cx);
                        }
                    });
                    window.refresh();
                }
            })
            .onblur({
                let state = state.clone();
                move |window, cx| {
                    state.update(cx, |state, cx| {
                        if let Some(handler) = state.handlers.onblur.clone() {
                            handler(window, cx);
                        }
                    });
                }
            })
            .onclear({
                let state = state.clone();
                move |_, window, cx| {
                    state.update(cx, |state, cx| state.clear(window, cx));
                    window.refresh();
                }
            })
            .on_key_down_filter({
                let state = state.clone();
                move |event, window, cx| {
                    let handled =
                        state.update(cx, |state, cx| state.key(&event.keystroke.key, window, cx));
                    if handled {
                        window.refresh();
                    }
                    handled
                }
            });
        if let Some(label) = &accessibility_label {
            input = input.aria_label(label.clone());
        }
        let is_range = props.picker_type.is_range();
        let control: AnyElement = if is_range {
            render_range_control(
                state.clone(),
                id.clone(),
                props.clone(),
                size,
                theme.clone(),
                locale,
                prefix.size(size.font_size()),
                open,
                clearable,
                accessibility_label.clone(),
                cx,
            )
            .into_any_element()
        } else {
            input.into_any_element()
        };
        let mut root = div()
            .id(id.clone())
            .relative()
            .w_full()
            .child(measure(state.clone(), false, Some(size.height())))
            .child(control)
            .on_mouse_down_out({
                let state = state.clone();
                move |event, window, cx| {
                    let inside_popup = state
                        .read(cx)
                        .popup_bounds
                        .is_some_and(|bounds| bounds.contains(&event.position))
                        || state
                            .read(cx)
                            .bounds
                            .is_some_and(|bounds| bounds.contains(&event.position));
                    if !inside_popup && !state.read(cx).time_popup_open {
                        state.update(cx, |state, cx| state.set_open(false, window, cx));
                        window.refresh();
                    }
                }
            });
        if open && let Some(target) = state.read(cx).bounds {
            let viewport = window.viewport_size();
            let scroll = window
                .use_keyed_state((id.clone(), "panel-scroll"), cx, |_, _| {
                    gpui::ScrollHandle::new()
                })
                .read(cx)
                .clone();
            let mut panel = div()
                .id(ElementId::NamedChild(Arc::new(id.clone()), "panel".into()))
                .debug_selector(|| "date-picker-panel".into())
                .flex()
                .flex_col()
                .max_h((viewport.height - px(8.)).max(px(120.)))
                .overflow_x_scroll()
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .on_scroll(|_, _, cx| cx.stop_propagation())
                .rounded(px(theme.radii().multiline))
                .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
                .border_1()
                .border_color(rgb(theme.border_lighter()))
                .bg(rgb(theme.overlay_background()))
                .shadow(theme.overlay_shadow())
                .occlude();
            let mut dates = div().flex();
            if !props.shortcuts.is_empty() {
                let mut sidebar = div()
                    .id(ElementId::NamedChild(
                        Arc::new(id.clone()),
                        "shortcuts".into(),
                    ))
                    .w(px(110.))
                    .flex_none()
                    .flex_col()
                    .pt(px(6.))
                    .border_r_1()
                    .border_color(rgb(theme.border_lighter()));
                for (index, shortcut) in props.shortcuts.iter().cloned().enumerate() {
                    let text = shortcut.text.clone();
                    let aria = shortcut.text.clone();
                    let state = state.clone();
                    let accent = props.active_color.unwrap_or(theme.colors().brand);
                    sidebar = sidebar.child(
                        div()
                            .id(ElementId::NamedChild(
                                Arc::new(id.clone()),
                                format!("shortcut-{index}").into(),
                            ))
                            .debug_selector(move || format!("date-picker-shortcut-{index}"))
                            .w_full()
                            .h(px(28.))
                            .flex()
                            .items_center()
                            .px(px(12.))
                            .text_size(px(14.))
                            .text_color(rgb(theme.regular_text()))
                            .focusable()
                            .tab_stop(true)
                            .role(gpui::Role::Button)
                            .aria_label(aria)
                            .hover(move |style| style.text_color(accent))
                            .focus_visible(move |style| {
                                style.shadow(vec![gpui::BoxShadow {
                                    color: accent,
                                    offset: point(px(0.), px(0.)),
                                    blur_radius: px(0.),
                                    spread_radius: px(1.),
                                    inset: true,
                                }])
                            })
                            .on_click(move |_, window, cx| {
                                let shortcut = shortcut.clone();
                                state.update(cx, |state, cx| {
                                    state.apply_shortcut(shortcut, window, cx)
                                });
                                window.refresh();
                                cx.stop_propagation();
                            })
                            .child(text),
                    );
                }
                dates = dates.child(sidebar);
            }
            dates = dates.child(render_panel(
                state.clone(),
                PanelSide::Left,
                id.clone(),
                props.clone(),
                theme.clone(),
                cx,
            ));
            let sidebar_width = if props.shortcuts.is_empty() { 0. } else { 110. };
            let two_panels = props.picker_type.is_range()
                && !props.single_panel
                && viewport.width >= px(2. * PANEL_WIDTH + sidebar_width + 10.);
            if two_panels {
                dates = dates.child(
                    render_panel(
                        state.clone(),
                        PanelSide::Right,
                        id.clone(),
                        props.clone(),
                        theme.clone(),
                        cx,
                    )
                    .border_l_1()
                    .border_color(rgb(theme.border_lighter())),
                );
            }
            panel = panel.child(dates);
            let is_datetime = props.picker_type == DatePickerType::DateTime;
            let show_now =
                props.show_now && !props.picker_type.is_range() && !props.picker_type.is_multiple();
            let show_confirm = props.show_confirm || is_datetime;
            if show_now || show_confirm {
                let mut footer = div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(12.))
                    .py(px(4.))
                    .border_t_1()
                    .border_color(rgb(theme.border_lighter()));
                if is_datetime {
                    let time_state = state.clone();
                    let visible_state = state.clone();
                    let time_format = props.effective_time_format();
                    let time_text = state
                        .read(cx)
                        .time
                        .format(time_pattern(time_format))
                        .to_string();
                    footer = footer.child(
                        el_time_picker()
                            .id(ElementId::NamedChild(Arc::new(id.clone()), "time".into()))
                            .size(InputSize::Small)
                            .format(time_format)
                            .value(Some(SharedString::from(time_text)))
                            .onvisiblechange(move |open, window, cx| {
                                visible_state.update(cx, |state, cx| {
                                    state.time_popup_open = open;
                                    cx.notify();
                                });
                                window.refresh();
                            })
                            .onchange(move |value, window, cx| {
                                let Some(value) = value else {
                                    return;
                                };
                                if let Some(time) = parse_time_value(&value, time_format) {
                                    time_state.update(cx, |state, cx| {
                                        state.set_time(time, window, cx);
                                        cx.notify();
                                    });
                                    window.refresh();
                                }
                            }),
                    );
                } else {
                    footer = footer.child(div());
                }
                let mut actions = div().flex().items_center().gap(px(4.));
                if show_now {
                    actions = actions.child(
                        el_button()
                            .id(ElementId::NamedChild(Arc::new(id.clone()), "now".into()))
                            .small()
                            .text()
                            .label(locale.date_picker_now())
                            .onclick({
                                let state = state.clone();
                                move |_, window, cx| {
                                    let now = Local::now();
                                    state.update(cx, |state, cx| {
                                        if state.props.picker_type == DatePickerType::DateTime {
                                            state.time = now.time();
                                            state.select_date(now.date_naive(), window, cx);
                                            // "Now" is a commit action for a datetime
                                            // field: fill the value and close instead
                                            // of waiting for a second Confirm press.
                                            state.confirm(window, cx);
                                        } else {
                                            state.select_date(now.date_naive(), window, cx);
                                        }
                                    });
                                    window.refresh();
                                }
                            }),
                    );
                }
                if show_confirm {
                    actions = actions.child(
                        el_button()
                            .id(ElementId::NamedChild(
                                Arc::new(id.clone()),
                                "confirm".into(),
                            ))
                            .small()
                            .primary()
                            .label(locale.date_picker_confirm())
                            .onclick({
                                let state = state.clone();
                                move |_, window, cx| {
                                    state.update(cx, |state, cx| state.confirm(window, cx));
                                    window.refresh();
                                }
                            }),
                    );
                }
                footer = footer.child(actions);
                panel = panel.child(footer);
            }
            root = root.child(
                deferred(
                    anchored()
                        .attach(target, gpui::Anchor::BottomLeft)
                        .offset(point(px(0.), px(4.)))
                        .snap_to_window_with_margin(px(4.))
                        .child(
                            crate::el_scrollbar()
                                .id((id.clone(), "panel-scrollbar"))
                                .always(scrollbar_always)
                                .decorate(panel, scroll)
                                .child(measure(state.clone(), true, None)),
                        ),
                )
                .with_priority(popup_layer),
            );
        } else {
            state.update(cx, |state, _| state.popup_bounds = None);
        }
        root.into_any_element()
    }
}

const PANEL_WIDTH: f32 = 280.;

fn render_panel(
    state: gpui::Entity<DatePickerState>,
    side: PanelSide,
    id: ElementId,
    props: DatePickerProps,
    theme: Theme,
    cx: &mut App,
) -> Div {
    let locale = Locale::current(cx);
    let accent: Hsla = props.active_color.unwrap_or(theme.colors().brand);
    let range_bg: Hsla = props
        .active_color
        .map(|color| color.opacity(0.12))
        .unwrap_or_else(|| theme.colors().brand.opacity(0.12));
    let (date, view) = state.read(cx).panel(side);
    let today = Local::now().date_naive();
    let selected = state.read(cx).selected_date();
    let range = state.read(cx).range_dates();
    let mut panel = div().w(px(PANEL_WIDTH)).flex_none().flex_col().p(px(12.));
    let child = |name: &str| ElementId::NamedChild(Arc::new(id.clone()), name.into());
    let prev_year = child(&format!("{}-prev-year", side.name()));
    let prev_month = child(&format!("{}-prev-month", side.name()));
    let next_month = child(&format!("{}-next-month", side.name()));
    let next_year = child(&format!("{}-next-year", side.name()));
    let year_label = child(&format!("{}-year-label", side.name()));
    let month_label = child(&format!("{}-month-label", side.name()));
    let mut header = div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(32.))
        .mb(px(8.));
    header = header.child(
        div()
            .flex()
            .items_center()
            .gap(px(2.))
            .child(nav_button(prev_year, "d-arrow-left", theme.clone(), {
                let state = state.clone();
                move |window, cx| {
                    state.update(cx, |state, _| {
                        state.shift_panel(
                            side,
                            0,
                            if state.panel_view(side) == PanelView::Year {
                                -10
                            } else {
                                -1
                            },
                        )
                    });
                    window.refresh();
                }
            }))
            .when(view == PanelView::Date, |el| {
                el.child(nav_button(prev_month, "arrow-left", theme.clone(), {
                    let state = state.clone();
                    move |window, cx| {
                        state.update(cx, |state, _| state.shift_panel(side, -1, 0));
                        window.refresh();
                    }
                }))
            }),
    );
    let year_text = if view == PanelView::Year {
        let start = date.year().div_euclid(10) * 10;
        format!("{start} - {}", start + 9)
    } else {
        date.year().to_string()
    };
    header = header.child(
        div()
            .id(year_label)
            .debug_selector(move || format!("date-picker-year-label-{}", side.name()))
            .px(px(5.))
            .py(px(4.))
            .rounded(px(theme.radii().small_control))
            .text_size(px(16.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(rgb(theme.regular_text()))
            .hover(move |style| style.text_color(accent))
            .child(year_text)
            .on_click({
                let state = state.clone();
                move |_, window, cx| {
                    state.update(cx, |state, _| state.set_panel_view(side, PanelView::Year));
                    window.refresh();
                }
            }),
    );
    if view == PanelView::Date {
        header = header.child(
            div()
                .id(month_label)
                .debug_selector(move || format!("date-picker-month-label-{}", side.name()))
                .px(px(5.))
                .py(px(4.))
                .rounded(px(theme.radii().small_control))
                .text_size(px(16.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(rgb(theme.regular_text()))
                .hover(move |style| style.text_color(accent))
                .child(
                    locale
                        .date_picker_months()
                        .get(date.month() as usize - 1)
                        .cloned()
                        .unwrap_or_else(|| date.month().to_string()),
                )
                .on_click({
                    let state = state.clone();
                    move |_, window, cx| {
                        state.update(cx, |state, _| state.set_panel_view(side, PanelView::Month));
                        window.refresh();
                    }
                }),
        );
    }
    header = header.child(
        div()
            .flex()
            .items_center()
            .gap(px(2.))
            .when(view == PanelView::Date, |el| {
                el.child(nav_button(next_month, "arrow-right", theme.clone(), {
                    let state = state.clone();
                    move |window, cx| {
                        state.update(cx, |state, _| state.shift_panel(side, 1, 0));
                        window.refresh();
                    }
                }))
            })
            .child(nav_button(next_year, "d-arrow-right", theme.clone(), {
                let state = state.clone();
                move |window, cx| {
                    state.update(cx, |state, _| {
                        state.shift_panel(
                            side,
                            0,
                            if state.panel_view(side) == PanelView::Year {
                                10
                            } else {
                                1
                            },
                        )
                    });
                    window.refresh();
                }
            })),
    );
    panel = panel.child(header);
    match view {
        PanelView::Date => {
            let day_width = if props.show_week_number {
                (256. - 24.) / 7.
            } else {
                256. / 7.
            };
            let mut weekdays = div().flex().w_full();
            if props.show_week_number {
                weekdays = weekdays.child(div().w(px(24.)).h(px(28.)));
            }
            for label in locale.date_picker_weekdays() {
                weekdays = weekdays.child(
                    div()
                        .w(px(day_width))
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(12.))
                        .text_color(rgb(theme.secondary_text()))
                        .border_b_1()
                        .border_color(rgb(theme.border_lighter()))
                        .child(label.clone()),
                );
            }
            panel = panel.child(weekdays);
            let multiple = state.read(cx).multiple_dates();
            let mut grid = div().flex_col().w_full();
            for (row_index, row) in calendar_cells(date).chunks(7).enumerate() {
                let mut row_view = div().flex().w_full();
                if props.show_week_number {
                    row_view = row_view.child(
                        div()
                            .w(px(24.))
                            .h(px(30.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.))
                            .text_color(rgb(theme.secondary_text()))
                            .child(row_week_label(row)),
                    );
                }
                for (column_index, cell_date) in row.iter().copied().enumerate() {
                    let index = row_index * 7 + column_index;
                    let in_month =
                        cell_date.month() == date.month() && cell_date.year() == date.year();
                    let is_start = range.0 == Some(cell_date);
                    let is_end = range.1 == Some(cell_date);
                    let hover_end = if state.read(cx).selecting_end {
                        state.read(cx).range_hover
                    } else {
                        None
                    };
                    let preview_end = hover_end.or(range.1);
                    let in_range = range.0.is_some_and(|start| {
                        preview_end.is_some_and(|end| {
                            let (start, end) = if start <= end {
                                (start, end)
                            } else {
                                (end, start)
                            };
                            cell_date >= start && cell_date <= end
                        })
                    });
                    let selected = selected == Some(cell_date)
                        || is_start
                        || is_end
                        || (props.picker_type.is_multiple() && multiple.contains(&cell_date));
                    let disabled = props.disabled_on(cell_date);
                    let cell_id = child(&format!("{}-day-{index}", side.name()));
                    let cell = picker_cell(
                        cell_id,
                        cell_date.day().to_string(),
                        day_width,
                        30.,
                        selected,
                        in_range,
                        is_start,
                        is_end,
                        cell_date == today,
                        disabled,
                        !in_month,
                        false,
                        accent,
                        range_bg,
                        theme.clone(),
                        {
                            let state = state.clone();
                            move |window, cx| {
                                state.update(cx, |state, cx| {
                                    state.select_date(cell_date, window, cx)
                                });
                                window.refresh();
                            }
                        },
                    )
                    .debug_selector(move || format!("date-picker-{}-day-{index}", side.name()));
                    row_view = row_view.child(cell.on_hover({
                        let state = state.clone();
                        move |hovered, window, cx| {
                            if !hovered {
                                return;
                            }
                            let selecting = state.read(cx).selecting_end;
                            let changed = state.read(cx).range_hover != Some(cell_date);
                            if selecting && changed {
                                state.update(cx, |state, _| state.range_hover = Some(cell_date));
                                window.refresh();
                            }
                        }
                    }));
                }
                grid = grid.child(row_view);
            }
            panel = panel.child(grid);
        }
        PanelView::Month => {
            panel = panel.child(render_unit_grid(
                state.clone(),
                side,
                id.clone(),
                props.clone(),
                theme.clone(),
                locale,
                today,
                PanelView::Month,
                cx,
            ));
        }
        PanelView::Year => {
            panel = panel.child(render_unit_grid(
                state,
                side,
                id,
                props,
                theme,
                locale,
                today,
                PanelView::Year,
                cx,
            ));
        }
        PanelView::Quarter => {
            panel = panel.child(render_unit_grid(
                state,
                side,
                id,
                props,
                theme,
                locale,
                today,
                PanelView::Quarter,
                cx,
            ));
        }
    }
    panel
}

#[allow(clippy::too_many_arguments)]
fn render_unit_grid(
    state: gpui::Entity<DatePickerState>,
    side: PanelSide,
    id: ElementId,
    props: DatePickerProps,
    theme: Theme,
    locale: Locale,
    today: NaiveDate,
    view: PanelView,
    cx: &App,
) -> Div {
    let date = state.read(cx).panel_date(side);
    let selected = state.read(cx).selected_date();
    let multiple = state.read(cx).multiple_dates();
    let range = state.read(cx).range_dates();
    let count = match view {
        PanelView::Month => 12,
        PanelView::Year => 10,
        PanelView::Quarter => 4,
        PanelView::Date => return div(),
    };
    let columns = 4;
    let start_year = date.year().div_euclid(10) * 10;
    let mut grid = div().flex().flex_wrap().w_full();
    for index in 0..count {
        let (cell_date, label, unit) = match view {
            PanelView::Month => {
                let month = index as u32 + 1;
                let cell_date = NaiveDate::from_ymd_opt(date.year(), month, 1).unwrap_or(date);
                let label = locale
                    .date_picker_months()
                    .get(index)
                    .cloned()
                    .unwrap_or_else(|| month.to_string());
                (cell_date, label, DateUnit::Month)
            }
            PanelView::Year => {
                let year = start_year + index as i32;
                let cell_date = NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or(date);
                (cell_date, year.to_string(), DateUnit::Year)
            }
            PanelView::Quarter => {
                let month = index as u32 * 3 + 1;
                let cell_date = NaiveDate::from_ymd_opt(date.year(), month, 1).unwrap_or(date);
                (cell_date, format!("Q{}", index + 1), DateUnit::Quarter)
            }
            PanelView::Date => continue,
        };
        let is_selected = selected == Some(cell_date)
            || multiple.contains(&cell_date)
            || range.0 == Some(cell_date)
            || range.1 == Some(cell_date);
        let is_cursor = state.read(cx).unit_cursor == Some(cell_date);
        let in_range = range.0.is_some_and(|start| {
            range.1.is_some_and(|end| {
                let (start, end) = if start <= end {
                    (start, end)
                } else {
                    (end, start)
                };
                cell_date >= start_of_unit(start, unit) && cell_date <= start_of_unit(end, unit)
            })
        });
        let cell_id = ElementId::NamedChild(
            Arc::new(id.clone()),
            format!("{}-{view:?}-{index}", side.name()).into(),
        );
        let next_view = drill_view(props.picker_type, view);
        let cell = picker_cell(
            cell_id,
            label,
            256. / columns as f32,
            48.,
            is_selected,
            in_range,
            range.0 == Some(cell_date),
            range.1 == Some(cell_date),
            start_of_unit(today, unit) == cell_date,
            props.unit_disabled(cell_date, unit),
            false,
            is_cursor,
            props.active_color.unwrap_or(theme.colors().brand),
            props
                .active_color
                .map(|color| color.opacity(0.12))
                .unwrap_or_else(|| theme.colors().brand.opacity(0.12)),
            theme.clone(),
            {
                let state = state.clone();
                move |window, cx| {
                    if unit_cell_drills(props.picker_type) {
                        state.update(cx, |state, cx| {
                            state.select_header_date(side, cell_date, next_view, window, cx)
                        });
                    } else {
                        state.update(cx, |state, cx| state.select_date(cell_date, window, cx));
                    }
                    window.refresh();
                }
            },
        )
        .debug_selector(move || format!("date-picker-{}-{view:?}-{index}", side.name()));
        grid = grid.child(cell);
    }
    grid
}

fn nav_button(
    id: ElementId,
    icon: &'static str,
    theme: Theme,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(28.))
        .h(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(theme.radii().small_control))
        .text_color(rgb(theme.regular_text()))
        .hover(|style| style.bg(rgb(theme.fill(crate::theme::Fill::Light))))
        .child(el_component_icon(icon).size(14.))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx);
        })
}

#[allow(clippy::too_many_arguments)]
fn picker_cell(
    id: ElementId,
    label: impl IntoElement,
    width: f32,
    height: f32,
    selected: bool,
    in_range: bool,
    start: bool,
    end: bool,
    today: bool,
    disabled: bool,
    muted: bool,
    cursor: bool,
    accent: Hsla,
    range_bg: Hsla,
    theme: Theme,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let text_size = if height <= 30. { 24. } else { 36. };
    let mut cell = div()
        .id(id)
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .justify_center()
        .when(in_range, |el| el.bg(range_bg))
        .when(cursor && !disabled, |el| {
            el.bg(rgb(theme.fill(crate::theme::Fill::Light)))
        })
        .when(start, |el| el.rounded_tl(px(18.)).rounded_bl(px(18.)))
        .when(end, |el| el.rounded_tr(px(18.)).rounded_br(px(18.)))
        .aria_selected(selected)
        .child(
            div()
                .w(px(text_size))
                .h(px(text_size))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(text_size / 2.))
                .text_size(px(12.))
                .text_color(if disabled {
                    rgb(theme.disabled_text()).into()
                } else if selected {
                    theme.colors().on_brand
                } else if muted {
                    rgb(theme.disabled_text()).into()
                } else if today {
                    accent
                } else {
                    rgb(theme.regular_text()).into()
                })
                .when(today && !selected, |el| {
                    el.font_weight(gpui::FontWeight::BOLD)
                })
                .when(selected, |el| el.bg(accent))
                .when(disabled, |el| {
                    el.bg(rgb(theme.fill(crate::theme::Fill::Light)))
                })
                .when(!disabled && !selected, |el| {
                    el.hover(move |style| style.text_color(accent))
                })
                .child(label),
        );
    if !disabled {
        cell = cell.on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx);
        });
    }
    cell
}

impl DatePickerState {
    fn panel(&self, side: PanelSide) -> (NaiveDate, PanelView) {
        match side {
            PanelSide::Left => (self.left_date, self.left_view),
            PanelSide::Right => (self.right_date, self.right_view),
        }
    }

    fn panel_date(&self, side: PanelSide) -> NaiveDate {
        self.panel(side).0
    }

    fn panel_view(&self, side: PanelSide) -> PanelView {
        self.panel(side).1
    }

    fn set_panel_view(&mut self, side: PanelSide, view: PanelView) {
        match side {
            PanelSide::Left => self.left_view = view,
            PanelSide::Right => self.right_view = view,
        }
        if side == PanelSide::Left {
            if view == PanelView::Date {
                self.unit_cursor = None;
            } else {
                self.anchor_unit_cursor();
            }
        }
    }

    fn range_dates(&self) -> (Option<NaiveDate>, Option<NaiveDate>) {
        let end = if self.selecting_end {
            self.range_hover.or(self.range_end)
        } else {
            self.range_end
        };
        (self.range_start, end)
    }

    fn multiple_dates(&self) -> Vec<NaiveDate> {
        self.props
            .multiple
            .iter()
            .filter_map(|value| parse_bound_date_with(&self.props, value))
            .collect()
    }
}

#[cfg(test)]
fn parse_bound_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").ok()
}

/// The view a unit panel drills into when one of its cells is activated:
/// date and datetime pickers descend year → month → date; the dedicated
/// month/year/quarter pickers commit instead, so their view never changes.
fn drill_view(picker_type: DatePickerType, view: PanelView) -> PanelView {
    match (picker_type, view) {
        (DatePickerType::Date, PanelView::Year) => PanelView::Month,
        (DatePickerType::Date, PanelView::Month) => PanelView::Date,
        (DatePickerType::DateRange, PanelView::Year) => PanelView::Month,
        (DatePickerType::DateRange, PanelView::Month) => PanelView::Date,
        (DatePickerType::DateTime, PanelView::Year) => PanelView::Month,
        (DatePickerType::DateTime, PanelView::Month) => PanelView::Date,
        _ => view,
    }
}

/// Whether activating a unit cell drills into the next view (date-family
/// pickers) or commits the unit (month/year/quarter pickers).
fn unit_cell_drills(picker_type: DatePickerType) -> bool {
    matches!(
        picker_type,
        DatePickerType::Date | DatePickerType::DateRange | DatePickerType::DateTime
    )
}

/// Parses an ISO week number (with its year) into the week's Monday.
fn iso_week_to_date(year: i32, week: u32) -> Option<NaiveDate> {
    if !(1..=53).contains(&week) {
        return None;
    }
    // January 4th always falls in ISO week 1, so the Monday of week 1 is
    // that day shifted back to the start of its week.
    let january_fourth = NaiveDate::from_ymd_opt(year, 1, 4)?;
    let monday = january_fourth
        - chrono::Duration::days(january_fourth.weekday().num_days_from_monday() as i64);
    monday.checked_add_signed(chrono::Duration::weeks((week - 1) as i64))
}

fn parse_bound_date_with(props: &DatePickerProps, value: &str) -> Option<NaiveDate> {
    let value = value.trim();
    if let Some(pattern) = props.value_format.as_deref() {
        return parse_date_pattern_value(value, pattern, props.picker_type);
    }
    match props.picker_type {
        DatePickerType::DateTime => NaiveDate::parse_from_str(date_part(value), "%Y-%m-%d").ok(),
        DatePickerType::Quarter | DatePickerType::QuarterRange | DatePickerType::Quarters => {
            let (year, quarter) = value.split_once("-Q")?;
            let quarter = quarter.parse::<u32>().ok()?;
            if !(1..=4).contains(&quarter) {
                return None;
            }
            let year = year.parse::<i32>().ok()?;
            NaiveDate::from_ymd_opt(year, (quarter - 1) * 3 + 1, 1)
        }
        // Month/year/week values carry no day, so NaiveDate's own parser
        // (which requires one) cannot round-trip their formats.
        DatePickerType::Month | DatePickerType::MonthRange | DatePickerType::Months => {
            let (year, month) = value.split_once('-')?;
            NaiveDate::from_ymd_opt(
                year.parse::<i32>().ok()?,
                month.trim_start_matches('0').parse::<u32>().ok()?,
                1,
            )
        }
        DatePickerType::Year | DatePickerType::YearRange | DatePickerType::Years => {
            NaiveDate::from_ymd_opt(value.parse::<i32>().ok()?, 1, 1)
        }
        DatePickerType::Week => {
            let (year, week) = value.split_once("-W")?;
            iso_week_to_date(
                year.parse::<i32>().ok()?,
                week.trim_start_matches('0').parse::<u32>().ok()?,
            )
        }
        _ => NaiveDate::parse_from_str(value, props.picker_type.default_format()).ok(),
    }
}

fn parse_input_date_with(props: &DatePickerProps, value: &str) -> Option<NaiveDate> {
    let value = value.trim();
    if let Some(pattern) = props.format.as_deref()
        && let Some(date) = parse_date_pattern_value(value, pattern, props.picker_type)
    {
        return Some(date);
    }
    parse_bound_date_with(props, value)
}

fn parse_date_pattern_value(
    value: &str,
    pattern: &str,
    picker_type: DatePickerType,
) -> Option<NaiveDate> {
    let pattern = chrono_pattern(pattern);
    if picker_type == DatePickerType::DateTime {
        if pattern_has_time(&pattern) {
            return chrono::NaiveDateTime::parse_from_str(value, &pattern)
                .ok()
                .map(|datetime| datetime.date());
        }
        let date = value
            .rsplit_once(' ')
            .map(|(date, _)| date)
            .unwrap_or(value);
        return NaiveDate::parse_from_str(date, &pattern).ok();
    }
    if let Ok(date) = NaiveDate::parse_from_str(value, &pattern) {
        return Some(date);
    }
    // A day-less pattern (a month or year value_format) cannot produce a
    // NaiveDate on its own; retry with a first day appended to both sides.
    if !pattern.contains("%d") && !pattern.contains("%e") && !pattern.contains("%j") {
        let padded = format!("{value}-01");
        let completed = format!("{pattern}-%d");
        if let Ok(date) = NaiveDate::parse_from_str(&padded, &completed) {
            return Some(date);
        }
    }
    None
}

fn parse_bound_time_with(props: &DatePickerProps, value: &str) -> Option<chrono::NaiveTime> {
    if props.picker_type != DatePickerType::DateTime {
        return None;
    }
    let value = value.trim();
    if let Some(pattern) = props.value_format.as_deref() {
        let pattern = chrono_pattern(pattern);
        if !pattern_has_time(&pattern) {
            return None;
        }
        if let Ok(datetime) = chrono::NaiveDateTime::parse_from_str(value, &pattern) {
            return Some(datetime.time());
        }
    }
    parse_time_part(value, props.effective_time_format())
}

fn parse_input_time_with(props: &DatePickerProps, value: &str) -> Option<chrono::NaiveTime> {
    if props.picker_type != DatePickerType::DateTime {
        return None;
    }
    let value = value.trim();
    if let Some(pattern) = props.format.as_deref() {
        let pattern = chrono_pattern(pattern);
        if pattern_has_time(&pattern)
            && let Ok(datetime) = chrono::NaiveDateTime::parse_from_str(value, &pattern)
        {
            return Some(datetime.time());
        }
    }
    parse_bound_time_with(props, value)
}

fn date_part(value: &str) -> &str {
    value
        .rsplit_once(' ')
        .map(|(date, _)| date)
        .or_else(|| value.rsplit_once('T').map(|(date, _)| date))
        .unwrap_or(value)
}

fn parse_time_part(value: &str, format: TimeFormat) -> Option<chrono::NaiveTime> {
    let time = value
        .rsplit_once(' ')
        .map(|(_, time)| time)
        .or_else(|| value.rsplit_once('T').map(|(_, time)| time))?;
    parse_time_value(time, format)
}

fn parse_time_value(value: &str, format: TimeFormat) -> Option<chrono::NaiveTime> {
    let fallback = match format {
        TimeFormat::HourMinute => "%H:%M:%S",
        TimeFormat::HourMinuteSecond => "%H:%M",
    };
    chrono::NaiveTime::parse_from_str(value, time_pattern(format))
        .or_else(|_| chrono::NaiveTime::parse_from_str(value, fallback))
        .ok()
}

fn time_pattern(format: TimeFormat) -> &'static str {
    match format {
        TimeFormat::HourMinute => "%H:%M",
        TimeFormat::HourMinuteSecond => "%H:%M:%S",
    }
}

fn format_time(time: chrono::NaiveTime, format: TimeFormat) -> String {
    time.format(time_pattern(format)).to_string()
}

fn pattern_has_time(pattern: &str) -> bool {
    pattern_has_minutes(pattern) || pattern_has_seconds(pattern)
}

fn pattern_has_minutes(pattern: &str) -> bool {
    pattern.contains("mm") || pattern.contains("%M")
}

fn pattern_has_seconds(pattern: &str) -> bool {
    pattern.contains("ss") || pattern.contains("%S")
}

fn chrono_pattern(pattern: &str) -> String {
    pattern
        .replace("%b", "MMM")
        .replace("%Y", "YYYY")
        .replace("%y", "YY")
        .replace("%m", "MM")
        .replace("%d", "DD")
        .replace("%V", "WW")
        .replace("%H", "HH")
        .replace("%M", "mm")
        .replace("%S", "ss")
        .replace("MMM", "%b")
        .replace("YYYY", "%Y")
        .replace("YY", "%y")
        .replace("MM", "%m")
        .replace("DD", "%d")
        .replace("WW", "%V")
        .replace("HH", "%H")
        .replace("mm", "%M")
        .replace("ss", "%S")
}

fn format_date_pattern(date: NaiveDate, pattern: &str, locale: Locale) -> String {
    format_pattern(date, None, pattern, locale)
}

fn format_pattern(
    date: NaiveDate,
    time: Option<chrono::NaiveTime>,
    pattern: &str,
    locale: Locale,
) -> String {
    if pattern == "%Y-%m-%d" {
        return date.format("%Y-%m-%d").to_string();
    }
    if pattern == "%Y-%m" {
        return date.format("%Y-%m").to_string();
    }
    if pattern == "%Y" {
        return date.format("%Y").to_string();
    }
    if pattern == "%Y-Q%q" {
        return format!("{:04}-Q{}", date.year(), (date.month() - 1) / 3 + 1);
    }
    if pattern == "%Y-W%V" {
        return date.format("%Y-W%V").to_string();
    }
    let mut output = String::new();
    let mut rest = pattern;
    while !rest.is_empty() {
        if rest.starts_with("YYYY") {
            output.push_str(&format!("{:04}", date.year()));
            rest = &rest[4..];
        } else if rest.starts_with("%Y") {
            output.push_str(&format!("{:04}", date.year()));
            rest = &rest[2..];
        } else if rest.starts_with("YY") || rest.starts_with("%y") {
            output.push_str(&format!("{:02}", date.year().rem_euclid(100)));
            rest = &rest[2..];
        } else if rest.starts_with("MMM") || rest.starts_with("%b") {
            output.push_str(
                locale
                    .date_picker_months()
                    .get(date.month() as usize - 1)
                    .map(String::as_str)
                    .unwrap_or(""),
            );
            rest = rest
                .strip_prefix("MMM")
                .or_else(|| rest.strip_prefix("%b"))
                .unwrap_or(rest);
        } else if rest.starts_with("MM") || rest.starts_with("%m") {
            output.push_str(&format!("{:02}", date.month()));
            rest = &rest[2..];
        } else if rest.starts_with("DD") || rest.starts_with("%d") {
            output.push_str(&format!("{:02}", date.day()));
            rest = &rest[2..];
        } else if rest.starts_with("Q") {
            output.push_str(&((date.month() - 1) / 3 + 1).to_string());
            rest = &rest[1..];
        } else if rest.starts_with("WW") || rest.starts_with("%V") {
            output.push_str(&date.format("%V").to_string());
            rest = &rest[2..];
        } else if rest.starts_with("HH") || rest.starts_with("%H") {
            output.push_str(
                &time
                    .map(|time| time.format("%H").to_string())
                    .unwrap_or_else(|| "00".into()),
            );
            rest = &rest[2..];
        } else if rest.starts_with("mm") || rest.starts_with("%M") {
            output.push_str(
                &time
                    .map(|time| time.format("%M").to_string())
                    .unwrap_or_else(|| "00".into()),
            );
            rest = &rest[2..];
        } else if rest.starts_with("ss") || rest.starts_with("%S") {
            output.push_str(
                &time
                    .map(|time| time.format("%S").to_string())
                    .unwrap_or_else(|| "00".into()),
            );
            rest = &rest[2..];
        } else if let Some(character) = rest.chars().next() {
            output.push(character);
            rest = &rest[character.len_utf8()..];
        }
    }
    output
}

fn shift_year(date: NaiveDate, delta: i32) -> NaiveDate {
    let Some(year) = date.year().checked_add(delta) else {
        return date;
    };
    NaiveDate::from_ymd_opt(
        year,
        date.month(),
        date.day().min(days_in_month(year, date.month())),
    )
    .unwrap_or(date)
}

pub(crate) fn days_in_month(year: i32, month: u32) -> u32 {
    let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else {
        return 28;
    };
    let next = if month == 12 {
        year.checked_add(1)
            .and_then(|year| NaiveDate::from_ymd_opt(year, 1, 1))
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    next.and_then(|next| next.pred_opt())
        .map(|last| last.day())
        .unwrap_or_else(|| first.day())
}

pub(crate) fn shift_month(date: NaiveDate, delta: i32) -> NaiveDate {
    let month = date.year() as i64 * 12 + date.month() as i64 - 1 + delta as i64;
    let year = month.div_euclid(12) as i32;
    let month = month.rem_euclid(12) as u32 + 1;
    let day = date.day().min(days_in_month(year, month));
    NaiveDate::from_ymd_opt(year, month, day).unwrap_or(date)
}

fn shift_by_unit(date: NaiveDate, delta: i32, unit: DateUnit) -> NaiveDate {
    match unit {
        DateUnit::Day | DateUnit::Month => shift_month(date, delta),
        DateUnit::Year => shift_year(date, delta),
        DateUnit::Quarter => shift_month(date, delta * 3),
    }
}

fn start_of_unit(date: NaiveDate, unit: DateUnit) -> NaiveDate {
    match unit {
        DateUnit::Day => date,
        DateUnit::Month => NaiveDate::from_ymd_opt(date.year(), date.month(), 1).unwrap_or(date),
        DateUnit::Year => NaiveDate::from_ymd_opt(date.year(), 1, 1).unwrap_or(date),
        DateUnit::Quarter => {
            let month = (date.month() - 1) / 3 * 3 + 1;
            NaiveDate::from_ymd_opt(date.year(), month, 1).unwrap_or(date)
        }
    }
}

/// Whether a unit-aligned date is visible on the given panel page.
fn unit_in_page(date: NaiveDate, page: NaiveDate, view: PanelView) -> bool {
    match view {
        PanelView::Month | PanelView::Quarter => date.year() == page.year(),
        PanelView::Year => date.year().div_euclid(10) == page.year().div_euclid(10),
        PanelView::Date => true,
    }
}

/// Labels a calendar row with its ISO week number. The grid week is
/// Sunday-first while `%V` is an ISO (Monday-first) week number, so the row
/// is labeled by its Thursday, which shares the ISO week of the row's other
/// six days even across year boundaries.
fn row_week_label(row: &[NaiveDate]) -> String {
    row.first()
        .and_then(|date| date.checked_add_signed(chrono::Duration::days(4)))
        .map(|thursday| thursday.format("%V").to_string())
        .unwrap_or_default()
}

pub(crate) fn calendar_cells(view: NaiveDate) -> Vec<NaiveDate> {
    let Some(first) = NaiveDate::from_ymd_opt(view.year(), view.month(), 1) else {
        return Vec::new();
    };
    let offset = match first.weekday() {
        Weekday::Sun => 0,
        Weekday::Mon => 1,
        Weekday::Tue => 2,
        Weekday::Wed => 3,
        Weekday::Thu => 4,
        Weekday::Fri => 5,
        Weekday::Sat => 6,
    };
    let Some(start) = first.checked_sub_signed(chrono::Duration::days(offset as i64)) else {
        return Vec::new();
    };
    (0..42)
        .filter_map(|index| start.checked_add_signed(chrono::Duration::days(index)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datetime_parses_and_formats_date_and_time() {
        let props = DatePickerProps {
            picker_type: DatePickerType::DateTime,
            ..DatePickerProps::default()
        };
        let value = "2026-11-28 09:30:15";
        assert_eq!(
            parse_bound_date_with(&props, value),
            NaiveDate::from_ymd_opt(2026, 11, 28)
        );
        assert_eq!(
            parse_bound_time_with(&props, value),
            chrono::NaiveTime::from_hms_opt(9, 30, 15)
        );
        let state = DatePickerState {
            props,
            time: chrono::NaiveTime::from_hms_opt(9, 30, 15).unwrap(),
            ..DatePickerState::default()
        };
        assert_eq!(
            state
                .format_bound(NaiveDate::from_ymd_opt(2026, 11, 28).unwrap())
                .as_ref(),
            "2026-11-28 09:30:15"
        );
    }

    #[test]
    fn datetime_formats_date_and_time_independently() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
        let time = chrono::NaiveTime::from_hms_opt(9, 30, 15).unwrap();
        let props = DatePickerProps {
            picker_type: DatePickerType::DateTime,
            format: Some("DD/MM/YYYY HH:mm".into()),
            ..DatePickerProps::default()
        };
        let state = DatePickerState {
            props,
            time,
            ..DatePickerState::default()
        };
        assert_eq!(
            state.format_display(date, Locale::English).as_ref(),
            "28/11/2026 09:30"
        );
        assert_eq!(state.format_bound(date).as_ref(), "2026-11-28 09:30");
        assert_eq!(
            parse_input_date_with(&state.props, "28/11/2026 09:30"),
            Some(date)
        );
        assert_eq!(
            parse_input_time_with(&state.props, "28/11/2026 09:30"),
            chrono::NaiveTime::from_hms_opt(9, 30, 0)
        );
        assert_eq!(state.props.effective_time_format(), TimeFormat::HourMinute);
    }

    #[test]
    fn datetime_value_format_parses_combined_date_and_time() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
        let props = DatePickerProps {
            picker_type: DatePickerType::DateTime,
            format: Some("YYYY-MM-DD".into()),
            value_format: Some("YYYY/MM/DD HH:mm".into()),
            time_format: Some(TimeFormat::HourMinute),
            ..DatePickerProps::default()
        };
        let state = DatePickerState {
            props,
            time: chrono::NaiveTime::from_hms_opt(9, 30, 15).unwrap(),
            ..DatePickerState::default()
        };
        assert_eq!(
            state.format_display(date, Locale::English).as_ref(),
            "2026-11-28 09:30"
        );
        assert_eq!(state.format_bound(date).as_ref(), "2026/11/28 09:30");
        assert_eq!(
            parse_bound_date_with(&state.props, "2026/11/28 09:30"),
            Some(date)
        );
        assert_eq!(
            parse_bound_time_with(&state.props, "2026/11/28 09:30"),
            chrono::NaiveTime::from_hms_opt(9, 30, 0)
        );
    }

    #[test]
    fn datetime_time_format_builder_is_optional() {
        let picker = el_date_picker().time_format(TimeFormat::HourMinute);
        assert_eq!(picker.time_format, Some(TimeFormat::HourMinute));
    }

    #[test]
    fn active_color_role_is_optional() {
        let accent = rgb(0x67c23a);
        let picker = el_date_picker().active_color(accent);
        assert_eq!(picker.active_color, Some(accent.into()));
    }

    #[test]
    fn parses_and_formats_iso_dates() {
        let date = parse_bound_date("2026-11-28").unwrap();
        assert_eq!(
            format_date_pattern(date, "%Y-%m-%d", Locale::English),
            "2026-11-28"
        );
        assert!(parse_bound_date("2026-02-30").is_none());
        assert!(parse_bound_date("not-a-date").is_none());
    }

    #[test]
    fn calendar_has_six_weeks_and_month_navigation_wraps() {
        let cells = calendar_cells(NaiveDate::from_ymd_opt(2026, 11, 1).unwrap());
        assert_eq!(cells.len(), 42);
        assert_eq!(
            cells
                .iter()
                .filter(|date| date.month() == 11 && date.year() == 2026)
                .count(),
            30
        );
        assert_eq!(
            shift_month(NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), 1),
            NaiveDate::from_ymd_opt(2027, 1, 15).unwrap()
        );
        assert_eq!(
            shift_month(NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(), -1),
            NaiveDate::from_ymd_opt(2025, 12, 15).unwrap()
        );
    }

    #[test]
    fn formats_picker_measurements() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
        assert_eq!(
            format_date_pattern(
                date,
                DatePickerType::Month.default_format(),
                Locale::English
            ),
            "2026-11"
        );
        assert_eq!(
            format_date_pattern(date, DatePickerType::Year.default_format(), Locale::English),
            "2026"
        );
        assert_eq!(
            format_date_pattern(
                date,
                DatePickerType::Quarter.default_format(),
                Locale::English
            ),
            "2026-Q4"
        );
    }

    #[test]
    fn week_labels_follow_the_iso_week_of_the_row() {
        // December 2025: the row starting Sunday 2025-12-28 spans the year
        // boundary, and Monday 2025-12-29 onward is ISO week 1 of 2026, so
        // the row is labeled 01 — not the Sunday's week 52.
        let cells = calendar_cells(NaiveDate::from_ymd_opt(2025, 12, 1).unwrap());
        let boundary_row = cells
            .chunks(7)
            .find(|row| row.first() == Some(&NaiveDate::from_ymd_opt(2025, 12, 28).unwrap()))
            .expect("the year-boundary row exists");
        assert_eq!(row_week_label(boundary_row), "01");
        // November 2026 ends on a Saturday, so its penultimate row starts
        // Sunday 2026-11-29; its Monday begins ISO week 49, not the Sunday's
        // 48.
        let cells = calendar_cells(NaiveDate::from_ymd_opt(2026, 11, 1).unwrap());
        let november_row = cells
            .chunks(7)
            .find(|row| row.first() == Some(&NaiveDate::from_ymd_opt(2026, 11, 29).unwrap()))
            .expect("the November tail row exists");
        assert_eq!(row_week_label(november_row), "49");
    }

    #[gpui::test]
    fn keyboard_navigation_skips_disabled_dates(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.props.value = Some("2026-11-28".into());
                    state.props.disabled_date = Some(Rc::new(|date| {
                        date == NaiveDate::from_ymd_opt(2026, 11, 29).unwrap()
                    }));
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            // Right from Saturday 2026-11-28 would land on the disabled
            // Sunday 2026-11-29, so navigation skips it.
            state.update(cx, |state, cx| state.key("right", window, cx));
            assert_eq!(
                state.read(cx).draft.as_deref(),
                Some("2026-11-30"),
                "navigation must skip the disabled date"
            );
            assert_eq!(
                *changes.borrow(),
                [Some(SharedString::from("2026-11-30"))],
                "the disabled date is never reported"
            );
            // A fully disabled calendar cannot move or report anything.
            state.update(cx, |state, _| {
                state.props.disabled_date = Some(Rc::new(|_| true));
            });
            state.update(cx, |state, cx| state.key("right", window, cx));
            assert_eq!(
                state.read(cx).draft.as_deref(),
                Some("2026-11-30"),
                "a fully disabled calendar leaves the preview untouched"
            );
            assert_eq!(changes.borrow().len(), 1);
        });
    }

    #[gpui::test]
    fn closed_picker_leaves_arrow_keys_to_the_input_caret(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let (harness, view) = cx.add_window_view(|_, cx| {
            let state = cx.new(|_| DatePickerState::default());
            state.update(cx, |state, _| {
                state.props.value = Some("2026-11-28".into());
            });
            Harness { state }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            // While the panel is closed the arrows belong to the input caret.
            for key in ["left", "right", "up", "down", "page-up", "page-down"] {
                assert!(
                    !state.update(cx, |state, cx| state.key(key, window, cx)),
                    "a closed picker must not swallow {key}"
                );
            }
            assert!(state.read(cx).draft.is_none());
            // Once open the same keys navigate the calendar.
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            assert!(state.update(cx, |state, cx| state.key("right", window, cx)));
            assert_eq!(state.read(cx).draft.as_deref(), Some("2026-11-29"));
        });
    }

    #[gpui::test]
    fn datetime_confirm_rejects_a_disabled_draft(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.props.picker_type = DatePickerType::DateTime;
                    state.props.disabled_date = Some(Rc::new(|date| {
                        date == NaiveDate::from_ymd_opt(2026, 11, 28).unwrap()
                    }));
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            // A typed draft can name a date the host disabled; confirm is a
            // commit entry point and must share the disabled rule.
            state.update(cx, |state, _| {
                state.draft = Some("2026-11-28 09:30:15".into());
            });
            state.update(cx, |state, cx| state.confirm(window, cx));
            assert!(state.read(cx).open, "the panel stays open on rejection");
            assert!(changes.borrow().is_empty());
        });
    }

    #[gpui::test]
    fn unit_panels_keep_a_keyboard_cursor_across_page_flips(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.props.picker_type = DatePickerType::Year;
                    state.props.value = Some("2026".into());
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            assert_eq!(state.read(cx).left_view, PanelView::Year);
            // Arrow moves keep a highlighted cursor without reporting, so the
            // user always sees the option Enter will activate.
            for _ in 0..4 {
                state.update(cx, |state, cx| state.key("right", window, cx));
            }
            assert_eq!(
                state.read(cx).unit_cursor,
                Some(NaiveDate::from_ymd_opt(2030, 1, 1).unwrap())
            );
            // Crossing the decade boundary flips the page with the cursor.
            assert_eq!(state.read(cx).left_date.year(), 2030);
            assert!(changes.borrow().is_empty());
            // Enter activates the highlighted cell like a click.
            state.update(cx, |state, cx| state.key("enter", window, cx));
            assert!(!state.read(cx).open);
        });
        assert_eq!(*changes.borrow(), [Some(SharedString::from("2030"))]);
    }

    #[gpui::test]
    fn unit_enter_drills_down_for_date_pickers(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.props.value = Some("2026-11-28".into());
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            state.update(cx, |state, _| {
                state.set_panel_view(PanelSide::Left, PanelView::Month)
            });
            // The cursor follows the selection, then moves to December.
            assert_eq!(
                state.read(cx).unit_cursor,
                Some(NaiveDate::from_ymd_opt(2026, 11, 1).unwrap())
            );
            state.update(cx, |state, cx| state.key("right", window, cx));
            assert_eq!(
                state.read(cx).unit_cursor,
                Some(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap())
            );
            // Enter drills into the date grid like clicking the month cell.
            state.update(cx, |state, cx| state.key("enter", window, cx));
            assert_eq!(state.read(cx).left_view, PanelView::Date);
            assert_eq!(
                state.read(cx).left_date,
                NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()
            );
            assert!(state.read(cx).unit_cursor.is_none());
        });
        assert_eq!(*changes.borrow(), [Some(SharedString::from("2026-12-01"))]);
    }

    #[gpui::test]
    fn unit_page_flips_reanchor_the_cursor(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let (harness, view) = cx.add_window_view(|_, cx| {
            let state = cx.new(|_| DatePickerState::default());
            state.update(cx, |state, _| {
                state.props.picker_type = DatePickerType::Year;
                state.props.value = Some("2026".into());
            });
            Harness { state }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            // Page-down flips a decade in the year grid and the cursor
            // follows the new page instead of pulling it back.
            state.update(cx, |state, cx| state.key("page-down", window, cx));
            assert_eq!(state.read(cx).left_date.year(), 2036);
            assert_eq!(
                state.read(cx).unit_cursor,
                Some(NaiveDate::from_ymd_opt(2036, 1, 1).unwrap())
            );
            state.update(cx, |state, cx| state.key("right", window, cx));
            assert_eq!(
                state.read(cx).unit_cursor,
                Some(NaiveDate::from_ymd_opt(2037, 1, 1).unwrap())
            );
        });
    }

    #[gpui::test]
    fn range_control_edits_and_commits_each_side(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let ranges = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let ranges = ranges.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.props.picker_type = DatePickerType::DateRange;
                    state.props.range = (Some("2026-11-01".into()), Some("2026-11-30".into()));
                    state.handlers.onrangechange = Some(Rc::new({
                        let ranges = ranges.clone();
                        move |start, end, _, _| ranges.borrow_mut().push((start, end))
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            // Each field shows its own committed side.
            assert_eq!(
                state.read(cx).side_display(false, Locale::English),
                Some("2026-11-01".into())
            );
            assert_eq!(
                state.read(cx).side_display(true, Locale::English),
                Some("2026-11-30".into())
            );
            // Typing buffers only that field.
            state.update(cx, |state, _| {
                state.accept_side_input(false, "2026-10-15".into())
            });
            assert_eq!(
                state.read(cx).side_display(false, Locale::English),
                Some("2026-10-15".into())
            );
            assert_eq!(
                state.read(cx).side_display(true, Locale::English),
                Some("2026-11-30".into())
            );
            // Committing one side keeps the other side.
            state.update(cx, |state, cx| {
                state.commit_side_input(false, Some("2026-10-15".into()), window, cx)
            });
            assert_eq!(
                state.read(cx).props.range,
                (Some("2026-10-15".into()), Some("2026-11-30".into()))
            );
            // Opening from the end field picks the end date first.
            state.update(cx, |state, cx| state.open_at_side(true, window, cx));
            assert!(state.read(cx).selecting_end);
            state.update(cx, |state, cx| state.open_at_side(false, window, cx));
            assert!(!state.read(cx).selecting_end);
        });
        assert_eq!(
            *ranges.borrow(),
            [(
                Some(SharedString::from("2026-10-15")),
                Some(SharedString::from("2026-11-30"))
            )]
        );
    }

    #[gpui::test]
    fn datetime_enter_confirms_and_tab_reaches_the_button(cx: &mut gpui::TestAppContext) {
        struct Harness {
            changes: Rc<std::cell::RefCell<Vec<Option<SharedString>>>>,
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let changes = self.changes.clone();
                div().p(px(20.)).child(
                    el_date_picker()
                        .id("probe-date-picker")
                        .state(self.state.clone())
                        .picker_type(DatePickerType::DateTime)
                        .value(Some("2026-11-28 09:30".into()))
                        .onchange(move |value, _, _| changes.borrow_mut().push(value)),
                )
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| Harness {
                changes,
                state: cx.new(|_| DatePickerState::default()),
            }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        // Click the input: this opens the panel and focuses the input, the
        // realistic entry point for keyboard use.
        view.simulate_event(gpui::MouseDownEvent {
            button: gpui::MouseButton::Left,
            position: point(px(40.), px(36.)),
            modifiers: gpui::Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let open = view.update(|_, cx| harness.read(cx).state.read(cx).open);
        assert!(open, "clicking the input opens the panel");
        // Tab walks into the popup; the last stop is the confirm button.
        let mut previous = view.update(|window, cx| window.focused(cx));
        for _ in 0..8 {
            view.update(|window, cx| window.focus_next(cx));
            let focused = view.update(|window, cx| window.focused(cx));
            if focused == previous || focused.is_none() {
                break;
            }
            previous = focused;
        }
        // Enter activates the focused confirm button, which commits the
        // datetime and closes the panel.
        let keystroke = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap()
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.simulate_event(gpui::KeyUpEvent { keystroke });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let open = view.update(|_, cx| harness.read(cx).state.read(cx).open);
        assert!(!open, "Enter on the confirm button closes the panel");
        assert_eq!(
            *changes.borrow(),
            [Some(SharedString::from("2026-11-28 09:30:00"))]
        );
    }

    #[gpui::test]
    fn month_picker_selection_fills_the_input(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.props.picker_type = DatePickerType::Month;
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            assert_eq!(state.read(cx).left_view, PanelView::Month);
            // Selecting April must report the unit and close the panel.
            state.update(cx, |state, cx| {
                state.select_date(NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(), window, cx)
            });
            assert!(!state.read(cx).open);
            // The input display follows the committed value once the draft
            // from opening is cleared.
            assert_eq!(state.read(cx).display_value(Locale::English), "2026-04");
        });
        assert_eq!(*changes.borrow(), [Some(SharedString::from("2026-04"))]);
    }

    #[gpui::test]
    fn datetime_unit_panels_drill_down_like_date_pickers(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.props.picker_type = DatePickerType::DateTime;
                    state.props.value = Some("2026-11-28 09:30".into());
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            state.update(cx, |state, _| {
                state.set_panel_view(PanelSide::Left, PanelView::Month)
            });
            // Enter on the highlighted month drills into the date grid
            // instead of being a dead end, matching the Date picker.
            state.update(cx, |state, cx| state.key("enter", window, cx));
            assert_eq!(state.read(cx).left_view, PanelView::Date);
            assert_eq!(
                state.read(cx).left_date,
                NaiveDate::from_ymd_opt(2026, 11, 1).unwrap()
            );
            assert!(changes.borrow().is_empty());
        });
    }

    #[gpui::test]
    fn year_picker_selection_fills_the_input(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.props.picker_type = DatePickerType::Year;
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            state.update(cx, |state, cx| {
                state.select_date(NaiveDate::from_ymd_opt(2030, 1, 1).unwrap(), window, cx)
            });
            assert!(!state.read(cx).open);
            assert_eq!(state.read(cx).display_value(Locale::English), "2030");
        });
        assert_eq!(*changes.borrow(), [Some(SharedString::from("2030"))]);
    }

    #[gpui::test]
    fn selecting_a_day_reports_and_closes(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            state.update(cx, |state, cx| {
                state.select_date(NaiveDate::from_ymd_opt(2026, 11, 28).unwrap(), window, cx)
            });
            assert!(!state.read(cx).open);
        });
        assert_eq!(*changes.borrow(), [Some(SharedString::from("2026-11-28"))]);
    }

    #[gpui::test]
    fn datetime_confirms_date_and_time_together(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.props.picker_type = DatePickerType::DateTime;
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            state.update(cx, |state, cx| {
                state.select_date(NaiveDate::from_ymd_opt(2026, 11, 28).unwrap(), window, cx);
            });
            assert!(state.read(cx).open);
            assert!(changes.borrow().is_empty());
            state.update(cx, |state, cx| {
                state.set_time(
                    chrono::NaiveTime::from_hms_opt(9, 30, 15).unwrap(),
                    window,
                    cx,
                );
            });
            state.update(cx, |state, cx| state.confirm(window, cx));
            assert!(!state.read(cx).open);
        });
        assert_eq!(
            *changes.borrow(),
            [Some(SharedString::from("2026-11-28 09:30:15"))]
        );
    }

    #[gpui::test]
    fn shortcuts_emit_single_date_and_close(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            state.update(cx, |state, cx| {
                state.apply_shortcut(
                    DatePickerShortcut::date(
                        "Month start",
                        NaiveDate::from_ymd_opt(2026, 11, 1).unwrap_or_default(),
                    ),
                    window,
                    cx,
                );
            });
            assert!(!state.read(cx).open);
        });
        assert_eq!(*changes.borrow(), [Some(SharedString::from("2026-11-01"))]);
    }

    #[gpui::test]
    fn shortcuts_sort_ranges_and_preserve_datetime_time(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let ranges = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (range_harness, range_view) = cx.add_window_view({
            let ranges = ranges.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.props.picker_type = DatePickerType::DateRange;
                    state.handlers.onrangechange = Some(Rc::new({
                        let ranges = ranges.clone();
                        move |start, end, _, _| ranges.borrow_mut().push((start, end))
                    }));
                });
                Harness { state }
            }
        });
        range_view.update(|window, cx| {
            let state = range_harness.read(cx).state.clone();
            state.update(cx, |state, cx| {
                state.apply_shortcut(
                    DatePickerShortcut::range(
                        "Last week",
                        NaiveDate::from_ymd_opt(2026, 11, 28).unwrap_or_default(),
                        NaiveDate::from_ymd_opt(2026, 11, 21).unwrap_or_default(),
                    ),
                    window,
                    cx,
                );
            });
        });
        assert_eq!(
            *ranges.borrow(),
            [(
                Some(SharedString::from("2026-11-21")),
                Some(SharedString::from("2026-11-28"))
            )]
        );

        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (datetime_harness, datetime_view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.props.picker_type = DatePickerType::DateTime;
                    state.time = chrono::NaiveTime::from_hms_opt(9, 30, 15).unwrap();
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        datetime_view.update(|window, cx| {
            let state = datetime_harness.read(cx).state.clone();
            state.update(cx, |state, cx| {
                state.apply_shortcut(
                    DatePickerShortcut::date(
                        "Today",
                        NaiveDate::from_ymd_opt(2026, 11, 28).unwrap_or_default(),
                    ),
                    window,
                    cx,
                );
            });
        });
        assert_eq!(
            *changes.borrow(),
            [Some(SharedString::from("2026-11-28 09:30:15"))]
        );
    }

    #[gpui::test]
    fn range_selection_swaps_dates_and_reports_once(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<DatePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| DatePickerState::default());
                state.update(cx, |state, _| {
                    state.props.picker_type = DatePickerType::DateRange;
                    state.handlers.onrangechange = Some(Rc::new({
                        let changes = changes.clone();
                        move |start, end, _, _| changes.borrow_mut().push((start, end))
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            state.update(cx, |state, cx| {
                state.select_date(NaiveDate::from_ymd_opt(2026, 11, 28).unwrap(), window, cx)
            });
            assert!(state.read(cx).open);
            state.update(cx, |state, cx| {
                state.select_date(NaiveDate::from_ymd_opt(2026, 11, 3).unwrap(), window, cx)
            });
            assert!(!state.read(cx).open);
        });
        assert_eq!(
            *changes.borrow(),
            [(
                Some(SharedString::from("2026-11-03")),
                Some(SharedString::from("2026-11-28"))
            )]
        );
    }
}

//! Element Plus TimePicker.
//!
//! Follows `time-picker.md`, `time-picker.tsx`, and Theme Chalk
//! `date-picker/time-picker.scss`/`time-spinner.scss`: an Input trigger, scrolling
//! hour/minute/second columns, keyboard stepping, and confirm/cancel actions.
//!
//! Native differences: disabled-time callbacks, custom popper configuration,
//! and imperative exposes are not mapped. Range mode uses one input showing
//! `start - end` and two linked spinner groups in the panel.

use std::{rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, Bounds, Div, ElementId, Hsla, IntoElement, MouseButton, Pixels, RenderOnce,
    SharedString, Window, anchored, deferred, div, point, prelude::*, px, rgb,
};

use crate::{Icon, InputSize, Locale, Theme, el_button, el_icon, el_input, layers};

/// Time display and binding format.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TimeFormat {
    /// Hour and minute, `HH:mm`.
    #[default]
    HourMinute,
    /// Hour, minute, and second, `HH:mm:ss`.
    HourMinuteSecond,
}

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
struct Time {
    hour: u32,
    minute: u32,
    second: u32,
}

impl Time {
    fn parse(value: &str, format: TimeFormat) -> Option<Self> {
        let parts: Vec<_> = value.trim().split(':').collect();
        let expected = if format == TimeFormat::HourMinuteSecond {
            3
        } else {
            2
        };
        if parts.len() != expected {
            return None;
        }
        let hour = parts.first()?.parse::<u32>().ok()?;
        let minute = parts.get(1)?.parse::<u32>().ok()?;
        let second = if expected == 3 {
            parts.get(2)?.parse::<u32>().ok()?
        } else {
            0
        };
        (hour < 24 && minute < 60 && second < 60).then_some(Self {
            hour,
            minute,
            second,
        })
    }

    fn format(self, format: TimeFormat) -> SharedString {
        if format == TimeFormat::HourMinuteSecond {
            format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second).into()
        } else {
            format!("{:02}:{:02}", self.hour, self.minute).into()
        }
    }

    fn step(mut self, unit: usize, direction: i32) -> Self {
        match unit {
            0 => self.hour = (self.hour as i32 + direction).rem_euclid(24) as u32,
            1 => self.minute = (self.minute as i32 + direction).rem_euclid(60) as u32,
            _ => self.second = (self.second as i32 + direction).rem_euclid(60) as u32,
        }
        self
    }
}

fn format_range_display(start: Option<&str>, end: Option<&str>) -> String {
    match (start, end) {
        (Some(start), Some(end)) => format!("{start} - {end}"),
        (Some(value), None) | (None, Some(value)) => value.to_string(),
        (None, None) => String::new(),
    }
}

fn parse_range_input(value: &str, format: TimeFormat) -> Option<(Time, Time)> {
    let value = value.trim();
    for separator in [" - ", " – ", "~", "-"] {
        if let Some((start, end)) = value.split_once(separator) {
            let start = Time::parse(start.trim(), format)?;
            let end = Time::parse(end.trim(), format)?;
            return Some((start, end));
        }
    }
    None
}

type ChangeHandler = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>;
type RangeChangeHandler =
    Rc<dyn Fn(Option<SharedString>, Option<SharedString>, &mut Window, &mut App)>;
type VisibleHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type FocusHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type TimePredicate = Rc<dyn Fn(u32) -> bool>;

#[derive(Clone)]
struct TimePickerProps {
    value: Option<SharedString>,
    range: bool,
    range_value: (Option<SharedString>, Option<SharedString>),
    format: TimeFormat,
    disabled: bool,
    readonly: bool,
    editable: bool,
    disabled_hours: Option<TimePredicate>,
    disabled_minutes: Option<TimePredicate>,
    disabled_seconds: Option<TimePredicate>,
}

#[derive(Clone, Default)]
struct TimePickerHandlers {
    onchange: Option<ChangeHandler>,
    onrangechange: Option<RangeChangeHandler>,
    onvisiblechange: Option<VisibleHandler>,
    onclear: Option<FocusHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
}

struct TimePickerState {
    draft: Option<String>,
    range_draft: (Option<String>, Option<String>),
    range_input: Option<String>,
    active_side: usize,
    open: bool,
    unit: usize,
    bounds: Option<Bounds<Pixels>>,
    popup_bounds: Option<Bounds<Pixels>>,
    props: TimePickerProps,
    handlers: TimePickerHandlers,
    last_value: Option<SharedString>,
    last_range_value: (Option<SharedString>, Option<SharedString>),
    scrolls: [[gpui::ScrollHandle; 3]; 2],
    open_scrolled: bool,
    layer: std::cell::Cell<Option<layers::PopupTicket>>,
}

impl Default for TimePickerState {
    fn default() -> Self {
        Self {
            draft: None,
            range_draft: (None, None),
            range_input: None,
            active_side: 0,
            open: false,
            unit: 0,
            bounds: None,
            popup_bounds: None,
            props: TimePickerProps {
                value: None,
                range: false,
                range_value: (None, None),
                format: TimeFormat::HourMinute,
                disabled: false,
                readonly: false,
                editable: true,
                disabled_hours: None,
                disabled_minutes: None,
                disabled_seconds: None,
            },
            handlers: TimePickerHandlers::default(),
            last_value: None,
            last_range_value: (None, None),
            scrolls: [
                [
                    gpui::ScrollHandle::new(),
                    gpui::ScrollHandle::new(),
                    gpui::ScrollHandle::new(),
                ],
                [
                    gpui::ScrollHandle::new(),
                    gpui::ScrollHandle::new(),
                    gpui::ScrollHandle::new(),
                ],
            ],
            open_scrolled: false,
            layer: Default::default(),
        }
    }
}

impl TimePickerState {
    fn sync_value(&mut self, value: Option<SharedString>) {
        if self.last_value == value {
            return;
        }
        self.last_value = value;
        if !self.open && !self.props.range {
            self.draft = None;
        }
    }

    fn sync_range_value(&mut self, start: Option<SharedString>, end: Option<SharedString>) {
        let value = (start, end);
        if self.last_range_value == value {
            return;
        }
        self.last_range_value = value;
        if !self.open {
            self.range_draft = (None, None);
            self.range_input = None;
        }
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.props.readonly || self.open == open {
            return;
        }
        self.open = open;
        if open {
            self.active_side = 0;
            self.open_scrolled = false;
            if self.props.range {
                let zero = Time::default().format(self.props.format).to_string();
                let start = self
                    .props
                    .range_value
                    .0
                    .as_ref()
                    .map(SharedString::to_string)
                    .unwrap_or_else(|| zero.clone());
                let end = self
                    .props
                    .range_value
                    .1
                    .as_ref()
                    .map(SharedString::to_string)
                    .unwrap_or_else(|| start.clone());
                self.range_draft = (Some(start), Some(end));
                self.range_input = None;
            } else {
                self.draft = self.props.value.as_ref().map(SharedString::to_string);
            }
        } else {
            self.draft = None;
            self.range_input = None;
        }
        if let Some(handler) = self.handlers.onvisiblechange.clone() {
            handler(open, window, cx);
        }
    }

    fn display_value(&self) -> String {
        if !self.props.range {
            return self
                .draft
                .clone()
                .or_else(|| self.props.value.as_ref().map(SharedString::to_string))
                .unwrap_or_default();
        }
        if self.open {
            if let Some(input) = &self.range_input {
                return input.clone();
            }
            return format_range_display(
                self.range_draft.0.as_deref(),
                self.range_draft.1.as_deref(),
            );
        }
        format_range_display(
            self.props.range_value.0.as_deref(),
            self.props.range_value.1.as_deref(),
        )
    }

    fn current_time(&self) -> Time {
        self.draft
            .as_deref()
            .or(self.props.value.as_deref())
            .and_then(|value| Time::parse(value, self.props.format))
            .unwrap_or_default()
    }

    fn time_for_side(&self, side: usize) -> Time {
        if !self.props.range {
            return self.current_time();
        }
        let value = if side == 0 {
            &self.range_draft.0
        } else {
            &self.range_draft.1
        };
        value
            .as_deref()
            .and_then(|value| Time::parse(value, self.props.format))
            .unwrap_or_default()
    }

    fn range_valid(&self) -> bool {
        self.time_for_side(0) <= self.time_for_side(1)
    }

    fn is_disabled(&self, unit: usize, value: u32) -> bool {
        match unit {
            0 => self
                .props
                .disabled_hours
                .as_ref()
                .is_some_and(|disabled| disabled(value)),
            1 => self
                .props
                .disabled_minutes
                .as_ref()
                .is_some_and(|disabled| disabled(value)),
            _ => self
                .props
                .disabled_seconds
                .as_ref()
                .is_some_and(|disabled| disabled(value)),
        }
    }

    fn accept_input(&mut self, value: SharedString) {
        if self.props.disabled || self.props.readonly || !self.props.editable {
            return;
        }
        if self.props.range {
            self.range_input = Some(value.to_string());
        } else {
            self.draft = Some(value.to_string());
        }
    }

    fn commit(&mut self, value: Option<SharedString>, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.props.readonly {
            return;
        }
        if self.props.range {
            self.commit_range(value, window, cx);
            return;
        }
        let normalized = value
            .as_deref()
            .and_then(|value| Time::parse(value, self.props.format))
            .map(|time| time.format(self.props.format));
        let new_value = if value.as_deref().is_some_and(|value| value.is_empty()) {
            None
        } else {
            normalized.or(value)
        };
        self.draft = None;
        self.props.value = new_value.clone();
        self.last_value = new_value.clone();
        if let Some(handler) = self.handlers.onchange.clone() {
            handler(new_value, window, cx);
        }
    }

    fn commit_range(&mut self, value: Option<SharedString>, window: &mut Window, cx: &mut App) {
        let raw = value.or_else(|| self.range_input.clone().map(SharedString::from));
        let Some(raw) = raw else {
            return;
        };
        if raw.trim().is_empty() {
            self.range_draft = (None, None);
            self.range_input = None;
            self.emit_range(None, None, window, cx);
            return;
        }
        let Some((start, end)) = parse_range_input(&raw, self.props.format) else {
            return;
        };
        let start = start.format(self.props.format);
        let end = end.format(self.props.format);
        self.range_draft = (Some(start.to_string()), Some(end.to_string()));
        self.range_input = None;
        self.emit_range(Some(start), Some(end), window, cx);
    }

    fn select_component(
        &mut self,
        side: usize,
        unit: usize,
        value: u32,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.props.disabled || self.props.readonly || self.is_disabled(unit, value) {
            return;
        }
        let mut time = self.time_for_side(side);
        match unit {
            0 => time.hour = value.min(23),
            1 => time.minute = value.min(59),
            _ => time.second = value.min(59),
        }
        self.active_side = side;
        self.unit = unit;
        let formatted = time.format(self.props.format).to_string();
        if self.props.range {
            if side == 0 {
                self.range_draft.0 = Some(formatted);
            } else {
                self.range_draft.1 = Some(formatted);
            }
            self.range_input = None;
        } else {
            self.draft = Some(formatted);
            if let Some(handler) = self.handlers.onchange.clone() {
                handler(self.draft.clone().map(SharedString::from), window, cx);
            }
        }
    }

    fn step(&mut self, direction: i32, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.props.readonly {
            return;
        }
        let side = self.active_side;
        let current = self.time_for_side(side);
        let count = match self.unit {
            0 => 24,
            1 => 60,
            _ => 60,
        };
        let mut time = current;
        for _ in 0..count {
            let candidate = time.step(self.unit, direction);
            if !self.is_disabled(
                self.unit,
                match self.unit {
                    0 => candidate.hour,
                    1 => candidate.minute,
                    _ => candidate.second,
                },
            ) {
                time = candidate;
                break;
            }
            time = candidate;
        }
        if time == current {
            return;
        }
        let formatted = time.format(self.props.format).to_string();
        if self.props.range {
            if side == 0 {
                self.range_draft.0 = Some(formatted);
            } else {
                self.range_draft.1 = Some(formatted);
            }
            self.range_input = None;
        } else {
            self.draft = Some(formatted);
            if let Some(handler) = self.handlers.onchange.clone() {
                handler(self.draft.clone().map(SharedString::from), window, cx);
            }
        }
    }

    fn emit_range(
        &mut self,
        start: Option<SharedString>,
        end: Option<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.props.range_value = (start.clone(), end.clone());
        self.last_range_value = (start.clone(), end.clone());
        if let Some(handler) = self.handlers.onrangechange.clone() {
            handler(start, end, window, cx);
        }
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut App) {
        if self.props.range {
            if let Some(raw) = self.range_input.clone() {
                let Some((start, end)) = parse_range_input(&raw, self.props.format) else {
                    return;
                };
                self.range_draft = (
                    Some(start.format(self.props.format).to_string()),
                    Some(end.format(self.props.format).to_string()),
                );
                self.range_input = None;
            }
            if !self.range_valid() {
                return;
            }
            let start = self.time_for_side(0).format(self.props.format);
            let end = self.time_for_side(1).format(self.props.format);
            self.emit_range(Some(start), Some(end), window, cx);
        } else {
            let value = self.draft.clone().map(SharedString::from);
            self.commit(value, window, cx);
        }
        self.set_open(false, window, cx);
    }

    fn cancel(&mut self, window: &mut Window, cx: &mut App) {
        self.draft = None;
        self.range_input = None;
        self.set_open(false, window, cx);
    }

    fn clear(&mut self, window: &mut Window, cx: &mut App) {
        if self.props.range {
            self.range_draft = (None, None);
            self.range_input = None;
            self.emit_range(None, None, window, cx);
        } else {
            self.commit(None, window, cx);
        }
        if let Some(handler) = self.handlers.onclear.clone() {
            handler(window, cx);
        }
        self.set_open(false, window, cx);
    }

    fn key(&mut self, key: &str, window: &mut Window, cx: &mut App) -> bool {
        if self.props.disabled || self.props.readonly {
            return false;
        }
        let last_unit = if self.props.format == TimeFormat::HourMinuteSecond {
            2
        } else {
            1
        };
        match key {
            "up" => {
                self.step(1, window, cx);
                true
            }
            "down" => {
                self.step(-1, window, cx);
                true
            }
            "left" => {
                if self.props.range && self.unit == 0 && self.active_side == 1 {
                    self.active_side = 0;
                    self.unit = last_unit;
                } else {
                    self.unit = self.unit.saturating_sub(1);
                }
                true
            }
            "right" => {
                if self.props.range && self.unit == last_unit && self.active_side == 0 {
                    self.active_side = 1;
                    self.unit = 0;
                } else {
                    self.unit = (self.unit + 1).min(last_unit);
                }
                true
            }
            "enter" => {
                self.confirm(window, cx);
                true
            }
            "escape" => {
                self.cancel(window, cx);
                true
            }
            _ => false,
        }
    }
}

/// An Element Plus time picker.
#[derive(IntoElement)]
#[must_use]
pub struct TimePicker {
    id: ElementId,
    #[cfg(test)]
    state: Option<gpui::Entity<TimePickerState>>,
    value: Option<SharedString>,
    range: bool,
    range_value: (Option<SharedString>, Option<SharedString>),
    format: TimeFormat,
    stepper: bool,
    size: InputSize,
    disabled: bool,
    readonly: bool,
    editable: bool,
    clearable: bool,
    disabled_hours: Option<TimePredicate>,
    disabled_minutes: Option<TimePredicate>,
    disabled_seconds: Option<TimePredicate>,
    placeholder: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    active_color: Option<Hsla>,
    prefix_icon: Option<Icon>,
    onchange: Option<ChangeHandler>,
    onrangechange: Option<RangeChangeHandler>,
    onvisiblechange: Option<VisibleHandler>,
    onclear: Option<FocusHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
}

/// Creates a time picker.
#[track_caller]
pub fn el_time_picker() -> TimePicker {
    TimePicker::new()
}

impl Default for TimePicker {
    fn default() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            #[cfg(test)]
            state: None,
            value: None,
            range: false,
            range_value: (None, None),
            format: TimeFormat::HourMinute,
            stepper: false,
            size: InputSize::Default,
            disabled: false,
            readonly: false,
            editable: true,
            clearable: true,
            disabled_hours: None,
            disabled_minutes: None,
            disabled_seconds: None,
            placeholder: None,
            accessibility_label: None,
            active_color: None,
            prefix_icon: None,
            onchange: None,
            onrangechange: None,
            onvisiblechange: None,
            onclear: None,
            onfocus: None,
            onblur: None,
        }
    }
}

impl TimePicker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    #[cfg(test)]
    fn state(mut self, state: gpui::Entity<TimePickerState>) -> Self {
        self.state = Some(state);
        self
    }

    pub fn value(mut self, value: Option<SharedString>) -> Self {
        self.value = value;
        self
    }

    /// Replaces scrolling lists with increment and decrement buttons for each time segment.
    pub fn stepper(mut self, enabled: bool) -> Self {
        self.stepper = enabled;
        self
    }

    /// Enables the start/end time range mode.
    pub fn range(mut self, range: bool) -> Self {
        self.range = range;
        self
    }

    /// Sets a controlled start/end range and enables range mode.
    pub fn value_range(mut self, start: Option<SharedString>, end: Option<SharedString>) -> Self {
        self.range = true;
        self.range_value = (start, end);
        self
    }

    pub fn format(mut self, format: TimeFormat) -> Self {
        self.format = format;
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

    pub fn disabled_hours(mut self, disabled: impl Fn(u32) -> bool + 'static) -> Self {
        self.disabled_hours = Some(Rc::new(disabled));
        self
    }

    pub fn disabled_minutes(mut self, disabled: impl Fn(u32) -> bool + 'static) -> Self {
        self.disabled_minutes = Some(Rc::new(disabled));
        self
    }

    pub fn disabled_seconds(mut self, disabled: impl Fn(u32) -> bool + 'static) -> Self {
        self.disabled_seconds = Some(Rc::new(disabled));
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

    /// Overrides the selected hour/minute/second color; primary by default.
    pub fn active_color(mut self, color: impl Into<Hsla>) -> Self {
        self.active_color = Some(color.into());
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

    #[track_caller]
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
    state: gpui::Entity<TimePickerState>,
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

struct TimeColumns<'a> {
    state: &'a gpui::Entity<TimePickerState>,
    id: &'a ElementId,
    side: usize,
    time: Time,
    format: TimeFormat,
    unit: usize,
    active_side: usize,
    list_h: Pixels,
    theme: &'a Theme,
    active_color: Option<Hsla>,
    stepper: bool,
    locale: Locale,
}

fn render_time_columns(columns: TimeColumns<'_>, cx: &App) -> Div {
    let values = [
        ("hour", 24, columns.time.hour),
        ("minute", 60, columns.time.minute),
        ("second", 60, columns.time.second),
    ];
    let mut column_lists = div().flex();
    for (index, (name, count, selected)) in values.into_iter().enumerate() {
        if index == 2 && columns.format == TimeFormat::HourMinute {
            continue;
        }
        if columns.stepper {
            let (units, [increase_label, decrease_label]) = columns.locale.time_step_labels();
            let Some(unit) = units.get(index) else {
                continue;
            };
            let side = columns.side;
            let mut segment = div().flex().flex_col().flex_1().min_w_0().items_center();
            for direction in [1, -1] {
                let increase = direction > 0;
                let subject = if columns.state.read(cx).props.range {
                    let side_name = if side == 0 {
                        columns.locale.time_picker_start_time()
                    } else {
                        columns.locale.time_picker_end_time()
                    };
                    format!("{side_name}: {unit}")
                } else {
                    unit.to_string()
                };
                let verb = if increase {
                    increase_label
                } else {
                    decrease_label
                };
                let state = columns.state.clone();
                let button = div()
                    .id(ElementId::NamedChild(
                        Arc::new(columns.id.clone()),
                        format!("{side}-{name}-step-{direction}").into(),
                    ))
                    .debug_selector(move || format!("time-step-{side}-{name}-{direction}"))
                    .w_full()
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .role(gpui::Role::Button)
                    .aria_label(format!("{verb} {subject}"))
                    .focusable()
                    .tab_stop(true)
                    .focus_visible({
                        let color = columns.theme.colors().focus;
                        move |style| style.border_1().border_color(color)
                    })
                    .on_click(move |_, window, cx| {
                        state.update(cx, |state, cx| {
                            state.active_side = side;
                            state.unit = index;
                            state.step(direction, window, cx);
                        });
                        window.refresh();
                        cx.stop_propagation();
                    })
                    .child(el_icon(if increase { "arrow-up" } else { "arrow-down" }).size(12.));
                if !increase {
                    segment =
                        segment.child(div().text_size(px(13.)).child(format!("{selected:02}")));
                }
                segment = segment.child(button);
            }
            column_lists = column_lists.child(segment);
            continue;
        }
        let scroll = columns
            .state
            .read(cx)
            .scrolls
            .get(columns.side)
            .and_then(|row| row.get(index))
            .cloned()
            .unwrap_or_default();
        let disabled_values: Vec<bool> = (0..count)
            .map(|value| columns.state.read(cx).is_disabled(index, value))
            .collect();
        let mut list = div()
            .id(ElementId::NamedChild(
                Arc::new(columns.id.clone()),
                format!("{}-{name}-list", columns.side).into(),
            ))
            .flex_1()
            .h(columns.list_h)
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .on_scroll(|_, _, cx| cx.stop_propagation());
        for value in 0..count {
            let active = value == selected;
            let disabled = disabled_values
                .get(value as usize)
                .copied()
                .unwrap_or(false);
            let side = columns.side;
            let cell = div()
                .id(ElementId::NamedChild(
                    Arc::new(columns.id.clone()),
                    format!("{side}-{name}-{value}").into(),
                ))
                .debug_selector(move || format!("time-picker-{side}-{name}-{value}"))
                .h(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.))
                .text_color(if disabled {
                    rgb(columns.theme.disabled_text()).into()
                } else if active {
                    columns.active_color.unwrap_or(columns.theme.colors().brand)
                } else {
                    rgb(columns.theme.regular_text()).into()
                })
                .when(active, |el| el.font_weight(gpui::FontWeight::MEDIUM))
                .when(
                    columns.side == columns.active_side && columns.unit == index,
                    |el| el.bg(rgb(columns.theme.fill(crate::theme::Fill::Light))),
                )
                .when(disabled, |el| {
                    el.cursor_not_allowed()
                        .bg(rgb(columns.theme.fill(crate::theme::Fill::Light)))
                })
                .when(!disabled, |el| {
                    el.cursor_pointer().on_mouse_down(MouseButton::Left, {
                        let state = columns.state.clone();
                        move |_, window, cx| {
                            cx.stop_propagation();
                            state.update(cx, |state, cx| {
                                state.select_component(side, index, value, window, cx)
                            });
                            window.refresh();
                        }
                    })
                })
                .child(value.to_string());
            list = list.child(cell);
        }
        column_lists = column_lists.child(list);
    }
    column_lists
}

impl RenderOnce for TimePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let TimePicker {
            id,
            #[cfg(test)]
                state: provided_state,
            value,
            range,
            range_value,
            format,
            stepper,
            size,
            disabled,
            readonly,
            editable,
            disabled_hours,
            disabled_minutes,
            disabled_seconds,
            clearable,
            placeholder,
            accessibility_label,
            active_color,
            prefix_icon,
            onchange,
            onrangechange,
            onvisiblechange,
            onclear,
            onfocus,
            onblur,
        } = self;
        let props = TimePickerProps {
            value: value.clone(),
            range,
            range_value: range_value.clone(),
            format,
            disabled,
            readonly,
            editable,
            disabled_hours,
            disabled_minutes,
            disabled_seconds,
        };
        let handlers = TimePickerHandlers {
            onchange,
            onrangechange,
            onvisiblechange,
            onclear,
            onfocus,
            onblur,
        };
        #[cfg(test)]
        let state = provided_state.unwrap_or_else(|| {
            window.use_keyed_state(id.clone(), cx, |_, _| TimePickerState::default())
        });
        #[cfg(not(test))]
        let state = window.use_keyed_state(id.clone(), cx, |_, _| TimePickerState::default());
        state.update(cx, |state, _| {
            state.props = props.clone();
            state.handlers = handlers;
        });
        state.update(cx, |state, _| {
            if range {
                state.sync_range_value(range_value.0.clone(), range_value.1.clone());
            } else {
                state.sync_value(value.clone());
            }
        });
        let open = state.read(cx).open && !disabled && !readonly;
        let popup_layer = layers::sync(window, cx, open, &state, |state| &state.layer);
        let display = state.read(cx).display_value();
        let locale = Locale::current(cx);
        let theme = Theme::current(cx);
        let placeholder = placeholder.unwrap_or_else(|| {
            if range {
                format!(
                    "{} - {}",
                    locale.time_picker_start_placeholder(),
                    locale.time_picker_end_placeholder()
                )
                .into()
            } else {
                locale.time_picker_placeholder().into()
            }
        });
        let prefix = prefix_icon.unwrap_or_else(|| el_icon("clock"));
        let mut input = el_input()
            .id(ElementId::NamedChild(Arc::new(id.clone()), "input".into()))
            .value(display)
            .placeholder(placeholder)
            .size(size)
            .radius_small()
            .disabled(disabled)
            .readonly(readonly || !editable)
            .clearable(clearable)
            .prefix(prefix.size(size.font_size()))
            .suffix(
                div()
                    .flex()
                    .items_center()
                    .text_color(rgb(theme.disabled_text()))
                    .child(
                        el_icon("arrow-down")
                            .size(size.font_size())
                            .rotate(if open { std::f32::consts::PI } else { 0. }),
                    ),
            )
            .oninput({
                let state = state.clone();
                move |reported, _, cx| state.update(cx, |state, _| state.accept_input(reported))
            })
            .on_mouse_down_filter({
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
        if let Some(label) = accessibility_label {
            input = input.aria_label(label);
        }
        let mut root = div()
            .id(id.clone())
            .relative()
            .w_full()
            .child(measure(state.clone(), false, Some(size.height())))
            .child(input)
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
                    if !inside_popup {
                        state.update(cx, |state, cx| state.set_open(false, window, cx));
                        window.refresh();
                    }
                }
            });
        if open && let Some(target) = state.read(cx).bounds {
            let viewport = window.viewport_size();
            let list_h = px(192.).min((viewport.height - px(64.)).max(px(96.)));
            let range = state.read(cx).props.range;
            let unit = state.read(cx).unit;
            let active_side = state.read(cx).active_side;
            // Center the selected values once per open, so the columns do not
            // start at 0 with the current times scrolled out of sight.
            if !state.read(cx).open_scrolled {
                let height = f32::from(list_h);
                let sides = if range { 2 } else { 1 };
                state.update(cx, |state, _| {
                    state.open_scrolled = true;
                    for side in 0..sides {
                        let time = state.time_for_side(side);
                        let columns = [(24, time.hour), (60, time.minute), (60, time.second)];
                        for (index, (count, selected)) in columns.iter().copied().enumerate() {
                            let max = (count as f32 * 32. - height).max(0.);
                            let centered = selected as f32 * 32. - (height - 32.) / 2.;
                            let y = centered.clamp(0., max);
                            if let Some(scroll) =
                                state.scrolls.get(side).and_then(|row| row.get(index))
                            {
                                scroll.set_offset(point(px(0.), px(-y)));
                            }
                        }
                    }
                });
            }
            let mut panel = div()
                .id(ElementId::NamedChild(Arc::new(id.clone()), "panel".into()))
                .debug_selector(|| "time-picker-panel".into())
                .w(px(if range { 354. } else { 180. }).min((viewport.width - px(8.)).max(px(0.))))
                .flex_col()
                .rounded(px(2.))
                .border_1()
                .border_color(rgb(theme.border_lighter()))
                .bg(rgb(theme.overlay_background()))
                .shadow(theme.overlay_shadow())
                .occlude();
            if range {
                let mut content = div().flex().gap(px(8.)).p(px(10.));
                for side in 0..2 {
                    let time = state.read(cx).time_for_side(side);
                    let header = if side == 0 {
                        locale.time_picker_start_time()
                    } else {
                        locale.time_picker_end_time()
                    };
                    let columns = render_time_columns(
                        TimeColumns {
                            state: &state,
                            id: &id,
                            side,
                            time,
                            format,
                            unit,
                            active_side,
                            list_h,
                            theme: &theme,
                            active_color,
                            stepper,
                            locale,
                        },
                        cx,
                    );
                    content = content.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .items_center()
                            .child(
                                div()
                                    .mb(px(5.))
                                    .text_size(px(14.))
                                    .text_color(rgb(theme.regular_text()))
                                    .child(header),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .rounded(px(2.))
                                    .border_1()
                                    .border_color(rgb(theme.border(false)))
                                    .overflow_hidden()
                                    .child(columns),
                            ),
                    );
                }
                panel = panel.child(content);
            } else {
                let time = state.read(cx).current_time();
                panel = panel.child(render_time_columns(
                    TimeColumns {
                        state: &state,
                        id: &id,
                        side: 0,
                        time,
                        format,
                        unit,
                        active_side,
                        list_h,
                        theme: &theme,
                        active_color,
                        stepper,
                        locale,
                    },
                    cx,
                ));
            }
            let confirm_disabled = range && !state.read(cx).range_valid();
            let mut actions = div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(4.))
                .p(px(4.))
                .border_t_1()
                .border_color(rgb(theme.border_lighter()));
            actions = actions.child(
                div().debug_selector(|| "time-picker-cancel".into()).child(
                    el_button()
                        .id(ElementId::NamedChild(Arc::new(id.clone()), "cancel".into()))
                        .small()
                        .text()
                        .label(locale.time_picker_cancel())
                        .onclick({
                            let state = state.clone();
                            move |_, window, cx| {
                                state.update(cx, |state, cx| state.cancel(window, cx));
                                window.refresh();
                            }
                        }),
                ),
            );
            actions = actions.child(
                div().debug_selector(|| "time-picker-confirm".into()).child(
                    el_button()
                        .id(ElementId::NamedChild(
                            Arc::new(id.clone()),
                            "confirm".into(),
                        ))
                        .small()
                        .primary()
                        .disabled(confirm_disabled)
                        .label(locale.time_picker_confirm())
                        .onclick({
                            let state = state.clone();
                            move |_, window, cx| {
                                state.update(cx, |state, cx| state.confirm(window, cx));
                                window.refresh();
                            }
                        }),
                ),
            );
            panel = panel
                .child(actions)
                .child(measure(state.clone(), true, None));
            root = root.child(
                deferred(
                    anchored()
                        .attach(target, gpui::Anchor::BottomLeft)
                        .offset(point(px(0.), px(4.)))
                        .snap_to_window_with_margin(px(4.))
                        .child(panel),
                )
                .with_priority(popup_layer),
            );
        } else {
            state.update(cx, |state, _| state.popup_bounds = None);
        }
        root.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_color_role_is_optional() {
        let accent = rgb(0x67c23a);
        let widget = el_time_picker().active_color(accent);
        assert_eq!(widget.active_color, Some(accent.into()));
    }

    #[test]
    fn parses_and_formats_supported_time_formats() {
        let time = Time::parse("09:08", TimeFormat::HourMinute).unwrap();
        assert_eq!(time.format(TimeFormat::HourMinute).as_ref(), "09:08");
        assert_eq!(
            Time::parse("23:59:59", TimeFormat::HourMinuteSecond)
                .unwrap()
                .format(TimeFormat::HourMinuteSecond)
                .as_ref(),
            "23:59:59"
        );
        assert!(Time::parse("24:00", TimeFormat::HourMinute).is_none());
        assert!(Time::parse("09:60", TimeFormat::HourMinute).is_none());
    }

    #[test]
    fn keyboard_steps_wrap_each_unit() {
        let time = Time {
            hour: 23,
            minute: 0,
            second: 59,
        };
        assert_eq!(time.step(0, 1).hour, 0);
        assert_eq!(time.step(1, -1).minute, 59);
        assert_eq!(time.step(2, 1).second, 0);
    }

    #[test]
    fn parses_range_input_and_formats_display() {
        assert_eq!(
            parse_range_input("09:00 - 10:30", TimeFormat::HourMinute),
            Some((
                Time {
                    hour: 9,
                    minute: 0,
                    second: 0,
                },
                Time {
                    hour: 10,
                    minute: 30,
                    second: 0,
                },
            ))
        );
        assert!(parse_range_input("11:00 - 09:00", TimeFormat::HourMinute).is_some());
        assert!(parse_range_input("09:00", TimeFormat::HourMinute).is_none());
        assert_eq!(
            format_range_display(Some("09:00"), Some("10:30")),
            "09:00 - 10:30"
        );
    }

    #[test]
    fn range_builders_enable_range_mode() {
        let picker = el_time_picker().value_range(Some("09:00".into()), Some("10:00".into()));
        assert!(picker.range);
        assert_eq!(
            picker.range_value,
            (Some("09:00".into()), Some("10:00".into()))
        );
        assert!(el_time_picker().range(true).range);
    }

    #[gpui::test]
    fn range_panel_selects_both_sides_and_rejects_inverted_confirm(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<TimePickerState>,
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
                let state = cx.new(|_| TimePickerState::default());
                state.update(cx, |state, _| {
                    state.props.range = true;
                    state.props.range_value = (Some("09:00".into()), Some("10:00".into()));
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
                state.select_component(0, 0, 8, window, cx);
                state.select_component(1, 0, 9, window, cx);
            });
            assert_eq!(state.read(cx).display_value(), "08:00 - 09:00".to_string());
            state.update(cx, |state, cx| state.confirm(window, cx));
            assert!(!state.read(cx).open);
        });
        assert_eq!(
            *changes.borrow(),
            [(
                Some(SharedString::from("08:00")),
                Some(SharedString::from("09:00"))
            )]
        );

        let (harness, view) = cx.add_window_view(|_, cx| {
            let state = cx.new(|_| TimePickerState::default());
            state.update(cx, |state, _| {
                state.props.range = true;
                state.props.range_value = (Some("11:00".into()), Some("10:00".into()));
            });
            Harness { state }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            assert!(!state.read(cx).range_valid());
            state.update(cx, |state, cx| state.confirm(window, cx));
            assert!(state.read(cx).open);
        });
    }

    #[gpui::test]
    fn rendered_panel_selects_hours(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;
        struct Harness {
            changes: Rc<RefCell<Vec<Option<SharedString>>>>,
            visible: Rc<RefCell<Vec<bool>>>,
            state: gpui::Entity<TimePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let changes = self.changes.clone();
                let visible = self.visible.clone();
                div().p(px(20.)).w(px(240.)).child(
                    el_time_picker()
                        .id("rendered-time-picker")
                        .state(self.state.clone())
                        .value(Some("09:30".into()))
                        .onchange(move |value, _, _| changes.borrow_mut().push(value))
                        .onvisiblechange(move |open, _, _| visible.borrow_mut().push(open)),
                )
            }
        }
        let changes = Rc::new(RefCell::new(Vec::new()));
        let visible = Rc::new(RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            let visible = visible.clone();
            move |_, cx| Harness {
                changes,
                visible,
                state: cx.new(|_| TimePickerState::default()),
            }
        });
        let state = view.update(|_, cx| harness.read(cx).state.clone());
        view.simulate_click(gpui::point(px(100.), px(36.)), gpui::Modifiers::default());
        assert_eq!(visible.borrow().as_slice(), [true]);
        view.update(|window, cx| window.draw(cx).clear(cx));
        let point = view.update(|_, cx| {
            cx.read_entity(&state, |state, _| {
                state
                    .popup_bounds
                    // The opened panel centers 09:30, so one row above the
                    // center is hour 8.
                    .map(|bounds| gpui::point(bounds.left() + px(40.), bounds.top() + px(48.)))
            })
        });
        let Some(point) = point else {
            panic!("time panel bounds were not measured");
        };
        view.simulate_click(point, gpui::Modifiers::default());
        assert_eq!(
            changes.borrow().as_slice(),
            [Some(SharedString::from("08:30"))],
            "point={point:?}, popup={:?}, open={}",
            view.update(|_, cx| cx.read_entity(&state, |state, _| state.popup_bounds)),
            view.update(|_, cx| cx.read_entity(&state, |state, _| state.open)),
        );
    }

    #[gpui::test]
    fn disabled_times_are_skipped_by_keyboard_and_reject_pointer_selection(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Harness {
            state: gpui::Entity<TimePickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let (harness, view) = cx.add_window_view(|_, cx| {
            let state = cx.new(|_| TimePickerState::default());
            state.update(cx, |state, _| {
                state.props.value = Some("09:30".into());
                state.props.disabled_hours = Some(Rc::new(|hour| hour == 10));
            });
            Harness { state }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.step(1, window, cx));
            assert_eq!(state.read(cx).draft.as_deref(), Some("11:30"));
            state.update(cx, |state, cx| state.select_component(0, 0, 10, window, cx));
            assert_eq!(state.read(cx).draft.as_deref(), Some("11:30"));
        });
    }

    #[gpui::test]
    fn selecting_a_column_commits_and_closes(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<TimePickerState>,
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
                let state = cx.new(|_| TimePickerState::default());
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
            state.update(cx, |state, cx| state.select_component(0, 0, 9, window, cx));
            state.update(cx, |state, cx| state.select_component(0, 1, 30, window, cx));
            assert!(state.read(cx).open);
            state.update(cx, |state, cx| state.confirm(window, cx));
            assert!(!state.read(cx).open);
        });
        assert_eq!(
            *changes.borrow(),
            [
                Some(SharedString::from("09:00")),
                Some(SharedString::from("09:30")),
                Some(SharedString::from("09:30")),
            ]
        );
    }
}

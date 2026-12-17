//! Element Plus Calendar.
//!
//! A month-grid calendar with controlled or initial selection, optional display
//! range, disabled dates, custom cells, pointer selection, and keyboard grid
//! navigation. It shares date-cell arithmetic with DatePicker and consumes the
//! same semantic theme roles.

use std::rc::Rc;

use chrono::{Datelike, Local, NaiveDate, Weekday};
use gpui::{
    AnyElement, App, ElementId, FocusHandle, IntoElement, KeyDownEvent, RenderOnce, SharedString,
    Window, div, prelude::*, px, relative, rgb,
};

use crate::{
    Locale, Theme,
    date_picker::{calendar_cells, shift_month},
    el_button, tokens,
};

type DisabledDate = Rc<dyn Fn(NaiveDate) -> bool>;
type CellRender = Rc<dyn Fn(CalendarCell) -> AnyElement>;
type ChangeHandler = Rc<dyn Fn(NaiveDate, &mut Window, &mut App)>;

/// Month ownership of a calendar cell.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CalendarCellKind {
    PreviousMonth,
    CurrentMonth,
    NextMonth,
}

/// Data passed to a custom calendar cell renderer.
#[derive(Clone, Debug)]
pub struct CalendarCell {
    pub date: NaiveDate,
    pub kind: CalendarCellKind,
    pub selected: bool,
    pub today: bool,
}

struct CalendarState {
    displayed: NaiveDate,
    selected: Option<NaiveDate>,
    active: NaiveDate,
    focus: FocusHandle,
}

/// Creates a Calendar with a stable call-site ID.
#[track_caller]
pub fn el_calendar() -> Calendar {
    Calendar::new()
}

/// An Element Plus calendar.
#[derive(IntoElement)]
#[must_use]
pub struct Calendar {
    id: ElementId,
    value: Option<NaiveDate>,
    default_value: Option<NaiveDate>,
    range: Option<(NaiveDate, NaiveDate)>,
    disabled_date: Option<DisabledDate>,
    cell_render: Option<CellRender>,
    cell_height: Option<f32>,
    header: Option<AnyElement>,
    onchange: Option<ChangeHandler>,
    accessibility_label: Option<SharedString>,
}

impl Default for Calendar {
    fn default() -> Self {
        Self::new()
    }
}

impl Calendar {
    /// Creates a calendar showing the current month.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            value: None,
            default_value: None,
            range: None,
            disabled_date: None,
            cell_render: None,
            cell_height: None,
            header: None,
            onchange: None,
            accessibility_label: None,
        }
    }

    /// Sets the day-cell height; the default is the upstream 85 px.
    pub fn cell_height(mut self, height: f32) -> Self {
        self.cell_height = (height.is_finite() && height >= 24.).then_some(height);
        self
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the controlled selected date.
    pub fn value(mut self, value: NaiveDate) -> Self {
        self.value = Some(value);
        self
    }

    /// Sets the initial selected date for uncontrolled use.
    pub fn default_value(mut self, value: NaiveDate) -> Self {
        self.default_value = Some(value);
        self
    }

    /// Sets the displayed month range. The range is normalized to whole weeks
    /// and clamped to at most two months.
    pub fn range(mut self, start: NaiveDate, end: NaiveDate) -> Self {
        self.range = Some((start, end));
        self
    }

    pub fn disabled_date(mut self, disabled: impl Fn(NaiveDate) -> bool + 'static) -> Self {
        self.disabled_date = Some(Rc::new(disabled));
        self
    }

    pub fn cell_render(mut self, render: impl Fn(CalendarCell) -> AnyElement + 'static) -> Self {
        self.cell_render = Some(Rc::new(render));
        self
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn onchange(
        mut self,
        handler: impl Fn(NaiveDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onchange = Some(Rc::new(handler));
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    fn months(&self, displayed: NaiveDate) -> Vec<NaiveDate> {
        let Some((start, end)) = self.range else {
            return vec![displayed];
        };
        let (start, end) = validated_range(start, end);
        let mut months = Vec::new();
        let mut month = NaiveDate::from_ymd_opt(start.year(), start.month(), 1).unwrap_or(start);
        let last = NaiveDate::from_ymd_opt(end.year(), end.month(), 1).unwrap_or(end);
        while month <= last && months.len() < 2 {
            months.push(month);
            month = shift_month(month, 1);
        }
        if months.is_empty() {
            months.push(displayed);
        }
        months
    }
}

fn validated_range(start: NaiveDate, end: NaiveDate) -> (NaiveDate, NaiveDate) {
    let (mut start, mut end) = if start <= end {
        (start, end)
    } else {
        (end, start)
    };
    let offset = match start.weekday() {
        Weekday::Sun => 0,
        Weekday::Mon => 1,
        Weekday::Tue => 2,
        Weekday::Wed => 3,
        Weekday::Thu => 4,
        Weekday::Fri => 5,
        Weekday::Sat => 6,
    };
    if let Some(value) = start.checked_sub_signed(chrono::Duration::days(offset as i64)) {
        start = value;
    }
    let end_offset = match end.weekday() {
        Weekday::Sun => 6,
        Weekday::Mon => 5,
        Weekday::Tue => 4,
        Weekday::Wed => 3,
        Weekday::Thu => 2,
        Weekday::Fri => 1,
        Weekday::Sat => 0,
    };
    if let Some(value) = end.checked_add_signed(chrono::Duration::days(end_offset as i64)) {
        end = value;
    }
    let limit = shift_month(start, 1);
    if end > limit {
        end = limit;
    }
    (start, end)
}

fn month_title(date: NaiveDate, locale: Locale) -> SharedString {
    let month = locale
        .date_picker_months()
        .get(date.month() as usize - 1)
        .cloned()
        .unwrap_or_else(|| date.month().to_string());
    if locale == Locale::SimplifiedChinese {
        format!("{} 年 {month}", date.year()).into()
    } else {
        format!("{month} {}", date.year()).into()
    }
}

fn cell_kind(date: NaiveDate, month: NaiveDate) -> CalendarCellKind {
    if date.year() == month.year() && date.month() == month.month() {
        CalendarCellKind::CurrentMonth
    } else if date < month {
        CalendarCellKind::PreviousMonth
    } else {
        CalendarCellKind::NextMonth
    }
}

fn move_active(date: NaiveDate, key: &str) -> Option<NaiveDate> {
    match key {
        "left" => date.checked_sub_signed(chrono::Duration::days(1)),
        "right" => date.checked_add_signed(chrono::Duration::days(1)),
        "up" => date.checked_sub_signed(chrono::Duration::days(7)),
        "down" => date.checked_add_signed(chrono::Duration::days(7)),
        "pageup" => Some(shift_month(date, -1)),
        "pagedown" => Some(shift_month(date, 1)),
        "home" => {
            let offset = match date.weekday() {
                Weekday::Sun => 0,
                Weekday::Mon => 1,
                Weekday::Tue => 2,
                Weekday::Wed => 3,
                Weekday::Thu => 4,
                Weekday::Fri => 5,
                Weekday::Sat => 6,
            };
            date.checked_sub_signed(chrono::Duration::days(offset as i64))
        }
        "end" => {
            let offset = match date.weekday() {
                Weekday::Sun => 6,
                Weekday::Mon => 5,
                Weekday::Tue => 4,
                Weekday::Wed => 3,
                Weekday::Thu => 2,
                Weekday::Fri => 1,
                Weekday::Sat => 0,
            };
            date.checked_add_signed(chrono::Duration::days(offset as i64))
        }
        _ => None,
    }
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = Locale::current(cx);
        let theme = Theme::current(cx);
        let colors = theme.colors();
        let mac_inactive = cfg!(target_os = "macos") && !window.is_window_active();
        let cell_height = self.cell_height.unwrap_or(85.).max(24.);
        let selected_bg = if mac_inactive {
            theme.fill(crate::theme::Fill::Base)
        } else {
            theme.tint(colors.brand_u32(), 9)
        };
        let accent = if mac_inactive {
            colors.inactive_on_accent
        } else {
            colors.brand
        };
        let today = Local::now().date_naive();
        let initial = self.value.or(self.default_value);
        let state = window.use_keyed_state(self.id.clone(), cx, move |_, cx| CalendarState {
            displayed: initial.unwrap_or(today),
            selected: initial,
            active: initial.unwrap_or(today),
            focus: cx.focus_handle(),
        });
        if let Some(value) = self.value {
            let changed = state.read(cx).selected != Some(value);
            if changed {
                state.update(cx, |state, _| {
                    state.selected = Some(value);
                    state.displayed = value;
                    state.active = value;
                });
            }
        }
        let selected = state.read(cx).selected;
        let displayed = state.read(cx).displayed;
        let active = state.read(cx).active;
        let months = self.months(displayed);
        let disabled_date = self.disabled_date.clone();
        let cell_render = self.cell_render.clone();
        let onchange = self.onchange.clone();
        let range_active = self.range.is_some();
        let label = self
            .accessibility_label
            .clone()
            .unwrap_or_else(|| locale.calendar_label().into());
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "calendar".into())
            .role(gpui::Role::Grid)
            .aria_label(label)
            .track_focus(&state.read(cx).focus)
            .tab_stop(true)
            .focusable()
            .w_full()
            .flex()
            .flex_col()
            .rounded(px(theme.radii().panel))
            .border_1()
            .border_color(colors.border_light)
            .bg(colors.surface)
            .text_color(colors.text_primary)
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .focus_visible(move |style| style.border_color(colors.focus).border_2())
            .on_key_down({
                let state = state.clone();
                let onchange = onchange.clone();
                let disabled_date = disabled_date.clone();
                move |event: &KeyDownEvent, window, cx| {
                    let key = event.keystroke.key.as_ref();
                    let handled = match key {
                        "enter" | "space" => {
                            let date = state.read(cx).active;
                            if disabled_date
                                .as_ref()
                                .is_some_and(|disabled| disabled(date))
                            {
                                return;
                            }
                            state.update(cx, |state, _| state.selected = Some(date));
                            if let Some(handler) = onchange.as_ref() {
                                handler(date, window, cx);
                            }
                            true
                        }
                        _ => {
                            let Some(next) = move_active(state.read(cx).active, key) else {
                                return;
                            };
                            state.update(cx, |state, _| {
                                state.active = next;
                                state.displayed = next;
                            });
                            true
                        }
                    };
                    if handled {
                        cx.stop_propagation();
                        window.refresh();
                    }
                }
            });

        if let Some(header) = self.header {
            root = root.child(header);
        } else {
            let state = state.clone();
            let mut header = div()
                .px(px(20.))
                .py(px(12.))
                .border_b_1()
                .border_color(colors.border_light)
                .flex()
                .items_center()
                .justify_between();
            let title = if months.len() > 1 {
                let first = months
                    .first()
                    .map(|date| month_title(*date, locale))
                    .unwrap_or_default();
                let last = months
                    .last()
                    .map(|date| month_title(*date, locale))
                    .unwrap_or_default();
                format!("{first} - {last}").into()
            } else {
                months
                    .first()
                    .map(|date| month_title(*date, locale))
                    .unwrap_or_default()
            };
            header = header.child(
                div()
                    .text_size(px(tokens::font_size::MEDIUM))
                    .font_weight(tokens::FONT_WEIGHT_PRIMARY)
                    .child(title),
            );
            if !range_active {
                header = header.child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(
                            el_button()
                                .id("calendar-previous-month")
                                .small()
                                .label(locale.calendar_previous_month())
                                .accessibility_label(locale.calendar_previous_month())
                                .onclick({
                                    let state = state.clone();
                                    move |_, window, cx| {
                                        state.update(cx, |state, _| {
                                            state.displayed = shift_month(state.displayed, -1);
                                            state.active = state.displayed;
                                        });
                                        window.refresh();
                                    }
                                }),
                        )
                        .child(
                            el_button()
                                .id("calendar-today")
                                .small()
                                .label(locale.calendar_today())
                                .onclick({
                                    let state = state.clone();
                                    move |_, window, cx| {
                                        state.update(cx, |state, _| {
                                            state.displayed = today;
                                            state.active = today;
                                        });
                                        window.refresh();
                                    }
                                }),
                        )
                        .child(
                            div().debug_selector(|| "calendar-next-month".into()).child(
                                el_button()
                                    .id("calendar-next-month")
                                    .small()
                                    .label(locale.calendar_next_month())
                                    .accessibility_label(locale.calendar_next_month())
                                    .onclick({
                                        let state = state.clone();
                                        move |_, window, cx| {
                                            state.update(cx, |state, _| {
                                                state.displayed = shift_month(state.displayed, 1);
                                                state.active = state.displayed;
                                            });
                                            window.refresh();
                                        }
                                    }),
                            ),
                        ),
                );
            }
            root = root.child(header);
        }

        root = root.child(div().p(px(20.)).pb(px(35.)).flex().gap(px(16.)).children(
            months.into_iter().enumerate().map(|(month_index, month)| {
                let mut view = div().flex_1().min_w(px(280.)).flex().flex_col();
                let mut weekdays = div().flex().w_full();
                for weekday in locale.date_picker_weekdays() {
                    weekdays = weekdays.child(
                        div()
                            .w(relative(1. / 7.))
                            .h(px(28.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(tokens::font_size::SMALL))
                            .text_color(colors.text_regular)
                            .border_b_1()
                            .border_color(colors.border_light)
                            .child(weekday.clone()),
                    );
                }
                view = view.child(weekdays);
                for (row_index, row) in calendar_cells(month).chunks(7).enumerate() {
                    let mut row_view = div().flex().w_full();
                    for (column_index, date) in row.iter().copied().enumerate() {
                        let index = month_index * 42 + row_index * 7 + column_index;
                        let kind = cell_kind(date, month);
                        let is_selected = selected == Some(date);
                        let is_today = date == today;
                        let disabled = disabled_date
                            .as_ref()
                            .is_some_and(|disabled| disabled(date));
                        let cell = CalendarCell {
                            date,
                            kind,
                            selected: is_selected,
                            today: is_today,
                        };
                        let content = cell_render.as_ref().map_or_else(
                            || date.day().to_string().into_any_element(),
                            |render| render(cell),
                        );
                        let state = state.clone();
                        let onchange = onchange.clone();
                        row_view = row_view.child(
                            div()
                                .id((self.id.clone(), format!("day-{index}")))
                                .debug_selector(move || format!("calendar-day-{index}"))
                                .w(relative(1. / 7.))
                                .h(px(cell_height))
                                .p(px(8.))
                                .border_r_1()
                                .border_b_1()
                                .border_color(colors.border_light)
                                .bg(if is_selected {
                                    rgb(selected_bg).into()
                                } else {
                                    colors.surface
                                })
                                .text_color(if disabled {
                                    colors.text_disabled
                                } else if is_today {
                                    accent
                                } else if kind == CalendarCellKind::CurrentMonth {
                                    colors.text_primary
                                } else {
                                    colors.text_placeholder
                                })
                                .hover(move |style| {
                                    if disabled {
                                        style
                                    } else {
                                        style.bg(rgb(selected_bg))
                                    }
                                })
                                .when(date == active, |el| {
                                    el.border_2().border_color(colors.focus)
                                })
                                .on_click(move |_, window, cx| {
                                    if disabled || state.read(cx).selected == Some(date) {
                                        return;
                                    }
                                    state.update(cx, |state, _| {
                                        state.selected = Some(date);
                                        state.active = date;
                                        state.displayed = date;
                                    });
                                    if let Some(handler) = onchange.as_ref() {
                                        handler(date, window, cx);
                                    }
                                    window.refresh();
                                })
                                .child(content),
                        );
                    }
                    view = view.child(row_view);
                }
                view
            }),
        ));
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date_picker::days_in_month;
    use std::cell::RefCell;

    #[test]
    fn calendar_cells_cover_six_weeks_and_month_kinds() {
        let month = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let cells = calendar_cells(month);
        assert_eq!(cells.len(), 42);
        assert_eq!(cells[0].weekday(), Weekday::Sun);
        assert!(
            cells
                .iter()
                .any(|date| cell_kind(*date, month) == CalendarCellKind::PreviousMonth)
        );
        assert!(
            cells
                .iter()
                .any(|date| cell_kind(*date, month) == CalendarCellKind::CurrentMonth)
        );
        assert!(
            cells
                .iter()
                .any(|date| cell_kind(*date, month) == CalendarCellKind::NextMonth)
        );
    }

    #[test]
    fn range_is_normalized_and_limited_to_two_months() {
        let start = NaiveDate::from_ymd_opt(2026, 11, 4).unwrap();
        let end = NaiveDate::from_ymd_opt(2027, 3, 2).unwrap();
        let (start, end) = validated_range(start, end);
        assert_eq!(start.weekday(), Weekday::Sun);
        assert!(end <= shift_month(start, 1));
        assert_eq!(days_in_month(2024, 2), 29);
    }

    #[test]
    fn keyboard_moves_by_day_week_month_and_week_edges() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 4).unwrap();
        assert_eq!(
            move_active(date, "left"),
            Some(NaiveDate::from_ymd_opt(2026, 11, 3).unwrap())
        );
        assert_eq!(
            move_active(date, "down"),
            Some(NaiveDate::from_ymd_opt(2026, 11, 11).unwrap())
        );
        assert_eq!(
            move_active(date, "pageup"),
            Some(NaiveDate::from_ymd_opt(2026, 10, 4).unwrap())
        );
        assert_eq!(
            move_active(date, "home"),
            Some(NaiveDate::from_ymd_opt(2026, 11, 1).unwrap())
        );
        assert_eq!(
            move_active(date, "end"),
            Some(NaiveDate::from_ymd_opt(2026, 11, 7).unwrap())
        );
    }

    struct Harness {
        changes: Rc<RefCell<Vec<NaiveDate>>>,
    }

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            let changes = self.changes.clone();
            div().size_full().p(px(20.)).child(
                el_calendar()
                    .id("calendar-test")
                    .default_value(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
                    .disabled_date(|date| date.day() == 10)
                    .onchange(move |date, _, _| changes.borrow_mut().push(date)),
            )
        }
    }

    #[gpui::test]
    fn keyboard_grid_navigation_selects_the_active_date(cx: &mut gpui::TestAppContext) {
        let changes = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, _| Harness { changes }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let calendar = view.debug_bounds("calendar").expect("calendar bounds");
        view.simulate_click(
            calendar.origin + gpui::point(px(5.), px(5.)),
            gpui::Modifiers::default(),
        );
        view.simulate_keystrokes("right");
        view.simulate_keystrokes("enter");
        assert_eq!(
            *changes.borrow(),
            vec![NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()]
        );
    }

    #[gpui::test]
    fn pointer_and_keyboard_select_dates_and_skip_disabled(cx: &mut gpui::TestAppContext) {
        let changes = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, _| Harness { changes }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let day = view.debug_bounds("calendar-day-14").expect("day cell");
        view.simulate_click(day.center(), gpui::Modifiers::default());
        assert_eq!(changes.borrow().len(), 1, "changes={:?}", changes.borrow());
        let disabled = view.debug_bounds("calendar-day-9").expect("disabled day");
        view.simulate_click(disabled.center(), gpui::Modifiers::default());
        assert_eq!(changes.borrow().len(), 1, "changes={:?}", changes.borrow());
    }
}

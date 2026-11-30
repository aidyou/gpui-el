use chrono::{Datelike, NaiveDate};
use gpui::{Context, Div, div, prelude::*, px, rgb};
use gpui_el::{CalendarCell, el_calendar};

use crate::{Gallery, copy::Copy};

impl Gallery {
    pub(crate) fn calendars(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(section(
                "calendar-basic",
                &s.calendar_basic,
                r#"el_calendar()
    .default_value(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
    .disabled_date(|date| date.day() == 10);"#,
                el_calendar()
                    .id("calendar-basic")
                    .default_value(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
                    .disabled_date(|date| date.day() == 10),
            ))
            .child(section(
                "calendar-range",
                &s.calendar_range,
                r#"el_calendar().range(
    NaiveDate::from_ymd_opt(2026, 11, 1).unwrap(),
    NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
);"#,
                el_calendar().id("calendar-range").range(
                    NaiveDate::from_ymd_opt(2026, 11, 1).unwrap(),
                    NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
                ),
            ))
            .child(section(
                "calendar-custom",
                &s.calendar_custom,
                r#"el_calendar().cell_render(|cell: CalendarCell| {
    div()
        .when(cell.selected, |el| el.text_color(rgb(0x409eff)))
        .child(cell.date.day().to_string())
});"#,
                el_calendar()
                    .id("calendar-custom")
                    .default_value(NaiveDate::from_ymd_opt(2026, 11, 18).unwrap())
                    .cell_render(|cell: CalendarCell| {
                        div()
                            .when(cell.selected, |el| {
                                el.text_color(rgb(0x409eff))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                            })
                            .child(cell.date.day().to_string())
                            .into_any_element()
                    }),
            ))
    }
}

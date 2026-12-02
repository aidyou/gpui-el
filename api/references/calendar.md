# Calendar

Use `el_calendar()` for a persistent, keyboard-navigable month grid, or [DatePicker](date-picker.md) for a compact field with a popup. Calendar values use `chrono::NaiveDate`.

```rust
use gpui_el::el_calendar;

let calendar = el_calendar()
    .id("schedule-calendar")
    .onchange(|date, _, _| { /* handle the selected date */ });
```

- `value(NaiveDate)` is controlled; `default_value(NaiveDate)` seeds local state. Without either, the calendar opens on the current month with no selected date.
- `range(start, end)` only chooses the displayed months: it is normalized to whole weeks, renders one or two months, and hides the built-in previous/Today/next buttons. It does not restrict selection; use `disabled_date(|date| bool)` for unavailable dates. A custom `header(element)` replaces both the title and those buttons.
- `cell_render(|cell: CalendarCell| AnyElement)` customizes cell content while the calendar keeps selection, hover, focus, and disabled styling. `cell_height(f32)` sets cell height in logical pixels; values below 24 or non-finite fall back to the default 85.
- Keyboard navigation is built in: arrows move by day or week, PageUp/PageDown change month, Home/End move to the week edges, and Enter/Space selects the active date.
- `onchange` takes `Fn(NaiveDate, &mut Window, &mut App)` after a new date is selected (a pointer click on the already-selected date is ignored); update `value` if controlled. Provide an `accessibility_label` where context is not otherwise clear. Custom cell visuals should preserve a clear date label and visible selected/disabled states.

[Source](../../src/calendar.rs) · [Gallery](../../examples/gallery/pages/calendar.rs)

# DatePicker

## When to use

Use `el_date_picker` for date, date-time, range, month, year, quarter, week,
and multiple selections. Values are formatted **strings**, not `chrono::Date`
objects.

```rust
use gpui_el::{DatePickerType, el_date_picker};

let start = el_date_picker()
    .id("start-date")
    .picker_type(DatePickerType::Date)
    .value(self.start.clone())
    .placeholder("Start date")
    .onchange({
        let view = cx.entity();
        move |value, _, cx| {
            view.update(cx, |this, cx| {
                this.start = value;
                cx.notify();
            });
        }
    });
```

Range mode:

```rust
use gpui_el::{DatePickerType, el_date_picker};

let view = cx.entity();
el_date_picker()
    .id("date-range")
    .picker_type(DatePickerType::DateRange)
    .value_range(self.range_start.clone(), self.range_end.clone())
    .onrangechange(move |start, end, _, cx| {
        view.update(cx, |this, cx| {
            this.range_start = start;
            this.range_end = end;
            cx.notify();
        });
    });
```

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_date_picker()`, `DatePicker::new()` | — | Date picker. Both generate the same fixed element ID; set `.id()` when more than one renders in a view. |
| `id` | `ElementId` | Keys panel, draft, and focus state. |
| `picker_type` | `DatePickerType::Date` | `Date`, `DateTime`, `DateRange`, `Month`, `MonthRange`, `Year`, `YearRange`, `Quarter`, `QuarterRange`, `Week`, `Dates`, `Months`, `Years`, `Quarters`. The enum is non-exhaustive. |
| `value` | `Option<SharedString>` | Controlled single value. |
| `value_range(start, end)` | `Option<SharedString>` pair | Controlled range; also sets `DateRange`. |
| `values` | `IntoIterator<Item = SharedString>` | Controlled multiple values; set `picker_type(Dates/Months/Years/Quarters)` yourself. |
| `range(bool)` | `bool` · `false` | `true` selects `DateRange`; `false` leaves the current type unchanged. |
| `format` | `String` | Display pattern using `YYYY`, `YY`, `MM`, `DD`, `MMM`, `Q`, `WW`, `HH`, `mm`, `ss`. |
| `value_format` | `String` | Bound-value pattern with the same tokens; defaults to each type's ISO-style format. |
| `time_format` | `TimeFormat` | Datetime precision (`HH:mm` or `HH:mm:ss`); inferred from `HH`/`mm`/`ss` in `format`, explicit call wins. `DateTime` defaults to `HH:mm:ss`. |
| `shortcut`, `shortcuts` | `DatePickerShortcut` | Quick dates/ranges in the sidebar; `DatePickerShortcut::date`/`range` take `NaiveDate`, and range shortcuts use the start date in single pickers. |
| `default_value` | `SharedString` | Initial calendar date when the panel opens; it takes precedence over the controlled value for that initial view. |
| `disabled_date` | `Fn(NaiveDate) -> bool` | Disable individual days; month/year/quarter cells disable when the whole unit is disabled. |
| `unlink_panels`, `single_panel` | `bool` · `false` | Unlink range panels, or force one panel. Narrow windows use one panel automatically. |
| `show_now`, `show_confirm`, `show_week_number` | `true` / `false` / `false` | Now action (hidden for range and multiple types), confirm action, and ISO week column. `DateTime` forces the confirm bar. |
| `size`, `large`, `small` | `InputSize::Default` | 40/32/24 px field heights. |
| `disabled`, `readonly`, `editable`, `clearable` | `false` / `false` / `true` / `true` | `disabled` blocks everything; `readonly` blocks edits and the calendar but keeps the text selectable/copyable; `editable(false)` blocks only text edits while keeping the calendar; `clearable` shows the clear control. |
| `placeholder`, `start_placeholder`, `end_placeholder`, `range_separator` | text / `"-"` | Hints and range separator. |
| `accessibility_label`, `prefix_icon` | `SharedString` / `Icon` | Accessible name and leading icon. |
| `active_color` | `Hsla` | Selected period, today marker, header hover, and range fill accent. |

Default display formats: `YYYY-MM-DD` (date), `YYYY-W48` using the ISO `WW`
week token (week), `YYYY-MM` (month), `YYYY` (year), `YYYY-Q1` through
`YYYY-Q4` (quarter), and `YYYY-MM-DD HH:mm:ss` (datetime).

## Events

| Event | Payload | When |
| --- | --- | --- |
| `onchange` | `Option<SharedString>, &mut Window, &mut App` | A day/cell pick, arrow-key move, typed commit (on blur), shortcut, single clear, or confirm. Blur reports even when the parsed value is unchanged; unparsable text is dropped without an event. |
| `onrangechange` | `Option<SharedString>, Option<SharedString>, &mut Window, &mut App` | A range is completed, edited, or cleared. |
| `onmultiplechange` | `Vec<SharedString>, &mut Window, &mut App` | Multiple date/month/year/quarter selection changes, including clear. |
| `onvisiblechange` | `bool, &mut Window, &mut App` | Calendar panel opened or closed. |
| `onclear` | `&mut Window, &mut App` | Clear control. The cleared value arrives through the event matching the picker type. |
| `onfocus`, `onblur` | `&mut Window, &mut App` | Inner field focus changes. |

## State and native behavior

- Store `Option<SharedString>` for single, a pair for range, and a
  `Vec<SharedString>` for multiple. Use `value_format` when your persisted
  strings must differ from the display pattern.
- Typing is committed on blur; text that does not parse is discarded and the
  display reverts to the bound value.
- `DateTime` adds a time picker and a Now/Confirm bar; the date panel stays open
  until confirm. **Now** is itself a commit action for a datetime field: it fills
  the current date and time, emits `onchange`, and closes the panel.
  Datetime **ranges are not provided yet**.
- Values are strings; Popper options, DOM slots, Vue exposes, and web-only
  formatting extensions are not mapped.
- `show_confirm` is optional for date-only pickers but always on for
  `DateTime`.

[Source: src/date_picker.rs](../../src/date_picker.rs) · [Gallery page](../../examples/gallery/pages/date_picker.rs)

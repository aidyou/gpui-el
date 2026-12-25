# Select

## When to use

Use `el_select` for a controlled single or multiple selection with optional
filtering, grouping, and caller-driven remote search. The application owns a
`SelectValue` and feeds it back.

```rust
use gpui_el::{SelectOption, SelectValue, el_select};

let city = el_select()
    .id("city")
    .value(self.city.clone())
    .placeholder("Choose a city")
    .clearable(true)
    .options([
        SelectOption::new("shanghai", "Shanghai"),
        SelectOption::new("beijing", "Beijing"),
        SelectOption::new("shenzhen", "Shenzhen"),
    ])
    .onchange({
        let view = cx.entity();
        move |value, _, cx| {
            let SelectValue::Single(value) = value else {
                return;
            };
            view.update(cx, |this, cx| {
                this.city = value;
                cx.notify();
            });
        }
    });
```

Multiple mode uses `.values()` and reports `SelectValue::Multiple`:

```rust
use gpui_el::{SelectOption, SelectValue, el_select};

el_select()
    .id("tags")
    .multiple(true)
    .values(self.tags.clone())
    .options([
        SelectOption::new("rust", "Rust"),
        SelectOption::new("gpui", "GPUI"),
    ])
    .onchange({
        let view = cx.entity();
        move |value, _, cx| {
            let SelectValue::Multiple(values) = value else {
                return;
            };
            view.update(cx, |this, cx| {
                this.tags = values;
                cx.notify();
            });
        }
    });
```

Removing a selected row or tag, or pressing Backspace, reports both `onchange`
(remaining values) and `onremove` (the removed key). Store the value once; do
not apply the removal again in `onremove`.

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_select()`, `Select::new()` | — | Empty select. Both generate the same fixed element ID; set `.id()` when more than one renders in a view. |
| `id` | `ElementId` | Keys popup, active row, query, and focus state. |
| `value` | `Option<SharedString>` | Controlled single value. Use with `multiple(false)` (the default). |
| `selected` | `Into<SharedString>` | Convenience for `value(Some(value))`. |
| `values` | `IntoIterator<Item = SharedString>` | Controlled multiple values. Combine with `multiple(true)`. |
| `options` | `IntoIterator<SelectOption>` | Flat options; `SelectOption::new(value, label).disabled(bool)`. |
| `option_groups` | `IntoIterator<SelectOptionGroup>` | Labeled groups; options still participate in filtering and keyboard navigation. |
| `multiple` | `bool` · `false` | Multiple mode; read and write values through `values`/`SelectValue::Multiple`. |
| `show_checkmark` | `bool` · defaults to `multiple` | Show a checkmark on selected rows. |
| `multiple_limit` | `usize` · `0` | Caps selected values; `0` is unlimited. At the cap, unselected rows and the create row ignore activation while selected rows remain removable. |
| `filterable` | `bool` · `false` | Type-to-filter; the query field exists only with this on. Static matching is case-insensitive over value and label. |
| `filter_method` | `Fn(&str, &mut Window, &mut App)` | Caller-driven filtering; disables local matching. Runs only while `filterable(true)`. |
| `debounce` | `Duration` · `0` | Delays `filter_method`; stale calls are canceled. |
| `remote` | `bool` · `false` | Remote mode; disables local filtering, so show the loaded subset in `options`. Typing still requires `filterable(true)`. |
| `allow_create` | `bool` · `false` | Turns a filtered query into a new option. Requires `filterable(true)`. |
| `default_first_option` | `bool` · `false` | Highlights the first matching row when the query changes. |
| `loading`, `loading_text` | `bool` / text | Popup loading row. |
| `reserve_keyword` | `bool` · `false` | When true, a multiple selection keeps the filter query after picking instead of clearing it. |
| `value_on_clear` | `Option<SharedString>` | Single-mode value committed by clear (ignored in multiple mode); default `None`. |
| `placeholder`, `accessibility_label` | `SharedString` | Empty hint and accessible name. |
| `active_color` | `Hsla` | Selected/active option color. |
| `prefix`, `suffix`, `header`, `footer` | `IntoElement` | Field adornments and popup header/footer. |
| `no_data_text`, `no_match_text` | `SharedString` | Override empty and no-match messages. |
| `option_render` | `Fn(&SelectOption) -> AnyElement` | Replace each option's label content; use `option.value()` and `option.label()`. |
| `size`, `large`, `small` | `InputSize::Default` | 40/32/24 px field heights. |
| `popup_radius` | `f32` · theme `multiline` | Native dropdown panel radius in logical pixels (12 macOS/GNOME, 8 Windows/KDE by default), independent of the trigger and `Theme::menu` radius. Negative and non-finite values become zero. |
| `disabled`, `clearable` | `bool` · `false` | Block interaction or show the clear control. |

## Events

| Event | Payload | When |
| --- | --- | --- |
| `onchange` | `SelectValue, &mut Window, &mut App` | A click, Enter, tag/Backspace removal, or clear changes the controlled value. Match `Single` or `Multiple` as built. |
| `onremove` | `SharedString, &mut Window, &mut App` | One multiple value was removed by clicking its row/tag or pressing Backspace; it runs after `onchange`. |
| `onclear` | `&mut Window, &mut App` | Clear control; it runs after the value's `onchange`, which is skipped when the resulting value equals the current one. |
| `onvisiblechange` | `bool, &mut Window, &mut App` | Popup opened or closed. |
| `onfocus`, `onblur` | `&mut Window, &mut App` | Inner field focus changes. |

## State and native behavior

- The select is controlled: store the reported `SelectValue` and pass it back.
  A later render restores whatever `.value()`/`.values()` supplies, so dropping
  a report reverts the visible selection.
- Store `Option<SharedString>` for single mode and `Vec<SharedString>` for
  multiple mode. Feeding a `Single` value into a multiple select (or the
  reverse) selects nothing useful; keep the mode and builder aligned.
- Multiple selections render as removable tags for the first three values, then
  a `+N` count. A non-empty filter query replaces the chips; with an empty query
  the chips stay visible while opened or focused. Backspace removes the last
  enabled selection and emits both `onchange` and `onremove`.
- Clearing a multiple select keeps selected values whose options are disabled,
  because those values cannot be removed from the UI.
- On macOS the field suffix uses the bundled `caret-up-down` glyph instead of
  the rotating `caret-down` disclosure icon used on other platforms.
- Popup option rows use the active `Theme` menu geometry (`item_inset`,
  `item_radius`, `padding_x`, and vertical popup padding), keeping hover fills
  inset and rounded inside the popup surface. Explicit `.popup_radius(...)`
  overrides only the panel radius.
- `filter_method` and `remote` are caller-driven and only apply with
  `filterable(true)`: update `.options()` in response. Imperative focus/blur
  exposes are not mapped.
- A single or multiple filterable selection clears the filter query
  immediately, so the selected label or tags replace the typed filter text in
  the field even while it still has focus. Set `reserve_keyword(true)` to keep
  the query after multiple picks. The caret moves to the end of the displayed
  value after a selection.
- GPUI 0.1.19 lacks an accesskit disabled state, so disabled options and the
  multiple limit have no dedicated screen-reader attribute.

[Source: src/select.rs](../../src/select.rs) · [Gallery page](../../examples/gallery/pages/select.rs)

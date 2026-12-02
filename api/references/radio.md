# Radio, RadioGroup, and RadioButton

## When to use

Use `el_radio` inside `el_radio_group` for mutually exclusive choices.
`el_radio_button` (or `.button(true)`) renders the filled button variant.

The group owns the selected `SharedString`; a standalone radio owns a `bool`.

```rust
use gpui_el::{RadioOption, el_radio_group};

let plan = el_radio_group()
    .id("plan")
    .vertical()
    .value(self.plan.clone())
    .options([
        RadioOption::new("free", "Free"),
        RadioOption::new("pro", "Pro"),
        RadioOption::new("enterprise", "Enterprise").disabled(true),
    ])
    .onchange({
        let view = cx.entity();
        move |value, _, cx| {
            view.update(cx, |this, cx| {
                this.plan = value;
                cx.notify();
            });
        }
    });
```

## Radio

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_radio()`, `Radio::new(id)` | — | Unselected radio. `Radio::new(id)` uses the ID you pass; `el_radio()` generates a fixed element ID, so set `.id()` when rendering several. |
| `id` | `ElementId` | Focus and activation key. |
| `label`, `content` | `SharedString` / `IntoElement` | Text or custom content; content wins. |
| `value` | `SharedString` · label | Value matched by a containing group. |
| `checked` | `bool` · `false` | Controlled selection marker. |
| `button` | `bool` · `false` | Filled radio-button presentation. |
| `size`, `large`, `small` | `RadioSize::Default` | 40/32/24 px rows; the input is 14/14/12 px, or 14/12/12 px with `border`. |
| `border` | `bool` · `false` | Draw the surrounding border. |
| `disabled` | `bool` · `false` | Blocks activation and leaves the Tab order. |
| `active_color`, `inactive_color`, `mark_color` | `Hsla` | Selected fill, unchecked outline, and selected dot. |
| `accessibility_label` | `SharedString` | Name icon-only radios; selected state is exposed. |
| `onchange` | `Fn(bool, &mut Window, &mut App)` | `true` when this radio is activated; not emitted when disabled or already selected. |

`el_radio_button()` is `el_radio().button(true)`.

## RadioGroup

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_radio_group()` | — | Supplies an accessible group ID. `el_radio_group()` uses a fixed library ID, so give each group a distinct `.id()`; sibling groups can otherwise share roving-focus state. `RadioGroup::default()` has none until `.id()` is called. |
| `id` | `ElementId` | Carries the accessibility radio-group role. |
| `value` | `Into<SharedString>` · none | Controlled selected value. |
| `options` | `IntoIterator<RadioOption>` | Data-driven children; `RadioOption::new(value, label).disabled(bool)`. |
| `radio`, `radios` | `Radio` / iterator | Add native children, each keeping its own `onchange`. |
| `button` | `bool` · `false` | Render data-driven children as connected radio buttons. |
| `direction`, `horizontal`, `vertical` | horizontal | Row or column layout. |
| `gap` | `f32` · 30, or 0 for buttons | Sibling spacing. |
| `size`, `disabled`, `border` | unset | Defaults for children. `size` only replaces children left at `Default`; `disabled`/`border` apply unless the child set them explicitly. |
| `active_color`, `inactive_color` | `Hsla` | Color defaults for children. |
| `accessibility_label` | `SharedString` | Names the group. |
| `onchange` | `Fn(SharedString, &mut Window, &mut App)` | Next selected value. Child handlers run first. |

## State and native behavior

- Store the selected value in application state and feed it back through
  `.value()`; the group marks the matching child checked.
- A group without `.value()` leaves each radio's own `.checked()` in control;
  adding `.value()` makes the group authoritative.
- Radio `onchange` reports a boolean activation, not the value. Use the group
  handler for the selected `SharedString`.
- The group implements roving Tab focus and Left/Up/Right/Down/Home/End
  navigation, skipping disabled items; moving to another radio activates it and
  reports through that radio's handler.
- A radio is focusable and in the Tab order only when an `onchange` handler
  reaches it (its own or the group's) and it is enabled; a group with
  `onchange` wires roving focus for its children. Disabled radios leave the
  focus/Tab order.
- There is no hidden radio input. Selection uses accessibility toggled state;
  GPUI 0.1.19 has no accesskit disabled state, so disabled radios have no
  announced disabled attribute either.
- Button groups share one outline; avoid per-child borders in that mode.

[Source: src/radio.rs](../../src/radio.rs) · [Gallery page](../../examples/gallery/pages/radio.rs)

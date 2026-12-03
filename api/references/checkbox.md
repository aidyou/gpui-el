# Checkbox, CheckboxGroup, and CheckboxButton

## When to use

Use `el_checkbox` for an independent boolean, `el_checkbox_group` to lay out
related values and enforce selection limits, and `el_checkbox_button` (or
`.button(true)`) for the filled button presentation.

A standalone checkbox owns one `bool`. A group owns a
`Vec<SharedString>` of checked values and reports the next array.

```rust
use gpui_el::{CheckboxOption, el_checkbox_group};

let choices = el_checkbox_group()
    .id("permissions")
    .vertical()
    .values(self.permissions.clone())
    .limits(1, 3)
    .options([
        CheckboxOption::new("read", "Read"),
        CheckboxOption::new("write", "Write"),
        CheckboxOption::new("admin", "Admin").disabled(true),
    ])
    .onchange({
        let view = cx.entity();
        move |values, _, cx| {
            view.update(cx, |this, cx| {
                this.permissions = values;
                cx.notify();
            });
        }
    });
```

## Checkbox

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_checkbox()`, `Checkbox::new(id)` | — | Unchecked box. `Checkbox::new(id)` uses the ID you pass; `el_checkbox()` generates a fixed element ID, so set `.id()` when rendering several. |
| `label`, `content` | `SharedString` / `IntoElement` | Text or custom content beside the box; content wins. |
| `value` | `SharedString` · label | Value used by a containing group; falls back to the label. |
| `checked` | `bool` · `false` | Controlled boolean. |
| `indeterminate` | `bool` · `false` | Partial state, e.g. a check-all parent. Activating reports `!checked`, so an indeterminate unchecked box reports `true`. |
| `button` | `bool` · `false` | Filled checkbox-button presentation. |
| `size`, `large`, `small` | `CheckboxSize::Default` | 40/32/24 px rows; the box is 14/14/12 px, or 14/12/12 px with `border`. |
| `font_size` | `f32` | Overrides the label size without changing the box or row metrics. |
| `border` | `bool` · `false` | Draw the surrounding border. |
| `disabled` | `bool` · `false` | Blocks activation and leaves the Tab order. |
| `active_color`, `inactive_color`, `mark_color` | `Hsla` | Checked/indeterminate fill, unchecked outline, and mark color. |
| `accessibility_label` | `SharedString` | Name icon-only boxes; state is exposed as `Toggled`. |
| `onchange` | `Fn(bool, &mut Window, &mut App)` | Next checked state on pointer or keyboard activation. |

`el_checkbox_button()` is `el_checkbox().button(true)`.

## CheckboxGroup

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_checkbox_group()` | — | Supplies an accessible group ID. `el_checkbox_group()` uses a fixed library ID, so give each group a distinct `.id()`; `CheckboxGroup::default()` has none until `.id()` is called. |
| `id` | `ElementId` | Carries the accessibility group role. |
| `values` | `IntoIterator<Item = SharedString>` | Controlled checked values. |
| `limits(min, max)` | `usize`, `usize` · `0, 0` | `min` prevents unchecking below the floor; `max > 0` disables unchecked items at the cap. Checked items remain removable, and a blocked activation emits nothing. |
| `options` | `IntoIterator<CheckboxOption>` | Data-driven children; `CheckboxOption::new(value, label).disabled(bool)`. |
| `checkbox`, `checkboxes` | `Checkbox` / iterator | Add native children, each keeping its own `onchange`. |
| `button` | `bool` · `false` | Render data-driven children as connected checkbox buttons. |
| `direction`, `horizontal`, `vertical` | horizontal | Row or column layout. |
| `gap` | `f32` · 30, or 0 for buttons | Sibling spacing. |
| `size`, `disabled`, `border` | unset | Defaults for children. `size` only replaces children left at `Default`; `disabled`/`border` apply unless the child set them explicitly. |
| `active_color`, `inactive_color` | `Hsla` | Color defaults for children. |
| `accessibility_label` | `SharedString` | Names the group. |
| `onchange` | `Fn(Vec<SharedString>, &mut Window, &mut App)` | Next checked array. Child handlers run first. |

## State and native behavior

- Standalone: store a `bool`. Group: store `Vec<SharedString>` and feed it
  back through `.values()`.
- Group values also decide each child's checked state; values are matched to
  `Checkbox::value`, which defaults to the label.
- `limits` and array aggregation are applied through the group's `onchange`.
  Without a group handler, children keep their own individual handlers: `max`
  still disables unchecked children at the cap, but `min` is not enforced and
  no array is aggregated.
- A box is focusable and in the Tab order only when it has an `onchange`
  handler and is enabled; disabled boxes leave the focus/Tab order.
- There is no hidden input. Checked/mixed state uses accessibility toggled
  state; GPUI 0.1.19 has no accesskit disabled state, so disabled boxes have no
  announced disabled attribute either.
- Group button children share one outline; do not add per-child borders when
  using `button(true)`.

[Source: src/checkbox.rs](../../src/checkbox.rs) · [Gallery page](../../examples/gallery/pages/checkbox.rs)

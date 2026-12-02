# Form

## When to use

Use `FormState` plus `el_form` / `el_form_item` for a validated, controlled
form. The model is a string map, validation rules live in shared state, and the
application reads and writes that state directly.

Keep the `FormHandle` returned by `FormState::new()` on the view. Set its
initial model and rules once, when constructing the view:

```rust
use gpui_el::{FormRule, FormState};

let form = FormState::new();
form.borrow_mut().set_model(
    [
        ("name".into(), "".into()),
        ("email".into(), "".into()),
    ]
    .into(),
);
form.borrow_mut().set_rules([
    FormRule::new("name").required(true).min(2).max(12),
    FormRule::new("email")
        .required(true)
        .validator(|value| {
            if value.contains('@') {
                Ok(())
            } else {
                Err("Invalid email".into())
            }
        })
        .message("Please enter a valid email"),
]);
```

In `Render::render`, reuse the handle and bind both required fields to the model:

```rust
use gpui_el::{FormValidateTrigger, el_form, el_form_item, el_input};

let form = self.form.clone();
let view = cx.entity();
let field = |key: &'static str, label, placeholder| {
    let value = form.borrow().field(&key.into()).cloned().unwrap_or_default();
    let model = form.clone();
    let view = view.clone();
    el_form_item(form.clone(), key)
        .id(format!("profile-field-{key}"))
        .label(label)
        .child(
            el_input()
                .id(format!("profile-input-{key}"))
                .value(value)
                .placeholder(placeholder)
                .oninput(move |value, _, cx| {
                    model.borrow_mut().set_field_and_validate(
                        key, value, FormValidateTrigger::Change, cx,
                    );
                    view.update(cx, |_, cx| cx.notify());
                }),
        )
};
let profile = el_form(form.clone())
    .id("profile")
    .show_actions(true)
    .child(field("name", "Name", "Jane"))
    .child(field("email", "Email", "name@example.com"))
    .onsubmit(move |model, _, cx| {
        view.update(cx, |this, cx| {
            this.saved = model.clone();
            cx.notify();
        });
    })
    .onreset({
        let view = cx.entity();
        move |_, cx| view.update(cx, |_, cx| cx.notify())
    });
```

`FormItem` only lays out the label, content, required mark, and validation
message. The content control still owns its own value; see state notes below.

## Model and state

| Item | Type | Behavior |
| --- | --- | --- |
| `FormModel` | `BTreeMap<SharedString, SharedString>` | String-valued field model. |
| `FormHandle` | `Rc<RefCell<FormState>>` | Shared handle passed to the form and every item. |
| `FormState::new()` | `FormHandle` | Create shared model/rule/error state. |
| `set_model` | `FormModel` | Replace the model, set the reset baseline, and clear errors. |
| `set_initial_model` | `FormModel` | Change only the reset baseline. |
| `set_field` | prop, value | Update a field without validating; any stored error stays until validation runs. |
| `set_field_and_validate` | prop, value, `FormValidateTrigger`, `&mut App` | Update and run that trigger's rules; returns errors. |
| `set_number_field` | prop, `Option<f64>`, trigger, `&mut App` | Store canonical numeric text (`number_text`) and validate. |
| `field`, `model` | — | Read one field or the whole model. |
| `error(prop)` | `Option<&SharedString>` | Read the current stored validation message for one field. |
| `set_rules` | iterator of `FormRule` | Replace all rules. |
| `validate(prop, cx)` | prop: `Option<&SharedString>` | Run rules now (all fields when `None`); stores and returns `Vec<FormError>`. |
| `validate_triggered` | prop, trigger, cx | Run only rules for that trigger. |
| `clear_validate` | `Option<&SharedString>` | Clear one or all errors. |
| `reset()` | — | Restore the initial model and clear errors. |
| `begin_async_validation()` / `finish_async_validation(gen, errors)` | `u64` / `Vec<FormError>` | Start a generation and apply async results only if still current. |
| `focus_first_error` | `&mut Window`, `&mut App` | Focus the first rendered errored group; `Form::scroll_to_error` also reveals it in the configured viewport. |
| `submit` | `&mut Window`, `&mut App` | Validate all, emit `onvalidate`, emit `onsubmit` only if valid, otherwise focus the first error. Returns validity. |
| `reset_and_notify` | `&mut Window`, `&mut App` | Reset and emit `onreset`. |

`FormError` has public `prop` and `message` fields. `number_text(Option<f64>)`
returns the canonical model string for an optional numeric value.

## Validation rules

`FormRule::new(prop)` starts with `trigger == Change`. Chain:

- `required(bool)`
- `min(usize)` / `max(usize)` — text length by default.
- `numeric(bool)` — compare `min`/`max` against the parsed number; empty or
  non-numeric text skips the range check unless `required` or a validator
  reports it.
- `message(SharedString)` — override the generated message.
- `validator(Fn(&str) -> Result<(), String>)`
- `trigger(FormValidateTrigger::Change | Blur)`

`FormValidateTrigger` defaults to `Change`.

## Form builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_form(handle)`, `Form::new(handle)` | `FormHandle` | Form container. Both generate the same fixed element ID; set `.id()` when more than one form renders in a view. |
| `child` | `IntoElement` | Add a row; usually a `FormItem`. |
| `layout`, `inline`, `vertical` | `FormLayout::Horizontal` | Horizontal, vertical, or inline rows. |
| `label_position` | `FormLabelPosition::Right` | `Left`, `Right`, or `Top`. |
| `label_width` | `f32` · `96` | Label column width. |
| `label_suffix` | `SharedString` | Appended to every label. |
| `hide_required_asterisk`, `required_mark_left` | `false` / `true` | Required-mark visibility and side. |
| `show_message`, `inline_message` | `true` / `false` | Error text visibility and placement. |
| `status_icon` | `bool` · `false` | Success/error icons; the success icon shows for any field without an error, even before validation. |
| `disabled` | `bool` · `false` | Disables the built-in submit/reset buttons; it does not disable child controls. |
| `show_actions` | `bool` · `false` | Show built-in localized Submit/Reset buttons. |
| `scroll_to_error` | `ScrollHandle` | Reveal the first invalid item in that scrolling ancestor. |

## FormItem builders

`el_form_item(handle, prop)` / `FormItem::new(handle, prop)` binds a row to a
model key. It reads the state's error for `prop` and registers focus for
`focus_first_error`. The constructor generates a fixed element ID, so give each
item a distinct `.id()`; that ID also keys its focus handle.

| Builder | Type | Behavior |
| --- | --- | --- |
| `id` | `ElementId` | Element ID for the row; also keys its focus handle. |
| `label` | `SharedString` | Label text. |
| `child` | `IntoElement` | The field content. |
| `required` | `bool` | Override whether the required mark shows. |
| `error` | `SharedString` | Force a display error. |
| `label_width`, `label_position` | `f32` / `FormLabelPosition` | Per-item overrides. |
| `show_message`, `inline_message`, `status_icon` | `bool` | Per-item overrides. |

## Events

| Event | Payload | When |
| --- | --- | --- |
| `onvalidate` | `&FormModel, bool, &[FormError], &mut Window, &mut App` | `submit` finishes validation, whether valid or not. |
| `onsubmit` | `&FormModel, &mut Window, &mut App` | `submit` succeeds. |
| `onreset` | `&mut Window, &mut App` | The built-in reset action resets the form. |

## State and native behavior

- The application owns the `FormHandle`. `FormState` is a `RefCell`, not an
  entity: after mutating it, call `cx.notify()` so the view re-renders.
- Only `InputNumber::form_field` binds a control automatically. For `Input` and
  other controls, update the model in `oninput` with `set_field_and_validate`
  and run blur rules from `onblur` (as the gallery does).
- `submit` emits `onvalidate` even on failure, but `onsubmit` only on success.
  When invalid it focuses the first rendered error group.
- Validation is synchronous. For async validators, call
  `begin_async_validation`, resolve your work, then apply results with
  `finish_async_validation`; stale generations are discarded. Any model change,
  `set_rules`, or `clear_validate` also bumps the generation, so in-flight
  results are dropped after those mutations.
- The built-in action buttons exist only with `show_actions(true)` and are
  disabled by `disabled(true)`; the form does not inject or disable child
  controls.

[Source: src/form.rs](../../src/form.rs) · [Gallery page](../../examples/gallery/pages/form.rs)

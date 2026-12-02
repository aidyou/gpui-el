# Dropdown

Command menu attached to a trigger, with hover/click/context-menu activation,
optional split button, disabled and divided items, and keyboard navigation.
Source: [`src/dropdown.rs`](../../src/dropdown.rs) · Gallery:
[`examples/gallery/pages/dropdown.rs`](../../examples/gallery/pages/dropdown.rs)

## When to use

Use Dropdown for a short list of actions that act immediately on a selection
(save, duplicate, delete). Use [Menu](menu.md) for persistent navigation, and
[Popconfirm](popconfirm.md) when a destructive choice needs confirmation.

## Basic usage

```rust
use gpui_el::{DropdownItem, DropdownTrigger, el_button, el_dropdown};

el_dropdown()
    .id("row-actions")
    .trigger(DropdownTrigger::Click)
    .item(DropdownItem::new("edit", "Edit"))
    .item(DropdownItem::new("delete", "Delete").divided(true))
    .oncommand(|command, _window, cx| match command.as_ref() {
        "edit" => edit(cx),
        "delete" => delete(cx),
        _ => {}
    })
    .child(el_button().id("row-actions-trigger").label("Actions"));
```

The `child` is the trigger surface. The popup is a native anchored overlay
rendered on the window's popup layer; it is not a separate GPUI window.

### Split button

```rust
use gpui_el::{ButtonType, DropdownItem, el_button, el_dropdown};

el_dropdown()
    .id("save-split")
    .split_button(true)
    .button_type(ButtonType::Primary)
    .label("Save")
    .onclick(|_, _| save_now())
    .item(DropdownItem::new("save-as", "Save as…"))
    .child(el_button().label("ignored when split_button is set"));
```

With `split_button(true)` the component draws the main button from `label` and
`button_type`; `onclick` handles the main press and `oncommand` handles menu
items.

## Options

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_dropdown()`, `Dropdown::new()` | `Dropdown` | Create a dropdown. Instances without an explicit ID share the same default ID. |
| `.id(impl Into<ElementId>)` | fixed default | Provide a stable, sibling-unique ID to separate open and focus state. |
| `.child(impl IntoElement)` | empty | Trigger content. |
| `.item(DropdownItem)` | empty | Appends a command row. |
| `.placement(PopupPlacement)` | `Bottom` | Popup placement (`TopStart`, `BottomEnd`, …). |
| `.effect(TooltipEffect)` | `Light` | Popup surface treatment. |
| `.trigger(DropdownTrigger)` | `Click` | `Hover`, `Click`, or `ContextMenu`. |
| `.hide_on_click(bool)` | `true` | Close after an item activation. |
| `.show_arrow(bool)` | `true` | Popper arrow. |
| `.show_timeout(Duration)` | 150 ms | Hover open delay. |
| `.hide_timeout(Duration)` | 150 ms | Hover close delay. |
| `.max_height(f32)` | unset | Clamps the scrollable menu height. |
| `.disabled(bool)` | `false` | Disables the trigger and popup. |
| `.size(ButtonSize)` | `Default` | `Small`, `Default`, `Large` menu and split-button metrics. |
| `.split_button(bool)` | `false` | Draw the built-in split trigger. |
| `.button_type(ButtonType)` | `Default` | Split-button main action style. |
| `.label(impl Into<SharedString>)` | unset | Split-button main label. |
| `.visible(bool)` | unset | Controlled open state. |
| `.accessibility_label(impl Into<SharedString>)` | unset | Accessible name for the menu. |

`show_timeout`/`hide_timeout` apply only to `Hover`; click and context-menu
triggers open immediately. Keyboard activation opens the menu from the trigger
(Enter/Space/Down, or the menu key / Shift+F10 for `ContextMenu`), then arrows
and typeahead move the highlight, Home/End jump, and Escape closes.

### `DropdownItem`

| Method | Type / default | Purpose |
| --- | --- | --- |
| `DropdownItem::new(command, label)` | — | Command id and visible label. |
| `.icon(Icon)` | unset | Leading icon. |
| `.disabled(bool)` | `false` | Non-activatable row. |
| `.divided(bool)` | `false` | Divider above the row. |

## Events

| Handler | Payload | Notes |
| --- | --- | --- |
| `.oncommand(impl Fn(SharedString, &mut Window, &mut App))` | activated command | Fired only for enabled items. |
| `.onvisible_change(impl Fn(bool, &mut App))` | new visibility | Popup opened or closed. |
| `.onclick(impl Fn(&mut Window, &mut App))` | no event argument | Split button's main action. |

## Controlled visibility

`visible` is optional. When set, it is authoritative: the popup opens and closes
to match the passed value, and user activation still reports through
`oncommand`/`onvisible_change`. Leave it unset to let the component manage the
hover/click state internally.

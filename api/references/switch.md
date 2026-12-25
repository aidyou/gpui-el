# Switch

## When to use

Use `el_switch` for a two-state setting. The application owns the boolean and
feeds it back through `.checked()`; activation reports the next state.

```rust
use gpui_el::el_switch;

let notifications = el_switch()
    .id("notifications")
    .checked(self.notifications)
    .active_text("On")
    .inactive_text("Off")
    .onchange({
        let view = cx.entity();
        move |checked, _, cx| {
            view.update(cx, |this, cx| {
                this.notifications = checked;
                cx.notify();
            });
        }
    });
```

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_switch()`, `Switch::new(id)` | — | Unchecked switch. `Switch::new(id)` uses the ID you pass; `el_switch()` generates a fixed element ID, so set `.id()` when rendering several (the knob animation is keyed by it). |
| `id` | `ElementId` | Keys the knob animation and activation. |
| `checked` | `bool` · `false` | Controlled state. |
| `disabled` | `bool` · `false` | Blocks activation. |
| `loading` | `bool` · `false` | Shows a spinner in the knob and blocks activation. |
| `inline_prompt` | `bool` · `false` | Draws active/inactive text or icons inside the core instead of beside it. |
| `label_position` | `SwitchLabelPosition` · `Left` | Places outside text or icon labels on the `Left` or `Right` of the core, with a 4 px gap. Ignored by `inline_prompt` and `show_on_off`. |
| `show_on_off` | `bool` · `false` | Draws localized On/Off text inside the core. On uses the on-brand foreground; Off picks black or white against the inactive track for light and dark themes. Explicit `active_text`/`inactive_text` take precedence. |
| `size`, `large`, `small` | `SwitchSize::Default` | 40/32/24 px rows; core heights 24/20/16 px. |
| `width` | `f32` | Overrides the core width, clamped so the knob and padding fit. |
| `speed`, `fast`, `slow`, `normal` | `MotionSpeed` | Knob slide speed. |
| `active_color`, `inactive_color`, `handle_color` | `Hsla` | On fill, off fill, and knob color. |
| `active_text`, `inactive_text` | `SharedString` | Labels beside the core (4 px gap); ignored when the matching icon is set. |
| `active_icon`, `inactive_icon` | `IntoElement` | Content beside the core, replacing text. |
| `active_action_icon`, `inactive_action_icon` | `IntoElement` | Content drawn inside the knob. |
| `active_value`, `inactive_value` | `SharedString` · `"true"` / `"false"` | Strings reported by `onvaluechange`. They do not replace the boolean model. |
| `accessibility_label` | `SharedString` | Name icon-only switches. |
| `before_change` | `Fn() -> bool` | Synchronous guard; returning `false` leaves the state untouched. |

## Events

| Event | Payload | When |
| --- | --- | --- |
| `onchange` | `bool, &mut Window, &mut App` | Next checked state on pointer or keyboard activation. Not emitted while disabled or loading. |
| `onvaluechange` | `SharedString, &mut Window, &mut App` | Active/inactive value for the next state; defaults to `"true"`/`"false"`. Not emitted while disabled or loading. |

## State and native behavior

- The boolean is the source of truth; `active_value`/`inactive_value` only
  format `onvaluechange`.
- `before_change` is synchronous. For an async confirmation, return whether the
  change is currently allowed and resolve the real decision in your own task.
- There is no hidden checkbox input; the state is exposed through accessibility
  toggled state and a visible focus ring.
- A switch joins the Tab order only when `onchange` or `onvaluechange` is
  attached; disabled and loading switches leave it and ignore activation.
- Outside labels stay on the configured `label_position` side (`Left` by
  default) for both states, with a 4 px gap, so the current label never jumps
  across the switch.
- `inline_prompt` renders the full text with ellipsis rather than upstream's
  first-character prompt.
- Inline text on the active track uses the on-brand foreground (white by
  default); inline text on the inactive track resolves to black or white
  against the track color, so it stays readable in both light and dark themes
  and with a custom `inactive_color`.

[Source: src/switch.rs](../../src/switch.rs) · [Gallery page](../../examples/gallery/pages/switch.rs)

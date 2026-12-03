# Button and ButtonGroup

## When to use

Use `Button` for a single native action and `ButtonGroup` to join related actions
into one segmented control. Buttons are real focusable GPUI controls, not styled
`div`s, so they participate in tab order and keyboard activation.

## Minimal example

```rust
use gpui::prelude::*;
use gpui_el::{ButtonType, Direction, el_button, el_button_group};

el_button()
    .label("Save")
    .primary()
    .onclick(|_event, _window, _cx| {
        // Update host-owned state here.
    });

el_button_group()
    .kind(ButtonType::Primary)
    .direction(Direction::Horizontal)
    .buttons([
        el_button().label("Cancel"),
        el_button().label("Confirm"),
    ]);
```

## API

`el_button() -> Button` creates a button with a call-site `ElementId`.
Use `Button::new(id)` or `.id(id)` for stable IDs when several buttons are
created at the same call site, such as in a loop. A `Button::default()` has no
ID, so its `onclick`, focus, and tab-stop wiring are skipped; `.onclick(...)`
does not assign one for you.

Content:

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `label` | `impl Into<SharedString>` | none | Text content; clears `content`. |
| `content` | `impl IntoElement` | none | Custom content; clears `label`. |
| `icon` | `impl IntoElement` | none | Leading icon. Size it explicitly if it does not inherit text size. |
| `loading_icon` | `impl IntoElement` | built-in spinner | Replaces the loading indicator. |
| `accessibility_label` | `impl Into<SharedString>` | label | Required for icon-only or custom-content buttons. |

Style:

| Builder | Type | Default |
| --- | --- | --- |
| `kind` / `primary` / `success` / `warning` / `danger` / `info` | `ButtonType` | `Default` |
| `variant` / `plain` / `dashed` / `text` / `ghost` / `text_with_background` / `link` | `ButtonVariant` | `Solid` |
| `size` / `small` / `large` | `ButtonSize` | `Default` |
| `shape` / `round` / `circle` | `ButtonShape` | `Normal` |
| `font_size` | `f32` | size metric; non-positive/non-finite clears override |
| `active_color` | `impl Into<Hsla>` | semantic accent |
| `auto_insert_space` | `bool` | `false`; spaces exactly two Han characters |

Sizes are 24 px (small), 32 px (default), and 40 px (large), with 11/13/13 px
text. `circle` uses the button height as both edges. `link` keeps only 2 px
horizontal padding and a transparent border instead of the normal frame.
`ghost` keeps the normal insets but paints no frame at rest, only the text and
hover/press feedback. Use it for icon-only row actions in custom chrome.

## Host style refinement

`Button` implements `Styled`, so a host can refine the frame after the Element
Plus palette is applied. This is useful when a window has its own control
metrics but still wants the library's semantic colors, focus ring, loading mask
and keyboard activation:

```rust
el_button()
    .label("Cancel")
    .h(px(24.))
    .px(px(8.))
    .rounded(px(4.));
```

Only the frame and text properties are refined. The type, variant, size,
disabled/loading behavior and click wiring stay owned by the component.

Behavior and identity:

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `disabled` | `bool` | `false` | Blocks activation and removes the button from focus/tab order. |
| `loading` | `bool` | `false` | Shows a spinner and mask; also blocks activation. |
| `tooltip` | `impl Into<SharedString>` | none | Native hover hint. |
| `focus_handle` | `FocusHandle` | local | Lets a parent place initial focus on this button. |
| `onclick` | `Fn(&ClickEvent, &mut Window, &mut App)` | none | Pointer and keyboard activation. |

## ButtonGroup

`el_button_group() -> ButtonGroup` renders adjacent buttons with shared outer
corners and 1 px overlap. It supports `.direction(Direction)`
(`Horizontal` by default), `.size(ButtonSize)`, `.kind(ButtonType)`,
`.button(Button)` and `.buttons(iter)`. Group size/kind apply only to buttons
that did not explicitly set their own `.size(...)` or `.kind(...)`.

## Events and state

`onclick` receives the native `ClickEvent`, `&mut Window`, and `&mut App`. Only
a standard click activates the handler; disabled and loading buttons install no
handler and add no local tab stop. A host-supplied `focus_handle` keeps its
tab-stop flag while the button is only loading. The handler runs before
`cx.stop_propagation()`, so surrounding cards and rows do not also react.

The button owns no application state. Keep labels, disabled/loading flags,
counters, and asynchronous save state in the host view and re-render to update
them. The component tracks hover, focus, and press internally by element ID.

## Native differences

- HTML-only properties such as `tag` and `native-type` have no native
  equivalent; connect app actions with `onclick`.
- GPUI's accesskit integration has no disabled state. Disabled buttons are
  removed from focus order instead; loading also removes the local tab stop, but
  does not clear a host `focus_handle` tab stop. Explain an unavailable action
  in context.
- `text` and `text_with_background` variants have no border and reduced padding;
  `link` is a text-style button, while the separate `Link` component models an
  actual hyperlink.

## Source

- [`src/button.rs`](../../src/button.rs)
- [`src/button/style.rs`](../../src/button/style.rs)
- Gallery: [`examples/gallery/pages/button.rs`](../../examples/gallery/pages/button.rs)

# Input

## When to use

Use `el_input` for single-line text, passwords, and multi-line textareas. The
application owns the text: pass it through `.value()` and store the
`SharedString` reported by `.oninput()`.

```rust
use gpui_el::el_input;

// `self.name` is a `String` field on the view.
let field = el_input()
    .id("project-name")
    .value(self.name.clone())
    .placeholder("Project name")
    .clearable(true)
    .oninput({
        let view = cx.entity();
        move |value, _, cx| {
            view.update(cx, |this, cx| {
                this.name = value.to_string();
                cx.notify();
            });
        }
    });
```

`onchange` is a commit event, not a per-key event: it runs on every blur, even
when the text did not change, and on the clear button. It does **not** run on
Enter.

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_input()`, `Input::new()` | — | Empty single-line field. Set an ID (or attach a handler) before rendering. |
| `id` | `ElementId` | Stable key for caret, selection, focus, and textarea scroll state. Required unless a handler assigns a call-site ID; a field with neither renders nothing. |
| `value` | `SharedString` · `""` | Controlled text. |
| `placeholder` | `SharedString` · `""` | Hint shown while empty. |
| `state` | `&Entity<InputState>` | Host-owned editing state for reading, replacing, and focusing the value. Without it the field keeps keyed state. |
| styled methods | `StyleRefinement` | `Input` implements `Styled`, so a host can size or tint the frame without replacing the Element Plus behavior. |
| `size`, `large`, `small` | `InputSize::Default` | Outer heights 40/32/24 px and font sizes 14/14/12 px. |
| `radius`, `radius_off`, `radius_small`, `radius_large`, `round` | `InputRadius::Default` | Explicit profiles use 0/4/8/12 px or a capsule. `Default` resolves from active theme radii: `control` (8 macOS, 4 Windows/KDE, 6 GNOME), and `small_control` for small fields. |
| `textarea` | `bool` · `false` | Switch to a multi-line field. |
| `rows` | `usize` · `2` | Visible rows for a textarea. |
| `autosize`, `autosize_rows(min, max)` | off | Grow/shrink with content; `max == 0` means unbounded. |
| `disabled` | `bool` · `false` | Removes the field from focus and Tab order. |
| `readonly` | `bool` · `false` | Keeps caret, selection, and copying; blocks edits. |
| `clearable` | `bool` · `false` | Adds the clear control. |
| `password`, `show_password` | `bool` · `false` | Mask text and optionally add a reveal toggle. |
| `maxlength`, `show_word_limit` | `usize` / `bool` | Cap input and show `length / maxlength`. |
| `scrollbar_color` | `Hsla` · theme | Textarea overlay thumb color. Defaults to `#666666` in light and `#999999` in dark themes. |
| `scrollbar_track_color` | `Hsla` · thumb @ 0.05 | Textarea track color. Hovering the scrollbar strip raises its alpha by 0.05 (the default `0.05 → 0.1`). |
| `autofocus` | `bool` · `false` | Focus on first render. |
| `prefix`, `suffix` | `IntoElement` | Leading/trailing content inside the field. |
| `active_color` | `Hsla` · theme brand | Focused border color. |
| `outline` | `bool` · `false` | Add a 2 px focus ring. |
| `borderless` | `bool` · `false` | Remove the field surface for composing range fields. |
| `text_color` | `Rgba` · theme text | Set text and caret color. |
| `accessibility_label` | `SharedString` | Name a field whose label is drawn by the host. |
| `text_suggestions` | `Fn(&str, Locale) -> Vec<SharedString>` | Native spelling/replacement suggestions; runs synchronously. |
| `on_paste` | `Fn(&ClipboardItem, &mut Window, &mut App) -> bool` | Intercept a paste, for example to turn images into attachments; return `true` when handled. |

## Host state

`InputState::new(window, cx)` creates the host-owned state used by `Input::state`.
It exposes `value()`, `set_value()`, `focus_handle()`, `focus()`,
`set_placeholder()`, `selected_range()`, `cursor()`, `is_composing()`,
`insert_text()`, and `replace_text_in_range()`. The field keeps caret,
selection, IME, and undo state inside that entity.

## Events

| Event | Payload | When |
| --- | --- | --- |
| `oninput` | `SharedString, &mut Window, &mut App` | Every edit and committed IME step. |
| `onchange` | `SharedString, &mut Window, &mut App` | Every blur (changed or not) and the clear button, with the field's current text. |
| `onkeydown` | `&KeyDownEvent, &mut Window, &mut App` → `bool` | Runs before built-in editing keys; return `true` to consume the key, for example to submit on Enter. |
| `onclear` | `SharedString, &mut Window, &mut App` | Clear control; payload is the emptied text. |
| `onfocus`, `onblur` | `&mut Window, &mut App` | Inner field focus changes. |
| `oncompositionstart` | `&mut Window, &mut App` | IME composition begins. |
| `oncompositionupdate`, `oncompositionend` | `SharedString, &mut Window, &mut App` | Preedit updates and the final composition text. `oninput` stays silent until commit. |

## State and native behavior

- The value is fully controlled. Do not rely on the widget to retain edits.
- Always render with `.id(...)` unless a handler is attached: handlers assign a
  call-site ID, but an ID-less field with no handlers draws nothing. Textarea
  scrolling and caret state live in that key, so repeated fields at one call
  site need distinct IDs.
- Editing keys follow the platform (Command on macOS, Control elsewhere).
  Command/Ctrl+Left and +Right move to the field's start/end; Option/Ctrl+Left
  and +Right move by word (Option on macOS, Ctrl elsewhere). Command+Backspace
  clears to the field start on macOS; Ctrl+Backspace deletes the preceding word
  elsewhere.
- Single-line fields scroll horizontally so the caret stays visible after an
  edit, paste, or IME commit. Textareas follow the caret on edits, paste,
  navigation, and focus; wheel and scrollbar scrolling stay where the user put
  them until the caret moves again.
- Textareas keep a transparent, full-height hover strip on the right edge.
  Hovering that strip reveals the track and thumb; scrolling also reveals them
  and restarts the idle timer. After about 1.5 s without scrolling, the bar
  fades out instead of disappearing abruptly. Clicking the track jumps to that
  position, and the thumb can be dragged. The native scrollbar gutter is
  suppressed so the transient bar is the only one visible.
- The selection fill follows the host primary accent at 28% alpha, matching the
  kit's selection color.
- The caret does not blink. With `clearable`, the clear control is drawn
  whenever the field has text; only the password reveal toggle fades while the
  field is empty and unfocused.
- A field joins the Tab order only while enabled; disabled fields leave it.
  Read-only fields stay focusable and selectable.
- There is no `formatter`/`parser` here; use `el_input_number` for numeric
  formatting.

[Source: src/input.rs](../../src/input.rs) · [Gallery page](../../examples/gallery/pages/input.rs)

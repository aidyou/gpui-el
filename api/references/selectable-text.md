# SelectableText

Read-only text with native pointer selection and clipboard copy, shared by
feedback surfaces such as Alert, Message, MessageBox, and DialogWindow. Source:
[`src/selectable_text.rs`](../../src/selectable_text.rs)

## When to use

Use `SelectableText` when users may need to copy an error, diagnostic, path, or
message. Use [Text](text.md) for decorative or non-copyable labels and
[Input](input.md) when the text is editable.

## Basic usage

```rust
use gpui_el::{SelectableTextWrap, el_selectable_text};

el_selectable_text("The file could not be saved.")
    .id("save-error")
    .wrap(SelectableTextWrap::Wrap)
    .text_size(14.)
    .line_height(20.);
```

The default constructor keys internal selection state by call location. Give
repeated or conditionally reordered instances a stable unique `.id(...)` so
selection state follows the right text.

## API

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_selectable_text(text)` | `impl Into<SharedString>` | Create selectable text. Defaults to 13 px, 20 px line height, theme regular text color, single-line wrapping, and no clamp. |
| `.id(impl Into<ElementId>)` | call site | Stable state key for selection and focus. |
| `.wrap(SelectableTextWrap)` | `SingleLine` | `SingleLine` or `Wrap`. Also available as `.single_line()` and `.wrapped()`. |
| `.text_size(f32)` | `13.0` | Logical pixels; non-positive or non-finite values are ignored. |
| `.line_height(f32)` | `20.0` | Logical pixels; non-positive or non-finite values are ignored. |
| `.color(impl Into<Hsla>)` | theme regular text | Overrides the text color while keeping the theme selection highlight. |
| `.font_weight(FontWeight)` | unset | Applies an explicit weight. |
| `.line_clamp(usize)` | unset | Clamps wrapped text to `N > 0` lines and clips overflow. |

`SelectableTextWrap::Wrap` enables normal whitespace and wraps at the host
width; `SingleLine` keeps one nowrap line. The resolved theme font is applied
automatically.

## Interaction and state

- Left press focuses the text; drag selects by shaped text position. Shift
  press extends the existing anchor.
- `Cmd+C` on macOS or `Ctrl+C` elsewhere copies a non-empty selection to the
  system clipboard. `Cmd+A`/`Ctrl+A` selects the full string; Escape clears the
  selection and blurs the text.
- The selection highlight uses the active theme brand color with translucent
  alpha for dark/light themes.
- Selection is keyed by `.id(...)`; changing the text clears the stored
  selection and drag state.

## Events

None.

## Source

- [`src/selectable_text.rs`](../../src/selectable_text.rs)

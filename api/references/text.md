# Text

## When to use

Use `Text` for Element Plus semantic text colors, desktop type sizes, and
ellipsis/clamp behavior. For arbitrary layout text, a plain GPUI `div().child`
is still appropriate; `Text` adds the semantic and truncation options.

## Minimal example

```rust
use gpui::{div, prelude::*, px};
use gpui_el::el_text;

el_text().label("Regular text");
el_text().primary().large().label("Primary large");
el_text().danger().small().bold(true).label("Danger small");

// Ellipsis needs a definite width from an ancestor.
div().w(px(220.)).child(
    el_text().truncated(true).label("A long line that clips with an ellipsis"),
);
```

## API

`el_text() -> Text` uses the default type and size. `Text` has no ID or event
handling.

Content:

| Builder | Type | Notes |
| --- | --- | --- |
| `label` | `impl Into<SharedString>` | Text content; clears `content`. |
| `content` | `impl IntoElement` | Custom content, such as a `StyledText` with mixed runs; clears `label`. |

Style:

| Builder | Type | Default |
| --- | --- | --- |
| `kind` / `primary` / `success` / `info` / `warning` / `danger` | `TextType` | `Default` (regular text color) |
| `size` / `large` / `small` | `TextSize` | `Default` |
| `bold` | `bool` | `false` |
| `italic` | `bool` | `false` |
| `underline` | `bool` | `false` |
| `strikethrough` | `bool` | `false` |
| `truncated` | `bool` | `false` |
| `line_clamp` | `usize` | unset; `0` clears it |

Sizes map to the desktop token scale: large 15 px, default 13 px, small 12 px.
Decorations are independent and can be combined.

## Events and state

None. Text is passive and owns no state. Selected text, copying, and any
interactive behavior belong to the host.

## Native differences

- `truncated` is GPUI's layout ellipsis, not a watched `isTruncated` flag. It
  needs a bounded width; a flex child also gets `min_w_0`/`max_w_full` so it can
  shrink.
- `line_clamp` is a layout effect and also needs a bounded box.
- The HTML `tag` property is not reproduced because GPUI has no element tag to
  override.
- Underline and strikethrough are separate GPUI decorations; there is no single
  CSS `text-decoration` shorthand with combined color/style semantics.

## Source

- [`src/text.rs`](../../src/text.rs)
- Gallery: [`examples/gallery/pages/text.rs`](../../examples/gallery/pages/text.rs)

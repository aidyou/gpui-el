# Result

Use `el_result()` (`ResultView`, not the error alias `gpui_el::Result`) for prominent final feedback such as a completed job or a failed operation.

```rust
use gpui_el::{el_button, el_result};

let result = el_result()
    .success()
    .title("Export finished")
    .subtitle("The file was saved locally.")
    .extra(el_button().label("Show file"));
```

`kind(ResultType)` selects the semantic icon and color, defaulting to Info. Shortcuts: `primary`, `success`, `warning`, `error`, `info`. Set `title` / `title_content` and `subtitle` / `subtitle_content` for text or custom content, `icon(element)` to override the illustration, `extra(element)` for actions, and `accessibility_label` to set a textual name. No intrinsic events: bind actions to the controls in the extra slot.

[Source](../../src/result.rs) · [Gallery](../../examples/gallery/pages/result.rs)

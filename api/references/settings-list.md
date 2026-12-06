# SettingsList

Use `el_settings_list()` for a section of settings with descriptions and interactive trailing controls. It is a native gpui-el extension, not the removed Descriptions component. For static key/value details, use [Card](card.md), [Row/Col](layout.md) and [Text](text.md).

```rust
use gpui_el::{SettingsItem, el_settings_list, el_text};

let panel = el_settings_list()
    .id("preferences")
    .title("Preferences")
    .item(SettingsItem::new("cache", "Cache")
        .description("Local cache settings")
        .details(el_text().label("Cache files are stored on this device.")));
```

- `SettingsList`: `id`, `title`, `header_action(element)`, `font_size(size)`, `radius(size)`, `item(SettingsItem)` or `items(iterable)`. `title` also names the section for accessibility. Items are appended in call order; descriptions render one pixel smaller than `font_size`.
- `SettingsItem::new(key, title)`: use a stable unique row key. Optional `description`, `leading(element)`, `action(element)` and `details(element)` set the row regions. Without `details`, the row has no disclosure. A trailing action is its own control and is not a disclosure trigger. Use `description_content(element)` to add rich content such as a link below the title, while `description` remains available for accessible plain text.
- `.expanded(bool)` makes disclosure controlled; omit it to let the list store expansion by `(list ID, row key)`, initially closed. `.onexpand(|expanded, window, cx| ...)` reports the requested state. In controlled mode, update the host value and render it back.
- `.onreorder(|from: &SharedString, to: &SharedString, window, cx| ...)` enables drag handles and Up/Down reordering when a row is focused. Resolve the target's original index, remove the source, and insert at that index. Store the resulting order in the host; the callback does not reorder the supplied items.
- `.disabled(true)` on a row blocks its disclosure and reordering. It does not disable a custom trailing button, switch or input; set that control's disabled state separately. To show independent actions, use the `action` element rather than wiring them through the row.

[Source](../../src/settings_list.rs) · [Gallery](../../examples/gallery/pages/settings_list.rs)

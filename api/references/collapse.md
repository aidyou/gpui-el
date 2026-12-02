# Collapse

Use `el_collapse()` when several sections share a disclosure group. For settings rows with trailing controls, prefer [SettingsList](settings-list.md).

```rust
use gpui_el::{el_collapse, el_collapse_item, el_text};

let sections = el_collapse()
    .id("diagnostics")
    .accordion(true)
    .item(el_collapse_item("network").title("Network").content(el_text().label("No issues")));
```

- Each item has a stable name, `title` or `title_content`, body `content`, optional `icon` and `disabled`. Append items with `item` or `items`.
- `.accordion(true)` restricts toggles to one open panel. `.active(iterable<SharedString>)` controls the open names; `.default_active(...)` seeds local state. These seeded names are not filtered, so pass at most one name with `accordion(true)` if the initial view must show a single panel. `.icon_position(CollapseIconPosition)` places the indicator.
- Headers are keyboard-focusable buttons: Enter toggles the focused panel, and disabled items are skipped.
- `before_collapse(|name: &SharedString| bool)` can veto a toggle. `onchange(|active: Vec<SharedString>, window, cx| ...)` reports all open names after an allowed toggle. Feed that vector back when controlled. `.accessibility_label(...)` names the disclosure group.

[Source](../../src/collapse.rs) · [Gallery](../../examples/gallery/pages/collapse.rs)

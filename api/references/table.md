# Table

Use `el_table(rows)` for typed records. `Table<T>` builds native columns and cells, not a DOM table. Use [Pagination](pagination.md) for host-owned paging, and a [Tree](tree.md) instead of a tree table when there are no additional columns.

```rust
use gpui_el::{Column, el_table};

let table = el_table([("Compile", 12_u32), ("Test", 28)])
    .id("jobs")
    .height(260.)
    .copyable(true)
    .column(Column::new("Job").text(|row: &(&str, u32), _| row.0.into()))
    .column(Column::new("Seconds").text(|row: &(&str, u32), _| row.1.to_string().into()));
```

- `Column::new(label)`: `.text(Fn(&T, usize) -> SharedString)` supplies plain text (also used by copy); `.render(Fn(&T, usize) -> AnyElement)` and `.header(Fn() -> AnyElement)` supply visuals. Set `width`, `min_width`, `align`, and `header_align` as needed. `.fixed_left()` / `.fixed_right()` require an explicit `.width(lp)`.
- Use `.sortable(key, compare)` for local sorting, or `.sortable_custom(key)` and `onsortchange` for host sorting. Give each sortable column a unique key independent of its label. `.sort(Option<TableSort>)` is controlled (`None` means no active sort); `.default_sort(TableSort)` seeds uncontrolled state. Above 4,096 rows, local sorting requires `Table::from_shared_rows(Rc<Vec<T>>)`. Reuse that allocation until the data or comparison rules change.
- `.row_key` takes a closure returning a stable record ID convertible to `ElementId`, so row identity survives paging and sorting. Use `.row_selection(TableRowSelection)` and `.selected_rows(iterable<ElementId>)` for controlled selection; `.row_disabled` prevents selecting matching rows.
- Text selection is on by default and independent of `.copyable(true)`, which adds a Markdown copy/save action. The action exports to a file rather than copying to the clipboard when the payload exceeds `.copy_limit(bytes)` (default and maximum 4 MiB), the table exceeds 10,000 cells, or the limit is zero.
- `.virtualized(true)` renders a window of fixed-height rows, not columns. Set `.height(lp)` or `.max_height(lp)` for a smaller viewport; without either, the virtual body is capped at 320 logical pixels. Detail content, `.row_height(...)`, or `.span_method(...)` disable row virtualization. Fixed columns are not combined with tree, details, summary, custom row height, or spans.
- `.tree_parent(|row| Option<ElementId>)` projects a flat parent-key tree; parent keys match `row_key`, and absent parents are treated as roots. `.tree_has_children` supplies lazy branch hints. Feed loaded rows back to the table. Local column sort is disabled in tree mode; pre-sort in the host. Use `.default_expand_all` or controlled `.expanded_tree_rows(keys)` for tree expansion.
- `.expand_row(|record, display_index| AnyElement)` is independent detail disclosure, controlled by `.expanded_detail_rows(keys)` if supplied. `.summary(|column_index, source_rows| AnyElement)` receives the complete supplied row slice (not all server-side records); cache expensive totals in the host. `.row_height` and `.span_method(... -> Option<CellSpan>)` customize geometry.

| Event | Arguments before `&mut Window, &mut App` |
| --- | --- |
| `onrowclick`, `onrowdblclick`, `onrowcontextmenu` | `&T, usize, &ClickEvent` (the keyboard context-menu event has no pointer position) |
| `onselectionchange` | `&[ElementId]` |
| `oncurrentchange` | `Option<&ElementId>` |
| `onsortchange` | `Option<TableSort>` |
| `on_tree_expand`, `on_row_expand` | `&ElementId, bool`; these two use the underscores shown |

[Source](../../src/table.rs) · [Gallery](../../examples/gallery/pages/table.rs)

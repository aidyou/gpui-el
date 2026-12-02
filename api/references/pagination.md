# Pagination

Use `el_pagination(total)` for browsing pages of records, often next to a [Table](table.md). `total` counts records, not pages. The host chooses the rendered page and updates its data slice.

```rust
use gpui_el::el_pagination;

let pager = el_pagination(340)
    .id("job-pages")
    .current(2)
    .page_size(25)
    .page_sizes([10, 25, 50])
    .layout("total, sizes, prev, pager, next, jumper")
    .onchange(|page, _, _| { /* use this 1-based page in the host */ })
    .onsizechange(|size, _, _| { /* apply the size and reconcile the page */ });
```

- `current(usize)` starts at 1 and is clamped for rendering. `page_size(usize)` defaults to 10 and is at least 1; `pager_count(usize)` defaults to 7. `layout(str)` accepts comma-separated controls; `.layout_items(...)` uses typed `PaginationLayout`. `extra(element)` supplies content for the extra layout slot.
- `size(PaginationSize)`, `small`, `large`, `compact`, `background`, `disabled`, and `hide_on_single_page` customize the control.
- Limits: `pager_count` is clamped to an odd value between 5 and 21, and `page_sizes` is sorted, deduplicated, floored at 1, and falls back to `page_size` when empty. `layout(str)` drops unknown tokens (an empty result restores prev/pager/next); `->` right-aligns the controls that follow, and `slot` is where `extra` appears.
- `onchange` and `onsizechange` take `Fn(usize, &mut Window, &mut App)`: requested page and page size respectively. Keep current page, total and page size consistent when filters or responses change; do not assume the pager fetches records.
- `pager_items(page_count, current, pager_count)` computes the visible pager window (`PagerItem`) independently of rendering.

[Source](../../src/pagination.rs) · [Gallery](../../examples/gallery/pages/pagination.rs)

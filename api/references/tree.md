# Tree

Use `el_tree()` for a file sidebar or nested list. Use [TreeSelect](tree-select.md) when the hierarchy should live inside a selection popup. Nodes are `TreeNode`, an alias for `CascaderOption`.

```rust
use gpui::{div, prelude::*};
use gpui_el::{TreeNode, el_icon, el_tree};

let sidebar = el_tree()
    .id("authorized-folders")
    .nodes([TreeNode::new("src", "src").children([
        TreeNode::new("src/main.rs", "main.rs"),
    ])])
    .show_expand_icon(false)
    .show_lines(true)
    .node_render_with_expansion(|node, expanded| {
        let icon = if node.child_options().is_empty() {
            "document"
        } else if expanded {
            "folder-opened"
        } else {
            "folder"
        };
        div().flex().items_center().gap_1().child(el_icon(icon)).child(node.label().clone()).into_any_element()
    });
```

- Give each tree a stable `.id(...)`; trees without one share the same default ID. Set stable, unique node keys, optionally using full paths instead of labels. `.default_expanded(keys)` seeds expansion once; `.selected(keys)` is controlled. `.multiple(true)` changes row selection to toggling keys. `.show_checkbox(true)` adds explicit checkboxes; in multiple mode, checks cascade and show indeterminate parents.
- By default, the triangle toggles expansion independently of row selection. `.show_expand_icon(false)` removes both the icon and its column: clicking an enabled branch row or pressing Enter/Space on it toggles expansion as well as selecting it. Leaf rows only select; clicking the checkbox does not toggle expansion. Left/Right remain available.
- `.node_render(|node| ...)` or `.node_render_with_expansion(|node, open| ...)` replaces the label content; the latter receives the projected open state including branches revealed by filtering. The last renderer wins. `.show_lines(true)` adds hierarchy guides; it does not change selection or expansion.
- `.filterable(true)` shows a search field; `.default_filter(query)` seeds it and `.filter(query)` replaces the query on each render. `.filter_method(|node, query| bool)` customizes matches. Matching descendants remain visible even if a branch's saved state is collapsed. `.height(lp)` constrains the scroll viewport; the control windows the rendered rows once more than 50 rows are visible.
- `.lazy(true).load(|node, window, cx| -> Vec<TreeNode> { ... })` loads an empty, non-leaf branch synchronously when the user opens it. `.default_expanded(...)` only seeds expansion and does not call the loader. Mark known leaves `.leaf(true)`; loaded results, even empty ones, are cached by key for the tree instance. Keep slow filesystem or network I/O out of this callback. The icon example above is for preloaded nodes: in lazy mode, an empty child list can also mean an unloaded folder.

| Event | Arguments before `&mut Window, &mut App` | Meaning |
| --- | --- | --- |
| `onselectionchange` | `&[SharedString]` | Full selection; feed it back if controlled. |
| `onexpand` | `&SharedString, bool` | Node key and its new saved expansion state. |
| `onmove` | `&SharedString, &SharedString` | Source and target keys with `.draggable(true)`; the host applies the move. |

[Source](../../src/tree.rs) · [Gallery](../../examples/gallery/pages/tree.rs)

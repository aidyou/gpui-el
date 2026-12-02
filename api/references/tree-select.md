# TreeSelect

## When to use

Use `el_tree_select` for a Select-like trigger over an expandable tree. Options
are the same `CascaderOption` nodes used by Cascader; the value is one node key
or a list of node keys, not a path.

```rust
use gpui_el::{CascaderOption, TreeSelectValue, el_tree_select};

let node = el_tree_select()
    .id("node")
    .value(self.node.clone())
    .options([CascaderOption::new("root", "Root").children([
        CascaderOption::new("branch", "Branch").children([
            CascaderOption::new("leaf", "Leaf"),
            CascaderOption::new("disabled", "Disabled").disabled(true),
        ]),
        CascaderOption::new("other", "Other"),
    ])])
    .clearable(true)
    .onchange({
        let view = cx.entity();
        move |value, _, cx| {
            view.update(cx, |this, cx| {
                this.node = value;
                cx.notify();
            });
        }
    });
```

Multiple mode stores a `TreeSelectValue::Multiple` in `self.nodes`:

```rust
use gpui_el::{CascaderOption, el_tree_select};

let view = cx.entity();
el_tree_select()
    .id("nodes")
    .value(self.nodes.clone())
    .options([CascaderOption::new("root", "Root").children([
        CascaderOption::new("leaf", "Leaf"),
        CascaderOption::new("other", "Other"),
    ])])
    .multiple(true)
    .onchange(move |value, _, cx| {
        view.update(cx, |this, cx| {
            this.nodes = value;
            cx.notify();
        });
    });
```

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_tree_select()`, `TreeSelect::new()` | — | Empty tree select. Both generate the same fixed element ID; set `.id()` when more than one renders in a view. |
| `id` | `ElementId` | Keys panel, expanded nodes, query, and focus state. |
| `value` | `TreeSelectValue::Single(None)` | `Single(Option<SharedString>)` or `Multiple(Vec<SharedString>)` node keys. |
| `options` | `IntoIterator<CascaderOption>` | Static tree; node value, label, children, and disabled flag are reused from `CascaderOption`. |
| `multiple` | `bool` · `false` | Multiple values; use `TreeSelectValue::Multiple`. |
| `check_strictly` | `bool` · `false` | Allow selecting parent/branch nodes directly. |
| `filterable` | `bool` · `false` | Filter visible nodes by label while typing. |
| `lazy`, `onload` | `false` / `Fn(Vec<SharedString>, &mut Window, &mut App)` | Load children for non-leaf empty nodes; the callback receives the node path. |
| `option_render` | `Fn(&CascaderOption) -> AnyElement` | Replace each node's text content. |
| `size`, `large`, `small` | `InputSize::Default` | 40/32/24 px field heights. |
| `disabled`, `clearable` | `bool` · `false` | Block interaction or show the clear control. |
| `placeholder`, `accessibility_label` | `SharedString` | Empty hint and accessible field name. |

## Events

| Event | Payload | When |
| --- | --- | --- |
| `onchange` | `TreeSelectValue, &mut Window, &mut App` | A node selection, multiple toggle, or clear changes the value. |
| `onvisiblechange` | `bool, &mut Window, &mut App` | Tree panel opened or closed. |
| `onclear` | `&mut Window, &mut App` | Clear control. When the value changes, the next value arrives through `onchange`; disabled selections may remain. |
| `onfocus`, `onblur` | `&mut Window, &mut App` | Inner field focus changes. |

## State and native behavior

- Store `TreeSelectValue`; single mode carries `Option<SharedString>`, multiple
  mode carries `Vec<SharedString>` of node keys.
- Clearing keeps selected keys whose nodes are disabled (they cannot be removed
  through the UI); enabled keys are cleared.
- `TreeSelectValue::Single` and `.multiple(true)` must agree, just as
  `Multiple` and multiple mode must agree.
- Lazy loading is host-driven: update `options` when `onload` reports a path.
- Static and lazily loaded trees, node-key values, custom node rendering, and
  viewport-only rows are supported. Cache-data, imperative tree/select exposes,
  and configurable popper placement are not mapped.

[Source: src/tree_select.rs](../../src/tree_select.rs) · [Gallery page](../../examples/gallery/pages/tree_select.rs)

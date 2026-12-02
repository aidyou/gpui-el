# Cascader

## When to use

Use `el_cascader` for hierarchical selection where a value is a path through
nested options. Single mode controls one path; multiple mode controls a list of
paths.

```rust
use gpui_el::{CascaderOption, CascaderSelection, el_cascader};

let location = el_cascader()
    .id("location")
    .selection(self.location.clone())
    .options([CascaderOption::new("china", "China").children([
        CascaderOption::new("zhejiang", "Zhejiang").children([
            CascaderOption::new("hangzhou", "Hangzhou"),
            CascaderOption::new("ningbo", "Ningbo"),
        ]),
        CascaderOption::new("jiangsu", "Jiangsu"),
    ])])
    .clearable(true)
    .onchange({
        let view = cx.entity();
        move |selection, _, cx| {
            view.update(cx, |this, cx| {
                this.location = selection;
                cx.notify();
            });
        }
    });
```

Multiple mode uses the same node options and a list of selected paths. Keep
`self.regions` as a `CascaderSelection::Multiple` and feed back the event value:

```rust
use gpui_el::{CascaderOption, el_cascader};

let view = cx.entity();
el_cascader()
    .id("regions")
    .multiple(true)
    .selection(self.regions.clone())
    .options([CascaderOption::new("china", "China").children([
        CascaderOption::new("hangzhou", "Hangzhou"),
        CascaderOption::new("nanjing", "Nanjing"),
    ])])
    .onchange(move |selection, _, cx| {
        view.update(cx, |this, cx| {
            this.regions = selection;
            cx.notify();
        });
    });
```

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_cascader()`, `Cascader::new()` | — | Empty cascader. Both generate the same fixed element ID; set `.id()` when more than one renders in a view. |
| `id` | `ElementId` | Keys panel, expanded columns, query, and focus state. |
| `selection` | `CascaderSelection::Single(empty)` | `Single(Vec<SharedString>)` path or `Multiple(Vec<Vec<SharedString>>)` paths. |
| `options` | `IntoIterator<CascaderOption>` | Nested value/label nodes. |
| `multiple` | `bool` · `false` | Multiple selection; use `CascaderSelection::Multiple`. |
| `check_strictly` | `bool` · `false` | Clicking a parent commits its path instead of expanding its column. |
| `filterable` | `bool` · `false` | Filter by label/path while typing. |
| `filter_method` | `Fn(&CascaderOption, &str) -> bool` | Replace the default matcher. |
| `option_render` | `Fn(&CascaderOption) -> AnyElement` | Replace each node's text content. |
| `lazy`, `onload` | `false` / `Fn(Vec<SharedString>, &mut Window, &mut App)` | Load children for non-leaf empty nodes; the callback receives the node path. Update `options` in response. |
| `CascaderOption::leaf` | `bool` · `false` | Marks an empty node as a true leaf so lazy loading is not attempted. |
| `show_all_levels` | `bool` · `true` | Show the full path, or only the last label. |
| `separator` | `SharedString` · `" / "` | Path separator in the field. |
| `size`, `large`, `small` | `InputSize::Default` | 40/32/24 px field heights. |
| `disabled`, `clearable` | `bool` · `false` | Block interaction or show the clear control. |
| `placeholder`, `accessibility_label` | `SharedString` | Empty hint and accessible field name. |
| `header`, `footer` | `IntoElement` | Content above/below the cascader columns. |

`CascaderOption` supports `new(value, label)`, `disabled(bool)`,
`children(iterator)`, and `leaf(bool)`. Read-only accessors include `value()`,
`label()`, `is_disabled()`, `is_leaf()`, and `child_options()`.

## Events

| Event | Payload | When |
| --- | --- | --- |
| `onchange` | `CascaderSelection, &mut Window, &mut App` | A leaf/parent path, multiple toggle, or clear changes the selection. |
| `onvisiblechange` | `bool, &mut Window, &mut App` | Panel opened or closed. |
| `onclear` | `&mut Window, &mut App` | Clear control; the empty selection also arrives through `onchange`. |
| `onfocus`, `onblur` | `&mut Window, &mut App` | Inner field focus changes. |

## State and native behavior

- Store `CascaderSelection`; a single value is a path of node values, not a
  joined display string.
- Keep the mode and variant aligned: a `Single` value in multiple mode shows
  one path but the first toggle returns `Multiple`; a `Multiple` value in
  single mode joins its paths until the next pick returns `Single`.
- Disabling a node disables its whole subtree: no path that runs through it can
  be selected, filtered, or reported.
- With `multiple(true)`, each reported path may end at a leaf or, with
  `check_strictly(true)`, at a parent node.
- Lazy loading is host-driven: `onload` reports the path, and the host replaces
  or extends `options` with loaded children.
- Static and lazy options are supported, with viewport-only column rendering.
  Collapse-tag tooltips, imperative exposes, and configurable popper placement
  are not mapped.

[Source: src/cascader.rs](../../src/cascader.rs) · [Gallery page](../../examples/gallery/pages/cascader.rs)

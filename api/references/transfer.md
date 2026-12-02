# Transfer

## When to use

Use `el_transfer` for two checkable lists where items move between a source and
a target list. The controlled value is the list of **target** item keys.

```rust
use gpui_el::{TransferItem, el_transfer};

let picked = el_transfer()
    .id("picked")
    .data([
        TransferItem::new("alpha", "Alpha"),
        TransferItem::new("beta", "Beta"),
        TransferItem::new("gamma", "Gamma"),
        TransferItem::new("delta", "Delta").disabled(true),
    ])
    .value(self.target.clone())
    .filterable(true)
    .onchange({
        let view = cx.entity();
        move |values, _direction, _moved, _, cx| {
            view.update(cx, |this, cx| {
                this.target = values;
                cx.notify();
            });
        }
    });
```

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_transfer()`, `Transfer::new()` | — | Empty transfer. Both generate the same fixed element ID; set `.id()` when more than one renders in a view. |
| `id` | `ElementId` | Keys panel queries, checks, and scroll state. |
| `data` | `IntoIterator<TransferItem>` | Static items; `TransferItem::new(key, label).disabled(bool)`. |
| `value` | `IntoIterator<Item = SharedString>` | Controlled target-list keys. |
| `filterable` | `bool` · `false` | Show a search field in each panel. |
| `filter_placeholder` | `SharedString` | Override the search hint. |
| `filter_method` | `Fn(&str, &TransferItem) -> bool` | Replace default label matching. |
| `item_render` | `Fn(&TransferItem) -> AnyElement` | Replace each row's label content. |
| `target_order` | `TransferTargetOrder::Original` | `Original` keeps source order, `Push` appends moved keys, `Unshift` prepends them. |
| `titles` | `[SharedString; 2]` | Left/right panel titles; default "List" / "Selected". |
| `button_texts` | `[SharedString; 2]` | Move-right/move-left button labels; default "Move right" / "Move left". |
| `left_footer`, `right_footer` | `IntoElement` | Panel footers. |
| `left_empty`, `right_empty` | `IntoElement` | Panel empty states. |
| `panel_width` | `f32` · `200` | Each panel width, clamped to at least 160. |
| `panel_height` | `f32` · `246` | Each list height, clamped to at least 120. |

`TransferItem` exposes `key()`, `label()`, and `is_disabled()`.

## Events

| Event | Payload | When |
| --- | --- | --- |
| `onchange` | `Vec<SharedString>, TransferDirection, Vec<SharedString>, &mut Window, &mut App` | A batch move. Arguments are the next target keys, `Right` (into the target) or `Left` (back to the source), and the keys moved in this batch. |
| `onleftcheckchange` | `Vec<SharedString>, &mut Window, &mut App` | The source list's checked set changed (item or select-all); the payload is the full set. |
| `onrightcheckchange` | `Vec<SharedString>, &mut Window, &mut App` | The target list's checked set changed; the payload is the full set. |

## State and native behavior

- Store the target key list and feed it back through `.value()`; the left list
  is derived as `data` minus the controlled target keys.
- `onchange` reports the whole next target list plus the direction and only the
  keys moved in that batch. Use the first and third arguments together when you
  need both state and the delta.
- Disabled items cannot be checked or moved; select-all applies only to the
  currently filtered, enabled rows.
- Keys must exist in `data` to appear in either list; a target key without a
  matching item is stored but invisible.
- Static data and text/custom row labels are supported. Prop aliases, virtual
  scrolling, and imperative panel/query exposes are not mapped.

[Source: src/transfer.rs](../../src/transfer.rs) · [Gallery page](../../examples/gallery/pages/transfer.rs)

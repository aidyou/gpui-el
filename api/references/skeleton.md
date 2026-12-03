# Skeleton

Use `el_skeleton()` for placeholder structure while the host loads content. Use [Loading](loading.md) for a busy overlay over existing content.

```rust
use gpui_el::{el_skeleton, el_text};

let body = el_skeleton().id("profile").loading(true).animated(true).rows(3)
    .content(el_text().label("Profile loaded"));
```

## API

`el_skeleton()` defaults to `loading = true`, `animated = false`, `count = 1`,
and `rows = 3`. `count` and `rows` are clamped to 100.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `loading` | `bool` | `true` | Shows the placeholder; with `false`, renders `content` or nothing. |
| `content` | `impl IntoElement` | none | Real content, shown only when not loading. |
| `count` | `usize` | 1 | Repeats the template, index `0..count`. |
| `rows` | `usize` | 3 | Paragraph bars in the built-in template (plus a leading bar). |
| `template` | `Fn(usize) -> AnyElement` | built-in | Called once per count on each render; it owns its item animation. |
| `animated` | `bool` | `false` | Animates the built-in template only. |
| `accessibility_label` | `impl Into<SharedString>` | locale loading label | Group name while loading. |

`el_skeleton_item()` builds one placeholder and assigns a call-site ID; set
`.id(...)` for repeated stateful items. `variant(SkeletonVariant)` selects
`Circle`, `Rect`, `H1`, `H3`, `Text` (default), `Caption`, `Paragraph`, `Image`,
or `Button`. `margin_top` clamps to 0. Its `animated` flag defaults to `false`
and is independent of the parent skeleton, so custom templates must set
`animated(true)` on their items.

For host-sized placeholders, `width` takes a relative fraction (`0.5` is half
the parent), `max_width` caps it in logical pixels, and `height` / `radius`
override the variant metrics. `fill` replaces the theme fill while keeping the
same pulse animation.

The pulse animation stops under reduced motion or in an inactive window. This is
display-only: no load or completion events are emitted, and the host must set
`loading(false)`. Do not rely on the pulse to signal loading state.

[Source](../../src/skeleton.rs) · [Gallery](../../examples/gallery/pages/skeleton.rs)

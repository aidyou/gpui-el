# Avatar and AvatarGroup

## When to use

Use `Avatar` for a user or entity image, icon, character, or generated initials.
Use `AvatarGroup` to overlap avatars and optionally collapse the overflow into a
`+N` indicator.

## Minimal example

```rust
use gpui::prelude::*;
use gpui_el::{
    AvatarFit, AvatarShape, AvatarSize, el_avatar, el_avatar_group, el_icon,
};

el_avatar().label("AB");
el_avatar().icon(el_icon("user"));
el_avatar()
    .src("avatars/ada.svg")
    .fit(AvatarFit::Contain)
    .alt("Ada Lovelace")
    .fallback(el_avatar().label("AL"));

el_avatar_group()
    .size(AvatarSize::Default)
    .shape(AvatarShape::Circle)
    .collapse(true)
    .max_collapse(2)
    .collapse_tooltip(true)
    .avatars([
        el_avatar().label("AB"),
        el_avatar().label("CD"),
        el_avatar().label("EF"),
        el_avatar().label("GH"),
    ]);
```

## Avatar API

`el_avatar()` and `Avatar::new()` assign a call-site ID; use `.id(id)` for
avatars created in a loop.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `size` / `small` / `large` | `AvatarSize` | `Default` | 24 / 40 / 56 px. |
| `diameter` | `f32` | none | Numeric size; replaces `size` (last setter wins) and clamps to at least 1 px. |
| `shape` / `circle` / `square` | `AvatarShape` | `Circle` | Square uses the active theme's control radius. |
| `fit` | `AvatarFit` | `Cover` | `Fill`, `Contain`, `Cover`, `None`, `ScaleDown`. |
| `src` | `impl Into<ImageSource>` | none | One native image source; paths, resources, URIs, and custom loaders. |
| `alt` | `impl Into<SharedString>` | none | Image alt text and default accessible name. |
| `accessibility_label` | `impl Into<SharedString>` | none | Alias that stores the accessible name in `alt`. |
| `icon` | `Icon` | none | Icon fallback/content. |
| `label` | `impl Into<SharedString>` | none | Character content, displayed as given. |
| `text` | `impl Into<SharedString>` | none | Generated initials from a name or arbitrary string. |
| `content` | `impl IntoElement` | none | Custom content fallback. |
| `fallback` | `impl IntoElement` | none | Replaces the normal image-error fallback. |
| `onerror` | `Fn(&mut Window, &mut App)` | none | Reports a failure once for the current source. |

Content precedence: `src` wins when present. On a missing source or an image
error, the fallback chain is explicit `fallback`, then `icon`, then custom
`content`, then generated `text` initials, then `label`, and finally an empty
colored circle. The content setters replace each other: `icon` clears
label/text/content, `label` clears text/content, `text` clears icon/label/
content, and `content` clears label/text (but an earlier icon still wins). The
accessible name is `alt`, then `text`, then `label`, then the localized avatar
label.

`text` generates initials: CJK text uses its first character; other text uses
the first two ASCII letters uppercased, ignoring spaces and punctuation. When
there are no ASCII letters, it falls back to the first two characters. The
background color is derived deterministically from those characters. `label`
does not generate initials; it is shown literally.

`onerror` is emitted once when the current source first fails. The avatar then
draws its fallback instead of the image. Pre-decoded `ImageSource::Render`
values have no load-failure path, so `onerror` does not apply to them.

## AvatarGroup API

`el_avatar_group()` / `AvatarGroup::new()` assign a call-site ID.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `avatar` / `avatars` | `Avatar` / `impl IntoIterator<Item = Avatar>` | none | Group members. |
| `size` / `shape` | `AvatarSize` / `AvatarShape` | none | Applied only where a member did not set its own size or shape. |
| `collapse` | `bool` | `false` | Collapse overflow into a `+N` avatar. |
| `max_collapse` | `usize` | 1 | Number of members shown when collapsed; minimum 1. |
| `collapse_tooltip` | `bool` | `false` | Shows hidden members in a tooltip on the indicator. |
| `tooltip_effect` | `TooltipEffect` | `Light` | Tooltip visual effect. |
| `tooltip_placement` | `PopupPlacement` | `Top` | Tooltip placement. |

Avatars overlap by 8 px. With `collapse(true)` and more members than
`max_collapse`, the group shows the first `max_collapse` avatars plus an extra
`+N` indicator for the rest. The indicator uses the group-level `size`/`shape`,
not a member's explicit override. `collapse_tooltip(true)` adds the hidden
avatars' accessible names to the indicator label and renders them in a tooltip.

## Events and state

The avatar has no click callback and owns no application state. The host owns
the user data, image source, fallback choice, and any click behavior (wrap the
avatar in a button or add a surrounding handler). `onerror` is the only
callback and carries no event struct: it reports that the image source failed
so the host can update alt text or external state. `AvatarGroup` is also
passive; the host owns the member list and collapse decisions.

## Native differences

- `srcset` is not mapped; GPUI accepts one `ImageSource`.
- Pre-decoded render images do not report `onerror`; only resource, custom, and
  clipboard image loaders have a failure path.
- AvatarGroup overlap is fixed at 8 px; there is no CSS gap/ring configuration.
- Group `size`/`shape` are defaults, not enforced: a member's explicit `size` or
  `diameter` and `shape` win.
- The generated-initials color is a deterministic native color, not the
  upstream hash-based CSS class.

## Source

- [`src/avatar.rs`](../../src/avatar.rs)
- Gallery: [`examples/gallery/pages/avatar.rs`](../../examples/gallery/pages/avatar.rs)

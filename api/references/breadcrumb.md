# Breadcrumb

Inline navigation trail of labels, separators, and optional links. Source:
[`src/breadcrumb.rs`](../../src/breadcrumb.rs) · Gallery:
[`examples/gallery/pages/breadcrumb.rs`](../../examples/gallery/pages/breadcrumb.rs)

## When to use

Use Breadcrumb to show the path to the current page in hierarchical content.
The last item is styled as the current page: regular weight, regular text
color, and an accessible "current" description. It can still navigate if you
give it an `href` or `onclick`; omit both for a static current page.

## Basic usage

```rust
use gpui_el::{BreadcrumbItem, el_breadcrumb};

el_breadcrumb()
    .id("docs-trail")
    .separator("/")
    .item(BreadcrumbItem::new("Home").href("https://example.com"))
    .item(BreadcrumbItem::new("Components").onclick(|_, cx| {
        // navigate to the section
        cx.refresh_windows();
    }))
    .item(BreadcrumbItem::new("Breadcrumb"));
```

`.href(...)` opens the URL through `cx.open_url` after the click handler runs;
`.onclick(...)` receives no event payload.

## Options

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_breadcrumb()`, `Breadcrumb::new()` | `Breadcrumb` | Create a trail. Instances without an explicit ID share the same default ID. |
| `.id(impl Into<ElementId>)` | fixed default | Use a stable, sibling-unique ID when rendering multiple trails. |
| `.item(BreadcrumbItem)` | empty | Appends one level in order. |
| `.separator(impl Into<SharedString>)` | `"/"` | Text separator between levels. |
| `.separator_icon(Icon)` | unset | Icon separator; replaces the text separator when set. |
| `.accessibility_label(impl Into<SharedString>)` | unset | Accessible name for the navigation landmark. |

### `BreadcrumbItem`

| Method | Type / default | Purpose |
| --- | --- | --- |
| `BreadcrumbItem::new(impl Into<SharedString>)` | label | Create one level. |
| `.href(impl Into<SharedString>)` | unset | Makes the level clickable and opens the URL. |
| `.onclick(impl Fn(&mut Window, &mut App))` | unset | Makes the level clickable with a native callback. |

## Behavior notes

- A non-final item is bold and brand-colored only when it has `href` or
  `onclick`; a static crumb stays regular so position alone does not imply
  navigation.
- The trail exposes navigation semantics and clickable labels get link roles.
  Clickable items are tab stops; long labels truncate, and clickable items and
  the current item keep the full text as their accessible label. A static
  intermediate crumb relies on its visible text instead.
- There are no events other than per-item `onclick`; the component holds no
  selection state.

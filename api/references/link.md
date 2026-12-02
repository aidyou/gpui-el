# Link

## When to use

Use `Link` for an inline text hyperlink. It is focusable, activates with
pointer or keyboard, and can either call application code, open a URL through
the platform handler, or do both.

## Minimal example

```rust
use gpui::prelude::*;
use gpui_el::{LinkUnderline, el_link};

el_link()
    .label("Element Plus")
    .href("https://element-plus.org");

el_link()
    .label("Details")
    .primary()
    .underline(LinkUnderline::Always)
    .onclick(|_event, _window, _cx| {
        // Host-owned navigation or side effect.
    });
```

## API

`el_link() -> Link` installs a call-site `ElementId`. Use `Link::new(id)` or
`.id(id)` when creating several links at one call site, particularly in a loop.
`.onclick(...)` also ensures an ID, but calling `Link::default().href(...)`
directly leaves the link without interaction; prefer `el_link()` or
`Link::new(id)`.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `label` | `impl Into<SharedString>` | none | Text content; clears `content`. |
| `content` | `impl IntoElement` | none | Custom content; clears `label`. |
| `icon` | `impl IntoElement` | none | Leading icon, 5 px gap. |
| `trailing_icon` | `impl IntoElement` | none | Trailing icon, 5 px gap. |
| `accessibility_label` | `impl Into<SharedString>` | label | Name for icon-only/custom content. |
| `kind` / `primary` / `success` / `info` / `warning` / `danger` | `LinkType` | `Default` | Default is regular text with primary hover. |
| `underline` | `LinkUnderline` | `Hover` | `Always`, `Hover`, or `Never`. |
| `href` | `impl Into<SharedString>` | none | Opened through the platform handler on activation. |
| `disabled` | `bool` | `false` | Blocks click, keyboard activation, and URL opening. |
| `onclick` | `Fn(&ClickEvent, &mut Window, &mut App)` | none | Fires before `href` opens. |

## Events and state

`onclick` receives `&ClickEvent`, `&mut Window`, and `&mut App`. On a standard
activation the callback runs first, then `cx.open_url(href)` if an `href` is
set, then `cx.stop_propagation()` so a surrounding row/card does not also
activate. Disabled links install no handler and do not open the URL.

The link owns only presentation and focus state. The host owns navigation
history, URL validation, and any clicked/visited bookkeeping. The underline
reserves a 1 px bottom border, so hover never shifts layout.

## Native differences

- `href` delegates to the platform URL handler instead of navigating a view.
- `target` is not reproduced; a desktop application has no frames to target.
- The deprecated boolean `underline` form was not carried over: `true` meant
  `Hover` and `false` meant `Never` upstream. Use the enum.
- Unlike the upstream anchor's `outline: none`, this link is keyboard-focusable
  and shows a visible focus ring.
- The application is responsible for validating URLs; `open_url` does not.

## Source

- [`src/link.rs`](../../src/link.rs)
- Gallery: [`examples/gallery/pages/link.rs`](../../examples/gallery/pages/link.rs)

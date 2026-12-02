# Tag and CheckTag

## When to use

Use `Tag` for compact labels and categories, optionally with a close button.
Use `CheckTag` for a controlled toggle tag that reports its next checked state.

## Minimal example

```rust
use gpui::prelude::*;
use gpui_el::{TagEffect, el_check_tag, el_tag};

el_tag().primary().label("Primary");
el_tag()
    .success()
    .effect(TagEffect::Plain)
    .round(true)
    .label("Complete");
el_tag()
    .label("Removable")
    .closable(true)
    .onclose(|_event, _window, _cx| {
        // The host removes the tag from its own collection.
    });

el_check_tag()
    .label("Selected")
    .checked(self.selected)
    .onchange(|checked, _window, _cx| {
        // The host updates `selected`.
    });
```

## Tag API

`el_tag() -> Tag` installs a call-site ID. Use `Tag::new(id)` or `.id(id)` for
tags created in a loop or other repeated call site. Defaults are
`TagType::Primary`, `TagEffect::Light`, `TagSize::Default` (24 px high, 12 px
text), not closable or round.

Content and style:

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `label` | `impl Into<SharedString>` | none | Text content; clears `content`. |
| `content` | `impl IntoElement` | none | Custom content; clears `label`. |
| `accessibility_label` | `impl Into<SharedString>` | label | Use for icon-only/custom content. |
| `kind` / `primary` / `success` / `info` / `warning` / `danger` | `TagType` | `Primary` | There is no neutral tag type. |
| `effect` / `dark` / `plain` | `TagEffect` | `Light` | `Light`, `Dark`, `Plain`. |
| `size` / `small` / `large` | `TagSize` | `Default` | Heights: small 20, default 24, large 32; font stays 12 px. |
| `round` | `bool` | `false` | Capsule radius derived from the outer height. |
| `color` | `gpui::Rgba` | type/effect color | Background only; alpha is preserved. Text and border do not change. |
| `hit` | `bool` | `false` | Replaces the border with the full-strength type color. |

Behavior:

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `closable` | `bool` | `false` | Shows the close glyph. |
| `onclick` | `Fn(&ClickEvent, &mut Window, &mut App)` | none | Makes the whole tag focusable and clickable. |
| `onclose` | `Fn(&ClickEvent, &mut Window, &mut App)` | none | Activates the close button. |

A close button is visible with `closable(true)`, but is only focusable and
clickable when an `onclose` handler is installed. With that handler, the close
button stops its click from reaching the tag's `onclick`; without one, it has no
click target of its own. The tag itself does not remove any data; the
application updates its collection in the callback. Tags have no `disabled`
builder.

## CheckTag API

`el_check_tag() -> CheckTag` installs a call-site ID. `CheckTag` is controlled:
defaults are `checked=false`, `disabled=false`, and `TagType::Primary`.

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `label` / `content` | text / `IntoElement` | none | Same replacement rules as `Tag`. |
| `accessibility_label` | `impl Into<SharedString>` | label | Accessible name. |
| `checked` | `bool` | `false` | Host-owned checked state. |
| `disabled` | `bool` | `false` | Blocks activation and hover feedback. |
| `kind` / `primary` / `success` / `info` / `warning` / `danger` | `TagType` | `Primary` | Accent for the checked state; unchecked tags normally use the info role. |
| `active_color` | `impl Into<Hsla>` | type color | Checked text color only. |
| `active_background` | `impl Into<Hsla>` | type tint | Checked background only. |
| `onchange` | `Fn(bool, &mut Window, &mut App)` | none | Reports the next state on pointer or keyboard activation. |

`CheckTag` uses a compact bold style with fixed vertical/horizontal padding; it
does not expose `effect`, `size`, `round`, `closable`, or `onclick`.

## Events and state

Tag uses native `ClickEvent` callbacks; `CheckTag` reports state through
`onchange` instead. Neither component owns application state. `Tag::onclick`
and `Tag::onclose` receive `&ClickEvent`; the close button stops propagation
before invoking `onclose`. `CheckTag::onchange` receives a `bool` with the
*next* checked value, not a click event. The host must store that value and feed
it back through `.checked(...)`. With no `onchange`, a `CheckTag` is not
focusable or clickable. Disabled `CheckTag`s ignore activation; their checked
state is still exposed through the accessibility selection attribute.

## Native differences

- The upstream `el-zoom-in-center` mount/unmount transition is not reproduced,
  so tags appear and disappear immediately; there is no `disable_transitions`.
- `color` overrides only the background, matching the upstream inline style.
- `CheckTag` uses the accessibility selection attribute for checked state
  because GPUI 0.3.14 has no `aria_pressed`. Disabled state is visual and
  behavioral; there is no `aria_disabled` to convey it to assistive technology.
- `CheckTag` is keyboard-focusable with a visible focus outline, unlike the
  upstream `span`.
- Tag close activation does not mutate the host's list; callbacks are the
  controlled boundary.

## Source

- [`src/tag.rs`](../../src/tag.rs)
- Gallery: [`examples/gallery/pages/tag.rs`](../../examples/gallery/pages/tag.rs)

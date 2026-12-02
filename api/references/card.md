# Card

## When to use

Use `Card` for a bordered surface with optional header and footer, a body, and
desktop-density padding. A height-limited body scrolls internally; an ordinary
card leaves scrolling to its container.

## Minimal example

```rust
use gpui::{div, prelude::*};
use gpui_el::{el_button, el_card};

el_card()
    .header_label("Project")
    .body(div().child("Card body"))
    .footer(div().child(el_button().primary().label("Open")))
    .padding(16.);
```

## API

`el_card()` and `Card::new()` assign a call-site ID; use `.id(id)` for cards
created at the same call site.

Regions and layout:

| Builder | Type | Default | Notes |
| --- | --- | --- | --- |
| `header_label` | `impl Into<SharedString>` | none | Text header; clears custom `header`. |
| `header` | `impl IntoElement` | none | Custom header; clears `header_label`. |
| `body` | `impl IntoElement` | none | Body content. The body region is always rendered. |
| `footer_label` | `impl Into<SharedString>` | none | Text footer; clears custom `footer`. |
| `footer` | `impl IntoElement` | none | Custom footer; clears `footer_label`. |
| `padding` | `f32` | 16 | Body and horizontal header/footer padding; negative clamps to 0. |
| `body_max_height` | `f32` | none | Caps body height and enables internal vertical scrolling; negative values clamp to 0. |
| `accessibility_label` | `impl Into<SharedString>` | `header_label` or locale | Accessible group name; a custom `header` element is not used as the name. |

Header and footer are compact regions: 8 px vertical inset, 40 px minimum
height, and a divider against the body. A text header uses the larger 15 px
font and primary weight. The card has a 1 px border, a 5 px radius, the theme
surface background, and clipped children.

Shadow:

| Builder | Type | Default |
| --- | --- | --- |
| `shadow` | `CardShadow` | `Always` |
| `always_shadow` | — | `Always` |
| `hover_shadow` | — | `Hover` |
| `never_shadow` | — | `Never` |

## Events and state

Cards have no event callbacks and own no application state. The host owns
headers, body content, footer actions, and whether the card is present.
`body_max_height` caps the body directly; when set, the body owns vertical wheel
scrolling and stops propagation so the outer card/container does not also
scroll.

## Native differences

- `CardShadow::Hover` is accepted for API parity but currently draws no shadow
  and does not react to hover; it behaves visually like `Never`. Use `Always`
  for a static shadow or `Never` for a flat card.
- The default padding is 16 px (desktop density), not the upstream 20 px.
- `body_max_height` is a native max-height plus overflow viewport, not a CSS
  `max-height` hook; the host does not receive scroll events.
- The `padding` builder is horizontal-only for header/footer; both regions also
  keep a fixed 8 px vertical inset. There is no separate header/footer slot
  styling API beyond custom content.

## Source

- [`src/card.rs`](../../src/card.rs)
- Gallery: [`examples/gallery/pages/card.rs`](../../examples/gallery/pages/card.rs)

# Tabs

Tab strip with line/card/border-card/pill treatments, four header positions,
closable and addable panes, lazy content, and synchronous leave interception.
Source: [`src/tabs.rs`](../../src/tabs.rs) · Gallery:
[`examples/gallery/pages/tabs.rs`](../../examples/gallery/pages/tabs.rs)

## When to use

Use Tabs to switch between sibling views in the same region. Use
[CapsuleSegments](capsule.md) for compact exclusive options that are not
content panels, and [Menu](menu.md) for navigation between pages.

## Basic usage

```rust
use gpui_el::{TabPane, TabsType, el_tabs};

let view = cx.entity();
el_tabs()
    .id("profile-tabs")
    .active(self.tab.clone())  // self.tab: TabValue; omit for internal state
    .kind(TabsType::Card)
    .pane(TabPane::new("general", "General").content(self.general_view()))
    .pane(TabPane::new("security", "Security").content(self.security_view()))
    .onchange(move |value, cx| {
        view.update(cx, |this, cx| {
            this.tab = value;
            cx.notify();
        });
    });
```

`TabValue` is `String(SharedString)` or `Number(i64)` and converts from `&str`,
`String`, `SharedString`, `i32`, `i64`, and `usize`.

## Options

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_tabs()`, `Tabs::new()` | `Tabs` | Create a tab strip. Instances without an explicit ID share the same default ID. |
| `.id(impl Into<ElementId>)` | fixed default | Provide a stable, sibling-unique ID to separate selection and focus state. |
| `.pane(TabPane)` | empty | Appends a pane in order. |
| `.active(impl Into<TabValue>)` | unset | Controlled selection; the host must pass the new value back. |
| `.default_value(impl Into<TabValue>)` | unset | Initial selection when uncontrolled. |
| `.kind(TabsType)` | `Default` | `Default` line, `Card`, `BorderCard`, or `Pill`. |
| `.position(TabsPosition)` | `Top` | `Top`, `Right`, `Bottom`, `Left`. |
| `.stretch(bool)` | `false` | Panes share the full strip width. |
| `.closable(bool)` | `false` | Close control on every pane. |
| `.addable(bool)` | `false` | Add button after the last tab. |
| `.editable(bool)` | `false` | Element Plus editable shortcut (close + add controls). |
| `.header_only(bool)` | `false` | Render only the animated tab strip; the host places the body itself. |
| `.active_color`, `.inactive_color`, `.active_background`, `.header_background`, `.content_background`, `.border_color` | theme | Palette overrides. |
| `.before_leave(impl Fn(TabValue, TabValue) -> bool)` | unset | `(next, current)`; return `true` to allow the activation. |
| `.ontabclick`, `.onchange`, `.onremove`, `.onadd` | unset | Events below. |

### `TabPane`

| Method | Type / default | Purpose |
| --- | --- | --- |
| `TabPane::new(name, label)` | — | `name: impl Into<TabValue>`, visible label. |
| `.content(impl IntoElement)` | empty | Pane body. |
| `.disabled(bool)` | `false` | Non-selectable pane. |
| `.closable(bool)` | inherits strip | Per-pane close control override. |
| `.lazy(bool)` | `false` | Do not mount the content until first selected. `.content(...)` still takes an already supplied element, not a factory. |

## Selection rules

- Without `active`, selection starts at `default_value` or the first pane. Use
  a valid, preferably enabled pane name; if an uncontrolled selection is
  missing, the strip falls back to an enabled pane when one is available.
- `active` is authoritative on every render. A controlled value that does not
  match a live pane selects nothing, leaving the content region empty.
- `before_leave(next, current)` can veto user activation in both modes. It does
  not intercept a host-driven `active` change or automatic fallback after removal.

## Events

| Handler | Payload | Notes |
| --- | --- | --- |
| `.ontabclick(impl Fn(TabValue, &mut Window, &mut App))` | activated pane name | Enabled tab click/activation, before the guard; also fires for the current tab. Does not fire for arrow navigation or close. |
| `.onchange(impl Fn(TabValue, &mut App))` | proposed active name | Fires when user activation passes the guard and selects a different tab, not for a host-driven change or automatic fallback. |
| `.onremove(impl Fn(TabValue, &mut Window, &mut App))` | pane name | Host removes the pane from its model. |
| `.onadd(impl Fn(&mut Window, &mut App))` | no event argument | Host appends a pane. |

## Native notes

- The line indicator slides between tabs and previous/next buttons appear on
  horizontal overflow; selecting near an edge reveals the next tab without
  fighting manual scrolling.
- Left/Right on horizontal strips, Up/Down on vertical strips, and Home/End
  navigate enabled panes. Delete/Backspace (also Cmd+W on macOS) on a focused,
  closable pane requests removal via `onremove`.
- `onremove`/`onadd` do not mutate the pane list. Re-render with the updated
  panes and, in controlled mode, set a surviving `active` value when removing
  the active pane. In uncontrolled mode the strip prefers the next enabled
  pane in the old order, then the previous one; focus follows that replacement
  if the removed active pane held focus.
- `active` is authoritative on every render. If the host does not adopt the
  value reported by `onchange`, the strip returns to the host's value on the
  next render.

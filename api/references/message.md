# Message

Transient, handle-backed feedback queue rendered as a stacked toast overlay.
Source: [`src/message.rs`](../../src/message.rs) · Gallery:
[`examples/gallery/pages/message.rs`](../../examples/gallery/pages/message.rs)

## When to use

Use Message for short-lived confirmations ("Saved", "Copied") that do not
require a decision. Use [Notification](notification.md) when the message needs
a title, a corner placement, or persistence; use [Alert](alert.md) for inline
state.

## Required wiring

Message is not a single builder. The host owns a `MessageState` entity, pushes
options into it, and renders one stack at the window root:

```rust
use gpui::{Context, Entity, div, prelude::*};
use gpui_el::{MessageOptions, MessageState, el_message_stack};

struct View {
    messages: Entity<MessageState>,
}

impl View {
    fn new(cx: &mut Context<Self>) -> Self {
        Self { messages: MessageState::new(cx) }
    }
}

// Push from an event; keep the u64 id to close this message later:
let id: u64 = self.messages.update(cx, |state, cx| {
    state.push(MessageOptions::new("Saved"), cx)
});
// self.messages.update(cx, |state, cx| state.close(id, cx));

// In the root render, last child:
div()
    .size_full()
    .child(self.content())
    .child(el_message_stack(self.messages.clone()).id("message-stack"))
```

The stack is a deferred overlay; mount exactly one per window, last in the root
tree, so it paints above normal content.

## `MessageState`

| Method | Returns | Purpose |
| --- | --- | --- |
| `MessageState::new(&mut App)` | `Entity<MessageState>` | Creates the queue. |
| `push(MessageOptions, &mut Context<Self>)` | `u64` | Adds a message; the handle closes it later. |
| `close(id: u64, &mut Context<Self>)` | — | Closes one message. |
| `close_all(&mut Context<Self>)` | — | Clears the queue. |
| `len()`, `is_empty()` | `usize` / `bool` | Queue inspection. |

## `MessageOptions`

| Method | Type / default | Purpose |
| --- | --- | --- |
| `MessageOptions::new(impl Into<SharedString>)` | message text | Create options. |
| `.kind(FeedbackType)` | `Info` | `Primary`, `Info`, `Success`, `Warning`, `Error`. |
| `.plain(bool)` | `false` | Neutral surface with semantic text. |
| `.show_close(bool)` | `false` | Manual close control. |
| `.persistent()` | — | `duration(Duration::ZERO)` + `show_close(true)`. |
| `.duration(Duration)` | 3000 ms | Auto-close delay; zero means stay open. |
| `.offset(f32)` | 16 | Distance from the viewport edge. |
| `.placement(MessagePlacement)` | `Top` | `Top`, `TopLeft`, `TopRight`, `Bottom`, `BottomLeft`, `BottomRight`. |
| `.grouping(bool)` | `false` | Merge matching messages. |
| `.repeat_num(u32)` | 1 | Initial repetition badge; clamped to at least 1. |
| `.pause_on_hover(bool)` | `true` | Pause the timer while hovered. |
| `.onclose(impl Fn(&mut App))` | unset | Runs when the message closes. |

## Events and state ownership

| Handler | Payload | Notes |
| --- | --- | --- |
| `.onclose(...)` | `&mut App` only | Manual close, timer expiry, or `close_all`. |

- The timer also pauses while a control inside the message has focus, not only
  on hover. Zero-duration messages never start a timer.
- Grouping matches the same text, kind, placement, and `plain` flag; the newer
  options replace the old ones and `repeat_num` accumulates.
- The stack shows at most four lines; use Notification or a dialog when the
  full text must stay visible. Message text is selectable and copyable with
  [`SelectableText`](selectable-text.md) (`Cmd+C`/`Ctrl+C`); pointer selection
  does not close the message.
- `push` must be called with the queue's `Context` (`state.push(options, cx)`),
  not `&mut App` directly; from a view event use `state.update(cx, ...)`.

## Accessibility

Each message exposes `Role::Status` with its text as the accessible name, so
assistive technology announces it without moving focus.

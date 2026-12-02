# Notification

Handle-backed notification queue with title/body, optional semantic icon,
corner placement, countdown bar, hover pause, and host-owned persistence.
Source: [`src/notification.rs`](../../src/notification.rs) · Gallery:
[`examples/gallery/pages/notification.rs`](../../examples/gallery/pages/notification.rs)

## When to use

Use Notification for out-of-flow status that should stay readable: a completed
background job, a server error, a persistent warning. Use
[Message](message.md) for quick single-line confirmations and
[Alert](alert.md) for inline state.

## Required wiring

```rust
use gpui::{Context, Entity, div, prelude::*};
use gpui_el::{FeedbackType, NotificationOptions, NotificationState,
    el_notification_stack};

struct View {
    notifications: Entity<NotificationState>,
}

impl View {
    fn new(cx: &mut Context<Self>) -> Self {
        Self { notifications: NotificationState::new(cx) }
    }
}

// Push from an event; keep the u64 id to close this notification later:
let id: u64 = self.notifications.update(cx, |state, cx| {
    state.push(
        NotificationOptions::new("Deploy finished")
            .title("Build")
            .kind(FeedbackType::Success)
            .progress(true),
        cx,
    )
});
// self.notifications.update(cx, |state, cx| state.close(id, cx));

// In the root render, last child:
div()
    .size_full()
    .child(self.content())
    .child(
        el_notification_stack(self.notifications.clone()).id("notification-stack"),
    )
```

The stack is a deferred overlay; mount exactly one per window at the root. The
returned `u64` identifies the pushed notification and can be passed to
`close(id, ...)` while it is still queued; ignore it when the timer or close
button is enough.

## `NotificationState`

| Method | Returns | Purpose |
| --- | --- | --- |
| `NotificationState::new(&mut App)` | `Entity<NotificationState>` | Creates the queue. |
| `push(NotificationOptions, &mut Context<Self>)` | `u64` | Adds a notification. |
| `close(id: u64, &mut Context<Self>)` | — | Closes one notification. |
| `close_all(&mut Context<Self>)` | — | Clears the queue. |
| `set_hovered(id, bool, &mut Context<Self>)` | — | Host-side hover pause control. |
| `persistent_records()` | `Vec<NotificationRecord>` | Snapshots undismissed zero-duration notifications. |
| `len()`, `is_empty()` | `usize` / `bool` | Queue inspection. |

## `NotificationOptions`

| Method | Type / default | Purpose |
| --- | --- | --- |
| `NotificationOptions::new(impl Into<SharedString>)` | message text | Create options. |
| `.title(impl Into<SharedString>)` | unset | Heading. |
| `.kind(FeedbackType)` | unset | Optional semantic icon/color. |
| `.persistent()` | — | `duration(ZERO)` + `show_close(true)`; in-window lifetime only. |
| `.duration(Duration)` | 4500 ms | Auto-close delay; zero stays open. |
| `.position(NotificationPosition)` | `TopRight` | `TopLeft`, `TopRight`, `BottomLeft`, `BottomRight`. |
| `.offset(f32)` | 0 | Extra distance from the corner, clamped to ≥ 0. |
| `.show_close(bool)` | `true` | Close control. |
| `.progress(bool)` | `false` | Countdown bar for timed notifications; ignored when the duration is zero. |
| `.pause_on_hover(bool)` | `true` | Pause the timer while hovered. |
| `.onclose(impl Fn(&mut App))` | unset | Closed manually, by timer, or by `close_all`. |
| `.onclick(impl Fn(&mut App))` | unset | Notification body activated. |

## Persistence

`persistent_records` returns only notifications with zero duration, as
serializable data:

```rust
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct NotificationRecord {
    pub title: Option<String>,
    pub message: String,
    pub kind: Option<FeedbackType>,
    pub position: NotificationPosition,
}
```

Callbacks and timers are deliberately excluded. Save records in host storage
and restore each one into an empty queue:

```rust
for record in saved {
    state.push(record.into_options(), cx);   // persistent, no timer
}
```

`into_options` restores a persistent notification (zero duration) without
starting a timer. Re-save after a dismissal so dismissed notifications do not
reappear on restart.

## Events and ownership

| Handler | Payload | Notes |
| --- | --- | --- |
| `.onclose(...)` | `&mut App` only | Manual close, timer expiry, or `close_all`. |
| `.onclick(...)` | `&mut App` only | Body activation; the notification does not close itself. |

Timers pause while hovered (unless disabled) and while a child control has
focus. Each notification exposes `Role::Alert`; the title names it and the
message remains available as content.

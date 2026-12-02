# Steps

Horizontal or vertical progress steps with descriptions, custom icons,
automatic or explicit statuses, and status-derived colors. Source:
[`src/steps.rs`](../../src/steps.rs) · Gallery:
[`examples/gallery/pages/steps.rs`](../../examples/gallery/pages/steps.rs)

## When to use

Use Steps to show progress through a multi-stage task (checkout, onboarding,
wizard). It is a display component: no step is clickable and no navigation is
built in. Drive `active` from your own Back/Next controls.

## Basic usage

```rust
use gpui_el::{StepItem, StepsDirection, el_steps};

el_steps()
    .id("checkout-steps")
    .active(self.checkout_step)
    .direction(StepsDirection::Horizontal)
    .step(StepItem::new("Cart").description("Review items"))
    .step(StepItem::new("Payment"))
    .step(StepItem::new("Done"));
```

Statuses are derived from the active index unless a step sets one:

```rust
use gpui_el::{StepItem, StepStatus};

StepItem::new("Payment").status(StepStatus::Error)
```

| Index position | Derived status |
| --- | --- |
| `index < active` | `finish_status` (default `Finish`) |
| `index == active` | `process_status` (default `Process`) |
| `index > active` | `Wait` |

## Options

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_steps()`, `Steps::new()` | `Steps` | Create a step bar. Instances without an explicit ID share the same default ID. |
| `.id(impl Into<ElementId>)` | fixed default | Use a stable, sibling-unique ID; it also keys the previous-active state. |
| `.step(StepItem)` | empty | Appends one step in order. |
| `.active(usize)` | `0` | Controlled current index. |
| `.direction(StepsDirection)` | `Horizontal` | `Horizontal` or `Vertical`. |
| `.align_center(bool)` | `false` | Centers titles/descriptions horizontally (horizontal, non-simple layout only). |
| `.simple(bool)` | `false` | Compact Element Plus style. |
| `.space(f32)` | unset | Fixed per-step length (width, or height when vertical); unset lets steps share the row. The 116 px default is only the auto-stack threshold. |
| `.process_status(StepStatus)` | `Process` | Status applied to the active step. |
| `.finish_status(StepStatus)` | `Finish` | Status applied to completed steps. |
| `.status_color(StepStatus, impl Into<Hsla>)` | theme | Per-status color override. |
| `.active_color`, `.finish_color`, `.inactive_color`, `.error_color`, `.success_color` | theme | Convenience wrappers over `status_color`. |

### `StepItem`

| Method | Type / default | Purpose |
| --- | --- | --- |
| `StepItem::new(impl Into<SharedString>)` | title | Create a step. |
| `.description(impl Into<SharedString>)` | unset | Secondary line. |
| `.icon(Icon)` | unset | Replaces the numeric marker. |
| `.status(StepStatus)` | derived | Explicit status for this step. |

`StepStatus` is `Wait`, `Process`, `Finish`, `Error`, or `Success`.

## Events

| Handler | Payload | Notes |
| --- | --- | --- |
| `.onchange(impl Fn(usize, usize, &mut App))` | `(active, previous)` | Reported during render when `active` differs from the previously rendered value. |

## State ownership and limitation

```rust
use gpui_el::{StepItem, el_steps};

el_steps()
    .id("checkout-progress")
    .step(StepItem::new("Review"))
    .step(StepItem::new("Done"))
    .active(self.step)
    .onchange(|active, previous, _cx| {
        // Observe a host-driven change; do not write the value back to the view.
        let _ = (active, previous);
    });
```

The callback fires from the render pass, not from a click, because Steps has no
interactive markers. Keep host navigation outside this component and treat
`onchange` as a change notification; avoid mutating `active` in a way that
oscillates every frame.

Horizontal steps automatically switch to the vertical layout when the window
viewport width is narrower than the step count × `space` (116 px when unset),
unless `simple(true)` is set. The check uses the window width, not the
component's available width, so a narrow padded container inside a wide window
still renders horizontally; force `direction(Vertical)` when that matters.

# Transition: Declarative Enter and Leave Animation

`Transition` collects Element Plus's fade, zoom, and collapse transitions into
one declarative component. Render it with the desired `visible` state on every
frame; it keeps content mounted while leaving and removes it once the animation
settles, similar to a Vue `<transition>`.

GPUI has no transform animation, so `ZoomInCenter` uses only its opacity
channel. Width and height collapse effects are supported through clipping and
measured content size.

## Basic usage

```rust
use gpui_el::{TransitionEffect, el_transition};

let open = true;
let panel = el_transition("details-panel", open, TransitionEffect::Collapse)
    .child("Animated content");

// Optional explicit speed instead of the theme's motion_speed.
let quick = el_transition("quick-hint", open, TransitionEffect::Fade).fast();
```

The host owns the boolean. Toggle it in application state and re-render the
same transition ID:

```rust
use gpui_el::{TransitionEffect, el_transition};

let expanded = self.advanced_expanded;
el_transition(("advanced-panel", 1_u32), expanded, TransitionEffect::Collapse)
    .child("Advanced settings")
```

`Transition` is `IntoElement`, so it can be placed directly in a view tree. It
has no callback; the animation is entirely driven by the target visibility.

## API

| API | Type / default | Behavior |
| --- | --- | --- |
| `el_transition(id, visible, effect)` | `impl Into<ElementId>`, `bool`, `TransitionEffect` | Creates a transition. The ID keys its animation state inside the window. |
| `Transition::new(id, visible, effect)` | same | Equivalent constructor. |
| `speed(speed)` | `MotionSpeed` / theme value | Sets an explicit speed for this transition. |
| `fast()` | none | Uses `MotionSpeed::Fast` (0.6x). |
| `slow()` | none | Uses `MotionSpeed::Slow` (1.6x). |
| `normal()` | none | Uses `MotionSpeed::Normal` (1.0x), overriding the theme for this transition. |
| `child(content)` | `impl IntoElement` | Sets the single animated child. Wrap multiple items in a container. |

`Transition` has no methods that mutate its own visibility. Pass the target
state to the constructor or `new` on every render.

## `TransitionEffect`

| Variant | Upstream effect | Channel | Normal duration | Easing |
| --- | --- | --- | --- | --- |
| `Fade` (default) | `el-fade-in` | Opacity | 0.20 s | `cubic-bezier(0.55, 0, 0.1, 1)` |
| `FadeLinear` | `el-fade-in-linear` | Opacity | 0.15 s | Linear |
| `ZoomInCenter` | `el-zoom-in-center` | Opacity only | 0.20 s | `cubic-bezier(0.55, 0, 0.1, 1)` |
| `Collapse` | `el-collapse-transition` | Height | 0.20 s | Ease in out |
| `CollapseHorizontal` | `horizontal-collapse-transition` | Width | 0.20 s | Ease in out |

Durations are the library's desktop variants of the Theme Chalk web values:
brief feedback rather than 300 ms fades.

## `MotionSpeed`

`MotionSpeed` is reexported from `gpui_el::motion` and also available as
`gpui_el::MotionSpeed`.

| Variant | Multiplier |
| --- | --- |
| `Fast` | 0.6x |
| `Normal` (default) | 1.0x |
| `Slow` | 1.6x |
| `Custom(f32)` | The supplied multiplier; `2.0` is twice as slow. Non-finite or non-positive values fall back to 1.0x. |

Speed precedence:

1. `Transition::speed`, `fast`, `slow`, or `normal`.
2. `Theme::current(cx).motion_speed`.
3. `MotionSpeed::Normal`.

Set the global default with `Theme::set`:

```rust
use gpui_el::{MotionSpeed, Theme};

fn install(cx: &mut gpui::App) {
    let mut theme = Theme::light();
    theme.motion_speed = MotionSpeed::Slow;
    theme.set(cx);
}
```

`Theme::motion_speed` is a public field; `Theme::set` installs the value and
refreshes open windows.

## Lifecycle and state

- State is stored in `window.use_keyed_state` under the supplied `ElementId`.
  Keep the ID stable across renders; changing it starts a fresh animation.
  Reusing one ID for two transitions in the same window makes them share state.
- A transition that starts hidden is settled immediately and paints nothing.
  It does not play a leave animation from full opacity on first mount.
- When `visible` flips, a new phase starts. A reversal during an in-flight
  animation continues from the amount currently displayed instead of snapping
  to an endpoint.
- The child stays mounted during the leave phase and is removed after the
  leave settles.
- While an animation is in flight, the component schedules the next animation
  frame. Once settled, it stops requesting frames.
- `Collapse` measures the child's natural height and paints a clipped height
  during the animation; `CollapseHorizontal` does the same on the width axis.
  The child is measured at paint time through a canvas.
- If the animation is settled, the child is rendered without the temporary
  clip/size constraint, so it keeps its natural size.
- The transition respects reduced motion: when `cx.reduce_motion()` is true or
  `Theme::reduced_motion` is enabled, it settles immediately and renders the
  final state without animating.

## Notes and limitations

- No transition events or callbacks are emitted. Observe the host's `visible`
  flag if application logic needs to react.
- No transform or scale animation: `ZoomInCenter` is opacity-only.
- Only one child is animated; use a container for multiple elements.
- The collapse effects clip overflow, so shadows or popups that extend outside
  the measured box are clipped while the animation runs.
- A child with no definite measured size before first paint will animate from
  the last measured size, or from zero on the first visible frame.
- There is no CSS class, DOM, or Vue transition scope; the component owns the
  state and timing directly.
- `speed` does not change the effect curve or channel, only the duration.

## Source files

- [src/transition.rs](../../src/transition.rs)
- [src/motion.rs](../../src/motion.rs)
- [src/theme.rs](../../src/theme.rs) (`motion_speed`, `reduced_motion`)

## See also

- [application.md](application.md) for `Theme`, `MotionSpeed`, and reduced
  motion configuration.
- [dialog.md](dialog.md), [message-box.md](message-box.md), and
  [titlebar.md](titlebar.md) for components that consume the same motion
  primitives.
- [window-frame.md](window-frame.md) for window-level chrome.

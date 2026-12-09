//! Text that scrolls horizontally when it is wider than its container.
//!
//! The title paints its own glyphs so the marquee and the optional sweep
//! highlight share one monotonic clock. The next frame is requested from
//! paint: GPUI Fast only treats a cached scroll tile as animated when it sees
//! that request, which is what keeps the motion running on X11.

use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, ElementId, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Window, canvas,
    div, point, prelude::*, px,
};

use crate::{Theme, motion::MotionSpeed};

const DEFAULT_SPEED: f32 = 36.;
const DEFAULT_GAP: f32 = 32.;
const DEFAULT_HOLD: Duration = Duration::from_millis(1_200);
const DEFAULT_SWEEP_PERIOD: Duration = Duration::from_secs(3);
const DEFAULT_SWEEP_HALF_WIDTH: f32 = 0.384;

#[derive(Clone, Copy)]
struct Sweep {
    color: Hsla,
    period: Duration,
    half_width: f32,
}

#[derive(Default)]
struct MarqueeMotion {
    started: Option<Instant>,
}

/// Creates a `TextMarquee` with a stable call-site ID.
#[track_caller]
pub fn el_text_marquee() -> TextMarquee {
    TextMarquee::new()
}

/// A single line that scrolls inside its container when it overflows.
///
/// The marquee inherits the surrounding text style, so set the font size and
/// color on a parent. It fills the available width, clips overflow, and stays
/// still when the text fits. The optional [`Self::sweep`] highlight marks an
/// active or working title, including while a short title rests in place.
///
/// ```
/// use gpui::rgb;
/// use gpui_el::el_text_marquee;
///
/// let title = el_text_marquee()
///     .label("A title that is wider than its container")
///     .sweep(rgb(0x409eff));
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct TextMarquee {
    id: ElementId,
    text: SharedString,
    speed: f32,
    gap: f32,
    hold: Duration,
    sweep: Option<Sweep>,
    ignore_reduced_motion: bool,
    animate_when_inactive: bool,
    accessibility_label: Option<SharedString>,
}

impl Default for TextMarquee {
    fn default() -> Self {
        Self::new()
    }
}

impl TextMarquee {
    /// Creates an empty marquee with a stable call-site ID.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            text: SharedString::default(),
            speed: DEFAULT_SPEED,
            gap: DEFAULT_GAP,
            hold: DEFAULT_HOLD,
            sweep: None,
            ignore_reduced_motion: false,
            animate_when_inactive: false,
            accessibility_label: None,
        }
    }

    /// Sets a stable sibling-unique ID for the marquee's animation clock.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the title text. Line breaks become spaces so the marquee stays a
    /// single shaped line.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.text = if label.contains('\n') || label.contains('\r') {
            SharedString::from(label.replace(['\r', '\n'], " "))
        } else {
            label
        };
        self
    }

    /// Sets the scroll speed in logical pixels per second. Non-positive or
    /// non-finite values keep the current speed; [`Self::fast`] and
    /// [`Self::slow`] cover the common presets.
    pub fn speed(mut self, speed: f32) -> Self {
        if speed.is_finite() && speed > 0. {
            self.speed = speed;
        }
        self
    }

    /// Runs the marquee at the shared fast preset (60 px/s by default).
    pub fn fast(mut self) -> Self {
        self.speed = DEFAULT_SPEED / MotionSpeed::Fast.scale(1.) as f32;
        self
    }

    /// Runs the marquee at the shared slow preset (22.5 px/s by default).
    pub fn slow(mut self) -> Self {
        self.speed = DEFAULT_SPEED / MotionSpeed::Slow.scale(1.) as f32;
        self
    }

    /// Restores the default speed after [`Self::fast`] or [`Self::slow`].
    pub fn normal(mut self) -> Self {
        self.speed = DEFAULT_SPEED;
        self
    }

    /// Sets the blank space between the trailing and leading copies in logical
    /// pixels. Negative or non-finite values keep the default.
    pub fn gap(mut self, gap: f32) -> Self {
        if gap.is_finite() && gap >= 0. {
            self.gap = gap;
        }
        self
    }

    /// Sets how long the title rests before each scroll.
    pub fn hold(mut self, hold: Duration) -> Self {
        self.hold = hold;
        self
    }

    /// Moves a highlight across the glyphs, like an active title. The sweep
    /// shares the marquee clock and runs even when the text fits.
    pub fn sweep(mut self, color: impl Into<Hsla>) -> Self {
        self.sweep = Some(Sweep {
            color: color.into(),
            period: DEFAULT_SWEEP_PERIOD,
            half_width: DEFAULT_SWEEP_HALF_WIDTH,
        });
        self
    }

    /// Keeps the motion running when the desktop reports reduced motion.
    ///
    /// Leave this off for decorative text. Turn it on for indeterminate
    /// progress feedback whose motion carries the state, as the bundled
    /// loading spinner does.
    pub fn ignore_reduced_motion(mut self, ignore: bool) -> Self {
        self.ignore_reduced_motion = ignore;
        self
    }

    /// Overrides the accessible name. The label is the default.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Keeps the marquee running when the window loses focus. Off by default:
    /// the title pauses while the window is inactive.
    pub fn animate_when_inactive(mut self, animate: bool) -> Self {
        self.animate_when_inactive = animate;
        self
    }
}

impl RenderOnce for TextMarquee {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let line_height = f32::from(window.text_style().line_height_in_pixels(window.rem_size()));
        let started = window
            .use_keyed_state(self.id.clone(), cx, |_, _| MarqueeMotion::default())
            .update(cx, |state, _| {
                *state.started.get_or_insert_with(Instant::now)
            });
        let text = self.text;
        let speed = self.speed;
        let gap = self.gap;
        let hold = self.hold;
        let sweep = self.sweep;
        let ignore_reduced_motion = self.ignore_reduced_motion;
        let animate_when_inactive = self.animate_when_inactive;
        let accessibility_label = self.accessibility_label.unwrap_or_else(|| text.clone());
        let canvas = canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| {
                paint_text(
                    bounds,
                    text.clone(),
                    started,
                    speed,
                    gap,
                    hold,
                    sweep,
                    ignore_reduced_motion,
                    animate_when_inactive,
                    window,
                    cx,
                )
            },
        )
        .w_full()
        .h(px(line_height));
        div()
            .id(self.id)
            .debug_selector(|| "text-marquee".into())
            .role(gpui::Role::Label)
            .aria_label(accessibility_label)
            .relative()
            .w_full()
            .min_w_0()
            .h(px(line_height))
            .overflow_hidden()
            .child(canvas)
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_text(
    bounds: Bounds<Pixels>,
    text: SharedString,
    started: Instant,
    speed: f32,
    gap: f32,
    hold: Duration,
    sweep: Option<Sweep>,
    ignore_reduced_motion: bool,
    animate_when_inactive: bool,
    window: &mut Window,
    cx: &mut App,
) {
    if bounds.size.width <= px(0.) || text.is_empty() {
        return;
    }
    let style = window.text_style();
    let font_size = style.font_size.to_pixels(window.rem_size());
    let runs = [style.to_run(text.len())];
    let foreground = style.color;
    let line = window
        .text_system()
        .shape_line(text, font_size, &runs, None);
    let text_width = line.width;
    let viewport = bounds.size.width;
    let viewport_f = f32::from(viewport);
    let animate = (animate_when_inactive || window.is_window_active())
        && (ignore_reduced_motion || !Theme::motion_reduced(cx));
    let overflowing = text_width > viewport;
    if animate && (sweep.is_some() || overflowing) {
        window.request_animation_frame();
    }
    let elapsed = if animate {
        started.elapsed()
    } else {
        Duration::ZERO
    };
    let shift = marquee_offset(elapsed, f32::from(text_width), viewport_f, speed, gap, hold);
    let copies: &[f32] = if shift > 0. {
        &[0., f32::from(text_width) + gap]
    } else {
        &[0.]
    };
    let center = sweep
        .map(|sweep| sweep_center(elapsed, sweep.period))
        .unwrap_or(0.);
    let height = bounds.size.height;
    let baseline = bounds.top() + (height - line.ascent - line.descent) / 2. + line.ascent;
    for copy in copies {
        let origin_x = bounds.left() + px(*copy - shift);
        for run in &line.runs {
            for glyph in &run.glyphs {
                let x = origin_x + glyph.position.x;
                if x + px(1.) < bounds.left() || x > bounds.right() {
                    continue;
                }
                let origin = point(x, baseline + glyph.position.y);
                if glyph.is_emoji {
                    let _ = window.paint_emoji(origin, run.font_id, glyph.id, line.font_size);
                } else {
                    let color = if animate {
                        sweep.map_or(foreground, |sweep| {
                            let position = f32::from(x - bounds.left()) / viewport_f;
                            let strength =
                                (1. - (position - center).abs() / sweep.half_width).max(0.);
                            foreground.blend(sweep.color.opacity(strength))
                        })
                    } else {
                        foreground
                    };
                    let _ =
                        window.paint_glyph(origin, run.font_id, glyph.id, line.font_size, color);
                }
            }
        }
    }
}

/// Horizontal offset for a title that is wider than its container.
///
/// The first `hold` keeps the start readable, then the text moves left at
/// `speed`. A second copy follows one `gap` behind, so wrapping from the
/// trailing gap back to zero is seamless rather than a visible jump.
fn marquee_offset(
    elapsed: Duration,
    text_width: f32,
    viewport_width: f32,
    speed: f32,
    gap: f32,
    hold: Duration,
) -> f32 {
    if !text_width.is_finite()
        || !viewport_width.is_finite()
        || text_width <= viewport_width
        || !speed.is_finite()
        || speed <= 0.
    {
        return 0.;
    }
    let distance = text_width + gap.max(0.);
    let hold = hold.as_secs_f32();
    let cycle = hold + distance / speed;
    if !cycle.is_finite() || cycle <= 0. {
        return 0.;
    }
    let t = elapsed.as_secs_f32() % cycle;
    if t <= hold {
        0.
    } else {
        ((t - hold) * speed).min(distance)
    }
}

fn sweep_center(elapsed: Duration, period: Duration) -> f32 {
    if period.is_zero() {
        return -0.7;
    }
    let phase = (elapsed.as_nanos() % period.as_nanos()) as f32 / period.as_nanos() as f32;
    // The highlight crosses during the first half of the cycle, then rests
    // off the right edge, matching the active tool-group title.
    let t = (phase * 2.).min(1.);
    -0.7 + 2.4 * t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::rgb;

    #[test]
    fn defaults_and_invalid_values_are_bounded() {
        let marquee = el_text_marquee();
        assert_eq!(marquee.speed, DEFAULT_SPEED);
        assert_eq!(marquee.gap, DEFAULT_GAP);
        assert_eq!(marquee.hold, DEFAULT_HOLD);
        assert!(marquee.sweep.is_none());
        assert!(!marquee.ignore_reduced_motion);
        assert!(!marquee.animate_when_inactive);

        let bounded = el_text_marquee().speed(0.).gap(-1.).hold(Duration::ZERO);
        assert_eq!(bounded.speed, DEFAULT_SPEED);
        assert_eq!(bounded.gap, DEFAULT_GAP);
        assert_eq!(bounded.hold, Duration::ZERO);
        assert_eq!(el_text_marquee().label("a\nb").text.to_string(), "a b");

        assert!((el_text_marquee().fast().speed - 60.).abs() < 0.01);
        assert!((el_text_marquee().slow().speed - 22.5).abs() < 0.01);
        assert_eq!(el_text_marquee().fast().normal().speed, DEFAULT_SPEED);
        assert!(
            el_text_marquee()
                .animate_when_inactive(true)
                .animate_when_inactive
        );
    }

    #[test]
    fn marquee_holds_then_scrolls_and_restarts_without_a_jump() {
        let speed = 36.;
        let gap = 32.;
        let hold = Duration::from_millis(1_200);
        assert_eq!(
            marquee_offset(Duration::ZERO, 80., 120., speed, gap, hold),
            0.
        );

        let distance = 200. + gap;
        let scroll = distance / speed;
        assert_eq!(marquee_offset(hold, 200., 100., speed, gap, hold), 0.);

        let halfway = hold + Duration::from_secs_f32(scroll / 2.);
        let offset = marquee_offset(halfway, 200., 100., speed, gap, hold);
        assert!((offset - distance / 2.).abs() < 0.01);

        let cycle = hold + Duration::from_secs_f32(scroll);
        let wrapped = marquee_offset(
            cycle + Duration::from_millis(1),
            200.,
            100.,
            speed,
            gap,
            hold,
        );
        assert!(wrapped < 1.);
    }

    #[test]
    fn sweep_crosses_the_text_then_rests_offscreen() {
        let period = Duration::from_secs(3);
        let start = sweep_center(Duration::ZERO, period);
        let middle = sweep_center(Duration::from_millis(750), period);
        let end = sweep_center(Duration::from_millis(1500), period);
        assert!(start + DEFAULT_SWEEP_HALF_WIDTH < 0.);
        assert!((middle - 0.5).abs() < 0.0001);
        assert!(end - DEFAULT_SWEEP_HALF_WIDTH > 1.);
        assert_eq!(sweep_center(Duration::from_millis(2250), period), end);
        assert_eq!(sweep_center(period, period), start);
        assert_eq!(sweep_center(Duration::ZERO, Duration::ZERO), -0.7);
    }

    struct Harness;

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().w(px(140.)).text_size(px(13.)).child(
                el_text_marquee()
                    .id("text-marquee-test")
                    .label("A title that is wider than its container")
                    .sweep(rgb(0x409eff)),
            )
        }
    }

    #[gpui::test]
    fn reduced_motion_keeps_a_static_title(cx: &mut gpui::TestAppContext) {
        let (_, view) = cx.add_window_view(|_, cx| {
            cx.set_reduce_motion(true);
            Harness
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("text-marquee").is_some());
    }

    #[gpui::test]
    fn title_draws_with_motion(cx: &mut gpui::TestAppContext) {
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("text-marquee").is_some());
    }
}

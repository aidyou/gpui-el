//! Element Plus Progress.
//!
//! Follows `progress.md` and Theme Chalk `progress.scss`: a determinate line
//! bar or circular ring, 0–100 percentage, configurable stroke width, optional
//! status color, custom text, indeterminate motion, and static/flowing stripes.
//! Animation stops for reduced motion or inactive windows.

use std::sync::Arc;

use gpui::{
    App, ElementId, Hsla, IntoElement, PathBuilder, RenderOnce, SharedString, Window, canvas, div,
    prelude::*, px, relative, rgb, rgba,
};

use crate::{Locale, Theme, motion, tokens};

/// Progress presentation.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ProgressType {
    #[default]
    Line,
    Circle,
}

/// Semantic status color; the default uses the theme primary color.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ProgressStatus {
    #[default]
    Default,
    Success,
    Warning,
    Exception,
}

impl ProgressStatus {
    fn icon(self) -> Option<&'static str> {
        match self {
            ProgressStatus::Default => None,
            ProgressStatus::Success => Some("circle-check"),
            ProgressStatus::Warning => Some("warning"),
            ProgressStatus::Exception => Some("circle-close"),
        }
    }

    fn color(self, theme: &Theme) -> Option<u32> {
        let colors = theme.colors();
        match self {
            ProgressStatus::Default => None,
            ProgressStatus::Success => Some(colors.success_u32()),
            ProgressStatus::Warning => Some(colors.warning_u32()),
            ProgressStatus::Exception => Some(colors.danger_u32()),
        }
    }
}

type TextFormatter = Arc<dyn Fn(f32) -> SharedString>;

/// An Element Plus progress bar.
#[derive(IntoElement)]
#[must_use]
pub struct Progress {
    id: ElementId,
    percentage: f32,
    kind: ProgressType,
    stroke_width: f32,
    diameter: f32,
    show_text: bool,
    text_inside: bool,
    indeterminate: bool,
    duration: f32,
    striped: bool,
    striped_flow: bool,
    status: ProgressStatus,
    /// Replaces the description with the status icon for non-default states.
    show_status_icon: bool,
    text: Option<SharedString>,
    format: Option<TextFormatter>,
    color: Option<Hsla>,
}

/// Creates a determinate progress bar at `percentage` (clamped to 0–100).
#[track_caller]
pub fn el_progress(percentage: f32) -> Progress {
    Progress::new(percentage)
}

impl Progress {
    #[track_caller]
    pub fn new(percentage: f32) -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            percentage: percentage.clamp(0., 100.),
            kind: ProgressType::Line,
            stroke_width: 6.,
            diameter: 100.,
            show_text: true,
            text_inside: false,
            indeterminate: false,
            duration: 3.,
            striped: false,
            striped_flow: false,
            status: ProgressStatus::Default,
            show_status_icon: true,
            text: None,
            format: None,
            color: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the controlled percentage; values outside 0–100 are clamped.
    pub fn percentage(mut self, percentage: f32) -> Self {
        self.percentage = percentage.clamp(0., 100.);
        self
    }

    pub fn progress_type(mut self, kind: ProgressType) -> Self {
        self.kind = kind;
        self
    }

    /// A circular ring with the given outer diameter (line progress ignores it).
    pub fn circle(mut self, diameter: f32) -> Self {
        self.kind = ProgressType::Circle;
        self.diameter = diameter.max(16.);
        self
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = width.max(1.);
        self
    }

    pub fn show_text(mut self, show: bool) -> Self {
        self.show_text = show;
        self
    }

    pub fn text_inside(mut self, inside: bool) -> Self {
        self.text_inside = inside;
        self
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    pub fn duration(mut self, seconds: f32) -> Self {
        self.duration = if seconds.is_finite() && seconds > 0. {
            seconds
        } else {
            3.
        };
        self
    }

    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    pub fn striped_flow(mut self, flow: bool) -> Self {
        self.striped_flow = flow;
        self.striped |= flow;
        self
    }

    /// Shows the success/warning/exception icon instead of the description for
    /// non-default states; the accessible value stays the percentage. On by
    /// default; disable to keep the number visible.
    pub fn show_status_icon(mut self, show: bool) -> Self {
        self.show_status_icon = show;
        self
    }

    pub fn status(mut self, status: ProgressStatus) -> Self {
        self.status = status;
        self
    }

    /// Replaces the percentage text; [`Self::format`] wins when both are set.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Formats the displayed percentage text.
    pub fn format(mut self, format: impl Fn(f32) -> SharedString + 'static) -> Self {
        self.format = Some(Arc::new(format));
        self
    }

    /// Overrides the bar/ring color; status colors take precedence when set.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    fn label(&self) -> SharedString {
        if let Some(format) = &self.format {
            return format(self.percentage);
        }
        if let Some(text) = &self.text {
            return text.clone();
        }
        SharedString::from(format!("{}%", self.percentage.round() as i32))
    }
}

fn animation_enabled(
    reduced_motion: bool,
    window_active: bool,
    indeterminate: bool,
    striped_flow: bool,
) -> bool {
    !reduced_motion && window_active && (indeterminate || striped_flow)
}

fn indeterminate_left(phase: f32, animated: bool) -> f32 {
    if animated { -0.4 + phase * 1.4 } else { 0.3 }
}

fn paint_stripes(bounds: gpui::Bounds<gpui::Pixels>, phase: f32, window: &mut Window) {
    let width = f32::from(bounds.size.width);
    let height = f32::from(bounds.size.height);
    let offset = phase * 24.;
    let mut x = -height - 24. + offset;
    let mut path = PathBuilder::fill();
    while x < width + 24. {
        path.move_to(bounds.origin + gpui::point(px(x), px(0.)));
        path.line_to(bounds.origin + gpui::point(px(x + 12.), px(0.)));
        path.line_to(bounds.origin + gpui::point(px(x + 12. - height), px(height)));
        path.line_to(bounds.origin + gpui::point(px(x - height), px(height)));
        path.close();
        x += 24.;
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, rgba(0x0000001a));
    }
}

impl RenderOnce for Progress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = Locale::current(cx);
        let theme = Theme::current(cx);
        let animated = animation_enabled(
            Theme::motion_reduced(cx),
            window.is_window_active(),
            self.indeterminate,
            self.striped_flow,
        );
        let time = if animated {
            motion::animation_time(window, cx)
        } else {
            0.
        };
        let phase = motion::turn_phase(time, f64::from(self.duration));
        let color: Hsla = self
            .color
            .or_else(|| self.status.color(&theme).map(|color| rgb(color).into()))
            .unwrap_or(theme.colors().brand);
        let track: Hsla = rgb(theme.fill(crate::theme::Fill::Dark)).into();
        let text_color: Hsla = if self.status == ProgressStatus::Default {
            rgb(theme.regular_text()).into()
        } else {
            color
        };
        let label = self.show_text.then(|| {
            if self.indeterminate {
                locale.progress_indeterminate().into()
            } else {
                self.label()
            }
        });
        let font_size = if self.kind == ProgressType::Circle {
            // The center label scales with the ring but stays legible.
            (self.diameter * 0.16).clamp(12., 28.)
        } else {
            tokens::font_size::BASE
        };
        let show_status_icon = self.status != ProgressStatus::Default && self.show_status_icon;
        let root = div()
            .id(self.id)
            .debug_selector(|| "progress".into())
            .role(gpui::Role::ProgressIndicator)
            .when(!self.indeterminate, |el| {
                el.aria_numeric_value(f64::from(self.percentage))
            })
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.)
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .when_some(label.clone(), |el, label| el.aria_label(label));
        match self.kind {
            ProgressType::Line => {
                let stroke = self.stroke_width;
                let width = if self.indeterminate {
                    0.4
                } else {
                    self.percentage / 100.
                };
                let left = if self.indeterminate {
                    indeterminate_left(phase, animated)
                } else {
                    0.
                };
                let mut fill = div()
                    .absolute()
                    .left(relative(left))
                    .h_full()
                    .w(relative(width))
                    .rounded(px(stroke / 2.))
                    .bg(color)
                    .overflow_hidden();
                if self.striped || self.striped_flow {
                    let stripe_phase = if self.striped_flow { phase } else { 0. };
                    fill = fill.child(
                        canvas(
                            move |_, _, _| {},
                            move |bounds, _, window, _| {
                                paint_stripes(bounds, stripe_phase, window);
                            },
                        )
                        .absolute()
                        .inset_0(),
                    );
                }
                if self.text_inside
                    && let Some(label) = label.clone()
                {
                    fill = fill.child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_end()
                            .pr(px(8.))
                            .text_size(px(12.))
                            .text_color(theme.colors().on_brand)
                            .child(label),
                    );
                }
                root.flex()
                    .w_full()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .h(px(stroke))
                            .rounded(px(stroke / 2.))
                            .bg(track)
                            .overflow_hidden()
                            .child(fill),
                    )
                    .when(show_status_icon && !self.text_inside, |el| {
                        el.child(
                            div()
                                .debug_selector(|| "progress-status-icon".into())
                                .flex_none()
                                .child(
                                    crate::el_component_icon(
                                        self.status.icon().unwrap_or("circle-check"),
                                    )
                                    .size(16.)
                                    .color(color),
                                ),
                        )
                    })
                    .when_some(label, |el, label| {
                        el.when(!self.text_inside && !show_status_icon, |el| {
                            el.child(
                                div()
                                    .debug_selector(|| "progress-label".into())
                                    .flex_none()
                                    .text_size(px(font_size))
                                    .text_color(text_color)
                                    .child(label),
                            )
                        })
                    })
                    .into_any_element()
            }
            ProgressType::Circle => {
                let diameter = self.diameter;
                let stroke = self.stroke_width.min(diameter / 2.);
                let radius = (diameter - stroke) / 2.;
                let center = diameter / 2.;
                let progress = if self.indeterminate {
                    0.25
                } else {
                    self.percentage / 100.
                };
                let start_angle = if self.indeterminate {
                    phase * std::f32::consts::TAU
                } else {
                    0.
                };
                root.relative()
                    .flex_none()
                    .w(px(diameter))
                    .h(px(diameter))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        canvas(
                            move |_, _, _| {},
                            move |bounds, _, window, _| {
                                let origin = bounds.origin;
                                // Track ring.
                                let mut ring = PathBuilder::stroke(px(stroke));
                                ring.move_to(origin + gpui::point(px(center), px(center - radius)));
                                for step in 0..=64 {
                                    let angle = std::f32::consts::TAU * step as f32 / 64.;
                                    ring.line_to(
                                        origin
                                            + gpui::point(
                                                px(center + radius * angle.sin()),
                                                px(center - radius * angle.cos()),
                                            ),
                                    );
                                }
                                ring.close();
                                if let Ok(path) = ring.build() {
                                    window.paint_path(path, track);
                                }
                                if progress <= 0. {
                                    return;
                                }
                                let sweep = std::f32::consts::TAU * progress;
                                let mut arc = PathBuilder::stroke(px(stroke));
                                arc.move_to(
                                    origin
                                        + gpui::point(
                                            px(center + radius * start_angle.sin()),
                                            px(center - radius * start_angle.cos()),
                                        ),
                                );
                                let steps = (64. * progress).ceil().max(2.) as usize;
                                for step in 0..=steps {
                                    let angle = start_angle + sweep * step as f32 / steps as f32;
                                    arc.line_to(
                                        origin
                                            + gpui::point(
                                                px(center + radius * angle.sin()),
                                                px(center - radius * angle.cos()),
                                            ),
                                    );
                                }
                                if let Ok(path) = arc.build() {
                                    window.paint_path(path, color);
                                }
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .when(show_status_icon, |el| {
                        el.child(
                            div()
                                .debug_selector(|| "progress-status-icon".into())
                                .child(
                                    crate::el_component_icon(
                                        self.status.icon().unwrap_or("circle-check"),
                                    )
                                    .size((diameter * 0.28).clamp(16., 40.))
                                    .color(color),
                                ),
                        )
                    })
                    .when_some(label, |el, label| {
                        el.when(!show_status_icon, |el| {
                            el.child(
                                div()
                                    .debug_selector(|| "progress-label".into())
                                    .text_size(px(font_size))
                                    .text_color(text_color)
                                    .child(label),
                            )
                        })
                    })
                    .into_any_element()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_defaults_and_gates_are_bounded() {
        let progress = el_progress(50.);
        assert!(!progress.indeterminate);
        assert!(!progress.striped);
        assert!(!progress.striped_flow);
        assert!(!progress.text_inside);
        assert_eq!(progress.duration, 3.);
        assert_eq!(el_progress(50.).duration(0.).duration, 3.);
        assert_eq!(el_progress(50.).duration(f32::NAN).duration, 3.);
        assert!(el_progress(50.).striped_flow(true).striped);
        assert!(animation_enabled(false, true, true, false));
        assert!(animation_enabled(false, true, false, true));
        assert!(!animation_enabled(true, true, true, true));
        assert!(!animation_enabled(false, false, true, true));
        assert!(!animation_enabled(false, true, false, false));
        assert!((indeterminate_left(0.5, true) - 0.3).abs() < 1e-6);
        assert_eq!(indeterminate_left(0.5, false), 0.3);
    }

    #[test]
    fn percentage_and_stroke_are_clamped() {
        let progress = el_progress(140.).stroke_width(0.);
        assert_eq!(progress.percentage, 100.);
        assert_eq!(progress.stroke_width, 1.);
        let progress = el_progress(-20.).circle(4.);
        assert_eq!(progress.percentage, 0.);
        assert_eq!(progress.diameter, 16.);
        assert_eq!(progress.kind, ProgressType::Circle);
    }

    #[gpui::test]
    fn a_status_icon_replaces_the_description_unless_disabled(cx: &mut gpui::TestAppContext) {
        struct Harness {
            status: ProgressStatus,
            icon: bool,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(240.)).child(
                    el_progress(60.)
                        .id(("progress-status", self.icon as u32))
                        .status(self.status)
                        .show_status_icon(self.icon),
                )
            }
        }
        let (_, synced) = cx.add_window_view(|_, _| Harness {
            status: ProgressStatus::Default,
            icon: true,
        });
        synced.simulate_resize(gpui::size(px(400.), px(200.)));
        synced.update(|window, cx| window.draw(cx).clear(cx));
        assert!(synced.debug_bounds("progress-label").is_some());
        assert!(synced.debug_bounds("progress-status-icon").is_none());

        let (_, success) = cx.add_window_view(|_, _| Harness {
            status: ProgressStatus::Success,
            icon: true,
        });
        success.simulate_resize(gpui::size(px(400.), px(200.)));
        success.update(|window, cx| window.draw(cx).clear(cx));
        assert!(success.debug_bounds("progress-status-icon").is_some());
        assert!(
            success.debug_bounds("progress-label").is_none(),
            "the finishing state reports through the icon"
        );

        let (_, number) = cx.add_window_view(|_, _| Harness {
            status: ProgressStatus::Success,
            icon: false,
        });
        number.simulate_resize(gpui::size(px(400.), px(200.)));
        number.update(|window, cx| window.draw(cx).clear(cx));
        assert!(number.debug_bounds("progress-label").is_some());
        assert!(number.debug_bounds("progress-status-icon").is_none());
    }

    #[test]
    fn label_prefers_format_then_text_then_percentage() {
        let progress = el_progress(42.5);
        assert_eq!(progress.label().as_ref(), "43%");
        let progress = progress.text("Loading");
        assert_eq!(progress.label().as_ref(), "Loading");
        let progress = progress.format(|value| SharedString::from(format!("{value:.1}")));
        assert_eq!(progress.label().as_ref(), "42.5");
    }

    #[test]
    fn status_colors_follow_theme_chalk() {
        let theme = Theme::light();
        assert_eq!(ProgressStatus::Success.color(&theme), Some(0x67c23a));
        assert_eq!(ProgressStatus::Warning.color(&theme), Some(0xe6a23c));
        assert_eq!(ProgressStatus::Exception.color(&theme), Some(0xf56c6c));
        assert_eq!(ProgressStatus::Default.color(&theme), None);
    }
}

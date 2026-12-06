//! Native categorical charts. Element Plus has no upstream chart component;
//! these render GPUI paths and quads using the active `gpui-el` theme.

use gpui::{
    App, Bounds, DispatchPhase, ElementId, HitboxBehavior, Hsla, MouseMoveEvent, PathBuilder,
    Pixels, Point, RenderOnce, SharedString, Window, canvas, div, fill, point, prelude::*, px, size,
};

use crate::{SemanticColors, Theme, el_tooltip, tokens};

/// One series, aligned to the chart's category labels. `None` denotes a gap.
#[derive(Clone)]
pub struct ChartSeries {
    label: SharedString,
    values: Vec<Option<f64>>,
    color: Option<Hsla>,
}

impl ChartSeries {
    pub fn new(label: impl Into<SharedString>, values: impl IntoIterator<Item = f64>) -> Self {
        Self::with_gaps(label, values.into_iter().map(Some))
    }

    pub fn with_gaps(
        label: impl Into<SharedString>,
        values: impl IntoIterator<Item = Option<f64>>,
    ) -> Self {
        Self {
            label: label.into(),
            values: values
                .into_iter()
                .map(|value| value.filter(|value| value.is_finite()))
                .collect(),
            color: None,
        }
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    fn value(&self, index: usize) -> Option<f64> {
        self.values.get(index).copied().flatten()
    }
}

/// Select a grouped comparison or a signed stacked total.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum BarLayout {
    #[default]
    Grouped,
    Stacked,
}

#[derive(Clone, Copy)]
enum Kind {
    Line { smooth: bool },
    Bar { horizontal: bool, layout: BarLayout },
    Pie { hole: f32 },
}

type ValueFormatter = fn(f64) -> String;
type Domain = (f64, f64, f64);

/// Category-based native chart. Labels, values, and formatting are owned by the caller.
#[derive(IntoElement)]
pub struct Chart {
    id: ElementId,
    kind: Kind,
    labels: Vec<SharedString>,
    series: Vec<ChartSeries>,
    height: f32,
    legend: bool,
    accessibility_label: Option<SharedString>,
    empty_text: SharedString,
    format: ValueFormatter,
    secondary_line: Option<(ChartSeries, ValueFormatter)>,
}

pub fn el_line_chart() -> Chart {
    Chart::new("line-chart", Kind::Line { smooth: false })
}

pub fn el_bar_chart() -> Chart {
    Chart::new(
        "bar-chart",
        Kind::Bar {
            horizontal: false,
            layout: BarLayout::Grouped,
        },
    )
}

/// A pie uses the first series only. Non-positive and missing values have no slice.
pub fn el_pie_chart() -> Chart {
    Chart::new("pie-chart", Kind::Pie { hole: 0. })
}

impl Chart {
    fn new(id: &'static str, kind: Kind) -> Self {
        Self {
            id: id.into(),
            kind,
            labels: Vec::new(),
            series: Vec::new(),
            height: 220.,
            legend: true,
            accessibility_label: None,
            empty_text: "—".into(),
            format: |value| value.to_string(),
            secondary_line: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn labels(mut self, labels: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    pub fn series(mut self, series: ChartSeries) -> Self {
        self.series.push(series);
        self
    }

    /// Sets the plot height in logical pixels (excluding the legend).
    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() && height > 0. {
            self.height = height;
        }
        self
    }

    pub fn legend(mut self, visible: bool) -> Self {
        self.legend = visible;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = text.into();
        self
    }

    pub fn format_value(mut self, format: fn(f64) -> String) -> Self {
        self.format = format;
        self
    }

    /// Adds or replaces a line with its own right-hand scale on a vertical bar chart.
    /// The line shares categories and tooltips with the bars. Other plots ignore it.
    pub fn secondary_line(mut self, series: ChartSeries, format: fn(f64) -> String) -> Self {
        self.secondary_line = Some((series, format));
        self
    }

    /// Smooth monotone interpolation between adjacent samples; never overshoots their values.
    pub fn smooth(mut self, smooth: bool) -> Self {
        if let Kind::Line { smooth: current } = &mut self.kind {
            *current = smooth;
        }
        self
    }

    pub fn horizontal(mut self, horizontal: bool) -> Self {
        if let Kind::Bar {
            horizontal: current,
            ..
        } = &mut self.kind
        {
            *current = horizontal;
        }
        self
    }

    pub fn bar_layout(mut self, layout: BarLayout) -> Self {
        if let Kind::Bar {
            layout: current, ..
        } = &mut self.kind
        {
            *current = layout;
        }
        self
    }

    /// Sets the hole radius as a fraction of the outer radius, from 0 to 0.9.
    pub fn inner_radius(mut self, ratio: f32) -> Self {
        if let Kind::Pie { hole } = &mut self.kind
            && ratio.is_finite()
        {
            *hole = ratio.clamp(0., 0.9);
        }
        self
    }
}

fn palette(colors: SemanticColors, index: usize) -> Hsla {
    let hue = (f64::from(colors.brand.h) + index as f64 * 0.381_966_011_25).fract() as f32;
    let color = if index == 0 {
        colors.brand
    } else {
        Hsla {
            h: hue,
            s: 0.66,
            l: if colors.dark { 0.65 } else { 0.41 },
            a: 1.,
        }
    };
    accessible_color(colors, color)
}

fn accessible_color(colors: SemanticColors, mut color: Hsla) -> Hsla {
    if !colors.high_contrast {
        return color;
    }
    // The contrast helper assumes opaque colors. Prevent an instance override
    // from making a chart mark transparent in high-contrast mode.
    color.a = 1.;
    if SemanticColors::contrast_ratio(color, colors.surface) >= 3. {
        return color;
    }
    let lighter = Hsla { l: 1., ..color };
    let darker = Hsla { l: 0., ..color };
    if SemanticColors::contrast_ratio(lighter, colors.surface)
        >= SemanticColors::contrast_ratio(darker, colors.surface)
    {
        lighter
    } else {
        darker
    }
}

fn normalized_domain(series: &[ChartSeries], n: usize, stacked: bool) -> Option<(f64, f64, f64)> {
    let norm = series
        .iter()
        .flat_map(|s| s.values.iter().take(n))
        .filter_map(|value| *value)
        .map(f64::abs)
        .reduce(f64::max)?
        .max(f64::MIN_POSITIVE);
    let mut low: f64 = 0.;
    let mut high: f64 = 0.;
    for category in 0..n {
        let mut above: f64 = 0.;
        let mut below: f64 = 0.;
        for value in series.iter().filter_map(|series| series.value(category)) {
            let value = value / norm;
            if stacked {
                if value >= 0. {
                    above += value;
                } else {
                    below += value;
                }
            } else {
                above = above.max(value);
                below = below.min(value);
            }
        }
        low = low.min(below);
        high = high.max(above);
    }
    Some((low, if low == high { 1. } else { high }, norm))
}

fn pie_fractions(series: &ChartSeries, n: usize) -> Vec<(usize, f64)> {
    let values = series
        .values
        .iter()
        .take(n)
        .enumerate()
        .filter_map(|(index, value)| {
            value
                .filter(|value| *value > 0.)
                .map(|value| (index, value))
        })
        .collect::<Vec<_>>();
    let max = values.iter().map(|(_, value)| *value).fold(0., f64::max);
    let sum: f64 = values.iter().map(|(_, value)| value / max).sum();
    values
        .into_iter()
        .map(|(index, value)| (index, (value / max) / sum))
        .collect()
}

fn pie_radius(bounds: Bounds<Pixels>) -> Pixels {
    bounds.size.width.min(bounds.size.height) / 2. - px(2.)
}

fn pie_slice_at(
    bounds: Bounds<Pixels>,
    hole: f32,
    slices: &[(usize, f64)],
    position: Point<Pixels>,
) -> Option<usize> {
    let radius = f32::from(pie_radius(bounds));
    let delta = position - bounds.center();
    let (x, y) = (f32::from(delta.x), f32::from(delta.y));
    let distance = x.hypot(y);
    if radius <= 0. || distance > radius || distance < radius * hole {
        return None;
    }
    let turn = if distance == 0. {
        0.
    } else {
        ((f64::from(y).atan2(f64::from(x)) + std::f64::consts::FRAC_PI_2)
            / std::f64::consts::TAU)
            .rem_euclid(1.)
    };
    let mut end = 0.;
    for &(index, fraction) in slices {
        end += fraction;
        if turn < end {
            return Some(index);
        }
    }
    // A sum of normalized fractions can fall just short of one turn.
    slices.last().map(|&(index, _)| index)
}

fn segment(window: &mut Window, start: Point<Pixels>, end: Point<Pixels>, color: Hsla) {
    let mut path = PathBuilder::stroke(px(1.));
    path.move_to(start);
    path.line_to(end);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn sector(
    window: &mut Window,
    center: Point<Pixels>,
    outer: Pixels,
    inner: Pixels,
    start: f64,
    sweep: f64,
    color: Hsla,
) {
    let mut path = PathBuilder::fill();
    let at = |radius: Pixels, theta: f64| {
        center + point(radius * theta.cos() as f32, radius * theta.sin() as f32)
    };
    let steps = (sweep * 24.).ceil().clamp(1., 152.) as u32;
    let angle = |step: u32| start + sweep * f64::from(step) / f64::from(steps);
    path.move_to(at(outer, start));
    for step in 1..=steps {
        path.line_to(at(outer, angle(step)));
    }
    if inner > px(0.) {
        for step in (0..=steps).rev() {
            path.line_to(at(inner, angle(step)));
        }
    } else {
        path.line_to(center);
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn paint_line(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    (low, high, norm): Domain,
    (series, n, smooth): (&ChartSeries, usize, bool),
    color: Hsla,
) {
    let mut path = PathBuilder::stroke(px(2.));
    let mut previous: Option<Point<Pixels>> = None;
    for i in 0..n {
        let Some(value) = series.value(i) else {
            previous = None;
            continue;
        };
        let scale = ((value / norm - low) / (high - low)).clamp(0., 1.) as f32;
        let current = bounds.origin + point(
            bounds.size.width * ((i as f32 + 0.5) / n as f32),
            bounds.size.height * (1. - scale),
        );
        if let Some(before) = previous {
            if smooth {
                let middle = (before.x + current.x) / 2.;
                path.cubic_bezier_to(current, point(middle, before.y), point(middle, current.y));
            } else {
                path.line_to(current);
            }
        } else {
            path.move_to(current);
        }
        let marker = px(2.);
        window.paint_quad(fill(
            Bounds::new(current - point(marker, marker), size(marker * 2., marker * 2.)),
            color,
        ).corner_radii(marker));
        previous = Some(current);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn paint_cartesian(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    domain: Domain,
    secondary: Option<Domain>,
    chart: &Chart,
    colors: SemanticColors,
) {
    let (low, high, norm) = domain;
    let n = chart.labels.len();
    let width = bounds.size.width;
    let height = bounds.size.height;
    if width <= px(0.) || height <= px(0.) {
        return;
    }
    let horizontal = matches!(
        chart.kind,
        Kind::Bar {
            horizontal: true,
            ..
        }
    );
    let scaled = |value: f64| ((value - low) / (high - low)).clamp(0., 1.) as f32;
    let at = |x, y| bounds.origin + point(width * x, height * y);
    for tick in 0..=4 {
        let tick = tick as f32 / 4.;
        let (from, to) = if horizontal {
            (at(tick, 0.), at(tick, 1.))
        } else {
            (at(0., tick), at(1., tick))
        };
        segment(window, from, to, colors.border_light);
    }
    let zero = scaled(0.);
    let (from, to) = if horizontal {
        (at(zero, 0.), at(zero, 1.))
    } else {
        (at(0., 1. - zero), at(1., 1. - zero))
    };
    segment(window, from, to, colors.border);
    match chart.kind {
        Kind::Line { smooth } => {
            for (index, series) in chart.series.iter().enumerate() {
                let color = series.color.map_or_else(
                    || palette(colors, index),
                    |color| accessible_color(colors, color),
                );
                paint_line(window, bounds, domain, (series, n, smooth), color);
            }
        }
        Kind::Bar { layout, .. } => {
            let k = if layout == BarLayout::Stacked {
                1
            } else {
                chart.series.len()
            } as f32;
            let thickness = 0.72 / n as f32 / k;
            for i in 0..n {
                let (mut upper, mut lower) = (0., 0.);
                for (j, series) in chart.series.iter().enumerate() {
                    let Some(value) = series
                        .value(i)
                        .map(|value| value / norm)
                        .filter(|value| *value != 0.)
                    else {
                        continue;
                    };
                    let base = if layout == BarLayout::Grouped {
                        0.
                    } else {
                        let stack = if value > 0. { &mut upper } else { &mut lower };
                        let base = *stack;
                        *stack += value;
                        base
                    };
                    let left = (i as f32 + 0.14) / n as f32
                        + if layout == BarLayout::Grouped {
                            j as f32 * thickness
                        } else {
                            0.
                        };
                    let right = left
                        + thickness
                            * if layout == BarLayout::Grouped {
                                0.92
                            } else {
                                1.
                            };
                    let min = scaled(base.min(base + value));
                    let max = scaled(base.max(base + value));
                    let (from, to) = if horizontal {
                        (at(min, left), at(max, right))
                    } else {
                        (at(left, 1. - max), at(right, 1. - min))
                    };
                    let color = series.color.map_or_else(
                        || palette(colors, j),
                        |color| accessible_color(colors, color),
                    );
                    window.paint_quad(fill(
                        Bounds {
                            origin: from,
                            size: size(to.x - from.x, to.y - from.y),
                        },
                        color,
                    ));
                }
            }
            if let (Some(domain), Some((series, _))) = (secondary, &chart.secondary_line) {
                let color = series.color.map_or_else(
                    || palette(colors, chart.series.len()),
                    |color| accessible_color(colors, color),
                );
                paint_line(window, bounds, domain, (series, n, false), color);
            }
        }
        Kind::Pie { .. } => {}
    }
}

impl RenderOnce for Chart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).colors();
        let Chart {
            height,
            legend,
            ref id,
            ref accessibility_label,
            ..
        } = self;
        let selector = match self.kind {
            Kind::Line { .. } => "native-line-chart",
            Kind::Bar { .. } => "native-bar-chart",
            Kind::Pie { .. } => "native-pie-chart",
        };
        let mut root = div()
            .id(id.clone())
            .debug_selector(|| selector.into())
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.));
        if let Some(label) = accessibility_label.clone() {
            root = root.aria_label(label);
        }
        let labels = self.labels.clone();
        let format = self.format;
        let empty = || {
            div()
                .h(px(height))
                .flex()
                .justify_center()
                .items_center()
                .child(self.empty_text.clone())
        };
        if let Kind::Pie { hole } = self.kind {
            let slices = self
                .series
                .first()
                .map(|s| pie_fractions(s, labels.len()))
                .unwrap_or_default();
            if slices.is_empty() {
                return root.child(empty());
            }
            let summary = |index, fraction: f64| {
                let label = labels.get(index)?;
                let value = self.series.first()?.value(index)?;
                Some(format!("{label}: {} ({:.1}%)", format(value), fraction * 100.))
            };
            let key = div().flex().flex_wrap().gap(px(8.)).children(
                slices.iter().filter_map(|&(index, fraction)| {
                    Some(legend_item(colors, palette(colors, index), summary(index, fraction)?))
                }),
            );
            let hover = window.use_keyed_state(id.clone(), cx, |_, _| None::<usize>);
            let content = hover.read(cx).and_then(|active| {
                let &(index, fraction) = slices.iter().find(|&&(index, _)| index == active)?;
                summary(index, fraction)
            });
            let exit = hover.clone();
            let plot = div()
                .id("pie-plot")
                .debug_selector(|| "native-pie-plot".into())
                .h(px(height))
                .w_full()
                .on_mouse_exit(move |_, _, cx| {
                    if exit.read(cx).is_some() {
                        exit.update(cx, |active, cx| {
                            *active = None;
                            cx.notify();
                        });
                    }
                })
                .child(
                    canvas(
                        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                        move |bounds, hitbox, window, _| {
                            let radius = pie_radius(bounds);
                            if radius <= px(0.) {
                                return;
                            }
                            let center = bounds.center();
                            let mut start = -std::f64::consts::FRAC_PI_2;
                            for &(index, fraction) in &slices {
                                let sweep = fraction * std::f64::consts::TAU;
                                sector(window, center, radius, radius * hole, start, sweep, palette(colors, index));
                                start += sweep;
                            }
                            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                                let active = hitbox.is_hovered(window)
                                    .then(|| pie_slice_at(bounds, hole, &slices, event.position))
                                    .flatten();
                                // Clear in capture so moving directly to another chart still
                                // clears this one if the new chart consumes the bubble event.
                                if phase == DispatchPhase::Capture && active.is_some() {
                                    return;
                                }
                                if *hover.read(cx) != active {
                                    hover.update(cx, |value, cx| {
                                        *value = active;
                                        cx.notify();
                                    });
                                }
                                if active.is_some() {
                                    cx.stop_propagation();
                                }
                            });
                        },
                    )
                    .size_full(),
                );
            return root
                .child(el_tooltip()
                    .id(ElementId::NamedChild(id.clone().into(), "slice-tooltip".into()))
                    .trigger(crate::TooltipTrigger::Focus)
                    .enterable(false)
                    .visible(content.is_some())
                    .content(content.unwrap_or_default())
                    .child(plot))
                .children(legend.then_some(key));
        }
        let stacked = matches!(
            self.kind,
            Kind::Bar {
                layout: BarLayout::Stacked,
                ..
            }
        );
        let horizontal = matches!(
            self.kind,
            Kind::Bar {
                horizontal: true,
                ..
            }
        );
        let Some(domain) = normalized_domain(&self.series, labels.len(), stacked) else {
            return root.child(empty());
        };
        let secondary = self.secondary_line.as_ref().and_then(|(series, format)| {
            if !matches!(self.kind, Kind::Bar { horizontal: false, .. }) {
                return None;
            }
            normalized_domain(std::slice::from_ref(series), labels.len(), false)
                .map(|domain| (series, *format, domain))
        });
        let secondary_domain = secondary.map(|(_, _, domain)| domain);
        let secondary_axis = secondary.map(|(_, format, domain)| (format, domain));
        let key = div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .children(self.series.iter().chain(secondary.map(|(series, _, _)| series)).enumerate().map(|(index, series)| {
                legend_item(
                    colors,
                    series.color.map_or_else(
                        || palette(colors, index),
                        |color| accessible_color(colors, color),
                    ),
                    series.label.clone(),
                )
            }));
        let hit_areas = div()
            .absolute()
            .inset_0()
            .flex()
            .when(horizontal, |el| el.flex_col())
            .children(labels.iter().enumerate().map(|(index, label)| {
                let summary = category_summary(
                    label,
                    index,
                    &self.series,
                    format,
                    secondary.map(|(series, format, _)| (series, format)),
                );
                div().flex_1().min_w_0().min_h_0().child(
                    el_tooltip()
                        .id(("chart-value", index))
                        .content(summary.clone())
                        .child(
                            div()
                                .id(("chart-point", index))
                                .size_full()
                                .aria_label(summary),
                        ),
                )
            }));
        let plot = div()
            .relative()
            .when(secondary_domain.is_some(), |plot| {
                plot.debug_selector(|| "native-chart-combined-plot".into())
            })
            .h(px(height))
            .w_full()
            .min_w_0()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        paint_cartesian(window, bounds, domain, secondary_domain, &self, colors)
                    },
                )
                .size_full(),
            )
            .child(hit_areas);
        let axis_label = |text: SharedString| {
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(tokens::font_size::EXTRA_SMALL))
                .text_color(colors.text_regular)
                .child(text)
        };
        let chart = if horizontal {
            div()
                .w_full()
                .flex()
                .gap(px(6.))
                .child(div().flex().flex_col().w(px(100.)).h(px(height)).children(
                    labels.iter().map(|label| {
                        div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .items_center()
                            .overflow_hidden()
                            .child(axis_label(label.clone()))
                    }),
                ))
                .child(div().flex_1().min_w_0().child(plot))
        } else {
            // Reserve half a label above and below the grid so the label
            // centers, including both endpoints, match the painted ticks.
            let tick_height = px(16.);
            let axis = |(low, high, norm): Domain, format: ValueFormatter, right: bool| {
                div()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .h(px(height) + tick_height)
                    .children((0..=4).map(|tick| {
                        let value = (high - (high - low) * f64::from(tick) / 4.) * norm;
                        axis_label(format(value.clamp(-f64::MAX, f64::MAX)).into())
                            .h(tick_height)
                            .line_height(tick_height)
                            .when(right, |label| {
                                label.debug_selector(move || format!("native-chart-secondary-tick-{tick}"))
                            })
                    }))
            };
            let max_labels = 7;
            let stride = labels.len().div_ceil(max_labels).max(1);
            div()
                .w_full()
                .flex()
                .gap(px(6.))
                .child(axis(domain, format, false))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .pt(tick_height / 2.)
                        .child(plot)
                        .child(div().flex().children(labels.into_iter().enumerate().map(
                            |(index, label)| {
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_center()
                                    .children((index % stride == 0).then(|| axis_label(label)))
                            },
                        ))),
                )
                .children(secondary_axis.map(|(format, domain)| {
                    axis(domain, format, true).debug_selector(|| "native-chart-secondary-axis".into())
                }))
        };
        root.child(chart).children(legend.then_some(key))
    }
}

fn category_summary(
    label: &str,
    index: usize,
    series: &[ChartSeries],
    format: ValueFormatter,
    secondary: Option<(&ChartSeries, ValueFormatter)>,
) -> String {
    let mut summary = label.to_owned();
    let values = series.iter().map(|series| (series, format)).chain(secondary);
    for (series, format) in values {
        if let Some(value) = series.value(index) {
            summary.push_str(" · ");
            summary.push_str(&series.label);
            summary.push_str(": ");
            summary.push_str(&format(value));
        }
    }
    summary
}

fn legend_item(
    colors: SemanticColors,
    color: Hsla,
    text: impl Into<SharedString>,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(tokens::font_size::EXTRA_SMALL))
        .text_color(colors.text_regular)
        .child(div().size(px(8.)).rounded_sm().bg(color))
        .child(text.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_stacks_include_both_baselines_and_exclude_unlabelled_values() {
        let input = [
            ChartSeries::new("A", [3., -2., 900.]),
            ChartSeries::new("B", [2., -1.]),
        ];
        let (low, high, norm) = normalized_domain(&input, 2, true).unwrap();
        assert_eq!(norm, 3.);
        assert!((low * norm + 3.).abs() < 1e-10);
        assert!((high * norm - 5.).abs() < 1e-10);
        assert_eq!(normalized_domain(&input, 0, false), None);
    }

    #[test]
    fn combined_plot_keeps_counts_and_percentages_on_independent_scales() {
        let counts = [ChartSeries::new("Requests", [6000., 3000.])];
        let rates = [ChartSeries::with_gaps("Errors", [Some(2.), None, Some(100.)])];
        assert_eq!(normalized_domain(&counts, 2, false), Some((0., 1., 6000.)));
        assert_eq!(normalized_domain(&rates, 2, false), Some((0., 1., 2.)));
        assert_eq!(rates[0].value(1), None);
    }

    #[test]
    fn category_tooltip_formats_both_axes_and_omits_missing_values() {
        let counts = [ChartSeries::new("Requests", [6000., 3000.])];
        let rates = ChartSeries::with_gaps("Errors", [Some(2.5), None]);
        let count = |value| format!("{value:.0}");
        let rate = |value| format!("{value:.1}%");
        assert_eq!(
            category_summary("Mon", 0, &counts, count, Some((&rates, rate))),
            "Mon · Requests: 6000 · Errors: 2.5%"
        );
        assert_eq!(
            category_summary("Tue", 1, &counts, count, Some((&rates, rate))),
            "Tue · Requests: 3000"
        );
    }

    #[test]
    fn pie_hit_testing_matches_the_painted_sectors_and_hole() {
        let bounds = Bounds::new(point(px(50.), px(30.)), size(px(240.), px(200.)));
        let center = bounds.center();
        let slices = [(1, 0.5), (3, 0.5)];
        let hit = |x, y, hole| pie_slice_at(bounds, hole, &slices, center + point(px(x), px(y)));
        assert_eq!(hit(75., 0., 0.55), Some(1));
        assert_eq!(hit(-75., 0., 0.55), Some(3));
        assert_eq!(hit(0., -75., 0.55), Some(1));
        assert_eq!(hit(0., 0., 0.55), None);
        assert_eq!(hit(0., 0., 0.), Some(1));
        assert_eq!(hit(99., 0., 0.), None);
        assert_eq!(hit(75., 75., 0.), None);
    }

    #[test]
    fn chart_marks_keep_contrast_with_host_surface_and_transparent_overrides() {
        for (theme, surface) in [(Theme::light(), 0x141414), (Theme::dark(), 0xf8f8f8)] {
            let colors = theme.high_contrast(true).surface_color(gpui::rgb(surface)).colors();
            let mark = accessible_color(colors, Hsla { a: 0., ..colors.surface });
            assert_eq!(mark.a, 1.);
            assert!(SemanticColors::contrast_ratio(mark, colors.surface) >= 3.);
        }
    }

    #[test]
    fn nonfinite_samples_are_missing_and_pie_ratios_never_overflow() {
        let input = ChartSeries::new(
            "Values",
            [f64::NAN, -1., 0., f64::MAX, f64::MAX, f64::INFINITY],
        );
        assert_eq!(input.value(0), None);
        assert_eq!(pie_fractions(&input, 6), [(3, 0.5), (4, 0.5)]);
        assert!(pie_fractions(&input, 3).is_empty());
    }
}

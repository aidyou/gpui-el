//! Native categorical charts. Element Plus has no upstream chart component;
//! these render GPUI paths and quads using the active `gpui-el` theme.
//!
//! Line and bar plots show a pointer-following tooltip and dashed crosshair on
//! hover. Series colors default to a light/dark-aware categorical palette and
//! can be overridden with [`Chart::palette`], [`ChartSeries::color`], or the
//! axis/grid/crosshair color methods on [`Chart`].

use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, DispatchPhase, ElementId, Entity, HitboxBehavior, Hsla,
    MouseExitEvent, MouseMoveEvent, PathBuilder, Pixels, Point, RenderOnce, SharedString, Window,
    canvas, div, fill, point, prelude::*, px, rgb, size,
};

use crate::{PopupPlacement, SemanticColors, Theme, TooltipTrigger, el_tooltip, tokens};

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

/// Default light-mode series colors, based on the ECharts categorical palette.
const LIGHT_PALETTE: [u32; 10] = [
    0x5470c6, 0x91cc75, 0xfac858, 0xee6666, 0x73c0de, 0x3ba272, 0xfc8452, 0x9a60b4, 0xea7ccc,
    0x48b8d0,
];

/// Slightly brighter variants so series marks stay legible on dark surfaces.
const DARK_PALETTE: [u32; 10] = [
    0x7b93f5, 0x9edb7d, 0xf6cf66, 0xf57d7d, 0x79d0ea, 0x4fc48b, 0xf79a63, 0xb487d4, 0xf090cf,
    0x5cc7dd,
];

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
    format_is_custom: bool,
    secondary_line: Option<(ChartSeries, ValueFormatter)>,
    palette: Vec<Hsla>,
    axis_color: Option<Hsla>,
    grid_color: Option<Hsla>,
    axis_label_color: Option<Hsla>,
    crosshair_color: Option<Hsla>,
    crosshair: bool,
    tick_count: usize,
    axis_format: Option<ValueFormatter>,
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
            format: default_value_format,
            format_is_custom: false,
            secondary_line: None,
            palette: Vec::new(),
            axis_color: None,
            grid_color: None,
            axis_label_color: None,
            crosshair_color: None,
            crosshair: true,
            tick_count: 4,
            axis_format: None,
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

    /// Formats values in tooltips. When set explicitly it also formats axis
    /// ticks unless [`Chart::axis_format`] overrides them; otherwise ticks use
    /// automatic, step-based precision.
    pub fn format_value(mut self, format: fn(f64) -> String) -> Self {
        self.format = format;
        self.format_is_custom = true;
        self
    }

    /// Overrides axis tick labels without changing tooltip values. Receive the
    /// real axis value; the default formatter already rounds to the tick step.
    pub fn axis_format(mut self, format: fn(f64) -> String) -> Self {
        self.axis_format = Some(format);
        self
    }

    /// Sets the series palette for both light and dark appearances. Explicit
    /// [`ChartSeries::color`] values still take precedence. An empty palette
    /// restores the theme-aware default.
    pub fn palette(mut self, colors: impl IntoIterator<Item = impl Into<Hsla>>) -> Self {
        self.palette = colors.into_iter().map(Into::into).collect();
        self
    }

    /// Overrides the axis line and tick-mark color. Defaults to the theme border.
    pub fn axis_color(mut self, color: impl Into<Hsla>) -> Self {
        self.axis_color = Some(color.into());
        self
    }

    /// Overrides plot split-line color. Defaults to the theme light border.
    pub fn grid_color(mut self, color: impl Into<Hsla>) -> Self {
        self.grid_color = Some(color.into());
        self
    }

    /// Overrides axis label color. Defaults to the theme secondary text color.
    pub fn axis_label_color(mut self, color: impl Into<Hsla>) -> Self {
        self.axis_label_color = Some(color.into());
        self
    }

    /// Overrides the hover crosshair color. Defaults to the placeholder text
    /// color, which adapts to light and dark themes.
    pub fn crosshair_color(mut self, color: impl Into<Hsla>) -> Self {
        self.crosshair_color = Some(color.into());
        self
    }

    /// Shows the hover crosshair on line and bar charts. Enabled by default.
    pub fn crosshair(mut self, visible: bool) -> Self {
        self.crosshair = visible;
        self
    }

    /// Sets the number of intervals between value-axis ticks, from 2 to 10.
    /// The default of four produces five labels.
    pub fn tick_count(mut self, intervals: usize) -> Self {
        self.tick_count = intervals.clamp(2, 10);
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

    fn resolved_axis_formatter(&self) -> Option<ValueFormatter> {
        self.axis_format
            .or_else(|| self.format_is_custom.then_some(self.format))
    }
}

fn palette_color(colors: SemanticColors, chart: &Chart, index: usize) -> Hsla {
    let color = if chart.palette.is_empty() {
        let palette = if colors.dark {
            &DARK_PALETTE
        } else {
            &LIGHT_PALETTE
        };
        palette
            .get(index % palette.len())
            .copied()
            .map_or(colors.brand, |color| rgb(color).into())
    } else {
        chart
            .palette
            .get(index % chart.palette.len())
            .copied()
            .unwrap_or(colors.brand)
    };
    accessible_color(colors, color)
}

fn series_color(colors: SemanticColors, chart: &Chart, index: usize, series: &ChartSeries) -> Hsla {
    series.color.map_or_else(
        || palette_color(colors, chart, index),
        |color| accessible_color(colors, color),
    )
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
    let max_abs = series
        .iter()
        .flat_map(|s| s.values.iter().take(n))
        .filter_map(|value| *value)
        .map(f64::abs)
        .reduce(f64::max)?;
    if max_abs <= 0. {
        // Keep an all-zero plot on a readable 0..1 scale.
        return Some((0., 1., 1.));
    }
    let norm = max_abs.max(f64::MIN_POSITIVE);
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

fn nice_step(raw: f64) -> f64 {
    if !raw.is_finite() || raw <= 0. {
        return 1.;
    }
    let exponent = raw.log10().floor();
    let magnitude = 10f64.powf(exponent);
    if !magnitude.is_finite() || magnitude <= 0. {
        return raw;
    }
    let fraction = raw / magnitude;
    let nice = if fraction <= 1. {
        1.
    } else if fraction <= 2. {
        2.
    } else if fraction <= 2.5 {
        2.5
    } else if fraction <= 5. {
        5.
    } else {
        10.
    };
    nice * magnitude
}

fn nice_bounds(low: f64, high: f64, intervals: usize) -> (f64, f64, f64) {
    let intervals = intervals.max(1) as f64;
    let span = high - low;
    if !span.is_finite() || span <= 0. {
        let step = 1.;
        return (low, low + step, step);
    }
    let step = nice_step(span / intervals);
    if !step.is_finite() || step <= 0. {
        return (low, high, span / intervals);
    }
    let mut min = (low / step).floor() * step;
    let mut max = (high / step).ceil() * step;
    if !min.is_finite() {
        min = low;
    }
    if !max.is_finite() {
        max = high;
    }
    if max <= min {
        max = min + step;
    }
    (min, max, step)
}

fn tick_values(min: f64, max: f64, step: f64) -> Vec<f64> {
    if !step.is_finite() || step <= 0. || max <= min {
        return vec![min, max];
    }
    let mut ticks = Vec::new();
    let epsilon = step.abs() * 1e-9;
    let mut index = 0_u32;
    loop {
        let value = min + step * f64::from(index);
        if !value.is_finite() || value >= max - epsilon {
            ticks.push(max);
            break;
        }
        ticks.push(value);
        index += 1;
        if index > 32 {
            ticks.push(max);
            break;
        }
    }
    if ticks.len() < 2 {
        ticks.push(max);
    }
    ticks
}

fn decimals_for_step(step: f64) -> usize {
    if !step.is_finite() || step <= 0. {
        return 0;
    }
    for decimals in 0..=12_usize {
        let factor = 10f64.powi(decimals as i32);
        let scaled = step * factor;
        if (scaled - scaled.round()).abs() <= 1e-9 * scaled.abs() {
            return decimals;
        }
    }
    12
}

fn format_fixed(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return "—".into();
    }
    let abs = value.abs();
    if abs != 0. && (abs >= 1.0e9 || abs < 1.0e-4) {
        return format!("{value:.3e}");
    }
    let text = format!("{value:.decimals$}");
    let magnitude = text.trim_start_matches('-');
    if magnitude
        .chars()
        .all(|character| character == '0' || character == '.')
    {
        return format!("{:.decimals$}", 0.0);
    }
    text
}

fn format_axis_value(value: f64, decimals: usize, format: Option<ValueFormatter>) -> String {
    format.map_or_else(|| format_fixed(value, decimals), |format| format(value))
}

/// Compact default tooltip formatting: up to four decimals, no float noise.
fn default_value_format(value: f64) -> String {
    if !value.is_finite() {
        return "—".into();
    }
    let abs = value.abs();
    if abs != 0. && (abs >= 1.0e9 || abs < 1.0e-4) {
        return format!("{value:.4e}");
    }
    let mut text = format!("{value:.4}");
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    if text == "-0" { "0".into() } else { text }
}

#[derive(Clone, Debug)]
struct AxisScale {
    /// Axis bounds in normalized sample units, so plotting cannot overflow.
    min: f64,
    max: f64,
    norm: f64,
    /// Tick positions as real values, evenly aligned to `step`.
    ticks: Vec<f64>,
    decimals: usize,
}

impl AxisScale {
    fn new((low, high, norm): Domain, intervals: usize) -> Self {
        let raw_low = saturating_mul(low, norm);
        let raw_high = saturating_mul(high, norm);
        let (raw_min, raw_max, step) = nice_bounds(raw_low, raw_high, intervals);
        let mut min = raw_min / norm;
        let mut max = raw_max / norm;
        if !min.is_finite() {
            min = low;
        }
        if !max.is_finite() {
            max = high;
        }
        if max <= min {
            max = min + 1.;
        }
        Self {
            min,
            max,
            norm,
            ticks: tick_values(raw_min, raw_max, step),
            decimals: decimals_for_step(step),
        }
    }

    fn position(&self, value: f64) -> f32 {
        self.position_normalized(value / self.norm)
    }

    fn position_normalized(&self, value: f64) -> f32 {
        if self.max <= self.min {
            return 0.;
        }
        ((value - self.min) / (self.max - self.min)).clamp(0., 1.) as f32
    }
}

fn saturating_mul(value: f64, norm: f64) -> f64 {
    let scaled = value * norm;
    if scaled.is_finite() {
        scaled
    } else if value.is_sign_negative() {
        -f64::MAX
    } else {
        f64::MAX
    }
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
        ((f64::from(y).atan2(f64::from(x)) + std::f64::consts::FRAC_PI_2) / std::f64::consts::TAU)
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

fn dashed_segment(window: &mut Window, start: Point<Pixels>, end: Point<Pixels>, color: Hsla) {
    let dx = f32::from(end.x - start.x);
    let dy = f32::from(end.y - start.y);
    let length = dx.hypot(dy);
    if length <= 0.5 {
        return;
    }
    let (ux, uy) = (dx / length, dy / length);
    let mut path = PathBuilder::stroke(px(1.));
    let mut offset = 0.;
    while offset < length {
        let dash_end = (offset + 4.).min(length);
        path.move_to(start + point(px(ux * offset), px(uy * offset)));
        path.line_to(start + point(px(ux * dash_end), px(uy * dash_end)));
        offset += 7.;
    }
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
    scale: &AxisScale,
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
        let current = bounds.origin
            + point(
                bounds.size.width * ((i as f32 + 0.5) / n as f32),
                bounds.size.height * (1. - scale.position(value)),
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
        window.paint_quad(
            fill(
                Bounds::new(
                    current - point(marker, marker),
                    size(marker * 2., marker * 2.),
                ),
                color,
            )
            .corner_radii(marker),
        );
        previous = Some(current);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn paint_cartesian(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    scale: &AxisScale,
    secondary: Option<&AxisScale>,
    chart: &Chart,
    colors: SemanticColors,
    hover: Option<PointerHover>,
) {
    let n = chart.labels.len();
    let width = bounds.size.width;
    let height = bounds.size.height;
    if width <= px(0.) || height <= px(0.) || n == 0 {
        return;
    }
    let horizontal = matches!(
        chart.kind,
        Kind::Bar {
            horizontal: true,
            ..
        }
    );
    let axis_color = chart.axis_color.unwrap_or(colors.border);
    let grid_color = chart.grid_color.unwrap_or(colors.border_light);
    let crosshair_color = chart.crosshair_color.unwrap_or(colors.text_placeholder);
    let at = |x, y| bounds.origin + point(width * x, height * y);

    let intervals = scale.ticks.len().saturating_sub(1).max(1);
    for tick in 0..=intervals {
        let fraction = tick as f32 / intervals as f32;
        let (from, to) = if horizontal {
            (at(fraction, 0.), at(fraction, 1.))
        } else {
            (at(0., fraction), at(1., fraction))
        };
        segment(window, from, to, grid_color);
        let tick_mark = px(4.);
        let (tick_from, tick_to) = if horizontal {
            (
                at(fraction, 1.),
                at(fraction, 1.) - point(px(0.), tick_mark),
            )
        } else {
            (
                at(0., fraction),
                at(0., fraction) + point(tick_mark, px(0.)),
            )
        };
        segment(window, tick_from, tick_to, axis_color);
    }

    if scale.min < 0. && scale.max > 0. {
        let zero = 1. - scale.position_normalized(0.);
        if horizontal {
            let zero = 1. - zero;
            segment(window, at(zero, 0.), at(zero, 1.), axis_color);
        } else {
            segment(window, at(0., zero), at(1., zero), axis_color);
        }
    }

    // Left and bottom axis rules, shared by both orientations.
    segment(window, at(0., 0.), at(0., 1.), axis_color);
    segment(window, at(0., 1.), at(1., 1.), axis_color);

    match chart.kind {
        Kind::Line { smooth } => {
            for (index, series) in chart.series.iter().enumerate() {
                let color = series_color(colors, chart, index, series);
                paint_line(window, bounds, scale, (series, n, smooth), color);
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
                        .map(|value| value / scale.norm)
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
                    let min = scale.position_normalized(base.min(base + value));
                    let max = scale.position_normalized(base.max(base + value));
                    let (from, to) = if horizontal {
                        (at(min, left), at(max, right))
                    } else {
                        (at(left, 1. - max), at(right, 1. - min))
                    };
                    let color = series_color(colors, chart, j, series);
                    window.paint_quad(fill(
                        Bounds {
                            origin: from,
                            size: size(to.x - from.x, to.y - from.y),
                        },
                        color,
                    ));
                }
            }
            if let (Some(scale), Some((series, _))) = (secondary, &chart.secondary_line) {
                let color = series_color(colors, chart, chart.series.len(), series);
                paint_line(window, bounds, scale, (series, n, false), color);
            }
        }
        Kind::Pie { .. } => {}
    }

    if chart.crosshair
        && let Some(hover) = hover
        && let Some(category) = hover.index
        && category < n
    {
        if horizontal {
            let y = (category as f32 + 0.5) / n as f32;
            dashed_segment(window, at(0., y), at(1., y), crosshair_color);
            let x =
                (f32::from(hover.position.x - bounds.origin.x) / f32::from(width)).clamp(0., 1.);
            dashed_segment(window, at(x, 0.), at(x, 1.), crosshair_color);
        } else {
            let x = (category as f32 + 0.5) / n as f32;
            dashed_segment(window, at(x, 0.), at(x, 1.), crosshair_color);
            let y =
                (f32::from(hover.position.y - bounds.origin.y) / f32::from(height)).clamp(0., 1.);
            dashed_segment(window, at(0., y), at(1., y), crosshair_color);
        }

        if matches!(chart.kind, Kind::Line { .. }) {
            for (index, series) in chart.series.iter().enumerate() {
                let Some(value) = series.value(category) else {
                    continue;
                };
                let color = series_color(colors, chart, index, series);
                let position = bounds.origin
                    + point(
                        width * ((category as f32 + 0.5) / n as f32),
                        height * (1. - scale.position(value)),
                    );
                let outer = px(5.);
                window.paint_quad(
                    fill(
                        Bounds::new(position - point(outer, outer), size(outer * 2., outer * 2.)),
                        colors.surface,
                    )
                    .corner_radii(outer),
                );
                let inner = px(3.);
                window.paint_quad(
                    fill(
                        Bounds::new(position - point(inner, inner), size(inner * 2., inner * 2.)),
                        color,
                    )
                    .corner_radii(inner),
                );
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PointerHover {
    index: Option<usize>,
    position: Point<Pixels>,
}

impl Default for PointerHover {
    fn default() -> Self {
        Self {
            index: None,
            position: point(px(0.), px(0.)),
        }
    }
}

fn update_hover(hover: &Entity<PointerHover>, next: PointerHover, cx: &mut App) {
    if *hover.read(cx) == next {
        return;
    }
    hover.update(cx, |state, cx| {
        *state = next;
        cx.notify();
    });
}

fn category_at(
    bounds: Bounds<Pixels>,
    count: usize,
    position: Point<Pixels>,
    horizontal: bool,
) -> Option<usize> {
    if count == 0 || !bounds.contains(&position) {
        return None;
    }
    let size = if horizontal {
        bounds.size.height
    } else {
        bounds.size.width
    };
    let offset = if horizontal {
        position.y - bounds.origin.y
    } else {
        position.x - bounds.origin.x
    };
    let fraction = f32::from(offset) / f32::from(size);
    if !(0. ..1.).contains(&fraction) {
        return None;
    }
    let index = (fraction * count as f32).floor() as usize;
    (index < count).then_some(index)
}

fn tooltip_row(
    colors: SemanticColors,
    color: Hsla,
    name: SharedString,
    value: String,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w(px(132.))
        .child(div().size(px(8.)).rounded_sm().bg(color))
        .child(
            div()
                .text_color(colors.text_regular)
                .whitespace_nowrap()
                .child(name),
        )
        .child(
            div()
                .ml_auto()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(colors.text_primary)
                .child(value),
        )
}

fn category_tooltip_content(
    colors: SemanticColors,
    chart: &Chart,
    label: SharedString,
    index: usize,
    secondary: Option<(&ChartSeries, ValueFormatter)>,
) -> AnyElement {
    let mut content = div().flex().flex_col().gap(px(4.)).child(
        div()
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(colors.text_primary)
            .child(label),
    );
    for (series_index, series) in chart.series.iter().enumerate() {
        let Some(value) = series.value(index) else {
            continue;
        };
        content = content.child(tooltip_row(
            colors,
            series_color(colors, chart, series_index, series),
            series.label.clone(),
            (chart.format)(value),
        ));
    }
    if let Some((series, format)) = secondary
        && let Some(value) = series.value(index)
    {
        content = content.child(tooltip_row(
            colors,
            series_color(colors, chart, chart.series.len(), series),
            series.label.clone(),
            format(value),
        ));
    }
    content.into_any_element()
}

fn pie_tooltip_content(
    colors: SemanticColors,
    chart: &Chart,
    label: SharedString,
    index: usize,
    fraction: f64,
    format: ValueFormatter,
) -> AnyElement {
    let Some(series) = chart.series.first() else {
        return div().into_any_element();
    };
    let Some(value) = series.value(index) else {
        return div().into_any_element();
    };
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(colors.text_primary)
                .child(label),
        )
        .child(tooltip_row(
            colors,
            palette_color(colors, chart, index),
            series.label.clone(),
            format!("{} ({:.1}%)", format(value), fraction * 100.),
        ))
        .into_any_element()
}

impl RenderOnce for Chart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).colors();
        let labels = self.labels.clone();
        let format = self.format;
        let empty_text = self.empty_text.clone();
        let id = self.id.clone();
        let accessibility_label = self.accessibility_label.clone();
        let height = self.height;
        let legend = self.legend;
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
        if let Some(label) = accessibility_label {
            root = root.aria_label(label);
        }
        let empty = || {
            div()
                .h(px(height))
                .flex()
                .justify_center()
                .items_center()
                .child(empty_text.clone())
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
                Some(format!(
                    "{label}: {} ({:.1}%)",
                    format(value),
                    fraction * 100.
                ))
            };
            let slice_colors = slices
                .iter()
                .map(|&(index, _)| palette_color(colors, &self, index))
                .collect::<Vec<_>>();
            let key = div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .children(slices.iter().filter_map(|&(index, fraction)| {
                    Some(legend_item(
                        colors,
                        palette_color(colors, &self, index),
                        summary(index, fraction)?,
                    ))
                }));
            let hover = window.use_keyed_state(
                ElementId::NamedChild(Arc::new(id.clone()), "slice-hover".into()),
                cx,
                |_, _| PointerHover::default(),
            );
            let hovered = *hover.read(cx);
            let content = hovered.index.and_then(|active| {
                let &(index, fraction) = slices.iter().find(|&&(index, _)| index == active)?;
                Some(pie_tooltip_content(
                    colors,
                    &self,
                    labels.get(index)?.clone(),
                    index,
                    fraction,
                    format,
                ))
            });
            let paint_hover = hover.clone();
            let paint_slices = slices.clone();
            let paint_colors = slice_colors.clone();
            let plot = div()
                .id("pie-plot")
                .debug_selector(|| "native-pie-plot".into())
                .h(px(height))
                .w_full()
                .child(
                    canvas(
                        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                        move |bounds, hitbox, window, _cx| {
                            let radius = pie_radius(bounds);
                            if radius > px(0.) {
                                let center = bounds.center();
                                let mut start = -std::f64::consts::FRAC_PI_2;
                                for (&(_, fraction), color) in
                                    paint_slices.iter().zip(paint_colors.iter())
                                {
                                    let sweep = fraction * std::f64::consts::TAU;
                                    sector(
                                        window,
                                        center,
                                        radius,
                                        radius * hole,
                                        start,
                                        sweep,
                                        *color,
                                    );
                                    start += sweep;
                                }
                            }
                            let move_hover = paint_hover.clone();
                            window.on_mouse_event(
                                move |event: &MouseMoveEvent, phase, window, cx| {
                                    let active = hitbox
                                        .is_hovered(window)
                                        .then(|| {
                                            pie_slice_at(
                                                bounds,
                                                hole,
                                                &paint_slices,
                                                event.position,
                                            )
                                        })
                                        .flatten()
                                        .map(|index| PointerHover {
                                            index: Some(index),
                                            position: event.position,
                                        })
                                        .unwrap_or_default();
                                    update_hover(&move_hover, active, cx);
                                    if phase == DispatchPhase::Bubble && active.index.is_some() {
                                        cx.stop_propagation();
                                    }
                                },
                            );
                            let exit_hover = paint_hover;
                            window.on_mouse_event(move |_: &MouseExitEvent, _, _, cx| {
                                update_hover(&exit_hover, PointerHover::default(), cx);
                            });
                        },
                    )
                    .size_full(),
                );
            let mut tooltip = el_tooltip()
                .id(ElementId::NamedChild(
                    Arc::new(id.clone()),
                    "slice-tooltip".into(),
                ))
                .trigger(TooltipTrigger::Focus)
                .enterable(false)
                .visible(hovered.index.is_some())
                .placement(PopupPlacement::BottomStart)
                .offset(12.)
                .content(content.unwrap_or_else(|| div().into_any_element()));
            if let Some(position) = hovered.index.map(|_| hovered.position) {
                tooltip = tooltip.pointer_anchor(position);
            }
            return root
                .child(tooltip.child(plot))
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
        let tick_count = self.tick_count;
        let scale = AxisScale::new(domain, tick_count);
        let secondary = self.secondary_line.as_ref().and_then(|(series, format)| {
            if !matches!(
                self.kind,
                Kind::Bar {
                    horizontal: false,
                    ..
                }
            ) {
                return None;
            }
            normalized_domain(std::slice::from_ref(series), labels.len(), false)
                .map(|domain| (series, *format, AxisScale::new(domain, tick_count)))
        });
        let key = div().flex().flex_wrap().gap(px(8.)).children(
            self.series
                .iter()
                .chain(secondary.as_ref().map(|(series, _, _)| *series))
                .enumerate()
                .map(|(index, series)| {
                    legend_item(
                        colors,
                        series_color(colors, &self, index, series),
                        series.label.clone(),
                    )
                }),
        );
        let hover = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(id.clone()), "value-hover".into()),
            cx,
            |_, _| PointerHover::default(),
        );
        let hovered = *hover.read(cx);
        let content = hovered.index.and_then(|index| {
            let label = labels.get(index)?.clone();
            Some(category_tooltip_content(
                colors,
                &self,
                label,
                index,
                secondary
                    .as_ref()
                    .map(|(series, format, _)| (*series, *format)),
            ))
        });
        let axis_formatter = self.resolved_axis_formatter();
        let axis_label_color = self.axis_label_color.unwrap_or(colors.text_secondary);
        let secondary_formatter = secondary.as_ref().map(|(_, format, _)| *format);
        let secondary_scale = secondary.as_ref().map(|(_, _, scale)| scale.clone());
        let paint_scale = scale.clone();
        let paint_secondary = secondary_scale.clone();
        let paint_hover = hover.clone();
        let plot = div()
            .relative()
            .when(secondary_scale.is_some(), |plot| {
                plot.debug_selector(|| "native-chart-combined-plot".into())
            })
            .h(px(height))
            .w_full()
            .min_w_0()
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |bounds, hitbox, window, cx| {
                        paint_cartesian(
                            window,
                            bounds,
                            &paint_scale,
                            paint_secondary.as_ref(),
                            &self,
                            colors,
                            Some(*paint_hover.read(cx)).filter(|hover| hover.index.is_some()),
                        );
                        let count = self.labels.len();
                        let horizontal = matches!(
                            self.kind,
                            Kind::Bar {
                                horizontal: true,
                                ..
                            }
                        );
                        let move_hover = paint_hover.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            let active = hitbox
                                .is_hovered(window)
                                .then(|| category_at(bounds, count, event.position, horizontal))
                                .flatten()
                                .map(|index| PointerHover {
                                    index: Some(index),
                                    position: event.position,
                                })
                                .unwrap_or_default();
                            update_hover(&move_hover, active, cx);
                            if phase == DispatchPhase::Bubble && active.index.is_some() {
                                cx.stop_propagation();
                            }
                        });
                        let exit_hover = paint_hover;
                        window.on_mouse_event(move |_: &MouseExitEvent, _, _, cx| {
                            update_hover(&exit_hover, PointerHover::default(), cx);
                        });
                    },
                )
                .size_full(),
            );
        let mut tooltip = el_tooltip()
            .id(ElementId::NamedChild(
                Arc::new(id.clone()),
                "value-tooltip".into(),
            ))
            .trigger(TooltipTrigger::Focus)
            .enterable(false)
            .visible(hovered.index.is_some())
            .placement(PopupPlacement::BottomStart)
            .offset(12.)
            .content(content.unwrap_or_else(|| div().into_any_element()));
        if let Some(position) = hovered.index.map(|_| hovered.position) {
            tooltip = tooltip.pointer_anchor(position);
        }
        let plot = tooltip.child(plot);

        let axis_label = |text: SharedString| {
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(tokens::font_size::EXTRA_SMALL))
                .text_color(axis_label_color)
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
            let axis = |scale: &AxisScale, formatter: Option<ValueFormatter>, right: bool| {
                div()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .h(px(height) + tick_height)
                    .children(scale.ticks.iter().rev().enumerate().map(|(tick, value)| {
                        let text = format_axis_value(*value, scale.decimals, formatter);
                        let label = axis_label(text.into())
                            .h(tick_height)
                            .line_height(tick_height);
                        if right {
                            label.debug_selector(move || {
                                format!("native-chart-secondary-tick-{tick}")
                            })
                        } else {
                            label
                        }
                    }))
            };
            let max_labels = 7;
            let stride = labels.len().div_ceil(max_labels).max(1);
            div()
                .w_full()
                .flex()
                .gap(px(6.))
                .child(axis(&scale, axis_formatter, false))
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
                .children(secondary_scale.map(|scale| {
                    axis(&scale, secondary_formatter, true)
                        .debug_selector(|| "native-chart-secondary-axis".into())
                }))
        };
        root.child(chart).children(legend.then_some(key))
    }
}

#[cfg(test)]
fn category_summary(
    label: &str,
    index: usize,
    series: &[ChartSeries],
    format: ValueFormatter,
    secondary: Option<(&ChartSeries, ValueFormatter)>,
) -> String {
    let mut summary = label.to_owned();
    let values = series
        .iter()
        .map(|series| (series, format))
        .chain(secondary);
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
        let rates = [ChartSeries::with_gaps(
            "Errors",
            [Some(2.), None, Some(100.)],
        )];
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
    fn axis_ticks_use_nice_values_and_consistent_precision() {
        let counts = AxisScale::new((0., 1., 20.), 4);
        assert_eq!(counts.ticks, [0., 5., 10., 15., 20.]);
        assert_eq!(counts.decimals, 0);
        let labels = counts
            .ticks
            .iter()
            .map(|value| format_axis_value(*value, counts.decimals, None))
            .collect::<Vec<_>>();
        assert_eq!(labels, ["0", "5", "10", "15", "20"]);

        let rates = AxisScale::new((0., 0.58, 1.), 4);
        assert_eq!(rates.decimals, 1);
        let labels = rates
            .ticks
            .iter()
            .map(|value| format_axis_value(*value, rates.decimals, None))
            .collect::<Vec<_>>();
        assert_eq!(labels, ["0.0", "0.2", "0.4", "0.6"]);
    }

    #[test]
    fn default_tooltip_values_drop_float_noise() {
        assert_eq!(default_value_format(12.), "12");
        assert_eq!(default_value_format(12.345_678_9), "12.3457");
        assert_eq!(default_value_format(0.1 + 0.2), "0.3");
        assert_eq!(default_value_format(-0.), "0");
    }

    #[test]
    fn palettes_follow_the_theme_and_keep_explicit_overrides() {
        let chart = el_line_chart();
        let light = palette_color(Theme::light().colors(), &chart, 0);
        let dark = palette_color(Theme::dark().colors(), &chart, 0);
        assert_ne!(light, dark);

        let custom: Hsla = gpui::rgb(0xf2_4d4d).into();
        let chart = el_line_chart().palette([custom]);
        assert_eq!(palette_color(Theme::light().colors(), &chart, 0), custom);
    }

    #[test]
    fn all_zero_series_keep_a_readable_domain() {
        let input = [ChartSeries::new("Flat", [0., 0., 0.])];
        assert_eq!(normalized_domain(&input, 3, false), Some((0., 1., 1.)));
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
            let colors = theme
                .high_contrast(true)
                .surface_color(gpui::rgb(surface))
                .colors();
            let mark = accessible_color(
                colors,
                Hsla {
                    a: 0.,
                    ..colors.surface
                },
            );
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

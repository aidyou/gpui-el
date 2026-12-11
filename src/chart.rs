//! Native categorical charts. Element Plus has no upstream chart component;
//! these render GPUI paths and quads using the active `gpui-el` theme.
//!
//! Line and bar plots show a pointer-following tooltip and dashed crosshair on
//! hover. Series colors default to a light/dark-aware categorical palette and
//! can be overridden with [`Chart::palette`], [`ChartSeries::color`], or the
//! axis/grid/crosshair color methods on [`Chart`].
//!
//! Legends can sit on any side, align start/center/end, and page vertically
//! when they run out of room. Clicking a legend item toggles its series or pie
//! slice. Pies can sort by value, merge their tail into one "Other" slice, and
//! pop a slice outward with a short animation. Dense series expose a pannable
//! data zoom: bars keep a minimum bar width, while lines drop their point
//! markers and may be squeezed or stretched without a density limit.

use std::collections::HashSet;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, CursorStyle, DispatchPhase, Div, ElementId, Entity, HitboxBehavior,
    Hsla, MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, PathBuilder,
    Pixels, Point, RenderOnce, ScrollHandle, SharedString, Window, canvas, div, fill, point,
    prelude::*, px, relative, rgb, size,
};

use crate::{
    PopupPlacement, SemanticColors, Theme, TooltipTrigger, el_tooltip,
    motion::{self, MotionSpeed},
    tokens,
};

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

/// Places the legend around the plot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LegendPosition {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

/// Aligns a horizontal legend left/center/right or a vertical legend top/middle/bottom.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LegendAlign {
    Start,
    #[default]
    Center,
    End,
}

/// Orders pie slices by the order supplied by the caller or by descending value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PieSort {
    #[default]
    Data,
    Descending,
}

#[derive(Clone, Copy)]
enum Kind {
    Line { smooth: bool },
    Bar { horizontal: bool, layout: BarLayout },
    Pie { hole: f32 },
}

/// Default light-mode categorical colors for series and ranked bars.
const LIGHT_PALETTE: [u32; 20] = [
    0x5470c6, 0x91cc75, 0xfac858, 0xee6666, 0x73c0de, 0x3ba272, 0xfc8452, 0x9a60b4, 0xea7ccc,
    0x48b8d0, 0xb6a2e8, 0xd4b106, 0x6a3d9a, 0x33a02c, 0xfb9a99, 0x1f78b4, 0xff7f00, 0x8dd3c7,
    0xb15928, 0x80b1d3,
];

/// Slightly brighter variants so series and bar marks stay legible on dark surfaces.
const DARK_PALETTE: [u32; 20] = [
    0x7b93f5, 0x9edb7d, 0xf6cf66, 0xf57d7d, 0x79d0ea, 0x4fc48b, 0xf79a63, 0xb487d4, 0xf090cf,
    0x5cc7dd, 0xc9b8ff, 0xe8c84a, 0xa77bff, 0x62d65a, 0xffb3b1, 0x5aa9e6, 0xffa64d, 0xa8e6d9,
    0xd98a5f, 0xa8cff0,
];

type ValueFormatter = fn(f64) -> String;
type Domain = (f64, f64, f64);

/// Category-based native chart. Labels, values, and formatting are owned by the caller.
#[derive(IntoElement)]
pub struct Chart {
    id: ElementId,
    scrollbar_always: bool,
    kind: Kind,
    labels: Vec<SharedString>,
    series: Vec<ChartSeries>,
    height: f32,
    legend: bool,
    legend_position: LegendPosition,
    legend_align: LegendAlign,
    pie_sort: PieSort,
    pie_max_slices: Option<usize>,
    pie_other_label: SharedString,
    data_zoom: Option<bool>,
    accessibility_label: Option<SharedString>,
    empty_text: SharedString,
    format: ValueFormatter,
    format_is_custom: bool,
    secondary_line: Option<(ChartSeries, ValueFormatter)>,
    palette: Vec<Hsla>,
    bar_category_colors: bool,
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
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    fn new(id: &'static str, kind: Kind) -> Self {
        Self {
            id: id.into(),
            scrollbar_always: false,
            kind,
            labels: Vec::new(),
            series: Vec::new(),
            height: 220.,
            legend: true,
            legend_position: LegendPosition::Bottom,
            legend_align: LegendAlign::Center,
            pie_sort: PieSort::Data,
            pie_max_slices: None,
            pie_other_label: "Other".into(),
            data_zoom: None,
            accessibility_label: None,
            empty_text: "—".into(),
            format: default_value_format,
            format_is_custom: false,
            secondary_line: None,
            palette: Vec::new(),
            bar_category_colors: false,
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

    /// Shows or hides the legend entirely. Enabled by default.
    pub fn legend(mut self, visible: bool) -> Self {
        self.legend = visible;
        self
    }

    /// Places the legend above, below, left or right of the plot.
    pub fn legend_position(mut self, position: LegendPosition) -> Self {
        self.legend_position = position;
        self
    }

    /// Aligns a horizontal legend left/center/right or a vertical legend top/middle/bottom.
    pub fn legend_align(mut self, align: LegendAlign) -> Self {
        self.legend_align = align;
        self
    }

    /// Orders pie slices by descending value. Labels move with their values.
    pub fn pie_sort(mut self, sort: PieSort) -> Self {
        self.pie_sort = sort;
        self
    }

    /// Keeps the largest `max` pie slices and merges the rest into the "other"
    /// slice. The total shown is `max + 1`; zero disables the cap.
    pub fn pie_max_slices(mut self, max: usize) -> Self {
        self.pie_max_slices = (max > 0).then_some(max);
        self
    }

    /// Sets the label used by the aggregated pie slice. Defaults to "Other".
    pub fn pie_other_label(mut self, label: impl Into<SharedString>) -> Self {
        self.pie_other_label = label.into();
        self
    }

    /// Forces the horizontal data zoom on or off. By default it appears only
    /// when the series would crowd the plot. Drag the selection window to pan;
    /// drag a handle inward to zoom (bars stop at 32×, lines keep going).
    pub fn data_zoom(mut self, visible: bool) -> Self {
        self.data_zoom = Some(visible);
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

    /// Colors each bar with the palette color for its category. Only applies
    /// to single-series bar charts; multi-series charts keep series colors.
    pub fn bar_category_colors(mut self, enabled: bool) -> Self {
        self.bar_category_colors = enabled;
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

fn bar_color(
    colors: SemanticColors,
    chart: &Chart,
    series_index: usize,
    series: &ChartSeries,
    category_index: usize,
) -> Hsla {
    if chart.bar_category_colors && chart.series.len() == 1 {
        palette_color(colors, chart, category_index)
    } else {
        series_color(colors, chart, series_index, series)
    }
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

fn normalized_domain(
    series: &[ChartSeries],
    n: usize,
    stacked: bool,
    zero_baseline: bool,
) -> Option<Domain> {
    normalized_domain_for(series.iter(), n, stacked, zero_baseline)
}

fn normalized_domain_for<'a>(
    series: impl IntoIterator<Item = &'a ChartSeries>,
    n: usize,
    stacked: bool,
    zero_baseline: bool,
) -> Option<Domain> {
    let series = series.into_iter().collect::<Vec<_>>();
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
    // Lines hug their own range so the curve fills the plot; bars keep the
    // zero baseline that their lengths encode.
    let mut data_low = f64::INFINITY;
    let mut data_high = f64::NEG_INFINITY;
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
                data_low = data_low.min(value);
                data_high = data_high.max(value);
            }
        }
        low = low.min(below);
        high = high.max(above);
    }
    if stacked || zero_baseline {
        Some((low, if low == high { 1. } else { high }, norm))
    } else {
        let low = data_low.min(data_high);
        let high = data_high.max(data_low);
        if low == high {
            // A flat line centers its axis on the value.
            let pad = (low.abs() * 0.1).max(1e-6);
            Some((low - pad, high + pad, norm))
        } else {
            Some((low, high, norm))
        }
    }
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

/// The next finer step on the 1, 2, 2.5, 5 ladder.
fn finer_step(step: f64) -> f64 {
    if !step.is_finite() || step <= 0. {
        return step;
    }
    let exponent = step.log10().floor();
    let magnitude = 10f64.powf(exponent);
    if !magnitude.is_finite() || magnitude <= 0. {
        return step;
    }
    let fraction = step / magnitude;
    let finer = if fraction > 5. {
        5.
    } else if fraction > 2.5 {
        2.5
    } else if fraction > 2. {
        2.
    } else if fraction > 1. {
        1.
    } else {
        5. * 10f64.powi(exponent as i32 - 1) / magnitude
    };
    finer * magnitude
}

/// Axis bounds that stay close to the data range. `nice_bounds` snaps outward
/// from zero, which can waste a third of a plot whose values never reach zero;
/// the tight variant steps down the nice ladder until the padding shrinks,
/// while keeping the label count readable.
fn tight_bounds(low: f64, high: f64, intervals: usize) -> (f64, f64, f64) {
    let intervals = intervals.max(1) as f64;
    let span = high - low;
    if !span.is_finite() || span <= 0. {
        return nice_bounds(low, high, intervals as usize);
    }
    let mut step = nice_step(span / intervals);
    if !step.is_finite() || step <= 0. {
        return (low, high, span / intervals);
    }
    let round = |step: f64| {
        let min = (low / step).floor() * step;
        let max = (high / step).ceil() * step;
        (min, max.max(min + step))
    };
    let (mut min, mut max) = round(step);
    for _ in 0..6 {
        let next = finer_step(step);
        if !next.is_finite() || next <= 0. {
            break;
        }
        let (next_min, next_max) = round(next);
        if next_max - next_min >= max - min {
            break;
        }
        if (next_max - next_min) / next > intervals * 1.6 {
            break;
        }
        step = next;
        min = next_min;
        max = next_max;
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
        Self::build(low, high, norm, intervals, false)
    }

    /// A line axis hugs its data so the curve fills the plot height; a bar
    /// axis keeps the zero baseline its lengths encode.
    fn tight((low, high, norm): Domain, intervals: usize) -> Self {
        Self::build(low, high, norm, intervals, true)
    }

    fn build(low: f64, high: f64, norm: f64, intervals: usize, tight: bool) -> Self {
        let raw_low = saturating_mul(low, norm);
        let raw_high = saturating_mul(high, norm);
        let (raw_min, raw_max, step) = if tight {
            tight_bounds(raw_low, raw_high, intervals)
        } else {
            nice_bounds(raw_low, raw_high, intervals)
        };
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

const OTHER_SLICE: usize = usize::MAX;
const PIE_EXPLODE: f32 = 8.;

#[derive(Clone, Debug)]
struct PieEntry {
    key: usize,
    label: SharedString,
    value: f64,
}

fn pie_entries(chart: &Chart) -> Vec<PieEntry> {
    let Some(series) = chart.series.first() else {
        return Vec::new();
    };
    let mut entries = series
        .values
        .iter()
        .take(chart.labels.len())
        .enumerate()
        .filter_map(|(index, value)| {
            let value = value.filter(|value| *value > 0.)?;
            Some(PieEntry {
                key: index,
                label: chart.labels.get(index)?.clone(),
                value,
            })
        })
        .collect::<Vec<_>>();
    if let Some(max) = chart.pie_max_slices
        && entries.len() > max
    {
        let mut ranked = (0..entries.len()).collect::<Vec<_>>();
        let value = |index: usize| entries.get(index).map_or(0., |entry| entry.value);
        ranked.sort_by(|a, b| value(*b).total_cmp(&value(*a)).then_with(|| a.cmp(b)));
        let keep = ranked.into_iter().take(max).collect::<HashSet<usize>>();
        let mut kept = Vec::with_capacity(max + 1);
        let mut other = 0.;
        for (index, entry) in entries.into_iter().enumerate() {
            if keep.contains(&index) {
                kept.push(entry);
            } else {
                other += entry.value;
            }
        }
        if other > 0. {
            kept.push(PieEntry {
                key: OTHER_SLICE,
                label: chart.pie_other_label.clone(),
                value: other,
            });
        }
        entries = kept;
    }
    if chart.pie_sort == PieSort::Descending {
        entries.sort_by(|a, b| b.value.total_cmp(&a.value).then_with(|| a.key.cmp(&b.key)));
    }
    entries
}

fn pie_slices(entries: &[PieEntry]) -> Vec<(usize, f64)> {
    let max = entries.iter().map(|entry| entry.value).fold(0., f64::max);
    let sum = entries.iter().map(|entry| entry.value / max).sum::<f64>();
    if !max.is_finite() || max <= 0. || !sum.is_finite() || sum <= 0. {
        return Vec::new();
    }
    entries
        .iter()
        .map(|entry| (entry.key, (entry.value / max) / sum))
        .collect()
}

fn pie_slice_offset(turn: f64, explode: f32) -> Point<Pixels> {
    // `turn` is a fraction of a full turn, 0 on the top of the pie and
    // growing clockwise.
    let angle = turn * std::f64::consts::TAU;
    let distance = PIE_EXPLODE * explode;
    point(
        px(distance * angle.sin() as f32),
        px(-distance * angle.cos() as f32),
    )
}

fn pie_radius(bounds: Bounds<Pixels>) -> Pixels {
    bounds.size.width.min(bounds.size.height) / 2. - px(PIE_EXPLODE + 2.)
}

fn pie_empty_placeholder(colors: SemanticColors, height: f32) -> AnyElement {
    let diameter = (height * 0.55).clamp(48., 160.);
    let thickness = (diameter * 0.16).clamp(6., 20.);
    div()
        .h(px(height))
        .w_full()
        .flex()
        .justify_center()
        .items_center()
        .child(
            div()
                .debug_selector(|| "native-pie-empty".into())
                .size(px(diameter))
                .rounded_full()
                .border(px(thickness))
                .border_color(colors.border_light),
        )
        .into_any_element()
}

fn pie_slice_at(
    bounds: Bounds<Pixels>,
    hole: f32,
    slices: &[(usize, f64)],
    position: Point<Pixels>,
    expanded: Option<usize>,
    explode: f32,
) -> Option<usize> {
    let radius = f32::from(pie_radius(bounds));
    if radius <= 0. {
        return None;
    }
    let mut start = 0.;
    for &(key, fraction) in slices {
        let center = if expanded == Some(key) {
            bounds.center() + pie_slice_offset(start + fraction / 2., explode)
        } else {
            bounds.center()
        };
        let delta = position - center;
        let (x, y) = (f32::from(delta.x), f32::from(delta.y));
        let distance = x.hypot(y);
        if distance <= radius && distance >= radius * hole {
            let turn = if distance == 0. {
                0.
            } else {
                ((f64::from(y).atan2(f64::from(x)) + std::f64::consts::FRAC_PI_2)
                    / std::f64::consts::TAU)
                    .rem_euclid(1.)
            };
            if turn >= start && turn < start + fraction {
                return Some(key);
            }
        }
        start += fraction;
    }
    None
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
    let show_symbols = show_line_symbols(bounds.size.width, n);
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
        if show_symbols {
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
        }
        previous = Some(current);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// Point markers stop painting once neighbouring points would collide.
fn show_line_symbols(width: Pixels, n: usize) -> bool {
    n == 0 || f32::from(width) / n as f32 >= MIN_SYMBOL_SPACING
}

#[allow(clippy::too_many_arguments)]
fn paint_cartesian(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    scale: &AxisScale,
    secondary: Option<&AxisScale>,
    chart: &Chart,
    colors: SemanticColors,
    hover: Option<PointerHover>,
    hidden: &HashSet<usize>,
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
                if hidden.contains(&index) {
                    continue;
                }
                let color = series_color(colors, chart, index, series);
                paint_line(window, bounds, scale, (series, n, smooth), color);
            }
        }
        Kind::Bar { layout, .. } => {
            let visible = chart
                .series
                .iter()
                .enumerate()
                .filter(|(index, _)| !hidden.contains(index))
                .collect::<Vec<_>>();
            let k = if layout == BarLayout::Stacked {
                1
            } else {
                visible.len().max(1)
            } as f32;
            let thickness = 0.72 / n as f32 / k;
            let zero_x = scale.position_normalized(0.);
            let zero_y = 1. - zero_x;
            for i in 0..n {
                let (mut upper, mut lower) = (0., 0.);
                for &(series_index, series) in &visible {
                    let Some(value) = series.value(i).map(|value| value / scale.norm) else {
                        continue;
                    };
                    let left = (i as f32 + 0.14) / n as f32
                        + if layout == BarLayout::Grouped {
                            visible
                                .iter()
                                .position(|(index, _)| *index == series_index)
                                .unwrap_or(0) as f32
                                * thickness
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
                    let color = bar_color(colors, chart, series_index, series, i);
                    if value == 0. {
                        // A zero bar still needs a visible baseline segment;
                        // otherwise an all-zero series disappears entirely.
                        let line = px(2.);
                        let bounds = if horizontal {
                            let x = at(zero_x, left).x - line * 0.5;
                            Bounds::new(
                                point(x, at(zero_x, left).y),
                                size(line, at(zero_x, right).y - at(zero_x, left).y),
                            )
                        } else {
                            let y = at(left, zero_y).y - line * 0.5;
                            Bounds::new(
                                point(at(left, zero_y).x, y),
                                size(at(right, zero_y).x - at(left, zero_y).x, line),
                            )
                        };
                        window.paint_quad(fill(bounds, color));
                        continue;
                    }
                    let base = if layout == BarLayout::Grouped {
                        0.
                    } else {
                        let stack = if value > 0. { &mut upper } else { &mut lower };
                        let base = *stack;
                        *stack += value;
                        base
                    };
                    let min = scale.position_normalized(base.min(base + value));
                    let max = scale.position_normalized(base.max(base + value));
                    let (from, to) = if horizontal {
                        (at(min, left), at(max, right))
                    } else {
                        (at(left, 1. - max), at(right, 1. - min))
                    };
                    window.paint_quad(fill(
                        Bounds {
                            origin: from,
                            size: size(to.x - from.x, to.y - from.y),
                        },
                        color,
                    ));
                }
            }
            if let (Some(scale), Some((series, _))) = (secondary, &chart.secondary_line)
                && !hidden.contains(&chart.series.len())
            {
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
                if hidden.contains(&index) {
                    continue;
                }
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

struct ChartInteraction {
    hidden_series: HashSet<usize>,
    hidden_slices: HashSet<usize>,
    legend_page: usize,
    pie_focus: Option<usize>,
    pie_open: bool,
    pie_explode_from: f32,
    pie_explode_started: f64,
    scroll: ScrollHandle,
    zoom: f32,
    pending_scroll: Option<f32>,
    /// An in-progress data-zoom drag: the grabbed window edge or handle.
    zoom_drag: Option<ZoomDrag>,
    /// The slider part under the pointer; drives the hover cursor.
    zoom_hover: Option<ZoomRegion>,
}

/// Which part of the data-zoom slider a pointer drag is moving.
#[derive(Clone, Copy, Debug)]
enum ZoomDrag {
    /// Dragging the selection window; `grab` is the pointer offset from the
    /// window's left edge where the press started.
    Window { grab: f32 },
    /// Dragging the right handle; the window's left edge stays anchored.
    RightHandle,
    /// Dragging the left handle; the window's right edge stays anchored.
    LeftHandle,
}

impl Default for ChartInteraction {
    fn default() -> Self {
        Self {
            hidden_series: HashSet::new(),
            hidden_slices: HashSet::new(),
            legend_page: 0,
            pie_focus: None,
            pie_open: false,
            pie_explode_from: 0.,
            pie_explode_started: 0.,
            scroll: ScrollHandle::new(),
            zoom: 1.,
            pending_scroll: None,
            zoom_drag: None,
            zoom_hover: None,
        }
    }
}

fn pie_explode_progress(
    focus: Option<usize>,
    open: bool,
    from: f32,
    started: f64,
    now: f64,
    reduced: bool,
    speed: MotionSpeed,
) -> f32 {
    let target = if open { 1. } else { 0. };
    if focus.is_none() || reduced {
        return target;
    }
    let duration = speed.scale(0.2);
    if duration <= 0. {
        return target;
    }
    let t = ((now - started) / duration).clamp(0., 1.) as f32;
    from + (target - from) * motion::element_plus(t)
}

fn activate_pie_slice(
    state: &mut ChartInteraction,
    key: usize,
    now: f64,
    reduced: bool,
    speed: MotionSpeed,
) {
    let explode = pie_explode_progress(
        state.pie_focus,
        state.pie_open,
        state.pie_explode_from,
        state.pie_explode_started,
        now,
        reduced,
        speed,
    );
    let same = state.pie_focus == Some(key);
    let open = if same { !state.pie_open } else { true };
    let from = if same { explode } else { 0. };
    state.pie_focus = Some(key);
    state.pie_open = open;
    state.pie_explode_from = if reduced {
        if open { 1. } else { 0. }
    } else {
        from
    };
    state.pie_explode_started = now;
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
    hidden: &HashSet<usize>,
) -> AnyElement {
    let mut content = div().flex().flex_col().gap(px(4.)).child(
        div()
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(colors.text_primary)
            .child(label),
    );
    for (series_index, series) in chart.series.iter().enumerate() {
        if hidden.contains(&series_index) {
            continue;
        }
        let Some(value) = series.value(index) else {
            continue;
        };
        content = content.child(tooltip_row(
            colors,
            bar_color(colors, chart, series_index, series, index),
            series.label.clone(),
            (chart.format)(value),
        ));
    }
    if let Some((series, format)) = secondary
        && !hidden.contains(&chart.series.len())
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

fn pie_entry_color(colors: SemanticColors, chart: &Chart, key: usize) -> Hsla {
    if key == OTHER_SLICE {
        colors.text_secondary
    } else {
        palette_color(colors, chart, key)
    }
}

fn pie_tooltip_content(
    colors: SemanticColors,
    chart: &Chart,
    entry: &PieEntry,
    fraction: f64,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w(px(132.))
        .child(
            div()
                .size(px(8.))
                .rounded_full()
                .bg(pie_entry_color(colors, chart, entry.key)),
        )
        .child(
            div()
                .text_color(colors.text_regular)
                .whitespace_nowrap()
                .child(entry.label.clone()),
        )
        .child(
            div()
                .ml_auto()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(colors.text_primary)
                .child(format!(
                    "{} ({:.1}%)",
                    (chart.format)(entry.value),
                    fraction * 100.
                )),
        )
        .into_any_element()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LegendMarker {
    Square,
    Circle,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LegendToggle {
    Series,
    Slice,
}

#[derive(Clone)]
struct LegendEntrySpec {
    color: Hsla,
    label: SharedString,
    active: bool,
    index: usize,
}

fn legend_toggle(state: &mut ChartInteraction, target: LegendToggle, index: usize) {
    let hidden = match target {
        LegendToggle::Series => &mut state.hidden_series,
        LegendToggle::Slice => &mut state.hidden_slices,
    };
    if !hidden.remove(&index) {
        hidden.insert(index);
        if target == LegendToggle::Slice && state.pie_focus == Some(index) {
            state.pie_focus = None;
            state.pie_open = false;
            state.pie_explode_from = 0.;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn legend_arrow(
    interaction: Entity<ChartInteraction>,
    id: ElementId,
    color: Hsla,
    label: &'static str,
    up: bool,
    enabled: bool,
    pages: usize,
    page: usize,
) -> impl IntoElement {
    let interaction = interaction;
    let aria = if up {
        "Previous legend items"
    } else {
        "Next legend items"
    };
    div()
        .id(id)
        .debug_selector(move || {
            if up {
                "native-chart-legend-page-up".into()
            } else {
                "native-chart-legend-page-down".into()
            }
        })
        .w_full()
        .h(px(14.))
        .flex()
        .justify_center()
        .items_center()
        .role(gpui::Role::Button)
        .aria_label(aria)
        .text_size(px(tokens::font_size::EXTRA_SMALL))
        .text_color(color)
        .when(!enabled, |el| el.opacity(0.3))
        .when(enabled, |el| el.cursor_pointer())
        .child(label)
        .on_click(move |_, _, cx| {
            if !enabled {
                return;
            }
            interaction.update(cx, |state, cx| {
                state.legend_page = if up {
                    page.saturating_sub(1)
                } else {
                    (page + 1).min(pages.saturating_sub(1))
                };
                cx.notify();
            });
        })
}

#[allow(clippy::too_many_arguments)]
fn legend_panel(
    interaction: Entity<ChartInteraction>,
    id: &ElementId,
    colors: SemanticColors,
    entries: &[LegendEntrySpec],
    toggle: LegendToggle,
    marker: LegendMarker,
    position: LegendPosition,
    align: LegendAlign,
    height: f32,
    page: usize,
) -> Div {
    let item = |entry: &LegendEntrySpec, vertical: bool| {
        let interaction = interaction.clone();
        let index = entry.index;
        div()
            .id(ElementId::NamedChild(
                Arc::new(id.clone()),
                format!("legend-{index}").into(),
            ))
            .flex()
            .items_center()
            .gap(px(5.))
            .role(gpui::Role::Button)
            .cursor_pointer()
            .when(vertical, |el| el.w_full())
            .text_size(px(tokens::font_size::EXTRA_SMALL))
            .text_color(colors.text_regular)
            .when(!entry.active, |el| el.opacity(0.35))
            .child(
                div()
                    .size(px(8.))
                    .bg(entry.color)
                    .when(marker == LegendMarker::Circle, |el| el.rounded_full())
                    .when(marker == LegendMarker::Square, |el| el.rounded_sm()),
            )
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .when(vertical, |el| el.flex_1())
                    .child(entry.label.clone()),
            )
            .on_click(move |_, _, cx| {
                interaction.update(cx, |state, cx| {
                    legend_toggle(state, toggle, index);
                    cx.notify();
                });
            })
    };
    if matches!(position, LegendPosition::Top | LegendPosition::Bottom) {
        let mut panel = div().w_full().flex().flex_wrap().gap(px(8.));
        panel = match align {
            LegendAlign::Start => panel.justify_start(),
            LegendAlign::Center => panel.justify_center(),
            LegendAlign::End => panel.justify_end(),
        };
        return panel.children(entries.iter().map(|entry| item(entry, false)));
    }

    let rows = (((height - 32.) / 22.).floor() as usize).max(1);
    // Side legends page by whole rows; horizontal legends wrap instead.
    let pages = entries.len().div_ceil(rows).max(1);
    let page = page.min(pages.saturating_sub(1));
    let start = page * rows;
    let end = entries.len().min(start + rows);
    let shown = entries.get(start..end).unwrap_or(&[]);
    let paginated = entries.len() > rows;
    let mut panel = div()
        .w(px(136.))
        .h(px(height))
        .flex()
        .flex_col()
        .items_start()
        .gap(px(4.));
    panel = match align {
        LegendAlign::Start => panel.justify_start(),
        LegendAlign::Center => panel.justify_center(),
        LegendAlign::End => panel.justify_end(),
    };
    if paginated {
        panel = panel.child(legend_arrow(
            interaction.clone(),
            ElementId::NamedChild(Arc::new(id.clone()), "legend-page-up".into()),
            colors.text_secondary,
            "▲",
            true,
            page > 0,
            pages,
            page,
        ));
    }
    panel = panel.children(shown.iter().map(|entry| item(entry, true)));
    if paginated {
        panel = panel.child(legend_arrow(
            interaction,
            ElementId::NamedChild(Arc::new(id.clone()), "legend-page-down".into()),
            colors.text_secondary,
            "▼",
            false,
            page + 1 < pages,
            pages,
            page,
        ));
    }
    panel
}

fn place_legend(
    root: gpui::Stateful<Div>,
    chart: impl IntoElement,
    legend: Option<Div>,
    position: LegendPosition,
) -> AnyElement {
    let chart = chart.into_any_element();
    let Some(legend) = legend else {
        return root.child(chart).into_any_element();
    };
    match position {
        LegendPosition::Top => root.child(legend).child(chart).into_any_element(),
        LegendPosition::Bottom => root.child(chart).child(legend).into_any_element(),
        LegendPosition::Left => root
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .child(legend)
                    .child(div().flex_1().min_w_0().child(chart)),
            )
            .into_any_element(),
        LegendPosition::Right => root
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .child(div().flex_1().min_w_0().child(chart))
                    .child(legend),
            )
            .into_any_element(),
    }
}

/// A bar never paints narrower than this; the slot adds the inter-bar gap.
const MIN_BAR_WIDTH: f32 = 2.;
const BAR_SLOT_FACTOR: f32 = 0.72 * 0.92;
/// A line chart shows its data zoom once points get closer than this.
const MIN_POINT_WIDTH: f32 = 2.;
/// Point markers vanish once neighbouring points are closer than this.
const MIN_SYMBOL_SPACING: f32 = 8.;
/// Gap kept on both sides of a category label when choosing its slot.
const X_LABEL_GAP: f32 = 16.;
/// More labels than this make a category axis noisy even on wide cards.
const MAX_X_LABELS: usize = 8;

fn x_label_text_width(label: &str) -> f32 {
    label
        .chars()
        .map(|ch| if ch.is_ascii() { 7. } else { 12. })
        .sum()
}

/// Picks the number of category labels that can keep their natural text width
/// at the measured plot width. Returns at least two labels while there are
/// multiple categories, so an axis never collapses to a single date.
fn x_label_budget(width: f32, labels: &[SharedString]) -> usize {
    let count = labels.len();
    if count <= 1 {
        return count;
    }
    let widest = labels
        .iter()
        .map(|label| x_label_text_width(label))
        .fold(0., f32::max);
    let slot = (widest + X_LABEL_GAP).max(48.);
    ((width.max(0.) / slot).floor() as usize)
        .clamp(2, MAX_X_LABELS)
        .min(count)
}

/// Distributes the label budget over category centers. Keeping the indices at
/// slot centers makes each flex label line up with the category it names.
fn x_label_indices(count: usize, budget: usize) -> Vec<usize> {
    if count == 0 || budget == 0 {
        return Vec::new();
    }
    if budget >= count {
        return (0..count).collect();
    }
    let mut indices = Vec::with_capacity(budget);
    for slot in 0..budget {
        let index = ((2 * slot + 1) * count) / (2 * budget);
        if indices.last().copied() != Some(index) {
            indices.push(index.min(count - 1));
        }
    }
    indices
}

/// Base content width for the data zoom. Bars need at least 2px per bar plus
/// their slot gap, so their base is the whole series. Lines have no lower
/// bound: points are drawn without markers once they crowd, so the base is a
/// single viewport and zooming only widens it. Without an explicit `data_zoom`
/// setting the zoom appears exactly when the natural content would overflow
/// `viewport`.
fn dense_plot_width(chart: &Chart, n: usize, viewport: f32) -> Option<f32> {
    if n == 0 {
        return None;
    }
    let viewport = viewport.max(1.);
    let (base, auto) = match chart.kind {
        Kind::Bar {
            horizontal: false,
            layout,
            ..
        } => {
            let k = if matches!(layout, BarLayout::Stacked) {
                1
            } else {
                chart.series.len().max(1)
            };
            let content = (n as f32 * k as f32 * MIN_BAR_WIDTH / BAR_SLOT_FACTOR).ceil();
            (content, content > viewport)
        }
        Kind::Line { .. } => (viewport, n as f32 * MIN_POINT_WIDTH > viewport),
        _ => return None,
    };
    let visible = chart.data_zoom.unwrap_or(auto);
    // An explicit request keeps the slider usable even when everything fits.
    visible.then(|| base.max(viewport))
}

#[cfg(test)]
fn bar_pixel_width(content_width: f32, n: usize, k: usize) -> f32 {
    content_width * BAR_SLOT_FACTOR / (n.max(1) as f32 * k.max(1) as f32)
}

fn set_data_zoom(scroll: &ScrollHandle, bounds: Bounds<Pixels>, x: Pixels) -> bool {
    let viewport = bounds.size.width;
    let max = scroll.max_offset().x;
    let content = viewport + max;
    if max <= px(0.) || content <= px(0.) || viewport <= px(0.) {
        return false;
    }
    let fraction = (f32::from(x - bounds.origin.x) / f32::from(viewport)).clamp(0., 1.);
    let offset = (content * fraction - viewport / 2.).clamp(px(0.), max);
    scroll.set_offset(point(-offset, scroll.offset().y));
    true
}

/// Moves the selection window so its left edge sits at `left` track pixels.
fn drag_data_window(scroll: &ScrollHandle, bounds: Bounds<Pixels>, left: f32) -> bool {
    let viewport = f32::from(bounds.size.width);
    let max = f32::from(scroll.max_offset().x);
    if max <= 0. || viewport <= 0. {
        return false;
    }
    let content = viewport + max;
    let thumb = zoom_thumb_width(viewport, content);
    let range = (viewport - thumb).max(0.);
    let offset = (left / range * max).clamp(0., max);
    scroll.set_offset(point(-px(offset), scroll.offset().y));
    true
}

const MAX_DATA_ZOOM: f32 = 32.;

/// Widest zoom the slider may reach. Bars stop at a fixed multiple because a
/// bar narrower than a pixel stops reading as a bar; a line can be drawn at
/// any density once its markers are dropped, so it is never capped.
fn zoom_limit(kind: &Kind) -> f32 {
    match kind {
        Kind::Line { .. } => f32::INFINITY,
        _ => MAX_DATA_ZOOM,
    }
}

/// The selection window's on-screen width: exactly the visible fraction of the
/// scrollable content, so the drag mapping stays proportional. The window maps
/// to the data range `[f_left*V, f_right*V]` on the track, matching ECharts.
fn zoom_thumb_width(viewport: f32, content: f32) -> f32 {
    if content <= 0. || viewport <= 0. {
        return viewport.max(0.);
    }
    let floor = 4_f32.min(viewport);
    (viewport * viewport / content).clamp(floor, viewport)
}

/// The data zoom's width budget: 1x content plus the widest allowed zoom.
#[derive(Clone, Copy, Debug)]
struct ZoomBounds {
    base: f32,
    limit: f32,
}

/// Resizes the window while one edge follows the pointer and the opposite edge
/// stays anchored at its data fraction, then stores the zoom and target offset.
fn drag_data_handle(
    interaction: &Entity<ChartInteraction>,
    scroll: &ScrollHandle,
    bounds: Bounds<Pixels>,
    zoom: ZoomBounds,
    x: Pixels,
    drag: ZoomDrag,
    cx: &mut App,
) {
    let viewport = f32::from(bounds.size.width);
    if viewport <= 0. || zoom.base <= 0. {
        return;
    }
    let max = f32::from(scroll.max_offset().x);
    let content = viewport + max;
    let slider = ZoomSlider::from_scroll(scroll, bounds);
    let pointer = f32::from(x - bounds.origin.x);
    // `span` is the window width the pointer asks for; `anchor` is the data
    // fraction of the edge that must not move.
    let (span, anchor) = match drag {
        ZoomDrag::RightHandle => ((pointer - slider.left).max(1.), slider.left / viewport),
        ZoomDrag::LeftHandle => {
            let right = slider.left + slider.thumb;
            ((right - pointer).max(1.), pointer / viewport)
        }
        ZoomDrag::Window { .. } => return,
    };
    let new_zoom = (content * slider.thumb / span / zoom.base).clamp(1., zoom.limit.max(1.));
    let new_content = zoom.base * new_zoom;
    let target = (anchor * new_content).clamp(0., (new_content - viewport).max(0.));
    interaction.update(cx, |state, cx| {
        state.zoom = new_zoom;
        state.pending_scroll = Some(target);
        cx.notify();
    });
}

/// The data-zoom slider geometry shared by painting and hit testing.
struct ZoomSlider {
    left: f32,
    thumb: f32,
}

impl ZoomSlider {
    fn from_scroll(scroll: &ScrollHandle, bounds: Bounds<Pixels>) -> Self {
        let viewport = f32::from(bounds.size.width);
        let max = f32::from(scroll.max_offset().x);
        let content = viewport + max;
        let thumb = zoom_thumb_width(viewport, content);
        let left = if max > 0. {
            f32::from(-scroll.offset().x) / max * (viewport - thumb)
        } else {
            0.
        };
        Self { left, thumb }
    }

    /// The pointer offset from the track's left edge.
    fn local(&self, bounds: Bounds<Pixels>, x: Pixels) -> f32 {
        f32::from(x - bounds.origin.x)
    }

    /// Which slider part the pointer is over. Handles win near the edges; when
    /// the window is narrower than the hit padding the closer edge wins.
    fn region(&self, bounds: Bounds<Pixels>, x: Pixels) -> ZoomRegion {
        let local = self.local(bounds, x);
        const HANDLE_HIT: f32 = 6.;
        let left_distance = (local - self.left).abs();
        let right_distance = (local - (self.left + self.thumb)).abs();
        if left_distance <= HANDLE_HIT && left_distance <= right_distance {
            ZoomRegion::LeftHandle
        } else if right_distance <= HANDLE_HIT {
            ZoomRegion::RightHandle
        } else if local >= self.left && local <= self.left + self.thumb {
            ZoomRegion::Window
        } else {
            ZoomRegion::Track
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ZoomRegion {
    Track,
    Window,
    LeftHandle,
    RightHandle,
}

const ZOOM_SLIDER_HEIGHT: f32 = 20.;
const ZOOM_HANDLE_WIDTH: f32 = 8.;

fn data_zoom(
    interaction: Entity<ChartInteraction>,
    id: ElementId,
    scroll: ScrollHandle,
    colors: SemanticColors,
    zoom: ZoomBounds,
    preview: Vec<f32>,
) -> impl IntoElement {
    let canvas_interaction = interaction.clone();
    div()
        .id(ElementId::NamedChild(Arc::new(id), "data-zoom".into()))
        .debug_selector(|| "native-chart-data-zoom".into())
        .w_full()
        .mt(px(2.))
        .cursor_pointer()
        .role(gpui::Role::Slider)
        .aria_label("Data zoom")
        .child(
            canvas(
                |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                move |bounds, hitbox, window, cx| {
                    let pending = canvas_interaction.read(cx).pending_scroll;
                    if let Some(target) = pending {
                        let max = f32::from(scroll.max_offset().x);
                        if max > 0. {
                            let target = target.clamp(0., max);
                            scroll.set_offset(point(-px(target), scroll.offset().y));
                            canvas_interaction.update(cx, |state, _| {
                                state.pending_scroll = None;
                            });
                            window.refresh();
                        }
                    }
                    let slider = ZoomSlider::from_scroll(&scroll, bounds);
                    let hover = canvas_interaction.read(cx).zoom_hover;
                    let cursor = match hover {
                        Some(ZoomRegion::LeftHandle | ZoomRegion::RightHandle) => {
                            CursorStyle::ResizeLeftRight
                        }
                        Some(ZoomRegion::Window) => CursorStyle::OpenHand,
                        _ => CursorStyle::PointingHand,
                    };
                    window.set_cursor_style(cursor, &hitbox);
                    let track_radius = px(tokens::radius::SMALL);
                    let width = f32::from(bounds.size.width);
                    let height = f32::from(bounds.size.height);
                    // ECharts-style track with the series envelope painted as
                    // a faint area shadow behind the selection window.
                    window.paint_quad(fill(bounds, colors.border_light).corner_radii(track_radius));
                    if preview.len() > 1 && width > 0. {
                        let mut path = PathBuilder::fill();
                        path.move_to(bounds.origin + point(px(0.), px(height)));
                        let buckets = (width / 2.).ceil().max(1.) as usize;
                        let count = preview.len();
                        for bucket in 0..buckets {
                            let start = bucket * count / buckets;
                            let end = ((bucket + 1) * count / buckets).max(start + 1).min(count);
                            let value = preview
                                .get(start..end)
                                .map(|chunk| chunk.iter().copied().fold(0., f32::max))
                                .unwrap_or(0.);
                            let x = (bucket as f32 + 0.5) * width / buckets as f32;
                            path.line_to(bounds.origin + point(px(x), px(height * (1. - value))));
                        }
                        path.line_to(bounds.origin + point(px(width), px(height)));
                        path.close();
                        if let Ok(path) = path.build() {
                            window.paint_path(path, colors.text_secondary.opacity(0.28));
                        }
                    }
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                bounds.origin + point(px(slider.left), px(0.)),
                                size(px(slider.thumb), bounds.size.height),
                            ),
                            colors.brand.opacity(0.22),
                        )
                        .corner_radii(track_radius),
                    );
                    // ECharts handles: a light grip with a brand border and
                    // shadow lines, riding the window's edges. Inset at the
                    // track ends so a full-width window still shows both.
                    for edge in [slider.left, slider.left + slider.thumb] {
                        let edge = edge.clamp(
                            ZOOM_HANDLE_WIDTH / 2.,
                            (width - ZOOM_HANDLE_WIDTH / 2.).max(ZOOM_HANDLE_WIDTH / 2.),
                        );
                        let grip = Bounds::new(
                            bounds.origin + point(px(edge - ZOOM_HANDLE_WIDTH / 2.), px(0.)),
                            size(px(ZOOM_HANDLE_WIDTH), bounds.size.height),
                        );
                        window
                            .paint_quad(fill(grip, colors.brand.opacity(0.6)).corner_radii(px(2.)));
                        window.paint_quad(
                            fill(
                                Bounds::new(
                                    grip.origin + point(px(1.), px(1.)),
                                    size(px(ZOOM_HANDLE_WIDTH - 2.), bounds.size.height - px(2.)),
                                ),
                                colors.surface,
                            )
                            .corner_radii(px(1.)),
                        );
                        for offset in [-1.5, 1.5] {
                            window.paint_quad(fill(
                                Bounds::new(
                                    grip.center() + point(px(offset), px(-4.)),
                                    size(px(1.), px(8.)),
                                ),
                                colors.text_secondary.opacity(0.6),
                            ));
                        }
                    }

                    let down_interaction = canvas_interaction.clone();
                    let down_scroll = scroll.clone();
                    let down_hitbox = hitbox.clone();
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        if event.button != MouseButton::Left || !down_hitbox.is_hovered(window) {
                            return;
                        }
                        let slider = ZoomSlider::from_scroll(&down_scroll, bounds);
                        let drag = match slider.region(bounds, event.position.x) {
                            ZoomRegion::LeftHandle => ZoomDrag::LeftHandle,
                            ZoomRegion::RightHandle => ZoomDrag::RightHandle,
                            ZoomRegion::Window => ZoomDrag::Window {
                                grab: slider.local(bounds, event.position.x) - slider.left,
                            },
                            ZoomRegion::Track => {
                                // Jump so the click centers the window, then
                                // keep dragging it from there.
                                if set_data_zoom(&down_scroll, bounds, event.position.x) {
                                    window.refresh();
                                }
                                ZoomDrag::Window {
                                    grab: slider.thumb / 2.,
                                }
                            }
                        };
                        down_interaction.update(cx, |state, cx| {
                            state.zoom_drag = Some(drag);
                            cx.notify();
                        });
                        if phase == DispatchPhase::Bubble {
                            cx.stop_propagation();
                        }
                    });
                    let move_interaction = canvas_interaction.clone();
                    let move_scroll = scroll.clone();
                    let cursor_scroll = scroll.clone();
                    let cursor_hitbox = hitbox.clone();
                    let cursor_interaction = canvas_interaction.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, _, window, cx| {
                        // Handles resize left/right, the window pans, and the
                        // empty track jumps; paint applies the hover cursor.
                        let cursor_slider = ZoomSlider::from_scroll(&cursor_scroll, bounds);
                        let region = cursor_hitbox
                            .is_hovered(window)
                            .then(|| cursor_slider.region(bounds, event.position.x));
                        let changed = cursor_interaction.update(cx, |state, _| {
                            let changed = state.zoom_hover != region;
                            state.zoom_hover = region;
                            changed
                        });
                        if changed {
                            window.refresh();
                        }
                        if event.pressed_button != Some(MouseButton::Left) {
                            return;
                        }
                        let Some(drag) = move_interaction.read(cx).zoom_drag else {
                            return;
                        };
                        match drag {
                            ZoomDrag::Window { grab } => {
                                let left = f32::from(event.position.x - bounds.origin.x) - grab;
                                if drag_data_window(&move_scroll, bounds, left) {
                                    window.refresh();
                                }
                            }
                            ZoomDrag::LeftHandle | ZoomDrag::RightHandle => {
                                drag_data_handle(
                                    &move_interaction,
                                    &move_scroll,
                                    bounds,
                                    zoom,
                                    event.position.x,
                                    drag,
                                    cx,
                                );
                            }
                        }
                    });
                    let up_interaction = canvas_interaction.clone();
                    window.on_mouse_event(move |event: &MouseUpEvent, _, window, cx| {
                        if event.button != MouseButton::Left {
                            return;
                        }
                        if up_interaction.read(cx).zoom_drag.is_some() {
                            up_interaction.update(cx, |state, cx| {
                                state.zoom_drag = None;
                                cx.notify();
                            });
                            window.refresh();
                        }
                    });
                },
            )
            .h(px(ZOOM_SLIDER_HEIGHT))
            .w_full(),
        )
}

impl RenderOnce for Chart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).colors();
        let labels = self.labels.clone();
        let empty_text = self.empty_text.clone();
        let id = self.id.clone();
        let accessibility_label = self.accessibility_label.clone();
        let height = self.height;
        let scrollbar_always = self.scrollbar_always;
        let legend = self.legend;
        let legend_position = self.legend_position;
        let legend_align = self.legend_align;
        let selector = match self.kind {
            Kind::Line { .. } => "native-line-chart",
            Kind::Bar { .. } => "native-bar-chart",
            Kind::Pie { .. } => "native-pie-chart",
        };
        let interaction = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(id.clone()), "interaction".into()),
            cx,
            |_, _| ChartInteraction::default(),
        );
        let (hidden_series, hidden_slices, legend_page, scroll, zoom) = {
            let state = interaction.read(cx);
            (
                state.hidden_series.clone(),
                state.hidden_slices.clone(),
                state.legend_page,
                state.scroll.clone(),
                state.zoom,
            )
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
                .debug_selector(|| "native-chart-empty".into())
                .h(px(height))
                .w_full()
                .flex()
                .justify_center()
                .items_center()
                .text_size(px(tokens::font_size::EXTRA_SMALL))
                .text_color(colors.text_placeholder)
                .child(empty_text.clone())
        };

        if let Kind::Pie { hole } = self.kind {
            let entries = pie_entries(&self);
            let legend_entries = entries
                .iter()
                .map(|entry| LegendEntrySpec {
                    color: pie_entry_color(colors, &self, entry.key),
                    label: entry.label.clone(),
                    active: !hidden_slices.contains(&entry.key),
                    index: entry.key,
                })
                .collect::<Vec<_>>();
            let legend = (legend && !legend_entries.is_empty()).then(|| {
                legend_panel(
                    interaction.clone(),
                    &id,
                    colors,
                    &legend_entries,
                    LegendToggle::Slice,
                    LegendMarker::Circle,
                    legend_position,
                    legend_align,
                    height,
                    legend_page,
                )
            });
            let visible = entries
                .into_iter()
                .filter(|entry| !hidden_slices.contains(&entry.key))
                .collect::<Vec<_>>();
            if visible.is_empty() {
                return place_legend(
                    root,
                    pie_empty_placeholder(colors, height),
                    legend,
                    legend_position,
                );
            }
            let slices = pie_slices(&visible);
            let slice_colors = visible
                .iter()
                .map(|entry| pie_entry_color(colors, &self, entry.key))
                .collect::<Vec<_>>();
            let hover = window.use_keyed_state(
                ElementId::NamedChild(Arc::new(id.clone()), "slice-hover".into()),
                cx,
                |_, _| PointerHover::default(),
            );
            let hovered = *hover.read(cx);
            let content = hovered.index.and_then(|active| {
                let fraction = slices
                    .iter()
                    .find(|(key, _)| *key == active)
                    .map(|(_, fraction)| *fraction)?;
                let entry = visible.iter().find(|entry| entry.key == active)?;
                Some(pie_tooltip_content(colors, &self, entry, fraction))
            });
            let paint_hover = hover.clone();
            let paint_slices = slices.clone();
            let paint_colors = slice_colors.clone();
            let paint_interaction = interaction.clone();
            let prepaint_interaction = interaction.clone();
            let pie_exploded = {
                let state = interaction.read(cx);
                let explode = pie_explode_progress(
                    state.pie_focus,
                    state.pie_open,
                    state.pie_explode_from,
                    state.pie_explode_started,
                    motion::elapsed(),
                    Theme::motion_reduced(cx),
                    Theme::current(cx).motion_speed,
                );
                explode > 0.5
            };
            let plot = div()
                .id("pie-plot")
                .debug_selector(|| "native-pie-plot".into())
                .when(interaction.read(cx).pie_open, |el| {
                    el.debug_selector(|| "native-pie-open".into())
                })
                .when(pie_exploded, |el| {
                    el.debug_selector(|| "native-pie-exploded".into())
                })
                .cursor_pointer()
                .h(px(height))
                .w_full()
                .child(
                    canvas(
                        move |bounds, window, cx| {
                            let now = motion::elapsed();
                            let reduced = Theme::motion_reduced(cx);
                            let speed = Theme::current(cx).motion_speed;
                            let state = prepaint_interaction.read(cx);
                            let explode = pie_explode_progress(
                                state.pie_focus,
                                state.pie_open,
                                state.pie_explode_from,
                                state.pie_explode_started,
                                now,
                                reduced,
                                speed,
                            );
                            if !reduced
                                && (explode - if state.pie_open { 1. } else { 0. }).abs() > 0.001
                            {
                                window.request_animation_frame();
                            }
                            window.insert_hitbox(bounds, HitboxBehavior::Normal)
                        },
                        move |bounds, hitbox, window, cx| {
                            let now = motion::elapsed();
                            let reduced = Theme::motion_reduced(cx);
                            let speed = Theme::current(cx).motion_speed;
                            let (focus, explode) = {
                                let state = paint_interaction.read(cx);
                                let mutate = pie_explode_progress(
                                    state.pie_focus,
                                    state.pie_open,
                                    state.pie_explode_from,
                                    state.pie_explode_started,
                                    now,
                                    reduced,
                                    speed,
                                );
                                let focus = state.pie_focus.filter(|key| {
                                    paint_slices.iter().any(|(slice, _)| slice == key)
                                });
                                (focus, mutate)
                            };
                            let radius = pie_radius(bounds);
                            if radius > px(0.) {
                                let mut start = -std::f64::consts::FRAC_PI_2;
                                for (&(key, fraction), color) in
                                    paint_slices.iter().zip(paint_colors.iter())
                                {
                                    let sweep = fraction * std::f64::consts::TAU;
                                    let center = if focus == Some(key) {
                                        bounds.center()
                                            + pie_slice_offset(
                                                (start + std::f64::consts::FRAC_PI_2 + sweep / 2.)
                                                    / std::f64::consts::TAU,
                                                explode,
                                            )
                                    } else {
                                        bounds.center()
                                    };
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
                            let move_hitbox = hitbox.clone();
                            let move_slices = paint_slices.clone();
                            let move_interaction = paint_interaction.clone();
                            window.on_mouse_event(
                                move |event: &MouseMoveEvent, phase, window, cx| {
                                    let now = motion::elapsed();
                                    let reduced = Theme::motion_reduced(cx);
                                    let speed = Theme::current(cx).motion_speed;
                                    let (focus, explode) = {
                                        let state = move_interaction.read(cx);
                                        let explode = pie_explode_progress(
                                            state.pie_focus,
                                            state.pie_open,
                                            state.pie_explode_from,
                                            state.pie_explode_started,
                                            now,
                                            reduced,
                                            speed,
                                        );
                                        let focus = state.pie_focus.filter(|key| {
                                            move_slices.iter().any(|(slice, _)| slice == key)
                                        });
                                        (focus, explode)
                                    };
                                    let active = move_hitbox
                                        .is_hovered(window)
                                        .then(|| {
                                            pie_slice_at(
                                                bounds,
                                                hole,
                                                &move_slices,
                                                event.position,
                                                focus,
                                                explode,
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
                            let click_slices = paint_slices;
                            let click_interaction = paint_interaction;
                            let click_hitbox = hitbox;
                            window.on_mouse_event(
                                move |event: &MouseDownEvent, phase, window, cx| {
                                    // MouseDown is delivered in both capture and
                                    // bubble phases; toggle the slice only once.
                                    if phase != DispatchPhase::Capture
                                        || event.button != MouseButton::Left
                                        || !click_hitbox.contains(&event.position)
                                    {
                                        return;
                                    }
                                    let now = motion::elapsed();
                                    let reduced = Theme::motion_reduced(cx);
                                    let speed = Theme::current(cx).motion_speed;
                                    let (focus, explode) = {
                                        let state = click_interaction.read(cx);
                                        let explode = pie_explode_progress(
                                            state.pie_focus,
                                            state.pie_open,
                                            state.pie_explode_from,
                                            state.pie_explode_started,
                                            now,
                                            reduced,
                                            speed,
                                        );
                                        let focus = state.pie_focus.filter(|key| {
                                            click_slices.iter().any(|(slice, _)| slice == key)
                                        });
                                        (focus, explode)
                                    };
                                    let Some(key) = pie_slice_at(
                                        bounds,
                                        hole,
                                        &click_slices,
                                        event.position,
                                        focus,
                                        explode,
                                    ) else {
                                        return;
                                    };
                                    click_interaction.update(cx, |state, cx| {
                                        activate_pie_slice(state, key, now, reduced, speed);
                                        cx.notify();
                                    });
                                    window.refresh();
                                    cx.stop_propagation();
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
            return place_legend(root, tooltip.child(plot), legend, legend_position);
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
        let mut legend_entries = self
            .series
            .iter()
            .enumerate()
            .map(|(index, series)| LegendEntrySpec {
                color: series_color(colors, &self, index, series),
                label: series.label.clone(),
                active: !hidden_series.contains(&index),
                index,
            })
            .collect::<Vec<_>>();
        if let Some((series, _)) = &self.secondary_line {
            let index = self.series.len();
            legend_entries.push(LegendEntrySpec {
                color: series_color(colors, &self, index, series),
                label: series.label.clone(),
                active: !hidden_series.contains(&index),
                index,
            });
        }
        let legend = (legend && !legend_entries.is_empty()).then(|| {
            legend_panel(
                interaction.clone(),
                &id,
                colors,
                &legend_entries,
                LegendToggle::Series,
                LegendMarker::Square,
                legend_position,
                legend_align,
                height,
                legend_page,
            )
        });
        let domain = normalized_domain_for(
            self.series
                .iter()
                .enumerate()
                .filter(|(index, _)| !hidden_series.contains(index))
                .map(|(_, series)| series),
            labels.len(),
            stacked,
            matches!(self.kind, Kind::Bar { .. }),
        );
        let Some(domain) = domain else {
            return place_legend(root, empty(), legend, legend_position);
        };
        let tick_count = self.tick_count;
        let scale = if matches!(self.kind, Kind::Line { .. }) {
            AxisScale::tight(domain, tick_count)
        } else {
            AxisScale::new(domain, tick_count)
        };
        let secondary = self
            .secondary_line
            .as_ref()
            .filter(|_| !hidden_series.contains(&self.series.len()))
            .and_then(|(series, format)| {
                if !matches!(
                    self.kind,
                    Kind::Bar {
                        horizontal: false,
                        ..
                    }
                ) {
                    return None;
                }
                normalized_domain(std::slice::from_ref(series), labels.len(), false, true)
                    .map(|domain| (series, *format, AxisScale::new(domain, tick_count)))
            });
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
                &hidden_series,
            ))
        });
        let axis_formatter = self.resolved_axis_formatter();
        let axis_label_color = self.axis_label_color.unwrap_or(colors.text_secondary);
        let label_count = labels.len();
        let x_label_measure = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(id.clone()), "x-label-width".into()),
            cx,
            |_, _| 0_f32,
        );
        let measured_label_width = *x_label_measure.read(cx);
        let x_label_width = if measured_label_width > 0. {
            measured_label_width
        } else {
            f32::from(window.viewport_size().width)
        };
        let dense_width = dense_plot_width(&self, label_count, x_label_width);
        // Upper envelope of the visible series for the slider's data shadow.
        let zoom_preview = if dense_width.is_some() {
            let mut envelope = vec![0_f32; label_count];
            for (index, series) in self.series.iter().enumerate() {
                if hidden_series.contains(&index) {
                    continue;
                }
                for (slot, point_index) in envelope.iter_mut().zip(0..label_count) {
                    if let Some(value) = series.value(point_index) {
                        *slot = slot.max(scale.position(value));
                    }
                }
            }
            envelope
        } else {
            Vec::new()
        };
        let secondary_formatter = secondary.as_ref().map(|(_, format, _)| *format);
        let secondary_scale = secondary.as_ref().map(|(_, _, scale)| scale.clone());
        let paint_scale = scale.clone();
        let paint_secondary = secondary_scale.clone();
        let paint_hover = hover.clone();
        let paint_hidden = hidden_series.clone();
        let dense = dense_width.is_some();
        let base_width = dense_width.unwrap_or(0.);
        let zoom_bounds = ZoomBounds {
            base: base_width,
            limit: zoom_limit(&self.kind),
        };
        // The slider is carved out of the requested height so the chart keeps
        // its footprint whether or not the data zoom is present.
        let plot_height = if dense {
            (height - ZOOM_SLIDER_HEIGHT - 2.).max(24.)
        } else {
            height
        };
        let plot = div()
            .relative()
            .when(secondary_scale.is_some(), |plot| {
                plot.debug_selector(|| "native-chart-combined-plot".into())
            })
            .h(px(plot_height))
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
                            &paint_hidden,
                        );
                        let move_hover = paint_hover.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            let active = hitbox
                                .is_hovered(window)
                                .then(|| {
                                    category_at(bounds, label_count, event.position, horizontal)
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
                    .h(px(plot_height) + tick_height)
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
            let content_width = base_width * zoom;
            let label_budget = x_label_budget(x_label_width, &labels);
            let visible_labels = x_label_indices(labels.len(), label_budget);
            let x_labels = if dense {
                let slot = content_width / labels.len() as f32;
                let stride = (72. / slot).ceil().max(1.) as usize;
                div()
                    .relative()
                    .w(px(content_width))
                    .h(tick_height)
                    .overflow_hidden()
                    .children(
                        labels
                            .iter()
                            .enumerate()
                            .filter(|(index, _)| index % stride == 0)
                            .map(|(index, label)| {
                                div()
                                    .absolute()
                                    .top(px(0.))
                                    .left(px(index as f32 * slot))
                                    .w(px(slot * stride as f32))
                                    .text_center()
                                    .child(axis_label(label.clone()))
                            }),
                    )
            } else {
                div()
                    .debug_selector(move || format!("native-chart-x-labels-{label_budget}"))
                    .relative()
                    .w_full()
                    .h(tick_height)
                    .flex()
                    .children(visible_labels.into_iter().filter_map(|index| {
                        let label = labels.get(index)?.clone();
                        Some(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_center()
                                .debug_selector(move || format!("native-chart-x-label-{index}"))
                                .child(axis_label(label)),
                        )
                    }))
            };
            let mut scroller = div()
                .id(ElementId::NamedChild(
                    Arc::new(id.clone()),
                    "zoom-viewport".into(),
                ))
                .overflow_x_scroll()
                .track_scroll(&scroll);
            if dense {
                scroller = scroller.on_scroll(move |_, window, _| window.refresh());
            }
            let content = div()
                .debug_selector(|| "native-chart-zoom-content".into())
                .flex()
                .flex_col()
                .child(plot)
                .child(x_labels);
            let content = if dense {
                content.w(px(content_width)).min_w(relative(1.))
            } else {
                content.w_full()
            };
            let scroller = scroller.child(content);
            // The x area is the plot's viewport: measuring it keeps the data
            // zoom base equal to the space the chart actually gets instead of
            // the whole window.
            let measure = x_label_measure.clone();
            let owner = window.current_view();
            let x_area = div()
                .relative()
                .flex_1()
                .min_w_0()
                .pt(tick_height / 2.)
                .child(
                    canvas(
                        move |bounds, window, cx| {
                            let width = f32::from(bounds.size.width);
                            let stored = *measure.read(cx);
                            if width > 0. && (width - stored).abs() > 1. {
                                measure.update(cx, |value, _| *value = width);
                                // The width drives both the label budget and the
                                // data zoom base, so any change re-renders.
                                cx.notify(owner);
                                window.refresh();
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
                .child(
                    crate::el_scrollbar()
                        .id((id.clone(), "zoom-scrollbar"))
                        .axis(gpui::Axis::Horizontal)
                        .always(scrollbar_always)
                        .decorate(scroller, scroll.clone()),
                )
                .when(dense, |el| {
                    el.child(data_zoom(
                        interaction.clone(),
                        id.clone(),
                        scroll.clone(),
                        colors,
                        zoom_bounds,
                        zoom_preview.clone(),
                    ))
                });
            div()
                .w_full()
                .flex()
                .gap(px(6.))
                .child(axis(&scale, axis_formatter, false))
                .child(x_area)
                .children(secondary_scale.map(|scale| {
                    axis(&scale, secondary_formatter, true)
                        .debug_selector(|| "native-chart-secondary-axis".into())
                }))
        };
        place_legend(root, chart, legend, legend_position)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_stacks_include_both_baselines_and_exclude_unlabelled_values() {
        let input = [
            ChartSeries::new("A", [3., -2., 900.]),
            ChartSeries::new("B", [2., -1.]),
        ];
        let (low, high, norm) = normalized_domain(&input, 2, true, true).unwrap();
        assert_eq!(norm, 3.);
        assert!((low * norm + 3.).abs() < 1e-10);
        assert!((high * norm - 5.).abs() < 1e-10);
        assert_eq!(normalized_domain(&input, 0, false, true), None);
    }

    #[test]
    fn combined_plot_keeps_counts_and_percentages_on_independent_scales() {
        let counts = [ChartSeries::new("Requests", [6000., 3000.])];
        let rates = [ChartSeries::with_gaps(
            "Errors",
            [Some(2.), None, Some(100.)],
        )];
        assert_eq!(
            normalized_domain(&counts, 2, false, true),
            Some((0., 1., 6000.))
        );
        assert_eq!(
            normalized_domain(&rates, 2, false, true),
            Some((0., 1., 2.))
        );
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
    fn category_label_budget_follows_width_and_text_size() {
        let labels = (0..30)
            .map(|_| SharedString::from("2026-12-08"))
            .collect::<Vec<_>>();
        assert_eq!(x_label_budget(420., &labels), 4);
        assert_eq!(x_label_budget(860., &labels), 8);
        assert_eq!(x_label_indices(30, 6), [2, 7, 12, 17, 22, 27]);
        assert_eq!(x_label_indices(7, 8), (0..7).collect::<Vec<_>>());
        assert_eq!(x_label_indices(10, 6), [0, 2, 4, 5, 7, 9]);
    }

    #[gpui::test]
    fn chart_x_labels_thin_to_the_measured_width(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(420.)).child(
                    el_line_chart()
                        .height(180.)
                        .legend(false)
                        .labels((0..30).map(|_| "2026-12-08"))
                        .series(ChartSeries::new("Cost", (0..30).map(f64::from))),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(size(px(900.), px(320.)));
        for _ in 0..3 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        assert!(
            view.debug_bounds("native-chart-x-labels-4").is_some(),
            "the chart must use the measured 420px width, not the 900px window"
        );
        assert!(view.debug_bounds("native-chart-x-label-3").is_some());
        assert!(view.debug_bounds("native-chart-x-label-0").is_none());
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
    fn default_palette_has_twenty_distinct_colors() {
        for colors in [Theme::light().colors(), Theme::dark().colors()] {
            let chart = el_line_chart();
            let mut seen = Vec::new();
            for index in 0..20 {
                let color = palette_color(colors, &chart, index);
                assert!(
                    !seen.contains(&color),
                    "palette color {index} is duplicated"
                );
                seen.push(color);
            }
        }
    }

    #[test]
    fn category_colors_distinguish_single_series_bars() {
        let colors = Theme::light().colors();
        let chart = el_bar_chart()
            .bar_category_colors(true)
            .labels(["A", "B"])
            .series(ChartSeries::new("", [1., 2.]));
        let series = chart.series.first().expect("series");
        assert_ne!(
            bar_color(colors, &chart, 0, series, 0),
            bar_color(colors, &chart, 0, series, 1)
        );

        let chart = el_bar_chart()
            .labels(["A", "B"])
            .series(ChartSeries::new("", [1., 2.]));
        let series = chart.series.first().expect("series");
        assert_eq!(
            bar_color(colors, &chart, 0, series, 0),
            bar_color(colors, &chart, 0, series, 1)
        );
    }

    #[test]
    fn all_zero_series_keep_a_readable_domain() {
        let input = [ChartSeries::new("Flat", [0., 0., 0.])];
        assert_eq!(
            normalized_domain(&input, 3, false, true),
            Some((0., 1., 1.))
        );
    }

    #[test]
    fn line_domains_hug_the_data_range() {
        let input = [ChartSeries::new("Requests", [45., 115.])];
        let (low, high, norm) = normalized_domain(&input, 2, false, false).unwrap();
        assert_eq!(norm, 115.);
        assert!((low * norm - 45.).abs() < 1e-10);
        assert!((high * norm - 115.).abs() < 1e-10);
        // Bars keep the zero baseline their lengths encode.
        let (low, high, _) = normalized_domain(&input, 2, false, true).unwrap();
        assert_eq!(low, 0.);
        assert!((high * norm - 115.).abs() < 1e-10);
        // A flat line centers its axis on the value instead of collapsing.
        let flat = [ChartSeries::new("Flat", [5., 5.])];
        let (low, high, norm) = normalized_domain(&flat, 2, false, false).unwrap();
        assert!(low * norm < 5. && high * norm > 5.);
    }

    #[test]
    fn dense_lines_drop_their_point_markers() {
        assert!(show_line_symbols(px(600.), 7));
        assert!(!show_line_symbols(px(600.), 10_000));
        assert!(show_line_symbols(px(80_000.), 10_000));
    }

    #[test]
    fn pie_hit_testing_matches_the_painted_sectors_and_hole() {
        let bounds = Bounds::new(point(px(50.), px(30.)), size(px(240.), px(200.)));
        let center = bounds.center();
        let slices = [(1, 0.5), (3, 0.5)];
        let hit = |x, y, hole| {
            pie_slice_at(
                bounds,
                hole,
                &slices,
                center + point(px(x), px(y)),
                None,
                0.,
            )
        };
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
        let chart = el_pie_chart()
            .labels(["0", "1", "2", "3", "4", "5"])
            .series(input.clone());
        assert_eq!(pie_slices(&pie_entries(&chart)), [(3, 0.5), (4, 0.5)]);
        let short = el_pie_chart().labels(["0", "1", "2"]).series(input);
        assert!(pie_entries(&short).is_empty());
    }

    #[test]
    fn pie_sorting_keeps_labels_attached_to_their_values() {
        let chart = el_pie_chart()
            .pie_sort(PieSort::Descending)
            .labels(["A", "B", "C"])
            .series(ChartSeries::new("", [5., 20., 10.]));
        let entries = pie_entries(&chart);
        assert_eq!(
            entries
                .iter()
                .map(|entry| (entry.label.as_ref(), entry.value))
                .collect::<Vec<_>>(),
            [("B", 20.), ("C", 10.), ("A", 5.)]
        );
        assert_eq!(
            pie_slices(&entries),
            [
                (1, 0.5714285714285714),
                (2, 0.2857142857142857),
                (0, 0.14285714285714285)
            ]
        );
    }

    #[test]
    fn pie_cap_merges_the_smallest_tail_into_other() {
        let chart = el_pie_chart()
            .pie_sort(PieSort::Descending)
            .pie_max_slices(2)
            .pie_other_label("Other")
            .labels(["A", "B", "C", "D", "E"])
            .series(ChartSeries::new("", [3., 1., 8., 4., 2.]));
        let entries = pie_entries(&chart);
        assert_eq!(
            entries
                .iter()
                .map(|entry| (entry.key, entry.label.as_ref(), entry.value))
                .collect::<Vec<_>>(),
            [(2, "C", 8.), (OTHER_SLICE, "Other", 6.), (3, "D", 4.)]
        );
    }

    #[test]
    fn dense_bars_keep_the_minimum_pixel_width() {
        let chart = el_bar_chart()
            .data_zoom(true)
            .series(ChartSeries::new("Requests", [1.]));
        let width = dense_plot_width(&chart, 10_000, 400.).unwrap();
        assert!(bar_pixel_width(width, 10_000, 1) >= MIN_BAR_WIDTH - 1e-3);
    }

    #[test]
    fn data_zoom_auto_decision_follows_the_chart_type() {
        // Bars need 2px plus their slot gap, so a 400px viewport holds ~130.
        let bars = el_bar_chart().series(ChartSeries::new("Requests", [1.]));
        assert!(dense_plot_width(&bars, 120, 400.).is_none());
        assert!(dense_plot_width(&bars, 200, 400.).is_some());
        // Lines only need point spacing, so the same viewport holds 200 points.
        let line = el_line_chart().series(ChartSeries::new("Requests", [1.]));
        assert!(dense_plot_width(&line, 200, 400.).is_none());
        assert!(dense_plot_width(&line, 300, 400.).is_some());
        // An explicit request keeps the slider even when everything fits.
        let fixed = el_line_chart()
            .data_zoom(true)
            .series(ChartSeries::new("Requests", [1.]));
        assert_eq!(dense_plot_width(&fixed, 10, 400.), Some(400.));
        assert_eq!(dense_plot_width(&line, 0, 400.), None);
        // A line's base is the viewport itself, however many points it holds:
        // the whole series fits and the window can always span the full track.
        assert_eq!(dense_plot_width(&line, 10_000, 400.), Some(400.));
        assert_eq!(zoom_limit(&Kind::Line { smooth: false }), f32::INFINITY);
        assert_eq!(
            zoom_limit(&Kind::Bar {
                horizontal: false,
                layout: BarLayout::Grouped,
            }),
            MAX_DATA_ZOOM
        );
    }

    #[test]
    fn legend_clicks_toggle_without_touching_other_series() {
        let mut state = ChartInteraction::default();
        legend_toggle(&mut state, LegendToggle::Series, 2);
        assert!(state.hidden_series.contains(&2));
        assert!(!state.hidden_series.contains(&1));
        legend_toggle(&mut state, LegendToggle::Series, 2);
        assert!(state.hidden_series.is_empty());
        legend_toggle(&mut state, LegendToggle::Slice, 2);
        assert!(state.hidden_slices.contains(&2));
        assert!(state.hidden_series.is_empty());
    }

    struct ChartHarness(fn() -> Chart);

    impl gpui::Render for ChartHarness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            (self.0)()
        }
    }

    #[gpui::test]
    fn pie_legend_paginates_when_the_side_column_runs_out_of_room(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        let (_, view) = cx.add_window_view(|_, _| {
            ChartHarness(|| {
                el_pie_chart()
                    .legend_position(LegendPosition::Right)
                    .legend_align(LegendAlign::Center)
                    .height(180.)
                    .labels((0..12).map(|index| index.to_string()))
                    .series(ChartSeries::new("", (1..=12).map(f64::from)))
            })
        });
        view.simulate_resize(size(px(520.), px(320.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("native-chart-legend-page-down").is_some());
    }

    #[gpui::test]
    fn empty_pie_renders_a_ring_placeholder(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        let (_, view) = cx.add_window_view(|_, _| {
            ChartHarness(|| {
                el_pie_chart()
                    .height(180.)
                    .labels(["A"])
                    .series(ChartSeries::new("", [0.]))
            })
        });
        view.simulate_resize(size(px(420.), px(320.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let ring = view
            .debug_bounds("native-pie-empty")
            .expect("empty pie placeholder");
        assert!(ring.size.width >= px(48.));
        assert_eq!(ring.size.width, ring.size.height);
    }

    #[gpui::test]
    fn empty_line_and_bar_charts_show_a_placeholder(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        let (_, line) = cx.add_window_view(|_, _| {
            ChartHarness(|| {
                el_line_chart()
                    .height(180.)
                    .labels(["A"])
                    .empty_text("No data")
            })
        });
        line.simulate_resize(size(px(420.), px(320.)));
        line.update(|window, cx| window.draw(cx).clear(cx));
        assert!(line.debug_bounds("native-chart-empty").is_some());

        let (_, bar) = cx.add_window_view(|_, _| {
            ChartHarness(|| {
                el_bar_chart()
                    .height(180.)
                    .labels(["A"])
                    .empty_text("No data")
            })
        });
        bar.simulate_resize(size(px(420.), px(320.)));
        bar.update(|window, cx| window.draw(cx).clear(cx));
        assert!(bar.debug_bounds("native-chart-empty").is_some());
    }

    #[gpui::test]
    fn pie_click_opens_exactly_one_slice(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme::light());
        let (_, view) = cx.add_window_view(|_, _| {
            ChartHarness(|| {
                el_pie_chart()
                    .id("pie-click")
                    .legend(false)
                    .height(180.)
                    .labels(["A", "B", "C", "D"])
                    .series(ChartSeries::new("", [1., 1., 1., 1.]))
            })
        });
        view.simulate_resize(size(px(420.), px(320.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let plot = view.debug_bounds("native-pie-plot").expect("pie plot");
        view.simulate_click(
            plot.center() + point(px(30.), px(0.)),
            gpui::Modifiers::default(),
        );
        view.update(|window, cx| {
            window.simulate_next_frame(cx);
            window.draw(cx).clear(cx);
        });
        assert!(view.debug_bounds("native-pie-open").is_some());
        std::thread::sleep(std::time::Duration::from_millis(250));
        view.update(|window, cx| {
            window.simulate_next_frame(cx);
            window.draw(cx).clear(cx);
        });
        assert!(view.debug_bounds("native-pie-exploded").is_some());
    }

    #[gpui::test]
    fn dense_line_zoom_spans_the_whole_viewport(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        let (_, view) = cx.add_window_view(|_, _| {
            ChartHarness(|| {
                el_line_chart()
                    .data_zoom(true)
                    .height(180.)
                    .labels((0..10_000).map(|index| index.to_string()))
                    .series(ChartSeries::new(
                        "Requests",
                        (0..10_000).map(|index| 20. + (index % 9) as f64),
                    ))
            })
        });
        view.simulate_resize(size(px(420.), px(320.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let content = view
            .debug_bounds("native-chart-zoom-content")
            .expect("zoom content");
        let slider = view
            .debug_bounds("native-chart-data-zoom")
            .expect("data zoom slider");
        // The whole series starts inside one viewport, so the selection window
        // already spans the full track instead of a n*2px strip of it.
        assert!(
            (f32::from(content.size.width) - f32::from(slider.size.width)).abs() <= 1.,
            "content {:?} slider {:?}",
            content.size,
            slider.size
        );
        // Dragging the right handle inward zooms past the bar ceiling.
        let viewport = f32::from(slider.size.width);
        let handle = slider.origin + point(px(viewport - 2.), slider.size.height / 2.);
        let target = slider.origin + point(px(10.), slider.size.height / 2.);
        view.simulate_mouse_down(handle, gpui::MouseButton::Left, Default::default());
        view.simulate_mouse_move(target, Some(gpui::MouseButton::Left), Default::default());
        view.simulate_mouse_up(target, gpui::MouseButton::Left, Default::default());
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let zoomed = view
            .debug_bounds("native-chart-zoom-content")
            .expect("zoom content");
        assert!(
            f32::from(zoomed.size.width) > viewport * MAX_DATA_ZOOM,
            "line zoom should not stop at {}x: {:?}",
            MAX_DATA_ZOOM,
            zoomed.size
        );
    }

    #[gpui::test]
    fn dense_bar_renders_the_data_zoom(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        let (_, view) = cx.add_window_view(|_, _| {
            ChartHarness(|| {
                el_bar_chart()
                    .data_zoom(true)
                    .height(180.)
                    .labels((0..120).map(|index| index.to_string()))
                    .series(ChartSeries::new(
                        "Requests",
                        (0..120).map(|index| 20. + (index % 9) as f64),
                    ))
            })
        });
        view.simulate_resize(size(px(420.), px(320.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let slider = view
            .debug_bounds("native-chart-data-zoom")
            .expect("data zoom slider");
        // The slider sits directly below the x-axis area and keeps the
        // ECharts height.
        let content = view
            .debug_bounds("native-chart-zoom-content")
            .expect("zoom content");
        assert!(slider.origin.y >= content.origin.y + content.size.height);
        assert_eq!(slider.size.height, px(ZOOM_SLIDER_HEIGHT));
    }

    #[gpui::test]
    fn dense_bar_handle_drag_widens_the_scrollable_plot(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        let (_, view) = cx.add_window_view(|_, _| {
            ChartHarness(|| {
                el_bar_chart()
                    .data_zoom(true)
                    .height(180.)
                    .labels((0..1_000).map(|index| index.to_string()))
                    .series(ChartSeries::new(
                        "Requests",
                        (0..1_000).map(|index| 20. + (index % 9) as f64),
                    ))
            })
        });
        view.simulate_resize(size(px(420.), px(320.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let before = view
            .debug_bounds("native-chart-zoom-content")
            .expect("zoom content");
        let slider = view
            .debug_bounds("native-chart-data-zoom")
            .expect("data zoom slider");
        // The right handle starts where the selection window ends: at the
        // thumb width, which mirrors viewport^2 / content. Grab it just inside
        // the track, since a full-width window ends exactly on the edge.
        let viewport = f32::from(slider.size.width);
        let thumb = viewport * viewport / f32::from(before.size.width);
        let handle = slider.origin + point(px(thumb - 2.), slider.size.height / 2.);
        view.simulate_mouse_down(handle, gpui::MouseButton::Left, Default::default());
        view.simulate_mouse_move(
            handle - point(px(viewport * 0.25), px(0.)),
            Some(gpui::MouseButton::Left),
            Default::default(),
        );
        view.simulate_mouse_up(
            handle - point(px(viewport * 0.25), px(0.)),
            gpui::MouseButton::Left,
            Default::default(),
        );
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let after = view
            .debug_bounds("native-chart-zoom-content")
            .expect("zoom content");
        assert!(
            after.size.width > before.size.width,
            "{before:?} -> {after:?}"
        );
        // Dragging the handle back to the right edge restores the full window.
        // The thumb is floor-clamped, so grab just inside the painted grip.
        let thumb_after = (viewport * viewport / f32::from(after.size.width)).max(4.);
        let handle_after = slider.origin + point(px(thumb_after - 1.), slider.size.height / 2.);
        let right_edge = slider.origin + point(slider.size.width, slider.size.height / 2.);
        view.simulate_mouse_down(handle_after, gpui::MouseButton::Left, Default::default());
        view.simulate_mouse_move(
            right_edge,
            Some(gpui::MouseButton::Left),
            Default::default(),
        );
        view.simulate_mouse_up(right_edge, gpui::MouseButton::Left, Default::default());
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let restored = view
            .debug_bounds("native-chart-zoom-content")
            .expect("zoom content");
        assert!((restored.size.width - before.size.width).abs() < px(0.5));
    }

    #[gpui::test]
    fn data_zoom_handle_drag_anchors_the_opposite_edge(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        let (_, view) = cx.add_window_view(|_, _| {
            ChartHarness(|| {
                el_bar_chart()
                    .data_zoom(true)
                    .height(180.)
                    .labels((0..10_000).map(|index| index.to_string()))
                    .series(ChartSeries::new(
                        "Requests",
                        (0..10_000).map(|index| 20. + (index % 9) as f64),
                    ))
            })
        });
        view.simulate_resize(size(px(420.), px(400.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let slider = view
            .debug_bounds("native-chart-data-zoom")
            .expect("data zoom slider");
        let viewport = f32::from(slider.size.width);
        // Pan to the middle so the anchored edge sits mid-content.
        let center = slider.origin + point(px(viewport / 2.), slider.size.height / 2.);
        view.simulate_click(center, gpui::Modifiers::default());
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let content = view
            .debug_bounds("native-chart-zoom-content")
            .expect("zoom content");
        let content_width = f32::from(content.size.width);
        let scroll = f32::from(slider.origin.x) - f32::from(content.origin.x);
        let anchored = scroll / content_width;
        assert!(anchored > 0.2, "pan should move mid-content: {anchored}");
        let thumb = viewport * viewport / content_width;
        let left = anchored * viewport;
        let handle = slider.origin + point(px(left + thumb), slider.size.height / 2.);
        let target = handle - point(px(3.), px(0.));
        view.simulate_mouse_down(handle, gpui::MouseButton::Left, Default::default());
        view.simulate_mouse_move(target, Some(gpui::MouseButton::Left), Default::default());
        view.simulate_mouse_up(target, gpui::MouseButton::Left, Default::default());
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let after = view
            .debug_bounds("native-chart-zoom-content")
            .expect("zoom content");
        let content_after = f32::from(after.size.width);
        assert!(content_after > content_width * 1.2);
        let scroll_after = f32::from(slider.origin.x) - f32::from(after.origin.x);
        let anchored_after = scroll_after / content_after;
        assert!(
            (anchored_after - anchored).abs() < 0.005,
            "{anchored} -> {anchored_after}"
        );
    }

    #[gpui::test]
    fn data_zoom_handle_drag_keeps_the_window_proportional(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        let (_, view) = cx.add_window_view(|_, _| {
            ChartHarness(|| {
                el_bar_chart()
                    .data_zoom(true)
                    .height(180.)
                    .labels((0..10_000).map(|index| index.to_string()))
                    .series(ChartSeries::new(
                        "Requests",
                        (0..10_000).map(|index| 20. + (index % 9) as f64),
                    ))
            })
        });
        view.simulate_resize(size(px(420.), px(400.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let slider = view
            .debug_bounds("native-chart-data-zoom")
            .expect("data zoom slider");
        let viewport = f32::from(slider.size.width);
        let before = view
            .debug_bounds("native-chart-zoom-content")
            .expect("zoom content");
        let content_before = f32::from(before.size.width);
        let thumb_before = viewport * viewport / content_before;
        // Tiny windows must stay proportional rather than snapped to a bigger
        // minimum: that clamp broke handle drags.
        assert!(thumb_before < viewport * 0.05, "{thumb_before}");
        let handle = slider.origin + point(px(thumb_before), slider.size.height / 2.);
        let target = handle - point(px(2.), px(0.));
        view.simulate_mouse_down(handle, gpui::MouseButton::Left, Default::default());
        view.simulate_mouse_move(target, Some(gpui::MouseButton::Left), Default::default());
        view.simulate_mouse_up(target, gpui::MouseButton::Left, Default::default());
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let after = view
            .debug_bounds("native-chart-zoom-content")
            .expect("zoom content");
        let content_after = f32::from(after.size.width);
        assert!(
            content_after > content_before * 1.5,
            "{content_before} -> {content_after}"
        );
        // The window spans exactly what the pointer dragged: 2px narrower.
        let thumb_after = viewport * viewport / content_after;
        assert!(
            (thumb_after - (thumb_before - 2.)).abs() < 0.3,
            "{thumb_before} -> {thumb_after}"
        );
        // The anchored left edge kept the content at its start.
        assert!(
            (f32::from(after.origin.x) - f32::from(before.origin.x)).abs() < 0.5,
            "{before:?} -> {after:?}"
        );
    }

    #[test]
    fn data_zoom_slider_regions_prioritize_handles() {
        let slider = ZoomSlider {
            left: 100.,
            thumb: 200.,
        };
        let bounds: Bounds<Pixels> = Bounds::new(point(px(0.), px(0.)), size(px(600.), px(20.)));
        assert_eq!(slider.region(bounds, px(100.)), ZoomRegion::LeftHandle);
        assert_eq!(slider.region(bounds, px(300.)), ZoomRegion::RightHandle);
        assert_eq!(slider.region(bounds, px(200.)), ZoomRegion::Window);
        assert_eq!(slider.region(bounds, px(50.)), ZoomRegion::Track);
        assert_eq!(slider.region(bounds, px(400.)), ZoomRegion::Track);
        // The handle hit padding reaches past the window edges.
        assert_eq!(slider.region(bounds, px(95.)), ZoomRegion::LeftHandle);
        assert_eq!(slider.region(bounds, px(305.)), ZoomRegion::RightHandle);
    }

    #[test]
    fn pie_slice_offsets_follow_the_sector_center() {
        for (turn, dx, dy) in [
            (0., 0., -8.),
            (0.25, 8., 0.),
            (0.5, 0., 8.),
            (0.75, -8., 0.),
        ] {
            let offset = pie_slice_offset(turn, 1.);
            assert!((f32::from(offset.x) - dx).abs() < 0.01);
            assert!((f32::from(offset.y) - dy).abs() < 0.01);
        }
    }

    #[test]
    fn pie_activation_toggles_once_and_keeps_the_interrupted_progress() {
        let mut state = ChartInteraction::default();
        activate_pie_slice(&mut state, 3, 0., false, MotionSpeed::Normal);
        assert_eq!(state.pie_focus, Some(3));
        assert!(state.pie_open);
        assert_eq!(state.pie_explode_from, 0.);

        activate_pie_slice(&mut state, 3, 0.1, false, MotionSpeed::Normal);
        assert!(!state.pie_open);
        assert!(state.pie_explode_from > 0.);

        activate_pie_slice(&mut state, 3, 0.2, false, MotionSpeed::Normal);
        assert!(state.pie_open);
        assert!(state.pie_explode_from < 1.);
    }

    #[test]
    fn pie_explosion_eases_between_closed_and_open() {
        let start = pie_explode_progress(Some(1), true, 0., 0., 0., false, MotionSpeed::Normal);
        let middle = pie_explode_progress(Some(1), true, 0., 0., 0.1, false, MotionSpeed::Normal);
        let end = pie_explode_progress(Some(1), true, 0., 0., 1., false, MotionSpeed::Normal);
        assert_eq!(start, 0.);
        assert!(middle > 0. && middle < 1.);
        assert_eq!(end, 1.);
        assert_eq!(
            pie_explode_progress(None, false, 0.7, 0., 0., false, MotionSpeed::Normal),
            0.
        );
        assert_eq!(
            pie_explode_progress(Some(1), true, 0., 0., 0., true, MotionSpeed::Normal),
            1.
        );
    }
}

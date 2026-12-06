use gpui::{Context, ParentElement};
use gpui_el::{BarLayout, ChartSeries, Space, el_bar_chart, el_line_chart, el_pie_chart};

use crate::{Gallery, copy::Copy, demo::stack};

impl Gallery {
    pub(crate) fn charts(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        stack(16.)
            .child(self.section(cx, "chart-line", &s.chart_line, || {
                "el_line_chart().smooth(true).labels([\"1\", \"2\", \"3\"])\n    .series(ChartSeries::new(\"A\", [12., 20., 17.]));".into()
            }, el_line_chart().id("chart-trend").smooth(true).labels(["1", "2", "3"])
                .accessibility_label(s.chart_line.as_str()).series(ChartSeries::new("A", [12., 20., 17.]))))
            .child(self.section(cx, "chart-bar", &s.chart_bar, || {
                "el_bar_chart().bar_layout(BarLayout::Stacked).labels([\"1\", \"2\"])\n    .series(ChartSeries::new(\"A\", [12., 8.]))\n    .series(ChartSeries::new(\"B\", [5., 11.]))\n    .secondary_line(ChartSeries::new(\"C\", [4., 2.]), |v| format!(\"{v:.0}%\"));".into()
            }, el_bar_chart().id("chart-columns").bar_layout(BarLayout::Stacked).labels(["1", "2"])
                .accessibility_label(s.chart_bar.as_str())
                .series(ChartSeries::new("A", [12., 8.]))
                .series(ChartSeries::new("B", [5., 11.]))
                .secondary_line(ChartSeries::new("C", [4., 2.]), |v| format!("{v:.0}%"))))
            .child(self.section(cx, "chart-pie", &s.chart_pie, || {
                "el_pie_chart().inner_radius(0.55).labels([\"A\", \"B\", \"C\"])\n    .series(ChartSeries::new(\"\", [22., 12., 6.]));".into()
            }, el_pie_chart().id("chart-proportions").inner_radius(0.55).labels(["A", "B", "C"])
                .accessibility_label(s.chart_pie.as_str()).series(ChartSeries::new("", [22., 12., 6.]))))
    }
}

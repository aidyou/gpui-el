use std::sync::OnceLock;

use gpui::{Context, ParentElement, SharedString};
use gpui_el::{
    BarLayout, ChartSeries, LegendAlign, LegendPosition, PieSort, Space, el_bar_chart,
    el_line_chart, el_pie_chart,
};

use crate::{Gallery, copy::Copy, demo::stack};

struct DenseSeries {
    labels: Vec<SharedString>,
    values: Vec<f64>,
}

fn dense_series() -> &'static DenseSeries {
    static DATA: OnceLock<DenseSeries> = OnceLock::new();
    DATA.get_or_init(|| {
        let labels = (0..10_000)
            .map(|index| SharedString::from(index.to_string()))
            .collect();
        let values = (0..10_000)
            .map(|index| {
                let wave = (index as f64 * 0.017).sin() * 35.;
                let noise = ((index * 37) % 101) as f64 * 0.6;
                (80. + wave + noise).max(1.)
            })
            .collect();
        DenseSeries { labels, values }
    })
}

impl Gallery {
    pub(crate) fn charts(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let dense = dense_series();
        stack(16.)
            .child(self.section(cx, "chart-line", &s.chart_line, || {
                "el_line_chart().smooth(true)\n    .legend_position(LegendPosition::Top)\n    .legend_align(LegendAlign::End)\n    .labels([\"Mon\", \"Tue\", \"Wed\", \"Thu\", \"Fri\", \"Sat\", \"Sun\"])\n    .series(ChartSeries::new(\"Visits\", [820., 932., 901., 934., 1290., 1330., 1320.]))\n    .series(ChartSeries::new(\"Orders\", [320., 432., 501., 534., 690., 730., 620.]));".into()
            }, el_line_chart().id("chart-trend").smooth(true)
                .legend_position(LegendPosition::Top)
                .legend_align(LegendAlign::End)
                .labels(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"])
                .accessibility_label(s.chart_line.as_str())
                .series(ChartSeries::new("Visits", [820., 932., 901., 934., 1290., 1330., 1320.]))
                .series(ChartSeries::new("Orders", [320., 432., 501., 534., 690., 730., 620.]))))
            .child(self.section(cx, "chart-bar", &s.chart_bar, || {
                "el_bar_chart().bar_layout(BarLayout::Stacked)\n    .legend_position(LegendPosition::Left)\n    .legend_align(LegendAlign::Center)\n    .labels([\"Q1\", \"Q2\", \"Q3\", \"Q4\"])\n    .series(ChartSeries::new(\"Online\", [120., 132., 101., 134.]))\n    .series(ChartSeries::new(\"Retail\", [220., 182., 191., 234.]))\n    .secondary_line(ChartSeries::new(\"Conversion\", [40., 22., 35., 28.]), |v| format!(\"{v:.0}%\"));".into()
            }, el_bar_chart().id("chart-columns").bar_layout(BarLayout::Stacked)
                .legend_position(LegendPosition::Left)
                .legend_align(LegendAlign::Center)
                .labels(["Q1", "Q2", "Q3", "Q4"])
                .accessibility_label(s.chart_bar.as_str())
                .series(ChartSeries::new("Online", [120., 132., 101., 134.]))
                .series(ChartSeries::new("Retail", [220., 182., 191., 234.]))
                .secondary_line(ChartSeries::new("Conversion", [40., 22., 35., 28.]), |v| {
                    format!("{v:.0}%")
                })))
            .child(self.section(cx, "chart-dense", &s.chart_dense, || {
                "el_line_chart().data_zoom(true)\n    .labels(0..10_000)\n    .series(ChartSeries::new(\"Requests\", values));".into()
            }, el_line_chart().id("chart-dense")
                .data_zoom(true)
                .height(220.)
                .labels(dense.labels.iter().cloned())
                .accessibility_label(s.chart_dense.as_str())
                .series(ChartSeries::new("Requests", dense.values.iter().copied()))))
            .child(self.section(cx, "chart-pie", &s.chart_pie, || {
                "el_pie_chart().inner_radius(0.55)\n    .legend_position(LegendPosition::Right)\n    .legend_align(LegendAlign::Center)\n    .pie_sort(PieSort::Descending)\n    .labels([\"Search\", \"Direct\", \"Email\", \"Social\"])\n    .series(ChartSeries::new(\"\", [1048., 735., 580., 484.]));".into()
            }, el_pie_chart().id("chart-proportions").inner_radius(0.55)
                .legend_position(LegendPosition::Right)
                .legend_align(LegendAlign::Center)
                .pie_sort(PieSort::Descending)
                .labels(["Search", "Direct", "Email", "Social"])
                .accessibility_label(s.chart_pie.as_str())
                .series(ChartSeries::new("", [1048., 735., 580., 484.]))))
            .child(self.section(cx, "chart-pie-other", &s.chart_pie_other, || {
                "el_pie_chart().inner_radius(0.55)\n    .legend_position(LegendPosition::Right)\n    .legend_align(LegendAlign::Center)\n    .pie_sort(PieSort::Descending)\n    .pie_max_slices(6)\n    .pie_other_label(\"Other\")\n    .labels([\"Chrome\", \"Safari\", \"Edge\", \"Firefox\", \"Opera\", \"Samsung\", \"UC\", \"QQ\", \"Baidu\", \"Sogou\", \"Quark\", \"Other\"])\n    .series(ChartSeries::new(\"\", [42., 22., 10., 8., 4., 3., 2.5, 2., 1.6, 1.2, 0.9, 0.8]));".into()
            }, el_pie_chart().id("chart-pie-other").inner_radius(0.55)
                .legend_position(LegendPosition::Right)
                .legend_align(LegendAlign::Center)
                .pie_sort(PieSort::Descending)
                .pie_max_slices(6)
                .pie_other_label(s.chart_other.as_str())
                .height(180.)
                .labels([
                    "Chrome", "Safari", "Edge", "Firefox", "Opera", "Samsung", "UC", "QQ", "Baidu",
                    "Sogou", "Quark", "Other",
                ])
                .accessibility_label(s.chart_pie_other.as_str())
                .series(ChartSeries::new(
                    "",
                    [42., 22., 10., 8., 4., 3., 2.5, 2., 1.6, 1.2, 0.9, 0.8],
                ))))
    }
}

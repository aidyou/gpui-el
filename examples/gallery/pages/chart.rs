use gpui::{Context, ParentElement};
use gpui_el::{BarLayout, ChartSeries, Space, el_bar_chart, el_line_chart, el_pie_chart};

use crate::{Gallery, copy::Copy, demo::stack};

impl Gallery {
    pub(crate) fn charts(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        stack(16.)
            .child(self.section(cx, "chart-line", &s.chart_line, || {
                "el_line_chart().smooth(true)\n    .labels([\"Mon\", \"Tue\", \"Wed\", \"Thu\", \"Fri\", \"Sat\", \"Sun\"])\n    .series(ChartSeries::new(\"Visits\", [820., 932., 901., 934., 1290., 1330., 1320.]))\n    .series(ChartSeries::new(\"Orders\", [320., 432., 501., 534., 690., 730., 620.]));".into()
            }, el_line_chart().id("chart-trend").smooth(true)
                .labels(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"])
                .accessibility_label(s.chart_line.as_str())
                .series(ChartSeries::new("Visits", [820., 932., 901., 934., 1290., 1330., 1320.]))
                .series(ChartSeries::new("Orders", [320., 432., 501., 534., 690., 730., 620.]))))
            .child(self.section(cx, "chart-bar", &s.chart_bar, || {
                "el_bar_chart().bar_layout(BarLayout::Stacked)\n    .labels([\"Q1\", \"Q2\", \"Q3\", \"Q4\"])\n    .series(ChartSeries::new(\"Online\", [120., 132., 101., 134.]))\n    .series(ChartSeries::new(\"Retail\", [220., 182., 191., 234.]))\n    .secondary_line(ChartSeries::new(\"Conversion\", [40., 22., 35., 28.]), |v| format!(\"{v:.0}%\"));".into()
            }, el_bar_chart().id("chart-columns").bar_layout(BarLayout::Stacked)
                .labels(["Q1", "Q2", "Q3", "Q4"])
                .accessibility_label(s.chart_bar.as_str())
                .series(ChartSeries::new("Online", [120., 132., 101., 134.]))
                .series(ChartSeries::new("Retail", [220., 182., 191., 234.]))
                .secondary_line(ChartSeries::new("Conversion", [40., 22., 35., 28.]), |v| {
                    format!("{v:.0}%")
                })))
            .child(self.section(cx, "chart-pie", &s.chart_pie, || {
                "el_pie_chart().inner_radius(0.55)\n    .labels([\"Search\", \"Direct\", \"Email\", \"Social\"])\n    .series(ChartSeries::new(\"\", [1048., 735., 580., 484.]));".into()
            }, el_pie_chart().id("chart-proportions").inner_radius(0.55)
                .labels(["Search", "Direct", "Email", "Social"])
                .accessibility_label(s.chart_pie.as_str())
                .series(ChartSeries::new("", [1048., 735., 580., 484.]))))
    }
}

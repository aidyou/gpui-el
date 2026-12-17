//! Element Plus Statistic.
//!
//! Displays a title and formatted numeric value with optional prefix/suffix.
//! Formatting follows the upstream string-based precision behavior: decimal
//! digits are padded or truncated, thousands are grouped, and a caller
//! formatter takes precedence.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Hsla, IntoElement, RenderOnce, SharedString, Window, div,
    prelude::*, px,
};

use crate::{Locale, Theme, tokens};

type Formatter = Rc<dyn Fn(f64) -> SharedString>;

/// Creates a Statistic with a stable call-site ID.
#[track_caller]
pub fn el_statistic(value: f64) -> Statistic {
    Statistic::new(value)
}

/// An Element Plus statistic.
#[derive(IntoElement)]
#[must_use]
pub struct Statistic {
    id: ElementId,
    value: f64,
    title: Option<SharedString>,
    title_content: Option<AnyElement>,
    prefix: Option<SharedString>,
    prefix_content: Option<AnyElement>,
    suffix: Option<SharedString>,
    suffix_content: Option<AnyElement>,
    precision: usize,
    decimal_separator: SharedString,
    group_separator: SharedString,
    formatter: Option<Formatter>,
    value_color: Option<Hsla>,
    accessibility_label: Option<SharedString>,
}

impl Statistic {
    /// Creates a statistic for `value` with a stable call-site ID.
    #[track_caller]
    pub fn new(value: f64) -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            value,
            title: None,
            title_content: None,
            prefix: None,
            prefix_content: None,
            suffix: None,
            suffix_content: None,
            precision: 0,
            decimal_separator: ".".into(),
            group_separator: ",".into(),
            formatter: None,
            value_color: None,
            accessibility_label: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self.title_content = None;
        self
    }

    pub fn title_content(mut self, title: impl IntoElement) -> Self {
        self.title_content = Some(title.into_any_element());
        self.title = None;
        self
    }

    pub fn prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.prefix = Some(prefix.into());
        self.prefix_content = None;
        self
    }

    pub fn prefix_content(mut self, prefix: impl IntoElement) -> Self {
        self.prefix_content = Some(prefix.into_any_element());
        self.prefix = None;
        self
    }

    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = Some(suffix.into());
        self.suffix_content = None;
        self
    }

    pub fn suffix_content(mut self, suffix: impl IntoElement) -> Self {
        self.suffix_content = Some(suffix.into_any_element());
        self.suffix = None;
        self
    }

    /// Sets decimal precision. Values above 15 are clamped to keep formatting
    /// bounded; upstream otherwise accepts any number.
    pub fn precision(mut self, precision: usize) -> Self {
        self.precision = precision.min(15);
        self
    }

    pub fn decimal_separator(mut self, separator: impl Into<SharedString>) -> Self {
        self.decimal_separator = separator.into();
        self
    }

    pub fn group_separator(mut self, separator: impl Into<SharedString>) -> Self {
        self.group_separator = separator.into();
        self
    }

    /// Overrides all built-in numeric formatting.
    pub fn formatter(mut self, formatter: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.formatter = Some(Rc::new(formatter));
        self
    }

    /// Overrides only the numeric value color.
    pub fn value_color(mut self, color: impl Into<Hsla>) -> Self {
        self.value_color = Some(color.into());
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    fn display_value(&self) -> SharedString {
        if let Some(formatter) = &self.formatter {
            return formatter(self.value);
        }
        format_statistic(
            self.value,
            self.precision,
            &self.decimal_separator,
            &self.group_separator,
        )
    }

    fn accessible_name(&self, locale: Locale) -> SharedString {
        self.accessibility_label
            .clone()
            .or_else(|| self.title.clone())
            .unwrap_or_else(|| locale.statistic_label().into())
    }
}

fn format_statistic(
    value: f64,
    precision: usize,
    decimal_separator: &str,
    group_separator: &str,
) -> SharedString {
    if value.is_nan() {
        return "NaN".into();
    }
    if value == f64::INFINITY {
        return "Infinity".into();
    }
    if value == f64::NEG_INFINITY {
        return "-Infinity".into();
    }
    let raw = format!("{value}");
    let Some((integer, decimal)) = raw.split_once('.') else {
        return group_integer(&raw, group_separator).into();
    };
    let mut decimal = decimal.to_owned();
    if precision == 0 {
        return group_integer(integer, group_separator).into();
    }
    if decimal.len() < precision {
        decimal.push_str(&"0".repeat(precision - decimal.len()));
    } else if decimal.len() > precision {
        decimal.truncate(precision);
    }
    format!(
        "{}{}{}",
        group_integer(integer, group_separator),
        decimal_separator,
        decimal
    )
    .into()
}

fn group_integer(integer: &str, separator: &str) -> String {
    if separator.is_empty() {
        return integer.to_owned();
    }
    let (sign, digits) = integer
        .strip_prefix('-')
        .map_or(("", integer), |digits| ("-", digits));
    if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return integer.to_owned();
    }
    let mut grouped = String::with_capacity(integer.len() + separator.len() * integer.len() / 3);
    for (index, character) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            grouped.push_str(separator);
        }
        grouped.push(character);
    }
    format!("{sign}{grouped}")
}

impl RenderOnce for Statistic {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let colors = theme.colors();
        let value = self.display_value();
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "statistic".into())
            .role(gpui::Role::Group)
            .aria_label(self.accessible_name(locale))
            .flex()
            .flex_col()
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family));
        if let Some(title) = self.title_content {
            root = root.child(
                div()
                    .mb(px(4.))
                    .text_size(px(tokens::font_size::EXTRA_SMALL))
                    .line_height(px(20.))
                    .text_color(colors.text_regular)
                    .child(title),
            );
        } else if let Some(title) = self.title {
            root = root.child(
                div()
                    .mb(px(4.))
                    .text_size(px(tokens::font_size::EXTRA_SMALL))
                    .line_height(px(20.))
                    .text_color(colors.text_regular)
                    .child(title),
            );
        }
        let mut content = div()
            .flex()
            .items_baseline()
            .text_size(px(tokens::font_size::EXTRA_LARGE))
            .text_color(colors.text_primary);
        if let Some(prefix) = self.prefix_content {
            content = content.child(div().mr(px(4.)).child(prefix));
        } else if let Some(prefix) = self.prefix {
            content = content.child(div().mr(px(4.)).child(prefix));
        }
        content = content.child(
            div()
                .text_color(self.value_color.unwrap_or(colors.text_primary))
                .child(value),
        );
        if let Some(suffix) = self.suffix_content {
            content = content.child(div().ml(px(4.)).child(suffix));
        } else if let Some(suffix) = self.suffix {
            content = content.child(div().ml(px(4.)).child(suffix));
        }
        root = root.child(content);
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::rgb;

    #[test]
    fn defaults_and_precision_match_upstream() {
        let statistic = el_statistic(0.);
        assert_eq!(statistic.value, 0.);
        assert_eq!(statistic.precision, 0);
        assert_eq!(statistic.decimal_separator.as_ref(), ".");
        assert_eq!(statistic.group_separator.as_ref(), ",");
        assert_eq!(statistic.display_value().as_ref(), "0");
        assert_eq!(
            el_statistic(1234.5).precision(2).display_value().as_ref(),
            "1,234.50"
        );
        assert_eq!(
            el_statistic(1.239).precision(2).display_value().as_ref(),
            "1.23"
        );
        assert_eq!(
            el_statistic(1.2).precision(4).display_value().as_ref(),
            "1.2000"
        );
    }

    #[test]
    fn grouping_and_separators_handle_custom_and_negative_values() {
        assert_eq!(
            el_statistic(-1234567.25)
                .precision(2)
                .group_separator("_")
                .decimal_separator(",")
                .display_value()
                .as_ref(),
            "-1_234_567,25"
        );
        assert_eq!(
            el_statistic(1234.5)
                .precision(1)
                .group_separator("")
                .display_value()
                .as_ref(),
            "1234.5"
        );
    }

    #[test]
    fn non_finite_values_are_explicit_and_formatter_wins() {
        assert_eq!(el_statistic(f64::NAN).display_value().as_ref(), "NaN");
        assert_eq!(
            el_statistic(f64::INFINITY).display_value().as_ref(),
            "Infinity"
        );
        assert_eq!(
            el_statistic(f64::NEG_INFINITY).display_value().as_ref(),
            "-Infinity"
        );
        assert_eq!(
            el_statistic(12.345)
                .precision(2)
                .formatter(|value| format!("~{value:.1}").into())
                .display_value()
                .as_ref(),
            "~12.3"
        );
    }

    #[test]
    fn fluent_settings_preserve_independent_dimensions() {
        let statistic = el_statistic(10.)
            .title("Total")
            .prefix("$")
            .suffix("USD")
            .precision(3)
            .value_color(rgb(0x123456));
        assert_eq!(statistic.title.as_deref(), Some("Total"));
        assert_eq!(statistic.prefix.as_deref(), Some("$"));
        assert_eq!(statistic.suffix.as_deref(), Some("USD"));
        assert_eq!(statistic.precision, 3);
        assert_eq!(statistic.value_color, Some(rgb(0x123456).into()));
        assert_eq!(el_statistic(1.).precision(100).precision, 15);
    }

    struct Harness;

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().p(px(20.)).child(
                el_statistic(1234.5)
                    .id("statistic-test")
                    .title("Revenue")
                    .prefix("$")
                    .suffix("USD")
                    .precision(2),
            )
        }
    }

    #[gpui::test]
    fn statistic_renders_title_and_formatted_value(cx: &mut gpui::TestAppContext) {
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("statistic").is_some());
    }
}

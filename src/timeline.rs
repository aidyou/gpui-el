//! Element Plus Timeline and TimelineItem.
//!
//! Timelines support start/end/alternate layouts, reverse order, top/bottom
//! timestamps, semantic or custom nodes, icons, hollow nodes, and custom dots.
//! Node and text colors resolve from the shared semantic theme roles.

use gpui::{
    AnyElement, App, ElementId, Hsla, IntoElement, RenderOnce, SharedString, Window, div,
    prelude::*, px, relative,
};

use crate::{Icon, Locale, Theme, tokens};

/// Relative placement of timeline content.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TimelineMode {
    #[default]
    Start,
    Alternate,
    AlternateReverse,
    End,
}

/// Semantic node color. `Default` uses the neutral timeline border role.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TimelineNodeType {
    #[default]
    Default,
    Primary,
    Success,
    Warning,
    Danger,
    Info,
}

/// Timeline node diameter.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TimelineNodeSize {
    #[default]
    Normal,
    Large,
}

impl TimelineNodeSize {
    fn pixels(self) -> f32 {
        match self {
            Self::Normal => 12.,
            Self::Large => 14.,
        }
    }
}

/// Timestamp position relative to item content.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TimelineTimestampPlacement {
    Top,
    #[default]
    Bottom,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Side {
    Left,
    Right,
}

/// Creates a Timeline with a stable call-site ID.
#[track_caller]
pub fn el_timeline() -> Timeline {
    Timeline::new()
}

/// An Element Plus timeline.
#[derive(IntoElement)]
#[must_use]
pub struct Timeline {
    id: ElementId,
    items: Vec<TimelineItem>,
    mode: TimelineMode,
    reverse: bool,
    accessibility_label: Option<SharedString>,
}

impl Default for Timeline {
    fn default() -> Self {
        Self::new()
    }
}

impl Timeline {
    /// Creates an empty start-mode timeline with a stable call-site ID.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            items: Vec::new(),
            mode: TimelineMode::Start,
            reverse: false,
            accessibility_label: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn item(mut self, item: TimelineItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = TimelineItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn mode(mut self, mode: TimelineMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    #[cfg(test)]
    fn side(&self, index: usize) -> Side {
        Self::side_for(self.mode, index)
    }

    fn side_for(mode: TimelineMode, index: usize) -> Side {
        match mode {
            TimelineMode::Start => Side::Left,
            TimelineMode::End => Side::Right,
            TimelineMode::Alternate if index.is_multiple_of(2) => Side::Left,
            TimelineMode::Alternate => Side::Right,
            TimelineMode::AlternateReverse if index.is_multiple_of(2) => Side::Right,
            TimelineMode::AlternateReverse => Side::Left,
        }
    }

    #[cfg(test)]
    fn ordered_items(&self) -> Vec<&TimelineItem> {
        let mut items: Vec<_> = self.items.iter().collect();
        if self.reverse {
            items.reverse();
        }
        items
    }
}

impl RenderOnce for Timeline {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = Locale::current(cx);
        let theme = Theme::current(cx);
        let label = self
            .accessibility_label
            .clone()
            .unwrap_or_else(|| locale.timeline_label().into());
        let total = self.items.len();
        let mode = self.mode;
        let parent_id = self.id.clone();
        let mut items = self.items;
        if self.reverse {
            items.reverse();
        }
        let mut root = div()
            .id(self.id)
            .debug_selector(|| "timeline".into())
            .role(gpui::Role::List)
            .aria_label(label)
            .w_full()
            .flex()
            .flex_col()
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family));
        match mode {
            TimelineMode::Start => root = root.pl(px(40.)),
            TimelineMode::End => root = root.pr(px(40.)),
            TimelineMode::Alternate | TimelineMode::AlternateReverse => {
                root = root.px(px(20.));
            }
        }
        for (index, item) in items.into_iter().enumerate() {
            root = root.child(item.render_item(
                parent_id.clone(),
                mode,
                Self::side_for(mode, index),
                index,
                total,
                cx,
            ));
        }
        root
    }
}

/// Creates a TimelineItem with a stable call-site ID.
#[track_caller]
pub fn el_timeline_item() -> TimelineItem {
    TimelineItem::new()
}

/// One Element Plus timeline entry.
#[must_use]
pub struct TimelineItem {
    id: ElementId,
    timestamp: Option<SharedString>,
    hide_timestamp: bool,
    timestamp_placement: TimelineTimestampPlacement,
    center: bool,
    node_type: TimelineNodeType,
    color: Option<Hsla>,
    node_size: TimelineNodeSize,
    icon: Option<Icon>,
    hollow: bool,
    dot: Option<AnyElement>,
    content: Option<AnyElement>,
}

impl Default for TimelineItem {
    fn default() -> Self {
        Self::new()
    }
}

impl TimelineItem {
    /// Creates an empty timeline item with a stable call-site ID.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            timestamp: None,
            hide_timestamp: false,
            timestamp_placement: TimelineTimestampPlacement::Bottom,
            center: false,
            node_type: TimelineNodeType::Default,
            color: None,
            node_size: TimelineNodeSize::Normal,
            icon: None,
            hollow: false,
            dot: None,
            content: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn timestamp(mut self, timestamp: impl Into<SharedString>) -> Self {
        self.timestamp = Some(timestamp.into());
        self
    }

    pub fn hide_timestamp(mut self, hide: bool) -> Self {
        self.hide_timestamp = hide;
        self
    }

    pub fn timestamp_placement(mut self, placement: TimelineTimestampPlacement) -> Self {
        self.timestamp_placement = placement;
        self
    }

    pub fn center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }

    pub fn node_type(mut self, node_type: TimelineNodeType) -> Self {
        self.node_type = node_type;
        self
    }

    pub fn primary(self) -> Self {
        self.node_type(TimelineNodeType::Primary)
    }

    pub fn success(self) -> Self {
        self.node_type(TimelineNodeType::Success)
    }

    pub fn warning(self) -> Self {
        self.node_type(TimelineNodeType::Warning)
    }

    pub fn danger(self) -> Self {
        self.node_type(TimelineNodeType::Danger)
    }

    pub fn info(self) -> Self {
        self.node_type(TimelineNodeType::Info)
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn node_size(mut self, size: TimelineNodeSize) -> Self {
        self.node_size = size;
        self
    }

    pub fn large(self) -> Self {
        self.node_size(TimelineNodeSize::Large)
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn hollow(mut self, hollow: bool) -> Self {
        self.hollow = hollow;
        self
    }

    /// Replaces the default node with custom GPUI content.
    pub fn dot(mut self, dot: impl IntoElement) -> Self {
        self.dot = Some(dot.into_any_element());
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    fn node_color(&self, theme: &Theme) -> Hsla {
        if let Some(color) = self.color {
            return color;
        }
        let colors = theme.colors();
        match self.node_type {
            TimelineNodeType::Default => colors.border_light,
            TimelineNodeType::Primary => colors.brand,
            TimelineNodeType::Success => colors.success,
            TimelineNodeType::Warning => colors.warning,
            TimelineNodeType::Danger => colors.danger,
            TimelineNodeType::Info => colors.info,
        }
    }

    fn render_item(
        self,
        parent_id: ElementId,
        mode: TimelineMode,
        side: Side,
        index: usize,
        total: usize,
        cx: &App,
    ) -> AnyElement {
        let theme = Theme::current(cx);
        let colors = theme.colors();
        let node_color = self.node_color(&theme);
        let node_size = self.node_size.pixels();
        let alternate = matches!(
            mode,
            TimelineMode::Alternate | TimelineMode::AlternateReverse
        );
        let show_tail = index + 1 < total || self.center;
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "timeline-item".into())
            .role(gpui::Role::ListItem)
            .relative()
            .pb(px(20.))
            .when(self.center, |el| el.flex().items_center());

        if show_tail {
            let mut tail = div().absolute().w(px(2.)).bg(colors.border_light);
            match mode {
                TimelineMode::Start => tail = tail.left(px(4.)).h_full(),
                TimelineMode::End => tail = tail.right(px(4.)).h_full(),
                TimelineMode::Alternate | TimelineMode::AlternateReverse => {
                    tail = tail.left(relative(0.5)).ml(px(-1.)).h_full();
                }
            }
            if self.center {
                tail = match (index, total) {
                    (0, 1) => tail.h(px(0.)),
                    (0, _) => tail.top(relative(0.5)).h(relative(0.5)),
                    (_, _) if index + 1 == total => tail.top_0().h(relative(0.5)),
                    _ => tail.top_0().h_full(),
                };
            }
            root = root.child(tail);
        }

        let mut node = div()
            .id((parent_id, format!("node-{index}")))
            .absolute()
            .w(px(node_size))
            .h(px(node_size))
            .rounded(px(node_size / 2.))
            .border_2()
            .border_color(node_color)
            .flex()
            .items_center()
            .justify_center();
        match mode {
            TimelineMode::Start => node = node.left(px(-1.)),
            TimelineMode::End => node = node.right(px(-1.)),
            TimelineMode::Alternate | TimelineMode::AlternateReverse => {
                node = node.left(relative(0.5)).ml(px(-node_size / 2.));
            }
        }
        if self.center {
            node = node.top(relative(0.5)).mt(px(-node_size / 2.));
        }
        if self.hollow {
            node = node.bg(colors.surface);
        } else {
            node = node.bg(node_color);
        }
        if let Some(icon) = self.icon {
            node = node
                .text_color(if self.hollow {
                    node_color
                } else {
                    colors.on_brand
                })
                .child(icon.size(tokens::font_size::SMALL));
        }
        if let Some(dot) = self.dot {
            node = node.child(dot);
        }
        root = root.child(node);

        let timestamp = self
            .timestamp
            .filter(|_| !self.hide_timestamp)
            .map(|timestamp| {
                div()
                    .text_size(px(tokens::font_size::SMALL))
                    .line_height(px(12.))
                    .text_color(colors.text_secondary)
                    .match_placement(self.timestamp_placement)
                    .child(timestamp)
            });
        let mut wrapper = div().relative();
        match mode {
            TimelineMode::Start => wrapper = wrapper.pl(px(28.)),
            TimelineMode::End => wrapper = wrapper.pr(px(28.)).text_right(),
            TimelineMode::Alternate | TimelineMode::AlternateReverse => {
                wrapper = match side {
                    Side::Left => wrapper.w(relative(0.5)).pr(px(28.)).text_right(),
                    Side::Right => wrapper.w(relative(0.5)).pl(px(28.)),
                };
                root = root.flex().when(side == Side::Left, |el| el.justify_end());
            }
        }
        if self.center && alternate {
            wrapper = wrapper.w_full().text_left();
        }
        match self.timestamp_placement {
            TimelineTimestampPlacement::Top => {
                if let Some(timestamp) = timestamp {
                    wrapper = wrapper.child(timestamp);
                }
                if let Some(content) = self.content {
                    wrapper = wrapper.child(div().text_color(colors.text_primary).child(content));
                }
            }
            TimelineTimestampPlacement::Bottom => {
                if let Some(content) = self.content {
                    wrapper = wrapper.child(div().text_color(colors.text_primary).child(content));
                }
                if let Some(timestamp) = timestamp {
                    wrapper = wrapper.child(timestamp);
                }
            }
        }
        root = root.child(wrapper);
        root.into_any_element()
    }
}

trait TimestampPlacement {
    fn match_placement(self, placement: TimelineTimestampPlacement) -> Self;
}

impl TimestampPlacement for gpui::Div {
    fn match_placement(self, placement: TimelineTimestampPlacement) -> Self {
        match placement {
            TimelineTimestampPlacement::Top => self.mb(px(8.)).pt(px(4.)),
            TimelineTimestampPlacement::Bottom => self.mt(px(8.)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::rgb;

    #[test]
    fn defaults_match_upstream() {
        let timeline = el_timeline();
        assert_eq!(timeline.mode, TimelineMode::Start);
        assert!(!timeline.reverse);
        let item = el_timeline_item();
        assert_eq!(item.node_size, TimelineNodeSize::Normal);
        assert_eq!(item.node_type, TimelineNodeType::Default);
        assert_eq!(item.timestamp_placement, TimelineTimestampPlacement::Bottom);
        assert!(!item.hide_timestamp);
        assert!(!item.center);
    }

    #[test]
    fn alternate_modes_choose_expected_sides() {
        let timeline = el_timeline().mode(TimelineMode::Alternate);
        assert_eq!(timeline.side(0), Side::Left);
        assert_eq!(timeline.side(1), Side::Right);
        let timeline = timeline.mode(TimelineMode::AlternateReverse);
        assert_eq!(timeline.side(0), Side::Right);
        assert_eq!(timeline.side(1), Side::Left);
        assert_eq!(el_timeline().mode(TimelineMode::End).side(0), Side::Right);
    }

    #[test]
    fn reverse_changes_display_order_without_mutating_items() {
        let timeline = el_timeline()
            .items([
                el_timeline_item().timestamp("first"),
                el_timeline_item().timestamp("second"),
            ])
            .reverse(true);
        assert_eq!(timeline.items[0].timestamp.as_deref(), Some("first"));
        assert_eq!(
            timeline.ordered_items()[0].timestamp.as_deref(),
            Some("second")
        );
    }

    #[test]
    fn node_colors_use_semantics_then_instance_override() {
        let theme = Theme::light();
        assert_eq!(
            el_timeline_item().node_color(&theme),
            theme.colors().border_light
        );
        assert_eq!(
            el_timeline_item().success().node_color(&theme),
            theme.colors().success
        );
        let custom = rgb(0x626aef).into();
        assert_eq!(
            el_timeline_item()
                .warning()
                .color(custom)
                .node_color(&theme),
            custom
        );
    }

    struct Harness;

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().p(px(20.)).child(
                el_timeline()
                    .id("timeline-test")
                    .item(
                        el_timeline_item()
                            .id("timeline-first")
                            .timestamp("09:00")
                            .primary()
                            .content(div().child("Created")),
                    )
                    .item(
                        el_timeline_item()
                            .id("timeline-second")
                            .timestamp("10:00")
                            .timestamp_placement(TimelineTimestampPlacement::Top)
                            .success()
                            .content(div().child("Reviewed")),
                    ),
            )
        }
    }

    #[gpui::test]
    fn timeline_renders_list_and_items(cx: &mut gpui::TestAppContext) {
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("timeline").is_some());
        assert!(view.debug_bounds("timeline-item").is_some());
    }
}

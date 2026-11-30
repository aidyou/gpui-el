//! Element Plus Descriptions and DescriptionsItem.
//!
//! A labeled field list with horizontal/vertical layouts, optional borders,
//! size presets, column spans, row spans, widths, and alignment. The native
//! layout uses flex rows with stable item IDs; row spans reserve cells in
//! following rows and use a minimum multi-row height.

use gpui::{
    AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
    relative,
};

use crate::{Locale, TableAlign, Theme, tokens};

/// Descriptions size preset.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DescriptionsSize {
    Large,
    #[default]
    Default,
    Small,
}

/// Horizontal places label and content side by side; Vertical stacks them.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DescriptionsDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// Descriptions cell alignment, shared with Table.
pub type DescriptionsAlign = TableAlign;

#[derive(Clone, Copy)]
struct Metrics {
    header_margin: f32,
    title_size: f32,
    cell_size: f32,
    padding_x: f32,
    padding_y: f32,
    cell_bottom: f32,
    label_gap: f32,
    vertical_label_gap: f32,
    row_height: f32,
}

impl DescriptionsSize {
    fn metrics(self, border: bool) -> Metrics {
        let (
            header_margin,
            title_size,
            cell_size,
            padding_x,
            padding_y,
            cell_bottom,
            label_gap,
            vertical_label_gap,
        ) = match self {
            Self::Large => (20., 16., 14., 15., 12., 16., 16., 8.),
            Self::Default => (16., 16., 14., 11., 8., 12., 16., 6.),
            Self::Small => (12., 14., 12., 7., 4., 8., 12., 4.),
        };
        Metrics {
            header_margin,
            title_size,
            cell_size,
            padding_x,
            padding_y,
            cell_bottom,
            label_gap,
            vertical_label_gap,
            row_height: if border {
                23. + padding_y * 2.
            } else {
                23. + cell_bottom
            },
        }
    }
}

#[derive(Clone, Copy)]
struct ItemRenderStyle {
    column: usize,
    direction: DescriptionsDirection,
    border: bool,
    default_label_width: Option<f32>,
    metrics: Metrics,
}

#[derive(Clone, Copy, Debug)]
struct PlacedItem {
    index: usize,
    row: usize,
    column: usize,
    span: usize,
    rowspan: usize,
}

/// Creates a Descriptions list with a stable call-site ID.
#[track_caller]
pub fn el_descriptions() -> Descriptions {
    Descriptions::new()
}

/// An Element Plus descriptions list.
#[derive(IntoElement)]
#[must_use]
pub struct Descriptions {
    id: ElementId,
    items: Vec<DescriptionsItem>,
    border: bool,
    column: usize,
    direction: DescriptionsDirection,
    size: DescriptionsSize,
    title: Option<SharedString>,
    title_content: Option<AnyElement>,
    extra: Option<SharedString>,
    extra_content: Option<AnyElement>,
    label_width: Option<f32>,
    accessibility_label: Option<SharedString>,
}

impl Default for Descriptions {
    fn default() -> Self {
        Self::new()
    }
}

impl Descriptions {
    /// Creates a three-column horizontal list with a stable call-site ID.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            items: Vec::new(),
            border: false,
            column: 3,
            direction: DescriptionsDirection::Horizontal,
            size: DescriptionsSize::Default,
            title: None,
            title_content: None,
            extra: None,
            extra_content: None,
            label_width: None,
            accessibility_label: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn item(mut self, item: DescriptionsItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = DescriptionsItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    /// Sets the column count, clamped to 1..=12.
    pub fn column(mut self, column: usize) -> Self {
        self.column = column.clamp(1, 12);
        self
    }

    pub fn direction(mut self, direction: DescriptionsDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn vertical(self) -> Self {
        self.direction(DescriptionsDirection::Vertical)
    }

    pub fn size(mut self, size: DescriptionsSize) -> Self {
        self.size = size;
        self
    }

    pub fn large(self) -> Self {
        self.size(DescriptionsSize::Large)
    }

    pub fn small(self) -> Self {
        self.size(DescriptionsSize::Small)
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

    pub fn extra(mut self, extra: impl Into<SharedString>) -> Self {
        self.extra = Some(extra.into());
        self.extra_content = None;
        self
    }

    pub fn extra_content(mut self, extra: impl IntoElement) -> Self {
        self.extra_content = Some(extra.into_any_element());
        self.extra = None;
        self
    }

    /// Sets the default label width in logical pixels.
    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = Some(width.max(0.));
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    fn accessible_name(&self, locale: Locale) -> SharedString {
        self.accessibility_label
            .clone()
            .or_else(|| self.title.clone())
            .unwrap_or_else(|| locale.descriptions_label().into())
    }

    fn layout(&self) -> Vec<Vec<PlacedItem>> {
        layout_items(&self.items, self.column)
    }

    fn render_item(
        item: &mut DescriptionsItem,
        placed: PlacedItem,
        style: ItemRenderStyle,
        cx: &App,
    ) -> AnyElement {
        let ItemRenderStyle {
            column,
            direction,
            border,
            default_label_width,
            metrics,
        } = style;
        let theme = Theme::current(cx);
        let colors = theme.colors();
        let width = item.width.unwrap_or(placed.span as f32 / column as f32);
        let mut cell = div()
            .id(item.id.clone())
            .debug_selector(|| "description-item".into())
            .role(gpui::Role::Cell)
            .flex_none()
            .when(item.width.is_some(), |el| el.w(px(width)))
            .when(item.width.is_none(), |el| el.w(relative(width)))
            .min_h(px(metrics.row_height * placed.rowspan as f32))
            .text_size(px(metrics.cell_size))
            .line_height(px(23.))
            .when_some(item.min_width, |el, width| el.min_w(px(width)))
            .when(border, |el| {
                el.border_1()
                    .border_color(colors.border_light)
                    .px(px(metrics.padding_x))
                    .py(px(metrics.padding_y))
            })
            .when(!border, |el| el.pb(px(metrics.cell_bottom)));

        let label_width = item.label_width.or(default_label_width);
        let label = if let Some(label) = item.label_content.take() {
            label
        } else if let Some(label) = item.label.clone() {
            label.into_any_element()
        } else {
            div().into_any_element()
        };
        let content = item
            .content
            .take()
            .unwrap_or_else(|| div().into_any_element());

        match direction {
            DescriptionsDirection::Horizontal => {
                cell = cell.flex();
                if border {
                    let mut label_region = div()
                        .flex_none()
                        .min_w(px(label_width.unwrap_or(72.)))
                        .mr(px(metrics.padding_x))
                        .font_weight(tokens::FONT_WEIGHT_PRIMARY)
                        .text_color(colors.text_regular)
                        .bg(colors.surface_muted)
                        .align_text(item.label_align.unwrap_or(item.align));
                    if let Some(width) = label_width {
                        label_region = label_region.w(px(width));
                    }
                    cell = cell.child(label_region.child(label)).child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_color(colors.text_primary)
                            .align_text(item.align)
                            .child(content),
                    );
                } else {
                    cell = cell
                        .items_baseline()
                        .child(
                            div()
                                .mr(px(metrics.label_gap))
                                .text_color(colors.text_primary)
                                .align_text(item.label_align.unwrap_or(item.align))
                                .when_some(label_width, |el, width| el.w(px(width)))
                                .child(label),
                        )
                        .child(
                            div()
                                .text_color(colors.text_regular)
                                .align_text(item.align)
                                .child(content),
                        );
                }
            }
            DescriptionsDirection::Vertical => {
                cell = cell.flex().flex_col();
                let mut label_region = div()
                    .mb(px(metrics.vertical_label_gap))
                    .text_color(if border {
                        colors.text_regular
                    } else {
                        colors.text_primary
                    })
                    .align_text(item.label_align.unwrap_or(item.align))
                    .when_some(label_width, |el, width| el.w(px(width)));
                if border {
                    label_region = label_region
                        .font_weight(tokens::FONT_WEIGHT_PRIMARY)
                        .bg(colors.surface_muted);
                }
                cell = cell.child(label_region.child(label)).child(
                    div()
                        .text_color(if border {
                            colors.text_primary
                        } else {
                            colors.text_regular
                        })
                        .align_text(item.align)
                        .child(content),
                );
            }
        }
        cell.into_any_element()
    }
}

trait AlignText {
    fn align_text(self, align: DescriptionsAlign) -> Self;
}

impl AlignText for gpui::Div {
    fn align_text(self, align: DescriptionsAlign) -> Self {
        match align {
            DescriptionsAlign::Left => self.text_left(),
            DescriptionsAlign::Center => self.text_center(),
            DescriptionsAlign::Right => self.text_right(),
        }
    }
}

impl RenderOnce for Descriptions {
    fn render(mut self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = Locale::current(cx);
        let colors = Theme::current(cx).colors();
        let metrics = self.size.metrics(self.border);
        let rows = self.layout();
        let column = self.column;
        let direction = self.direction;
        let border = self.border;
        let label_width = self.label_width;
        let parent_id = self.id.clone();
        let style = ItemRenderStyle {
            column,
            direction,
            border,
            default_label_width: label_width,
            metrics,
        };
        let mut items = std::mem::take(&mut self.items);
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "descriptions".into())
            .role(gpui::Role::Table)
            .aria_label(self.accessible_name(locale))
            .w_full()
            .flex()
            .flex_col()
            .text_color(colors.text_primary);
        if self.title_content.is_some()
            || self.title.is_some()
            || self.extra_content.is_some()
            || self.extra.is_some()
        {
            let mut header = div()
                .mb(px(metrics.header_margin))
                .flex()
                .items_center()
                .justify_between();
            if let Some(title) = self.title_content {
                header = header.child(
                    div()
                        .text_size(px(metrics.title_size))
                        .font_weight(tokens::FONT_WEIGHT_PRIMARY)
                        .text_color(colors.text_primary)
                        .child(title),
                );
            } else if let Some(title) = self.title {
                header = header.child(
                    div()
                        .text_size(px(metrics.title_size))
                        .font_weight(tokens::FONT_WEIGHT_PRIMARY)
                        .text_color(colors.text_primary)
                        .child(title),
                );
            }
            if let Some(extra) = self.extra_content {
                header = header.child(extra);
            } else if let Some(extra) = self.extra {
                header = header.child(extra);
            }
            root = root.child(header);
        }
        root = root.child(div().w_full().bg(colors.surface).children(
            rows.into_iter().enumerate().map(|(row_index, row)| {
                let mut view = div()
                    .id((parent_id.clone(), format!("row-{row_index}")))
                    .role(gpui::Role::Row)
                    .flex()
                    .w_full();
                let mut current_column = 0;
                while current_column < column {
                    if let Some(placed) = row.iter().find(|placed| placed.column == current_column)
                    {
                        if let Some(item) = items.get_mut(placed.index) {
                            view = view.child(Self::render_item(item, *placed, style, cx));
                        }
                        current_column += placed.span;
                    } else {
                        view = view.child(
                            div()
                                .w(relative(1. / column as f32))
                                .min_h(px(metrics.row_height)),
                        );
                        current_column += 1;
                    }
                }
                view
            }),
        ));
        root
    }
}

/// Creates a DescriptionsItem with a stable call-site ID.
#[track_caller]
pub fn el_descriptions_item() -> DescriptionsItem {
    DescriptionsItem::new()
}

/// One labeled field in a Descriptions list.
#[must_use]
pub struct DescriptionsItem {
    id: ElementId,
    label: Option<SharedString>,
    label_content: Option<AnyElement>,
    content: Option<AnyElement>,
    span: usize,
    rowspan: usize,
    width: Option<f32>,
    min_width: Option<f32>,
    label_width: Option<f32>,
    align: DescriptionsAlign,
    label_align: Option<DescriptionsAlign>,
}

impl Default for DescriptionsItem {
    fn default() -> Self {
        Self::new()
    }
}

impl DescriptionsItem {
    /// Creates a one-column, one-row item with a stable call-site ID.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            label: None,
            label_content: None,
            content: None,
            span: 1,
            rowspan: 1,
            width: None,
            min_width: None,
            label_width: None,
            align: DescriptionsAlign::Left,
            label_align: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self.label_content = None;
        self
    }

    pub fn label_content(mut self, label: impl IntoElement) -> Self {
        self.label_content = Some(label.into_any_element());
        self.label = None;
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn span(mut self, span: usize) -> Self {
        self.span = span.max(1);
        self
    }

    pub fn rowspan(mut self, rowspan: usize) -> Self {
        self.rowspan = rowspan.clamp(1, 100);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.));
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width.max(0.));
        self
    }

    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = Some(width.max(0.));
        self
    }

    pub fn align(mut self, align: DescriptionsAlign) -> Self {
        self.align = align;
        self
    }

    pub fn label_align(mut self, align: DescriptionsAlign) -> Self {
        self.label_align = Some(align);
        self
    }
}

fn layout_items(items: &[DescriptionsItem], column: usize) -> Vec<Vec<PlacedItem>> {
    let column = column.max(1);
    let mut grid: Vec<Vec<Option<usize>>> = Vec::new();
    let mut rows: Vec<Vec<PlacedItem>> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let span = item.span.clamp(1, column);
        let rowspan = item.rowspan.clamp(1, 100);
        let mut row = 0;
        let mut start = 0;
        let placed = 'search: loop {
            while start + span <= column {
                if range_free(&grid, row, rowspan, start, span) {
                    break 'search PlacedItem {
                        index,
                        row,
                        column: start,
                        span,
                        rowspan,
                    };
                }
                start += 1;
            }
            row += 1;
            start = 0;
        };
        while grid.len() < row + rowspan {
            grid.push(vec![None; column]);
        }
        occupy(&mut grid, row, rowspan, start, span, index);
        while rows.len() <= row {
            rows.push(Vec::new());
        }
        if let Some(row_items) = rows.get_mut(row) {
            row_items.push(placed);
        }
    }

    if let Some(last) = items.len().checked_sub(1)
        && let Some(placed) = rows
            .iter_mut()
            .flatten()
            .find(|placed| placed.index == last)
    {
        while placed.column + placed.span < column {
            let next = placed.column + placed.span;
            if !range_free(&grid, placed.row, placed.rowspan, next, 1) {
                break;
            }
            occupy(&mut grid, placed.row, placed.rowspan, next, 1, last);
            placed.span += 1;
        }
    }
    rows.resize(grid.len(), Vec::new());
    rows
}

fn range_free(
    grid: &[Vec<Option<usize>>],
    row: usize,
    rowspan: usize,
    start: usize,
    span: usize,
) -> bool {
    (row..row + rowspan).all(|grid_row| {
        (start..start + span).all(|column| {
            grid.get(grid_row)
                .and_then(|cells| cells.get(column))
                .copied()
                .flatten()
                .is_none()
        })
    })
}

fn occupy(
    grid: &mut [Vec<Option<usize>>],
    row: usize,
    rowspan: usize,
    start: usize,
    span: usize,
    index: usize,
) {
    for grid_row in row..row + rowspan {
        if let Some(cells) = grid.get_mut(grid_row) {
            for column in start..start + span {
                if let Some(cell) = cells.get_mut(column) {
                    *cell = Some(index);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_size_metrics_match_theme_chalk() {
        let descriptions = el_descriptions();
        assert_eq!(descriptions.column, 3);
        assert_eq!(descriptions.direction, DescriptionsDirection::Horizontal);
        assert!(!descriptions.border);
        assert_eq!(el_descriptions().column(0).column, 1);
        assert_eq!(el_descriptions().column(99).column, 12);
        let large = DescriptionsSize::Large.metrics(true);
        let default = DescriptionsSize::Default.metrics(true);
        let small = DescriptionsSize::Small.metrics(true);
        assert_eq!((large.padding_x, large.padding_y), (15., 12.));
        assert_eq!((default.padding_x, default.padding_y), (11., 8.));
        assert_eq!((small.padding_x, small.padding_y), (7., 4.));
        assert_eq!(default.row_height, 39.);
    }

    #[test]
    fn spans_pack_rows_and_last_item_fills_remaining_columns() {
        let items = [
            el_descriptions_item().label("A").span(2),
            el_descriptions_item().label("B"),
            el_descriptions_item().label("C"),
        ];
        let rows = layout_items(&items, 3);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0][0].span, 2);
        assert_eq!(rows[0][1].column, 2);
        assert_eq!(rows[0][1].span, 1);
        assert_eq!(rows[1][0].span, 3);
    }

    #[test]
    fn rowspans_reserve_following_rows() {
        let items = [
            el_descriptions_item().label("A").rowspan(2),
            el_descriptions_item().label("B").span(2),
            el_descriptions_item().label("C").span(2),
        ];
        let rows = layout_items(&items, 3);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0][0].rowspan, 2);
        assert_eq!(rows[0][1].column, 1);
        assert_eq!(rows[1][0].column, 1);
        assert_eq!(rows[1][0].span, 2);
    }

    #[test]
    fn item_dimensions_and_alignment_are_independent() {
        let item = el_descriptions_item()
            .label("Name")
            .content(div().child("Ada"))
            .span(2)
            .rowspan(3)
            .width(180.)
            .min_width(120.)
            .label_width(72.)
            .align(DescriptionsAlign::Right)
            .label_align(DescriptionsAlign::Center);
        assert_eq!(item.span, 2);
        assert_eq!(item.rowspan, 3);
        assert_eq!(item.width, Some(180.));
        assert_eq!(item.min_width, Some(120.));
        assert_eq!(item.label_width, Some(72.));
        assert_eq!(item.align, DescriptionsAlign::Right);
        assert_eq!(item.label_align, Some(DescriptionsAlign::Center));
    }

    struct Harness;

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().p(px(20.)).child(
                el_descriptions()
                    .id("descriptions-test")
                    .border(true)
                    .title("Project")
                    .item(
                        el_descriptions_item()
                            .id("description-name")
                            .label("Name")
                            .content(div().child("gpui-el")),
                    )
                    .item(
                        el_descriptions_item()
                            .id("description-version")
                            .label("Version")
                            .content(div().child("0.1.0")),
                    ),
            )
        }
    }

    #[gpui::test]
    fn descriptions_render_table_and_cells(cx: &mut gpui::TestAppContext) {
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("descriptions").is_some());
        assert!(view.debug_bounds("description-item").is_some());
    }
}

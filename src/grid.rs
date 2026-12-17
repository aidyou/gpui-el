use gpui::{
    AnyElement, App, Div, ElementId, IntoElement, ParentElement, RenderOnce, Window, canvas, div,
    prelude::*, px, relative,
};

use crate::Theme;

pub fn el_row() -> Row {
    Row::default()
}
pub fn el_col() -> Col {
    Col::default()
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RowJustify {
    #[default]
    Start,
    End,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RowAlign {
    #[default]
    Stretch,
    Top,
    Middle,
    Bottom,
}

/// Element Plus 24-column flex row. A gutter is split across each column and
/// offset on both edges of the row. Use `.col()` to attach typed columns.
#[derive(Default, IntoElement)]
pub struct Row {
    gutter: Option<f32>,
    vertical_gutter: Option<f32>,
    justify: RowJustify,
    align: RowAlign,
    columns: Vec<Col>,
    container_id: Option<ElementId>,
}

impl Row {
    /// Gutter in logical pixels. The value controls both the horizontal
    /// gutter and the default vertical gap between wrapped lines; negative or
    /// non-finite values reset to zero. Use [`Self::gutter_xy`] or
    /// [`Self::vertical_gutter`] for independent control.
    pub fn gutter(mut self, gutter: f32) -> Self {
        let gutter = if gutter.is_finite() {
            gutter.max(0.)
        } else {
            0.
        };
        self.gutter = Some(gutter);
        self
    }
    /// Sets independent horizontal and vertical gutters.
    pub fn gutter_xy(mut self, horizontal: f32, vertical: f32) -> Self {
        let horizontal = if horizontal.is_finite() {
            horizontal.max(0.)
        } else {
            0.
        };
        let vertical = if vertical.is_finite() {
            vertical.max(0.)
        } else {
            0.
        };
        self.gutter = Some(horizontal);
        self.vertical_gutter = Some(vertical);
        self
    }
    /// Sets the vertical gap between wrapped lines without changing the
    /// horizontal gutter.
    pub fn vertical_gutter(mut self, gutter: f32) -> Self {
        self.vertical_gutter = Some(if gutter.is_finite() {
            gutter.max(0.)
        } else {
            0.
        });
        self
    }
    pub fn justify(mut self, value: RowJustify) -> Self {
        self.justify = value;
        self
    }
    pub fn align(mut self, value: RowAlign) -> Self {
        self.align = value;
        self
    }
    pub fn col(mut self, col: Col) -> Self {
        self.columns.push(col);
        self
    }
    pub fn cols(mut self, cols: impl IntoIterator<Item = Col>) -> Self {
        self.columns.extend(cols);
        self
    }
    /// Resolves column breakpoints against the laid-out row, not the window.
    /// Use a stable ID unique among sibling container queries.
    pub fn container_query(mut self, id: impl Into<ElementId>) -> Self {
        self.container_id = Some(id.into());
        self
    }
}

impl RenderOnce for Row {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let spacing = Theme::current(cx).spacing_tokens();
        let gutter = self.gutter.unwrap_or(spacing.row_gutter_x);
        let vertical = self
            .vertical_gutter
            .or(self.gutter)
            .unwrap_or(spacing.row_gutter_y);
        let half = gutter / 2.;
        let owner = window.current_view();
        let measurement = self.container_id.map(|id| {
            let width = window.use_keyed_state(id.clone(), cx, |_, _| 0_f32);
            (id, width)
        });
        let width = measurement.as_ref().map_or_else(
            || f32::from(window.viewport_size().width),
            |(_, width)| *width.read(cx),
        );
        let row = div()
            .relative()
            .flex()
            .flex_wrap()
            .mx(px(-half))
            .when(vertical > 0., |el| el.gap_y(px(vertical)))
            .map(|el| match self.justify {
                RowJustify::Start => el.justify_start(),
                RowJustify::End => el.justify_end(),
                RowJustify::Center => el.justify_center(),
                RowJustify::SpaceBetween => el.justify_between(),
                RowJustify::SpaceAround => el.justify_around(),
                RowJustify::SpaceEvenly => el.justify_evenly(),
            })
            .map(|el| match self.align {
                RowAlign::Stretch => el.items_stretch(),
                RowAlign::Top => el.items_start(),
                RowAlign::Middle => el.items_center(),
                RowAlign::Bottom => el.items_end(),
            })
            .children(
                self.columns
                    .into_iter()
                    .filter_map(|col| col.resolve(width, half)),
            );
        match measurement {
            Some((id, measured)) => row
                .id(id)
                .child(
                    canvas(
                        move |bounds, window, cx| {
                            let width = (f32::from(bounds.size.width) - 2. * half).max(0.);
                            if breakpoint_count(width) != breakpoint_count(*measured.read(cx)) {
                                measured.update(cx, |value, _| *value = width);
                                cx.notify(owner);
                                window.refresh();
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
                .into_any_element(),
            None => row.into_any_element(),
        }
    }
}

const BREAKPOINTS: [f32; 4] = [768., 992., 1200., 1920.];

fn breakpoint_count(width: f32) -> usize {
    BREAKPOINTS.partition_point(|threshold| width >= *threshold)
}

/// Optional overrides at one breakpoint. Unspecified properties inherit the preceding breakpoint.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ColSpec {
    pub span: Option<u8>,
    pub offset: Option<u8>,
    pub push: Option<u8>,
    pub pull: Option<u8>,
}
impl From<u8> for ColSpec {
    fn from(span: u8) -> Self {
        Self {
            span: Some(span),
            ..Self::default()
        }
    }
}

#[derive(IntoElement)]
pub struct Col {
    base: ColSpec,
    breakpoints: [ColSpec; 5],
    children: Vec<AnyElement>,
}
impl Default for Col {
    fn default() -> Self {
        Self {
            base: 24.into(),
            breakpoints: [ColSpec::default(); 5],
            children: Vec::new(),
        }
    }
}
impl Col {
    pub fn span(mut self, span: u8) -> Self {
        self.base.span = Some(span);
        self
    }
    pub fn offset(mut self, offset: u8) -> Self {
        self.base.offset = Some(offset);
        self
    }
    pub fn push(mut self, push: u8) -> Self {
        self.base.push = Some(push);
        self
    }
    pub fn pull(mut self, pull: u8) -> Self {
        self.base.pull = Some(pull);
        self
    }
    pub fn xs(mut self, spec: impl Into<ColSpec>) -> Self {
        self.breakpoints[0] = spec.into();
        self
    }
    pub fn sm(mut self, spec: impl Into<ColSpec>) -> Self {
        self.breakpoints[1] = spec.into();
        self
    }
    pub fn md(mut self, spec: impl Into<ColSpec>) -> Self {
        self.breakpoints[2] = spec.into();
        self
    }
    pub fn lg(mut self, spec: impl Into<ColSpec>) -> Self {
        self.breakpoints[3] = spec.into();
        self
    }
    pub fn xl(mut self, spec: impl Into<ColSpec>) -> Self {
        self.breakpoints[4] = spec.into();
        self
    }

    fn at(&self, width: f32) -> ColSpec {
        let mut spec = self.base;
        let count = breakpoint_count(width);
        let active = if count == 0 {
            &self.breakpoints[..1]
        } else {
            self.breakpoints.get(1..=count).unwrap_or_default()
        };
        for next in active {
            spec = ColSpec {
                span: next.span.or(spec.span),
                offset: next.offset.or(spec.offset),
                push: next.push.or(spec.push),
                pull: next.pull.or(spec.pull),
            };
        }
        spec
    }

    fn resolve(self, width: f32, half: f32) -> Option<Div> {
        let spec = self.at(width);
        let span = spec.span.unwrap_or(24).min(24);
        if span == 0 {
            return None;
        }
        let percent = |value: Option<u8>| f32::from(value.unwrap_or(0).min(24)) / 24.;
        let shift = percent(spec.push) - percent(spec.pull);
        Some(
            div()
                .flex_none()
                .w(relative(f32::from(span) / 24.))
                .ml(relative(percent(spec.offset)))
                .when(shift != 0., |el| el.relative().left(relative(shift)))
                .when(half > 0., |el| el.px(px(half)).min_h(px(1.)))
                .children(self.children),
        )
    }
}
impl ParentElement for Col {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(children);
    }
}
impl RenderOnce for Col {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        self.resolve(f32::from(window.viewport_size().width), 0.)
            .map(IntoElement::into_any_element)
            .unwrap_or_else(|| div().hidden().into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn grid_geometry_matches_flex_spans_gutters_and_placement(cx: &mut gpui::TestAppContext) {
        use gpui::{Bounds, Context, Pixels, Render};
        use std::{cell::RefCell, rc::Rc};
        cx.update(|cx| {
            cx.set_global(Theme::light().spacing(crate::SpacingOverrides {
                row_gutter_x: Some(0.),
                row_gutter_y: Some(0.),
                ..Default::default()
            }));
        });

        type Rects = Rc<RefCell<[Option<Bounds<Pixels>>; 11]>>;
        struct Probe(Rects);
        impl Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let mark = |index: usize| {
                    let rects = self.0.clone();
                    gpui::canvas(
                        move |rect, _, _| rects.borrow_mut()[index] = Some(rect),
                        |_, _, _, _| {},
                    )
                    .h(px(if index == 9 { 40. } else { 20. }))
                };
                div()
                    .w(px(240.))
                    .flex()
                    .flex_col()
                    .child(
                        el_row()
                            .gutter(20.)
                            .cols((0..4).map(|i| el_col().span(6).child(mark(i)))),
                    )
                    .child(
                        el_row()
                            .col(el_col().span(6).offset(6).child(mark(4)))
                            .col(el_col().span(6).push(6).child(mark(5)))
                            .col(el_col().span(6).pull(6).child(mark(6))),
                    )
                    .child(
                        el_row()
                            .justify(RowJustify::End)
                            .col(el_col().span(18).child(mark(7)))
                            .col(el_col().span(12).child(mark(8))),
                    )
                    .child(
                        el_row()
                            .align(RowAlign::Middle)
                            .col(el_col().span(12).child(mark(9)))
                            .col(el_col().span(12).child(mark(10))),
                    )
            }
        }

        let rects: Rects = Default::default();
        let (_, view) = cx.add_window_view({
            let rects = rects.clone();
            move |_, _| Probe(rects)
        });
        view.update(|w, cx| w.draw(cx).clear(cx));
        let bounds = rects
            .borrow()
            .map(|rect| rect.expect("column content laid out"));
        let actual = bounds.map(|rect| {
            (
                f32::from(rect.origin.x),
                f32::from(rect.origin.y),
                f32::from(rect.size.width),
            )
        });
        assert_eq!(
            actual,
            [
                (0., 0., 45.),
                (65., 0., 45.),
                (130., 0., 45.),
                (195., 0., 45.),
                (60., 20., 60.),
                (180., 20., 60.),
                (120., 20., 60.),
                (60., 40., 180.),
                (120., 60., 120.),
                (0., 80., 120.),
                (120., 90., 120.),
            ]
        );
    }

    #[gpui::test]
    fn container_queries_follow_the_row_in_a_wide_window(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::light().spacing(crate::SpacingOverrides {
                row_gutter_x: Some(0.),
                row_gutter_y: Some(0.),
                ..Default::default()
            }));
        });
        struct Probe;
        impl gpui::Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div().w(px(400.)).child(
                            el_row().container_query("narrow-row").col(
                                el_col().xs(24).sm(12).child(
                                    div()
                                        .id("narrow-child")
                                        .debug_selector(|| "narrow-child".into())
                                        .w_full()
                                        .h(px(20.)),
                                ),
                            ),
                        ),
                    )
                    .child(
                        div().w(px(800.)).child(
                            el_row().container_query("wide-row").col(
                                el_col().xs(24).sm(12).child(
                                    div()
                                        .id("wide-child")
                                        .debug_selector(|| "wide-child".into())
                                        .w_full()
                                        .h(px(20.)),
                                ),
                            ),
                        ),
                    )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Probe);
        view.simulate_resize(gpui::size(px(1100.), px(600.)));
        for _ in 0..2 {
            view.update(|w, cx| w.draw(cx).clear(cx));
        }
        assert_eq!(
            view.debug_bounds("narrow-child").unwrap().size.width,
            px(400.)
        );
        assert_eq!(
            view.debug_bounds("wide-child").unwrap().size.width,
            px(400.)
        );
    }

    #[test]
    fn responsive_columns_follow_viewport_breakpoints_and_merge_properties() {
        let col = el_col()
            .span(24)
            .xs(0)
            .sm(12)
            .md(ColSpec {
                offset: Some(3),
                ..Default::default()
            })
            .xl(6);
        assert_eq!(col.at(767.9).span, Some(0));
        assert_eq!(col.at(768.).span, Some(12));
        assert_eq!(col.at(991.9).offset, None);
        assert_eq!(col.at(992.).offset, Some(3));
        assert_eq!(col.at(1919.9).span, Some(12));
        assert_eq!(col.at(1920.).span, Some(6));
    }
    #[test]
    fn gutter_api_keeps_defaults_inheritable_and_allows_vertical_override() {
        let default = el_row();
        assert!(default.gutter.is_none());
        assert!(default.vertical_gutter.is_none());
        let square = el_row().gutter(16.);
        assert_eq!(square.gutter, Some(16.));
        assert_eq!(square.vertical_gutter, None);
        let independent = el_row().gutter_xy(8., 4.);
        assert_eq!(independent.gutter, Some(8.));
        assert_eq!(independent.vertical_gutter, Some(4.));
        let vertical = square.vertical_gutter(8.);
        assert_eq!(vertical.gutter, Some(16.));
        assert_eq!(vertical.vertical_gutter, Some(8.));
        assert_eq!(el_row().gutter(f32::NAN).gutter, Some(0.));
    }
}

use gpui::{Context, Div, div, prelude::*, px, rgb};
use gpui_el::{SliderMark, Space, el_button, el_icon, el_slider};

use crate::{
    Gallery,
    copy::Copy,
    demo::{row, stack},
};

/// `Space` wraps each child in an auto-width flex item. A horizontal Slider
/// fills that item with `w_full()`, but its visual children are absolute, so
/// the item's intrinsic width is zero unless the demo supplies one.
fn horizontal_demo() -> Div {
    div().w(px(300.))
}

pub(crate) struct State {
    basic: f32,
    sizes: f32,
    steps: f32,
    range: (f32, f32),
    vertical: f32,
    marks: f32,
    formatted: f32,
    colors: f32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            basic: 30.,
            sizes: 60.,
            steps: 20.,
            range: (0., 100.),
            vertical: 40.,
            marks: 30.,
            formatted: 40.,
            colors: 55.,
        }
    }
}

impl Gallery {
    pub(crate) fn sliders(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let view = cx.entity();
        // One slot per demo, so a single helper wires every slider back to its
        // own state.
        let slider = |slot: usize, id: gpui::ElementId, value: f32| {
            let view = view.clone();
            el_slider()
                .id(id)
                .value(value)
                .oninput(move |reported, _, cx| {
                    let gpui_el::SliderValue::Single(reported) = reported else {
                        return;
                    };
                    view.update(cx, |this, cx| {
                        let target = match slot {
                            0 => &mut this.slider.basic,
                            1 => &mut this.slider.sizes,
                            2 => &mut this.slider.steps,
                            3 => &mut this.slider.vertical,
                            4 => &mut this.slider.marks,
                            5 => &mut this.slider.formatted,
                            _ => &mut this.slider.colors,
                        };
                        *target = reported;
                        cx.notify();
                    })
                })
        };
        let basic = row().child(horizontal_demo().child(slider(
            0,
            "slider-basic".into(),
            self.slider.basic,
        )));
        let input = row().child(
            horizontal_demo().child(
                slider(0, "slider-input".into(), self.slider.basic)
                    .show_input(true)
                    .show_input_controls(true),
            ),
        );
        let sizes = row().children((0..3u32).map(|index| {
            horizontal_demo().child(
                slider(1, ("slider-sized", index).into(), self.slider.sizes)
                    .when(index == 0, |el| el.large())
                    .when(index == 2, |el| el.small()),
            )
        }));
        let steps = row().child(
            horizontal_demo().child(
                slider(2, "slider-steps".into(), self.slider.steps)
                    .step(10.)
                    .show_stops(true),
            ),
        );
        let range_view = view.clone();
        let range = row().child(
            div().w(px(240.)).overflow_hidden().child(
                el_slider()
                    .id("slider-range")
                    .range(self.slider.range.0, self.slider.range.1)
                    .oninput(move |reported, _, cx| {
                        let gpui_el::SliderValue::Range(low, high) = reported else {
                            return;
                        };
                        range_view.update(cx, |this, cx| {
                            this.slider.range = (low, high);
                            cx.notify();
                        })
                    }),
            ),
        );
        let vertical = row().child(
            slider(3, "slider-vertical".into(), self.slider.vertical)
                .vertical(true)
                .height(180.),
        );
        let marks = row().child(horizontal_demo().child(
            slider(4, "slider-marks".into(), self.slider.marks).marks([
                SliderMark {
                    point: 0.,
                    label: s.slider_mark_a.as_str().into(),
                },
                SliderMark {
                    point: 25.,
                    label: s.slider_mark_b.as_str().into(),
                },
                SliderMark {
                    point: 50.,
                    label: s.slider_mark_c.as_str().into(),
                },
                SliderMark {
                    point: 75.,
                    label: s.slider_mark_d.as_str().into(),
                },
                SliderMark {
                    point: 100.,
                    label: s.slider_mark_e.as_str().into(),
                },
            ]),
        ));
        let formatted = row().child(
            horizontal_demo().child(
                slider(5, "slider-formatted".into(), self.slider.formatted)
                    .format_tooltip(|value| format!("{value:.0}%").into()),
            ),
        );
        let colors = row().child(
            horizontal_demo().child(
                slider(6, "slider-colors".into(), self.slider.colors)
                    .active_color(rgb(0x13ce66))
                    .inactive_color(rgb(0xff4949)),
            ),
        );
        let readonly = row().child(
            horizontal_demo().child(el_slider().id("slider-readonly").value(70.).disabled(true)),
        );

        let reset = s.tag_reset.clone();
        stack(16.)
            .child(self.section(
                cx,
                "slider-basic",
                &s.slider_basic,
                || "el_slider().value(30.);".into(),
                basic.into_any_element(),
            ))
            .child(self.section(
                cx,
                "slider-input",
                &s.slider_input,
                || "el_slider().value(30.).show_input(true).show_input_controls(true);".into(),
                input.into_any_element(),
            ))
            .child(self.section(
                cx,
                "slider-sizes",
                &s.slider_sizes,
                || "el_slider().large();\nel_slider();\nel_slider().small();".into(),
                sizes.into_any_element(),
            ))
            .child(self.section(
                cx,
                "slider-steps",
                &s.slider_steps,
                || "el_slider().step(10.).show_stops(true);".into(),
                steps.into_any_element(),
            ))
            .child(self.section(
                cx,
                "slider-range",
                &s.slider_range,
                || "div().w(px(240.)).overflow_hidden().child(\n    el_slider().id(\"range\").range(0., 100.)\n);".into(),
                range.into_any_element(),
            ))
            .child(self.section(
                cx,
                "slider-vertical",
                &s.slider_vertical,
                || "el_slider().vertical(true).height(180.);".into(),
                vertical.into_any_element(),
            ))
            .child(self.section(
                cx,
                "slider-marks",
                &s.slider_marks,
                || "el_slider().marks([\n    SliderMark { point: 25., label: \"25%\".into() },\n    SliderMark { point: 50., label: \"50%\".into() },\n]);".into(),
                marks.into_any_element(),
            ))
            .child(self.section(
                cx,
                "slider-formatted",
                &s.slider_formatted,
                || "el_slider().value(40.).format_tooltip(|v| format!(\"{v:.0}%\"));".into(),
                formatted.into_any_element(),
            ))
            .child(self.section(
                cx,
                "slider-colors",
                &s.slider_colors,
                || "el_slider().value(55.).active_color(rgb(0x13ce66)).inactive_color(rgb(0xff4949));"
                    .into(),
                colors.into_any_element(),
            ))
            .child(self.section(
                cx,
                "slider-readonly",
                &s.slider_readonly,
                || "el_slider().value(70.).disabled(true);".into(),
                readonly.into_any_element(),
            ))
            .child(
                row().child(
                    el_button()
                        .id("slider-reset")
                        .small()
                        .label(reset.as_str())
                        .icon(el_icon("refresh-left"))
                        .onclick(cx.listener(|this, _, _, cx| {
                            this.slider = Default::default();
                            cx.notify();
                        })),
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    #[gpui::test]
    fn formatted_horizontal_slider_has_width_and_drags_inside_a_wrapping_row(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Harness {
            value: Rc<RefCell<f32>>,
            bounds: Rc<RefCell<Option<gpui::Bounds<gpui::Pixels>>>>,
        }
        impl gpui::Render for Harness {
            fn render(
                &mut self,
                _: &mut gpui::Window,
                _: &mut gpui::Context<Self>,
            ) -> impl IntoElement {
                let value = self.value.clone();
                let current = value.borrow().clone();
                let measured = self.bounds.clone();
                div().w(px(600.)).child(
                    row().child(
                        horizontal_demo()
                            .child(
                                el_slider()
                                    .id("row-slider")
                                    .value(current)
                                    .format_tooltip(|value| format!("{value:.0}%").into())
                                    .oninput(move |reported, _, _| {
                                        let gpui_el::SliderValue::Single(reported) = reported
                                        else {
                                            return;
                                        };
                                        *value.borrow_mut() = reported;
                                    }),
                            )
                            .child(
                                gpui::canvas(
                                    move |bounds, _, _| {
                                        *measured.borrow_mut() = Some(bounds);
                                    },
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .inset_0(),
                            ),
                    ),
                )
            }
        }
        let value = Rc::new(RefCell::new(30.));
        let bounds = Rc::new(RefCell::new(None));
        let (_, view) = cx.add_window_view({
            let value = value.clone();
            let bounds = bounds.clone();
            move |_, _| Harness { value, bounds }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            bounds
                .borrow()
                .expect("slider probe should paint")
                .size
                .width,
            px(300.),
            "a horizontal slider in a wrapping row must not collapse to zero width"
        );
        view.simulate_mouse_down(
            gpui::point(px(150.), px(16.)),
            gpui::MouseButton::Left,
            gpui::Modifiers::default(),
        );
        // The 300 px row reserves half a 30 px handle area at each runway
        // end, so 210 px from the row start is 72 % of the 270 px runway.
        view.simulate_event(gpui::MouseMoveEvent {
            position: gpui::point(px(210.), px(16.)),
            pressed_button: Some(gpui::MouseButton::Left),
            ..Default::default()
        });
        assert_eq!(*value.borrow(), 72.);
        view.simulate_mouse_up(
            gpui::point(px(210.), px(16.)),
            gpui::MouseButton::Left,
            gpui::Modifiers::default(),
        );
        assert_eq!(*value.borrow(), 72.);
    }
}

//! A compact single-selection capsule for forms and dense popovers.
//!
//! The geometry follows a compact segmented control: a gray,
//! hairline-bordered well with edge-to-edge options, 2 px gaps, capsule
//! corners, wrapping, and a 30 px default height. Colors are resolved through
//! this crate's Element Plus theme rather than an application palette.

use std::{rc::Rc, sync::Arc};

use gpui::{
    App, ElementId, FocusHandle, Hsla, IntoElement, RenderOnce, SharedString, Toggled, Window, div,
    prelude::*, px, rgb,
};

use crate::Theme;

/// One selectable capsule option.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapsuleOption {
    value: SharedString,
    label: SharedString,
}

impl CapsuleOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

/// How the capsule track sizes itself inside its parent.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CapsuleWidth {
    /// Stretch the track to the parent's width.
    Fill,
    /// Size the track to the total width of its options.
    #[default]
    Auto,
}

type SelectHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

fn capsule_item_colors(
    is_selected: bool,
    disabled: bool,
    primary: Hsla,
    on_primary: Hsla,
    regular: Hsla,
    disabled_color: Hsla,
) -> (Option<Hsla>, Hsla) {
    if disabled {
        (
            is_selected.then(|| primary.opacity(0.65)),
            if is_selected {
                on_primary
            } else {
                disabled_color
            },
        )
    } else if is_selected {
        (Some(primary), on_primary)
    } else {
        (None, regular)
    }
}

#[derive(Default)]
struct CapsuleState {
    focuses: Vec<FocusHandle>,
}

/// A connected, wrapping single-selection capsule.
#[derive(IntoElement)]
#[must_use]
pub struct CapsuleSegments {
    id: ElementId,
    options: Vec<CapsuleOption>,
    selected: Option<SharedString>,
    width: CapsuleWidth,
    height: f32,
    font_size: Option<f32>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    active_color: Option<Hsla>,
    track_color: Option<Hsla>,
    border_color: Option<Hsla>,
    text_color: Option<Hsla>,
    onselect: Option<SelectHandler>,
}

/// Creates a capsule control.
#[track_caller]
pub fn el_capsule_segments() -> CapsuleSegments {
    CapsuleSegments::new()
}

impl Default for CapsuleSegments {
    fn default() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            options: Vec::new(),
            selected: None,
            width: CapsuleWidth::Auto,
            height: 30.,
            font_size: None,
            disabled: false,
            accessibility_label: None,
            active_color: None,
            track_color: None,
            border_color: None,
            text_color: None,
            onselect: None,
        }
    }
}

impl CapsuleSegments {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = CapsuleOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    /// Marks the controlled selection. Unknown or absent values select nothing.
    pub fn selected(mut self, value: impl Into<SharedString>) -> Self {
        self.selected = Some(value.into());
        self
    }

    pub fn clear_selection(mut self) -> Self {
        self.selected = None;
        self
    }

    /// Sets whether the track fills the parent or hugs its options.
    pub fn width(mut self, width: CapsuleWidth) -> Self {
        self.width = width;
        self
    }

    /// Sets the shared option and track height. Invalid values restore 30 px.
    pub fn height(mut self, height: f32) -> Self {
        self.height = if height.is_finite() && height > 0. {
            height
        } else {
            30.
        };
        self
    }

    /// Overrides the label size; otherwise it follows the height, clamped to 10–13 px.
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = (size.is_finite() && size > 0.).then_some(size);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Overrides the selected segment color; primary by default.
    pub fn active_color(mut self, color: impl Into<Hsla>) -> Self {
        self.active_color = Some(color.into());
        self
    }

    /// Overrides the capsule well fill.
    pub fn track_color(mut self, color: impl Into<Hsla>) -> Self {
        self.track_color = Some(color.into());
        self
    }

    /// Overrides the track hairline.
    pub fn border_color(mut self, color: impl Into<Hsla>) -> Self {
        self.border_color = Some(color.into());
        self
    }

    /// Overrides the unselected label color.
    pub fn text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.text_color = Some(color.into());
        self
    }

    /// Reports every activated option, including an already selected one.
    #[track_caller]
    pub fn onselect(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onselect = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CapsuleSegments {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let CapsuleSegments {
            id,
            options,
            selected,
            width,
            height,
            font_size,
            disabled,
            accessibility_label,
            active_color,
            track_color,
            border_color,
            text_color,
            onselect,
        } = self;
        let state = window.use_keyed_state(id.clone(), cx, |_, _| CapsuleState {
            focuses: Vec::new(),
        });
        state.update(cx, |state, cx| {
            while state.focuses.len() < options.len() {
                state.focuses.push(cx.focus_handle());
            }
            state.focuses.truncate(options.len());
        });
        let theme = Theme::current(cx);
        let font_size = font_size.unwrap_or_else(|| (height * 0.44).clamp(10., 13.));
        let track_border: Hsla = border_color.unwrap_or_else(|| rgb(theme.border(false)).into());
        let track_bg: Hsla =
            track_color.unwrap_or_else(|| rgb(theme.fill(crate::theme::Fill::Base)).into());
        let hover_bg = rgb(theme.fill(crate::theme::Fill::Light));
        let mac_inactive = cfg!(target_os = "macos") && !window.is_window_active();
        let primary: Hsla = if mac_inactive {
            theme.colors().inactive_accent
        } else {
            active_color.unwrap_or(theme.colors().brand)
        };
        let on_primary = if mac_inactive {
            theme.colors().inactive_on_accent
        } else {
            theme.colors().on_brand
        };
        let regular: Hsla = text_color.unwrap_or_else(|| rgb(theme.regular_text()).into());
        let disabled_color: Hsla = rgb(theme.disabled_text()).into();
        let values: Vec<SharedString> = options.iter().map(|option| option.value.clone()).collect();
        let selected_index = selected
            .as_ref()
            .and_then(|value| values.iter().position(|candidate| candidate == value));
        let roving_index = selected_index
            .unwrap_or(0)
            .min(values.len().saturating_sub(1));
        // gpui-fast's div `tab_stop` doesn't apply to a tracked handle; keep
        // the roving tab stop in sync so exactly one radio per group is
        // reachable by Tab navigation.
        let roving = roving_index;
        let group_disabled = disabled;
        state.update(cx, |state, _| {
            for (index, focus) in state.focuses.iter_mut().enumerate() {
                crate::sync_tab_stop(focus, !group_disabled && index == roving);
            }
        });
        let key_focuses = state.read(cx).focuses.clone();
        let key_values = values.clone();
        let key_selected = selected.clone();
        let key_handler = onselect.clone();
        let mut track = div()
            .id(id.clone())
            .min_w_0()
            .max_w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(2.))
            .rounded(px(height / 2.))
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .border_1()
            .border_color(track_border)
            .bg(track_bg)
            .role(gpui::Role::RadioGroup)
            .on_key_down(move |event: &gpui::KeyDownEvent, window, cx| {
                if disabled || key_focuses.is_empty() || key_values.is_empty() {
                    return;
                }
                let current = key_selected
                    .as_ref()
                    .and_then(|value| key_values.iter().position(|candidate| candidate == value))
                    .unwrap_or(0);
                let next = match event.keystroke.key.as_str() {
                    "left" | "up" => (current + key_values.len() - 1) % key_values.len(),
                    "right" | "down" => (current + 1) % key_values.len(),
                    "home" => 0,
                    "end" => key_values.len() - 1,
                    _ => return,
                };
                let Some(focus) = key_focuses.get(next).cloned() else {
                    return;
                };
                focus.focus(window, cx);
                let Some(value) = key_values.get(next).cloned() else {
                    return;
                };
                if key_selected.as_ref() != Some(&value)
                    && let Some(handler) = key_handler.as_ref()
                {
                    handler(value, window, cx);
                }
                window.prevent_default();
                cx.stop_propagation();
                window.refresh();
            })
            .when(width == CapsuleWidth::Fill, |el| el.w_full())
            .when(width == CapsuleWidth::Auto, |el| el.flex_none());
        #[cfg(test)]
        {
            let selector = format!("capsule-track-{id}");
            track = track.debug_selector(move || selector);
        }
        if let Some(label) = accessibility_label {
            track = track.aria_label(label);
        }
        for (index, option) in options.into_iter().enumerate() {
            let value = option.value.clone();
            let is_selected = selected.as_ref() == Some(&option.value);
            let (segment_bg, segment_text) = capsule_item_colors(
                is_selected,
                disabled,
                primary,
                on_primary,
                regular,
                disabled_color,
            );
            let focused = state
                .read(cx)
                .focuses
                .get(index)
                .is_some_and(|focus| focus.is_focused(window));
            let Some(focus) = state.read(cx).focuses.get(index).cloned() else {
                continue;
            };
            let mut item = div()
                .id(ElementId::NamedChild(
                    Arc::new(id.clone()),
                    option.value.clone(),
                ))
                .flex()
                .items_center()
                .justify_center()
                .when(width == CapsuleWidth::Fill, |el| el.flex_1().min_w_0())
                .h(px(height))
                .px(px(8.))
                .pt(px(0.))
                .pb(px(2.))
                .line_height(px(font_size + 4.))
                .rounded(px(height / 2.))
                .border_1()
                .border_color(gpui::transparent_black())
                .text_color(segment_text)
                .track_focus(&focus)
                .tab_stop(!disabled && index == roving_index)
                .role(gpui::Role::RadioButton)
                .aria_toggled(if is_selected {
                    Toggled::True
                } else {
                    Toggled::False
                })
                .aria_label(option.label.clone())
                .child(div().text_size(px(font_size)).child(option.label))
                .when(!disabled && !is_selected, |el| {
                    el.hover(|style| style.bg(hover_bg).text_color(primary))
                })
                .when_some(segment_bg, |el, bg| el.bg(bg))
                .when(focused && !disabled, |el| el.border_color(primary));
            if !disabled && let Some(handler) = onselect.clone() {
                let click_focus = focus.clone();
                item = item.on_click(move |_, window, cx| {
                    click_focus.focus(window, cx);
                    cx.stop_propagation();
                    handler(value.clone(), window, cx);
                });
            }
            track = track.child(item);
        }
        // A block-level flex track with an auto width would fill its parent.
        // The row frame keeps the track a flex item so Auto can hug its
        // options; Fill promotes that frame to the parent's full width.
        div()
            .flex()
            .flex_none()
            .min_w_0()
            .when(width == CapsuleWidth::Fill, |el| el.w_full())
            .child(track)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_color_role_is_optional() {
        let accent = rgb(0x67c23a);
        let widget = el_capsule_segments().active_color(accent);
        assert_eq!(widget.active_color, Some(accent.into()));
    }

    #[test]
    fn width_defaults_to_auto_and_supports_fill() {
        assert_eq!(CapsuleWidth::default(), CapsuleWidth::Auto);
        let capsule = el_capsule_segments();
        assert_eq!(capsule.width, CapsuleWidth::Auto);
        let capsule = capsule.width(CapsuleWidth::Fill);
        assert_eq!(capsule.width, CapsuleWidth::Fill);
    }

    #[test]
    fn disabled_selection_keeps_a_muted_primary() {
        let primary: Hsla = rgb(0x409eff).into();
        let on_primary: Hsla = rgb(0xffffff).into();
        let regular: Hsla = rgb(0x303133).into();
        let disabled_color: Hsla = rgb(0xa8abb2).into();
        let (bg, text) =
            capsule_item_colors(true, true, primary, on_primary, regular, disabled_color);
        let bg = bg.expect("disabled selected background");
        assert_eq!(bg.a, 0.65);
        assert_eq!(text, on_primary);
        assert_eq!(
            capsule_item_colors(false, true, primary, on_primary, regular, disabled_color).0,
            None
        );
        assert_eq!(
            capsule_item_colors(true, false, primary, on_primary, regular, disabled_color).0,
            Some(primary)
        );
    }

    #[gpui::test]
    fn fill_stretches_to_the_parent_while_auto_hugs_the_options(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let options = || {
                    [
                        CapsuleOption::new("daily", "Daily"),
                        CapsuleOption::new("interval", "Interval"),
                        CapsuleOption::new("once", "Once"),
                    ]
                };
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(
                        el_capsule_segments()
                            .id("auto")
                            .width(CapsuleWidth::Auto)
                            .options(options()),
                    )
                    .child(
                        el_capsule_segments()
                            .id("fill")
                            .width(CapsuleWidth::Fill)
                            .options(options()),
                    )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(400.), px(200.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let auto = view
            .debug_bounds("capsule-track-auto")
            .expect("auto capsule track");
        let fill = view
            .debug_bounds("capsule-track-fill")
            .expect("fill capsule track");
        assert!(auto.size.width < px(400.), "{:?}", auto.size.width);
        assert_eq!(fill.size.width, px(400.));
    }

    #[test]
    fn style_setters_are_independent_and_invalid_sizes_fall_back() {
        let capsule = el_capsule_segments()
            .height(24.)
            .font_size(11.)
            .selected("interval")
            .disabled(true);
        assert_eq!(capsule.height, 24.);
        assert_eq!(capsule.font_size, Some(11.));
        assert_eq!(capsule.selected.as_deref(), Some("interval"));
        assert!(capsule.disabled);
        let capsule = capsule.height(f32::NAN).font_size(0.);
        assert_eq!(capsule.height, 30.);
        assert_eq!(capsule.font_size, None);
    }

    #[gpui::test]
    fn pointer_and_keyboard_activation_report_values(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;
        struct Harness {
            selected: Rc<RefCell<Option<SharedString>>>,
            events: Rc<RefCell<Vec<SharedString>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let selected = self.selected.clone();
                let events = self.events.clone();
                let current = selected.borrow().clone().unwrap_or_default();
                div().p(px(20.)).child(
                    el_capsule_segments()
                        .id("frequency")
                        .options([
                            CapsuleOption::new("daily", "Daily"),
                            CapsuleOption::new("interval", "Interval"),
                            CapsuleOption::new("once", "Once"),
                        ])
                        .selected(current)
                        .onselect(move |value, _, _| {
                            *selected.borrow_mut() = Some(value.clone());
                            events.borrow_mut().push(value);
                        }),
                )
            }
        }
        let selected = Rc::new(RefCell::new(None));
        let events = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let selected = selected.clone();
            let events = events.clone();
            move |_, _| Harness { selected, events }
        });
        view.simulate_click(gpui::point(px(35.), px(35.)), gpui::Modifiers::default());
        assert_eq!(selected.borrow().as_deref(), Some("daily"));
        view.simulate_click(gpui::point(px(95.), px(35.)), gpui::Modifiers::default());
        assert_eq!(selected.borrow().as_deref(), Some("interval"));
        let keystroke = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap()
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.simulate_event(gpui::KeyUpEvent { keystroke });
        assert_eq!(events.borrow().len(), 3);
    }

    #[gpui::test]
    fn disabled_capsules_do_not_report_activation(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;
        struct Harness {
            events: Rc<RefCell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let events = self.events.clone();
                div().p(px(20.)).child(
                    el_capsule_segments()
                        .id("disabled-frequency")
                        .options([CapsuleOption::new("daily", "Daily")])
                        .disabled(true)
                        .onselect(move |_, _, _| *events.borrow_mut() += 1),
                )
            }
        }
        let events = Rc::new(RefCell::new(0));
        let (_, view) = cx.add_window_view({
            let events = events.clone();
            move |_, _| Harness { events }
        });
        view.simulate_click(gpui::point(px(35.), px(35.)), gpui::Modifiers::default());
        assert_eq!(*events.borrow(), 0);
    }
}

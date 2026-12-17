//! Selectable, copyable read-only text shared by feedback components.
//!
//! The widget renders one [`gpui::StyledText`] and paints a translucent brand
//! selection highlight behind the selected byte range. Pointer drags update the
//! anchor/head offsets with the shaped [`gpui::TextLayout`], while the platform
//! primary shortcut (`Cmd+C` on macOS, `Ctrl+C` elsewhere) copies the selection
//! and `Cmd/Ctrl+A` selects the whole string.

use std::ops::Range;

use gpui::{
    App, ClipboardItem, ElementId, FocusHandle, HighlightStyle, IntoElement, MouseButton, Pixels,
    Point, RenderOnce, SharedString, StyledText, TextLayout, Window, div, prelude::*, px, rgb,
};

use crate::{Theme, tokens};

struct SelectableTextState {
    text: SharedString,
    focus: FocusHandle,
    anchor: usize,
    head: usize,
    dragging: bool,
}

impl SelectableTextState {
    fn new(text: SharedString, focus: FocusHandle) -> Self {
        Self {
            text,
            focus,
            anchor: 0,
            head: 0,
            dragging: false,
        }
    }

    fn selection(&self) -> Range<usize> {
        let start = self.anchor.min(self.head).min(self.text.len());
        let end = self.anchor.max(self.head).min(self.text.len());
        start..end
    }

    fn index(&self, layout: &TextLayout, position: Point<Pixels>) -> usize {
        let bounds = layout.bounds();
        if position.y < bounds.top() {
            return 0;
        }
        if position.y >= bounds.bottom() {
            return self.text.len();
        }
        let index = layout
            .index_for_position(position)
            .unwrap_or_else(|edge| edge);
        self.text.floor_char_boundary(index.min(self.text.len()))
    }
}

/// How the text wraps inside its host surface.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SelectableTextWrap {
    /// Single-line text that does not wrap.
    #[default]
    SingleLine,
    /// Multi-line text that wraps at the host's available width.
    Wrap,
}

/// One selectable read-only text run.
///
/// Hosts build it with [`el_selectable_text`] and render it in place of the
/// plain string they previously passed to Alert, Message, MessageBox or
/// DialogWindow.
#[derive(IntoElement)]
#[must_use]
pub struct SelectableText {
    id: ElementId,
    text: SharedString,
    wrap: SelectableTextWrap,
    text_size: f32,
    line_height: f32,
    color: Option<gpui::Hsla>,
    font_weight: Option<gpui::FontWeight>,
    line_clamp: Option<usize>,
}

/// Creates selectable read-only text with a call-site-stable state key.
#[track_caller]
pub fn el_selectable_text(text: impl Into<SharedString>) -> SelectableText {
    SelectableText {
        id: ElementId::CodeLocation(*std::panic::Location::caller()),
        text: text.into(),
        wrap: SelectableTextWrap::SingleLine,
        text_size: tokens::font_size::BASE,
        line_height: 20.,
        color: None,
        font_weight: None,
        line_clamp: None,
    }
}

impl SelectableText {
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn wrap(mut self, wrap: SelectableTextWrap) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn single_line(self) -> Self {
        self.wrap(SelectableTextWrap::SingleLine)
    }

    pub fn wrapped(self) -> Self {
        self.wrap(SelectableTextWrap::Wrap)
    }

    pub fn text_size(mut self, size: f32) -> Self {
        if size.is_finite() && size > 0. {
            self.text_size = size;
        }
        self
    }

    pub fn line_height(mut self, height: f32) -> Self {
        if height.is_finite() && height > 0. {
            self.line_height = height;
        }
        self
    }

    pub fn color(mut self, color: impl Into<gpui::Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn font_weight(mut self, weight: gpui::FontWeight) -> Self {
        self.font_weight = Some(weight);
        self
    }

    pub fn line_clamp(mut self, lines: usize) -> Self {
        self.line_clamp = (lines > 0).then_some(lines);
        self
    }
}

impl RenderOnce for SelectableText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let selection_color = theme
            .colors()
            .brand
            .opacity(if theme.dark { 0.42 } else { 0.28 });
        let text_color = self
            .color
            .unwrap_or_else(|| rgb(theme.regular_text()).into());
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| {
            SelectableTextState::new(self.text.clone(), cx.focus_handle())
        });
        if state.read(cx).text != self.text {
            state.update(cx, |state, _| {
                state.text = self.text.clone();
                state.anchor = 0;
                state.head = 0;
                state.dragging = false;
            });
        }
        let focus = state.read(cx).focus.clone();
        let selected = state.read(cx).selection();
        let highlights = (!selected.is_empty())
            .then(|| {
                vec![(
                    selected,
                    HighlightStyle {
                        background_color: Some(selection_color),
                        ..Default::default()
                    },
                )]
            })
            .unwrap_or_default();
        let styled = StyledText::new(self.text.clone()).with_highlights(highlights);
        let layout = styled.layout().clone();
        let wrap = self.wrap;
        let text_len = self.text.len();

        let down_state = state.clone();
        let move_state = state.clone();
        let up_state = state.clone();
        let out_state = state.clone();
        let select_all_state = state.clone();
        let copy_state = state.clone();
        let layout_for_down = layout.clone();
        let layout_for_move = layout.clone();
        let layout_for_up = layout.clone();
        let layout_for_out = layout;

        div()
            .id(self.id)
            .track_focus(&focus)
            .tab_stop(false)
            .on_key_down(move |event, window, cx| {
                let key = event.keystroke.key.as_str();
                let modifiers = event.keystroke.modifiers;
                if key == "c" && modifiers.secondary(cx) {
                    let state = copy_state.read(cx);
                    let range = state.selection();
                    if !range.is_empty()
                        && let Some(text) = state.text.get(range)
                    {
                        cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
                    }
                    cx.stop_propagation();
                } else if key == "a" && modifiers.secondary(cx) {
                    select_all_state.update(cx, |state, _| {
                        state.anchor = 0;
                        state.head = text_len;
                        state.dragging = false;
                    });
                    window.refresh();
                    cx.stop_propagation();
                } else if key == "escape" {
                    copy_state.update(cx, |state, _| {
                        state.anchor = 0;
                        state.head = 0;
                        state.dragging = false;
                    });
                    window.blur(cx);
                    window.refresh();
                    cx.stop_propagation();
                }
            })
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                let focus = down_state.read(cx).focus.clone();
                focus.focus(window, cx);
                down_state.update(cx, |state, _| {
                    let index = state.index(&layout_for_down, event.position);
                    if !event.modifiers.shift {
                        state.anchor = index;
                    }
                    state.head = index;
                    state.dragging = true;
                });
                window.refresh();
                cx.stop_propagation();
            })
            .on_mouse_move(move |event, window, cx| {
                if !move_state.read(cx).dragging || !event.dragging() {
                    return;
                }
                let index = move_state.read(cx).index(&layout_for_move, event.position);
                if move_state.read(cx).head != index {
                    move_state.update(cx, |state, _| state.head = index);
                    window.refresh();
                }
            })
            .on_mouse_up(MouseButton::Left, move |event, window, cx| {
                if up_state.read(cx).dragging {
                    up_state.update(cx, |state, _| {
                        state.head = state.index(&layout_for_up, event.position);
                        state.dragging = false;
                    });
                    window.refresh();
                }
            })
            .on_mouse_up_out(MouseButton::Left, move |event, window, cx| {
                if out_state.read(cx).dragging {
                    out_state.update(cx, |state, _| {
                        state.head = state.index(&layout_for_out, event.position);
                        state.dragging = false;
                    });
                    window.refresh();
                }
            })
            .when(wrap == SelectableTextWrap::Wrap, |el| {
                el.min_w_0()
                    .whitespace_normal()
                    .when_some(self.line_clamp, |el, lines| {
                        el.line_clamp(lines).overflow_hidden()
                    })
            })
            .when(wrap == SelectableTextWrap::SingleLine, |el| {
                el.whitespace_nowrap()
            })
            .text_size(px(self.text_size))
            .line_height(px(self.line_height))
            .text_color(text_color)
            .when_some(self.font_weight, |el, weight| el.font_weight(weight))
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .cursor_text()
            .child(styled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{KeyDownEvent, KeyUpEvent, Keystroke, MouseDownEvent, MouseMoveEvent, MouseUpEvent};

    struct Harness;

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().w(px(300.)).child(
                el_selectable_text("first line\nsecond line")
                    .id("selectable-text-test")
                    .wrapped(),
            )
        }
    }

    #[gpui::test]
    fn drag_and_select_all_copy_the_selected_text(cx: &mut gpui::TestAppContext) {
        let (_, mut view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: Point::new(px(10.), px(8.)),
            click_count: 1,
            ..Default::default()
        });
        view.simulate_event(MouseMoveEvent {
            position: Point::new(px(150.), px(24.)),
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        });
        view.simulate_event(MouseUpEvent {
            button: MouseButton::Left,
            position: Point::new(px(150.), px(24.)),
            click_count: 1,
            ..Default::default()
        });
        let press = |view: &mut gpui::VisualTestContext, key| {
            let keystroke =
                view.update(|_, cx| Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
            view.simulate_event(KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            });
            view.simulate_event(KeyUpEvent { keystroke });
        };
        let (copy, select_all) = if cfg!(target_os = "macos") {
            ("cmd-c", "cmd-a")
        } else {
            ("ctrl-c", "ctrl-a")
        };
        view.update(|window, cx| window.draw(cx).clear(cx));
        press(&mut view, copy);
        let copied = view.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
        assert!(copied.is_some());
        press(&mut view, select_all);
        press(&mut view, copy);
        let all = view.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
        assert_eq!(all.as_deref(), Some("first line\nsecond line"));
    }
}

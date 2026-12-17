use std::ops::Range;

use gpui::{
    App, ClipboardItem, Context, FocusHandle, IntoElement, KeyBinding, MouseButton, Pixels, Point,
    RenderOnce, SharedString, StyledText, TextLayout, Window, actions, div, prelude::*, px, rgb,
    rgba,
};
use gpui_el::{
    Locale, Space, SpaceAlignment, TransitionEffect, el_button, el_card, el_icon, el_space, el_tag,
    el_text, el_transition, tokens,
};

pub(crate) use crate::row::row;
use crate::{Gallery, copy::strings, syntax};

actions!(gallery_code, [CopySelection, SelectAll]);

pub(crate) fn bind(cx: &mut App) {
    let (copy, all) = if cfg!(target_os = "macos") {
        ("cmd-c", "cmd-a")
    } else {
        ("ctrl-c", "ctrl-a")
    };
    cx.bind_keys([
        KeyBinding::new(copy, CopySelection, Some("GalleryCode")),
        KeyBinding::new(all, SelectAll, Some("GalleryCode")),
    ]);
}

struct Selection {
    text: SharedString,
    focus: FocusHandle,
    anchor: usize,
    head: usize,
    dragging: bool,
}

impl Selection {
    fn range(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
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

#[derive(IntoElement)]
struct CodeBlock {
    id: &'static str,
    text: SharedString,
    dark: bool,
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = (self.id, 2_u32);
        let state = window.use_keyed_state(id, cx, |_, cx| Selection {
            text: self.text.clone(),
            focus: cx.focus_handle(),
            anchor: 0,
            head: 0,
            dragging: false,
        });
        if state.read(cx).text != self.text {
            state.update(cx, |state, _| {
                state.text = self.text.clone();
                state.anchor = 0;
                state.head = 0;
                state.dragging = false;
            });
        }
        let selection = state.read(cx);
        let focus = selection.focus.clone();
        let range = selection.range();
        // Token colors and the selection background merge into one sorted,
        // disjoint range list: StyledText computes one text run per range and
        // requires them to be ordered and non-overlapping.
        let selected = (!range.is_empty()).then(|| {
            (
                range,
                rgba(if self.dark { 0x409eff66 } else { 0x409eff40 }).into(),
            )
        });
        let highlights = syntax::highlights(&self.text, selected, self.dark);
        let styled = StyledText::new(self.text.clone()).with_highlights(highlights);
        let line_count = self.text.matches('\n').count() + 1;
        let gutter = (1..=line_count)
            .map(|number| format!("{number:>2}"))
            .collect::<Vec<_>>()
            .join("\n");
        let layout = styled.layout().clone();
        let (down, move_to, up, outside, select_all, copy) = (
            state.clone(),
            state.clone(),
            state.clone(),
            state.clone(),
            state.clone(),
            state,
        );
        let (down_layout, move_layout, up_layout, out_layout) =
            (layout.clone(), layout.clone(), layout.clone(), layout);
        div()
            .id((self.id, 2_u32))
            .key_context("GalleryCode")
            .track_focus(&focus)
            .tab_stop(true)
            .aria_label(self.text)
            .role(gpui::Role::Label)
            .w_full()
            .min_w_0()
            .flex()
            .p(px(11.))
            .gap(px(12.))
            .border_1()
            .border_color(rgba(0))
            .focus_visible(|s| s.border_color(rgb(0x409eff)))
            .font_family("monospace")
            .text_size(px(13.))
            .line_height(px(20.))
            .cursor_text()
            .child(
                // Line numbers stay fixed while the code scrolls horizontally.
                div()
                    .flex_none()
                    .w(px(22.))
                    .text_color(rgb(if self.dark { 0x8b949e } else { 0x909399 }))
                    .child(gutter),
            )
            .child(
                // Horizontal scrolling keeps every line on a single row so the
                // gutter stays aligned.
                div()
                    .id((self.id, 3_u32))
                    .flex_1()
                    .min_w_0()
                    .overflow_x_scroll()
                    .on_scroll(|_, _, cx| cx.stop_propagation())
                    .child(styled),
            )
            .on_action(move |_: &CopySelection, _, cx| {
                let state = copy.read(cx);
                if let Some(text) = state
                    .text
                    .get(state.range())
                    .filter(|text| !text.is_empty())
                {
                    cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
                }
            })
            .on_action(move |_: &SelectAll, window, cx| {
                select_all.update(cx, |state, _| {
                    state.anchor = 0;
                    state.head = state.text.len();
                    state.dragging = false;
                });
                window.refresh();
            })
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                down.update(cx, |state, cx| {
                    state.focus.focus(window, cx);
                    let index = state.index(&down_layout, event.position);
                    if !event.modifiers.shift {
                        state.anchor = index;
                    }
                    state.head = index;
                    state.dragging = true;
                });
                window.refresh();
            })
            .on_mouse_move(move |event, window, cx| {
                if !move_to.read(cx).dragging {
                    return;
                }
                if !event.dragging() {
                    move_to.update(cx, |state, _| state.dragging = false);
                    return;
                }
                let index = move_to.read(cx).index(&move_layout, event.position);
                if move_to.read(cx).head != index {
                    move_to.update(cx, |state, _| state.head = index);
                    window.refresh();
                }
            })
            .on_mouse_up(MouseButton::Left, move |event, window, cx| {
                if up.read(cx).dragging {
                    up.update(cx, |state, _| {
                        state.head = state.index(&up_layout, event.position);
                        state.dragging = false;
                    });
                    window.refresh();
                }
            })
            .on_mouse_up_out(MouseButton::Left, move |event, window, cx| {
                if outside.read(cx).dragging {
                    outside.update(cx, |state, _| {
                        state.head = state.index(&out_layout, event.position);
                        state.dragging = false;
                    });
                    window.refresh();
                }
            })
    }
}

pub(crate) fn stack(gap: f32) -> Space {
    el_space()
        .vertical()
        .alignment(SpaceAlignment::Stretch)
        .gap(0., gap)
}

pub(crate) fn font_weight_sample(s: &crate::Copy) -> gpui_el::Card {
    use gpui::FontWeight;
    el_card()
        .never_shadow()
        .header_label(s.font_weight_title.as_str())
        .body(
            stack(8.)
                .child(el_text().label(s.font_weight_note.as_str()))
                .children(
                    [
                        ("400", FontWeight::NORMAL),
                        ("500", FontWeight::MEDIUM),
                        ("600", FontWeight::SEMIBOLD),
                        ("700", FontWeight::BOLD),
                    ]
                    .map(|(weight, font)| {
                        row()
                            .child(el_text().label(weight))
                            // Text only exposes normal/bold; this typography fixture must
                            // request the two intermediate weights directly from GPUI.
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_weight(font)
                                    .child("Project status · 项目状态"),
                            )
                    }),
                ),
        )
}

impl Gallery {
    /// The section that demonstrates a component's unmodified platform
    /// defaults. Other sections can still show explicit overrides.
    pub(crate) fn platform_default_section_id(page: crate::Page) -> Option<&'static str> {
        use crate::Page;
        Some(match page {
            Page::Alert => "alert-basic",
            Page::AutoComplete => "auto-complete-basic",
            Page::Avatar => "avatar-basic",
            Page::Badge => "badge-basic",
            Page::Breadcrumb => "breadcrumb-basic",
            Page::Button => "solid",
            Page::Calendar => "calendar-basic",
            Page::Capsule => "capsule-frequency",
            Page::Card => "card-basic",
            Page::Carousel => "carousel-basic",
            Page::Cascader => "cascader-basic",
            Page::Chart => "chart-line",
            Page::Checkbox => "checkbox-basic",
            Page::Collapse => "collapse-basic",
            Page::ColorPicker => "color-picker-basic",
            Page::Container => "container",
            Page::DatePicker => "date-picker-basic",
            Page::Dialog => "dialog-basic",
            Page::Drawer => "drawer-basic",
            Page::Dropdown => "dropdown-basic",
            Page::Empty => "empty-default",
            Page::FilePicker => "file-picker-directory",
            Page::Form => "form-horizontal",
            Page::Icon => "icon-catalog",
            Page::Image => "image-basic",
            Page::InfiniteScroll => "infinite-scroll-basic",
            Page::Init => "init-example",
            Page::Input => "input-basic",
            Page::InputNumber => "input-number-basic",
            Page::Layout => "grid-basic",
            Page::Link => "link-basic",
            Page::Loading => "mask",
            Page::Marquee => "marquee-basic",
            Page::Menu => "menu-vertical",
            Page::Message => "message-basic",
            Page::MessageBox => "message-box-basic",
            Page::Notification => "notification-basic",
            Page::Pagination => "pagination-basic",
            Page::Popconfirm => "popconfirm-basic",
            Page::Popover => "popover-basic",
            Page::Progress => "progress-line",
            Page::Radio => "radio-basic",
            Page::Rate => "rate-basic",
            Page::Result => "result-success",
            Page::ScenarioForm | Page::ScenarioTable => "scenario-nested",
            Page::Scrollbar => "scrollbar-basic",
            Page::Select => "select-basic",
            Page::SettingsList => "settings-general",
            Page::Skeleton => "skeleton-basic",
            Page::Slider => "slider-basic",
            Page::Space => "space-presets",
            Page::Splitter => "splitter-basic",
            Page::Statistic => "statistic-basic",
            Page::Steps => "steps-basic",
            Page::Switch => "switch-basic",
            Page::Table => "table-basic",
            Page::Tabs => "tabs-basic",
            Page::Tag => "tag-basic",
            Page::Text => "text-basic",
            Page::TimePicker => "time-picker-basic",
            Page::Timeline => "timeline-basic",
            Page::TitleBar => "titlebar-demo",
            Page::Tooltip => "tooltip-basic",
            Page::Tour => "tour-basic",
            Page::Transfer => "transfer-basic",
            Page::Tree => "tree-basic",
            Page::TreeSelect => "tree-select-basic",
        })
    }

    pub(crate) fn section(
        &self,
        cx: &Context<Self>,
        id: &'static str,
        title: &str,
        example: impl FnOnce() -> String,
        controls: impl IntoElement,
    ) -> Space {
        let s = strings(Locale::current(cx));
        let expanded = self.expanded.contains(id);
        let is_platform_default = Self::platform_default_section_id(self.page) == Some(id);
        // Keep the source mounted through the closing transition; the copy
        // button retains a separate reference to the original source.
        let snippet: SharedString = example().into();
        let copy_snippet = snippet.clone();
        let title_row = row()
            .child(el_text().large().bold(true).label(title.to_owned()))
            .when(is_platform_default, |row| {
                row.child(el_tag().small().info().label(
                    if Locale::current(cx) == Locale::SimplifiedChinese {
                        "平台默认"
                    } else {
                        "Platform default"
                    },
                ))
            });
        stack(tokens::spacing::DEFAULT).child(title_row).child(
            el_card()
                .id((id, 4_u32))
                .never_shadow()
                .body(
                    stack(12.).child(controls).child(
                        el_transition((id, 3_u32), expanded, TransitionEffect::Collapse)
                            .fast()
                            .child(
                                stack(4.)
                                    .child(el_text().small().bold(true).info().label("RUST"))
                                    .child(CodeBlock {
                                        id,
                                        text: snippet,
                                        dark: self.dark,
                                    }),
                            ),
                    ),
                )
                .footer(
                    row()
                        .child(
                            el_button()
                                .id((id, 0_u32))
                                .small()
                                .text()
                                .label(if expanded {
                                    s.hide_code.as_str()
                                } else {
                                    s.show_code.as_str()
                                })
                                .icon(el_icon(if expanded { "arrow-up" } else { "arrow-down" }))
                                .onclick(cx.listener(move |this, _, _, cx| {
                                    if !this.expanded.insert(id) {
                                        this.expanded.remove(id);
                                    }
                                    cx.notify();
                                })),
                        )
                        // Copying only makes sense while the source is
                        // visible, so the button joins the toggle then.
                        .when(expanded, |row| {
                            let snippet = copy_snippet.clone();
                            row.child(
                                el_button()
                                    .id((id, 1_u32))
                                    .small()
                                    .text()
                                    .font_size(12.0)
                                    .label(s.copy.as_str())
                                    .icon(el_icon("document-copy"))
                                    .onclick(move |_, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            snippet.to_string(),
                                        ))
                                    }),
                            )
                        }),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        KeyDownEvent, KeyUpEvent, Keystroke, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Render,
        point,
    };

    const SAMPLE: &str = "    确认\nel_tag().small()\nnext line";

    struct SnippetDemo;

    impl Render for SnippetDemo {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(300.)).child(CodeBlock {
                id: "test-code",
                text: SAMPLE.into(),
                dark: false,
            })
        }
    }

    #[gpui::test]
    fn drag_copies_only_selected_source_and_select_all_copies_everything(
        cx: &mut gpui::TestAppContext,
    ) {
        let (_, mut view) = cx.add_window_view(|_, cx| {
            bind(cx);
            SnippetDemo
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let start = point(px(50.), px(22.));
        let end = point(px(250.), px(42.));
        view.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: end,
            click_count: 1,
            ..Default::default()
        });
        view.simulate_event(MouseMoveEvent {
            position: start,
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        });
        view.simulate_event(MouseUpEvent {
            button: MouseButton::Left,
            position: start,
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
        let clipboard = |view: &mut gpui::VisualTestContext| {
            view.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
        };
        view.update(|window, cx| window.draw(cx).clear(cx));
        press(&mut view, copy);
        assert_eq!(
            clipboard(&mut view).as_deref(),
            Some("    确认\nel_tag().small()")
        );
        press(&mut view, select_all);
        press(&mut view, copy);
        assert_eq!(clipboard(&mut view).as_deref(), Some(SAMPLE));
    }
}

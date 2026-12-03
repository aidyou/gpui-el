use gpui::{Context, div, prelude::*, px};
use gpui_el::{Space, TabPane, TabValue, TabsPosition, TabsType, el_space, el_tabs};

use crate::{Gallery, copy::Copy, demo::stack};

pub(crate) struct State {
    editable: Vec<i64>,
    active: i64,
    next: i64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            editable: vec![1, 2],
            active: 1,
            next: 3,
        }
    }
}

fn tab_number(value: TabValue) -> Option<i64> {
    match value {
        TabValue::Number(value) => Some(value),
        TabValue::String(_) => None,
    }
}

impl Gallery {
    pub(crate) fn tabs(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let editable_tabs = {
            let mut tabs = el_tabs()
                .id("tabs-editable-demo")
                .kind(TabsType::Card)
                .editable(true)
                .active(self.tabs.active);
            for (index, name) in self.tabs.editable.iter().copied().enumerate() {
                let mut pane =
                    TabPane::new(name, format!("Tab {name}")).content(format!("Pane {name}"));
                if index == 1 {
                    pane = pane.lazy(true);
                }
                tabs = tabs.pane(pane);
            }
            let change = cx.entity();
            tabs = tabs.onchange(move |value, cx| {
                let Some(value) = tab_number(value) else {
                    return;
                };
                change.update(cx, |this, cx| {
                    this.tabs.active = value;
                    cx.notify();
                });
            });
            let remove = cx.entity();
            tabs = tabs.onremove(move |value, _, cx| {
                let Some(value) = tab_number(value) else {
                    return;
                };
                remove.update(cx, |this, cx| {
                    let state = &mut this.tabs;
                    let Some(index) = state.editable.iter().position(|name| *name == value) else {
                        return;
                    };
                    state.editable.remove(index);
                    if state.active == value {
                        state.active = state
                            .editable
                            .get(index.saturating_sub(1))
                            .or_else(|| state.editable.first())
                            .copied()
                            .unwrap_or(0);
                    }
                    cx.notify();
                });
            });
            let add = cx.entity();
            tabs.onadd(move |_, cx| {
                add.update(cx, |this, cx| {
                    let state = &mut this.tabs;
                    state.editable.push(state.next);
                    state.active = state.next;
                    state.next += 1;
                    cx.notify();
                });
            })
        };
        stack(16.)
            .child(self.section(
                cx,
                "tabs-basic",
                &s.tabs_basic,
                || "el_tabs().pane(TabPane::new(\"first\", \"First\").content(\"First pane\"));".into(),
                el_tabs()
                    .id("tabs-basic-demo")
                    .pane(TabPane::new("first", s.tabs_first.as_str()).content(s.tabs_first_content.as_str()))
                    .pane(TabPane::new("second", s.tabs_second.as_str()).content(s.tabs_second_content.as_str()))
                    .pane(TabPane::new("disabled", s.tabs_disabled.as_str()).disabled(true).content(s.tabs_disabled_content.as_str())),
            ))
            .child(self.section(
                cx,
                "tabs-header-only",
                &s.tabs_header_only,
                || "el_tabs().active(0).header_only(true)\n    .pane(TabPane::new(0, \"Overview\"))\n    .pane(TabPane::new(1, \"Settings\"));\n// The body is rendered by the host below the strip.".into(),
                el_tabs()
                    .id("tabs-header-only-demo")
                    .active(0)
                    .header_only(true)
                    .pane(TabPane::new(0, "Overview"))
                    .pane(TabPane::new(1, "Settings")),
            ))
            .child(self.section(
                cx,
                "tabs-overflow",
                &s.tabs_overflow,
                || "el_tabs() // overflow scrolls with prev/next buttons".into(),
                {
                    let mut tabs = el_tabs().id("tabs-overflow-demo");
                    for index in 0..10 {
                        tabs = tabs.pane(
                            TabPane::new(index, format!("Tab {index}"))
                                .content(format!("Pane {index}")),
                        );
                    }
                    div().w(px(360.)).child(tabs)
                },
            ))
            .child(self.section(
                cx,
                "tabs-card",
                &s.tabs_card,
                || "el_tabs().kind(TabsType::Card).stretch(true);".into(),
                el_tabs()
                    .id("tabs-card-demo")
                    .kind(TabsType::Card)
                    .stretch(true)
                    .pane(TabPane::new("first", s.tabs_first.as_str()).content(s.tabs_first_content.as_str()))
                    .pane(TabPane::new("second", s.tabs_second.as_str()).content(s.tabs_second_content.as_str())),
            ))
            .child(self.section(
                cx,
                "tabs-border-card",
                &s.tabs_border_card,
                || "el_tabs().kind(TabsType::BorderCard);".into(),
                el_tabs()
                    .id("tabs-border-card-demo")
                    .kind(TabsType::BorderCard)
                    .pane(TabPane::new("first", s.tabs_first.as_str()).content(s.tabs_first_content.as_str()))
                    .pane(TabPane::new("second", s.tabs_second.as_str()).content(s.tabs_second_content.as_str())),
            ))
            .child(self.section(
                cx,
                "tabs-pill",
                &s.tabs_pill,
                || "el_tabs().kind(TabsType::Pill).stretch(true);".into(),
                el_tabs()
                    .id("tabs-pill-demo")
                    .kind(TabsType::Pill)
                    .stretch(true)
                    .pane(TabPane::new("first", s.tabs_first.as_str()).content(s.tabs_first_content.as_str()))
                    .pane(TabPane::new("second", s.tabs_second.as_str()).content(s.tabs_second_content.as_str())),
            ))
            .child(self.section(
                cx,
                "tabs-position",
                &s.tabs_position,
                || "el_tabs().position(TabsPosition::Left);".into(),
                el_space().gap(16., 16.).wrap(true).children([
                    el_tabs().id("tabs-left").position(TabsPosition::Left).pane(TabPane::new("first", s.tabs_first.as_str()).content(s.tabs_first_content.as_str())).pane(TabPane::new("second", s.tabs_second.as_str()).content(s.tabs_second_content.as_str())),
                    el_tabs().id("tabs-right").position(TabsPosition::Right).pane(TabPane::new("first", s.tabs_first.as_str()).content(s.tabs_first_content.as_str())).pane(TabPane::new("second", s.tabs_second.as_str()).content(s.tabs_second_content.as_str())),
                    el_tabs().id("tabs-bottom").position(TabsPosition::Bottom).pane(TabPane::new("first", s.tabs_first.as_str()).content(s.tabs_first_content.as_str())).pane(TabPane::new("second", s.tabs_second.as_str()).content(s.tabs_second_content.as_str())),
                ]),
            ))
            .child(self.section(
                cx,
                "tabs-editable",
                &s.tabs_editable,
                || "el_tabs().editable(true).onremove(...).onadd(...);".into(),
                editable_tabs,
            ))
    }
}

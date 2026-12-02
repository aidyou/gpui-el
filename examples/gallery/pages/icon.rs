use std::{ops::Range, rc::Rc};

use gpui::{AppContext, ClipboardItem, Context, Entity, SharedString, Window, div, prelude::*, px};
use gpui_el::{
    IconPack, Locale, SelectOption, SelectValue, Space, TabPane, TabValue, el_pagination,
    el_select, el_tabs, tokens,
};

use crate::{
    Gallery, catalog,
    copy::Copy,
    demo::{row, stack},
    icon_grid::{GridMetrics, IconGrid},
    search,
};

#[derive(Default)]
pub(crate) struct State {
    category: SharedString,
    search: Option<Entity<search::Search>>,
    copied: Option<&'static str>,
    results: Option<Results>,
    page: usize,
}

struct Results {
    pack: IconPack,
    category: SharedString,
    query: String,
    names: Rc<[&'static str]>,
}

impl State {
    fn select_results(&mut self, pack: IconPack, query: String) -> Rc<[&'static str]> {
        if let Some(results) = &self.results
            && results.pack == pack
            && results.category == self.category
            && results.query == query
        {
            return Rc::clone(&results.names);
        }
        let names = if self.category.is_empty() {
            pack.names()
                .filter(|name| catalog::matches(name, &query))
                .collect()
        } else {
            catalog::groups(pack)
                .iter()
                .find(|group| group.en == self.category.as_ref())
                .into_iter()
                .flat_map(|group| group.names.iter().copied())
                .filter(|name| catalog::matches(name, &query))
                .collect()
        };
        self.page = 1;
        self.copied = None;
        self.results = Some(Results {
            pack,
            category: self.category.clone(),
            query,
            names: Rc::clone(&names),
        });
        names
    }
}

fn page_range(total: usize, page_size: usize, requested_page: usize) -> (usize, Range<usize>) {
    let page = requested_page.clamp(1, total.div_ceil(page_size).max(1));
    let start = (page - 1) * page_size;
    (page, start..start.saturating_add(page_size).min(total))
}

impl Gallery {
    pub(crate) fn icons(
        &mut self,
        window: &Window,
        s: &'static Copy,
        cx: &mut Context<Self>,
    ) -> Space {
        let pack = IconPack::current(cx);
        let locale = Locale::current(cx);
        let input = self
            .icon
            .search
            .get_or_insert_with(|| {
                let search = cx.new(search::Search::new);
                cx.observe(&search, |_, _, cx| cx.notify()).detach();
                search
            })
            .clone();
        if input.read(cx).placeholder.as_ref() != s.icon_search {
            input.update(cx, |input, cx| {
                input.placeholder = s.icon_search.as_str().into();
                cx.notify();
            });
        }
        let query = input.read(cx).query();
        let groups = catalog::groups(pack);
        if !groups
            .iter()
            .any(|group| group.en == self.icon.category.as_ref())
        {
            self.icon.category = SharedString::default();
        }
        let names = self.icon.select_results(pack, query);
        let count = names.len();
        let width = f32::from(window.viewport_size().width);
        let metrics = GridMetrics::for_viewport(width);
        let page_size = metrics.page_size();
        let (page, range) = page_range(count, page_size, self.icon.page);
        self.icon.page = page;
        let copied = self.icon.copied;
        let view = cx.weak_entity();
        let tab_view = view.clone();
        let group_name = |group: &catalog::Group| {
            if locale == Locale::SimplifiedChinese && pack == IconPack::Tabler {
                s.icon_tabler_categories
                    .get(group.en)
                    .map_or(group.en, String::as_str)
            } else if locale == Locale::SimplifiedChinese {
                group.zh
            } else {
                group.en
            }
        };
        let category = el_select()
            .id("icon-category")
            .show_checkmark(true)
            .value(Some(self.icon.category.clone()))
            .options(
                std::iter::once(SelectOption::new("", s.icon_all_categories.as_str())).chain(
                    groups
                        .iter()
                        .map(|group| SelectOption::new(group.en, group_name(group))),
                ),
            )
            .onchange({
                let view = view.clone();
                move |value, _, cx| {
                    if let SelectValue::Single(Some(value)) = value {
                        let _ = view.update(cx, |this, cx| {
                            this.icon.category = value;
                            cx.notify();
                        });
                    }
                }
            });
        let pager = el_pagination(count)
            .id("icon-pagination")
            .current(page)
            .page_size(page_size)
            .small()
            .pager_count(5)
            .compact(width < 560.)
            .layout("prev, pager, next")
            .onchange({
                let view = view.clone();
                move |page, _, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.icon.page = page;
                        this.icon.copied = None;
                        cx.notify();
                    });
                }
            });
        let grid = IconGrid::new(
            "icon-results",
            pack,
            names,
            range,
            metrics,
            move |name, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(catalog::snippet(pack, name)));
                let _ = view.update(cx, |this, cx| {
                    this.icon.copied = Some(name);
                    cx.notify();
                });
            },
        );
        let catalog = div()
            .pt(px(tokens::spacing::LARGE))
            .flex()
            .flex_col()
            .gap(px(tokens::spacing::DEFAULT))
            .child(
                div()
                    .w_full()
                    .flex()
                    .gap(px(tokens::spacing::DEFAULT))
                    .when(width < 560., |el| el.flex_col())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .debug_selector(|| "icon-catalog-search".into())
                            .child(input),
                    )
                    .child(
                        div()
                            .flex_none()
                            .when(width >= 560., |el| el.w(px(180.)))
                            .debug_selector(|| "icon-catalog-category".into())
                            .child(category),
                    ),
            )
            .child(
                row()
                    .child(s.icon_results.replace("%{count}", &count.to_string()))
                    .when_some(copied, |row, name| {
                        row.child(s.icon_copied.replace("%{name}", name))
                    }),
            )
            .when(count == 0, |el| el.child(s.icon_empty.as_str()))
            .when(count > 0, |el| {
                el.child(div().text_size(px(12.)).child(s.icon_grid_help.as_str()))
                    .child(grid)
            })
            .when(count > page_size, |el| {
                el.child(
                    div()
                        .flex()
                        .justify_center()
                        .mt(px(tokens::spacing::DEFAULT))
                        .child(pager),
                )
            });
        let (element_plus, tabler, active) = if pack == IconPack::Tabler {
            (
                TabPane::new("element-plus", "Element Plus"),
                TabPane::new("tabler", "Tabler").content(catalog),
                "tabler",
            )
        } else {
            (
                TabPane::new("element-plus", "Element Plus").content(catalog),
                TabPane::new("tabler", "Tabler"),
                "element-plus",
            )
        };
        let pack_tabs = el_tabs()
            .id("icon-pack-tabs")
            .stretch(true)
            .active(active)
            .pane(element_plus)
            .pane(tabler)
            .onchange(move |value, cx| {
                let TabValue::String(value) = value else {
                    return;
                };
                let option = match value.as_ref() {
                    "element-plus" => IconPack::ElementPlus,
                    "tabler" => IconPack::Tabler,
                    _ => return,
                };
                if IconPack::current(cx) != option {
                    option.set(cx);
                    let _ = tab_view.update(cx, |this, cx| {
                        this.icon.category = SharedString::default();
                        cx.notify();
                    });
                }
            });
        stack(tokens::spacing::DEFAULT)
            .child(self.section(
                cx,
                "icon-catalog",
                &s.named_icons,
                || {
                    catalog::snippet(
                        pack,
                        if pack == IconPack::ElementPlus {
                            "Plus"
                        } else {
                            "plus"
                        },
                    )
                },
                pack_tabs,
            ))
            .child(self.section(
                cx,
                "icon-explicit",
                &s.specific_icons,
                || {
                    r#"el_space()
    .child(el_icon("Plus").size(24.))
    .child(Icon::from_pack(IconPack::ElementPlus, "Plus").size(24.))
    .child(Icon::from_pack(IconPack::Tabler, "plus").size(24.));"#
                        .into()
                },
                explicit_icons(),
            ))
    }
}

#[path = "explicit_icons.rs"]
mod explicit;
use explicit::explicit_icons;

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn gallery_tabler_paginates_searches_and_uses_the_page_scroll(cx: &mut gpui::TestAppContext) {
        let (gallery, view) = cx.add_window_view(|_, cx| {
            cx.set_reduce_motion(true);
            Locale::English.set(cx);
            IconPack::Tabler.set(cx);
            Gallery {
                page: crate::Page::Icon,
                ..Gallery::default()
            }
        });
        view.simulate_resize(gpui::size(px(1040.), px(1000.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let first = view.debug_bounds("icon-grid-cell-a-b").unwrap();
        let tabs = view.debug_bounds("tabs-nav").unwrap();
        let left_tab = view.debug_bounds("tab-0").unwrap();
        let right_tab = view.debug_bounds("tab-1").unwrap();
        assert_eq!(
            (left_tab.left(), right_tab.right()),
            (tabs.left(), tabs.right())
        );
        assert!((left_tab.size.width - right_tab.size.width).abs() <= px(1.));
        assert!(view.debug_bounds("tabs-active-bar").is_some());
        let search = view.debug_bounds("icon-catalog-search").unwrap();
        let category = view.debug_bounds("icon-catalog-category").unwrap();
        let glyph = view.debug_bounds("icon-catalog-search-glyph").unwrap();
        assert_eq!(
            (search.top(), search.size.height),
            (category.top(), category.size.height)
        );
        assert!(search.contains(&glyph.center()));
        let footer = view.debug_bounds("pagination").unwrap();
        let grid_bottom = first.top() + first.size.height * 5.;
        assert!(footer.top() >= grid_bottom + px(2. * tokens::spacing::DEFAULT));
        assert!(view.debug_bounds("icon-grid-cell-message-spark").is_none());
        view.simulate_event(gpui::ScrollEvent {
            position: first.center(),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-60.))),
            modifiers: Default::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            view.debug_bounds("icon-grid-cell-a-b").unwrap().top(),
            first.top() - px(60.)
        );
        let next = view.debug_bounds("pagination-next").unwrap();
        view.simulate_click(next.center(), Default::default());
        view.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert_eq!(gallery.read(cx).icon.page, 2);
        });
        assert!(view.debug_bounds("icon-grid-cell-a-b").is_none());
        let search = view.debug_bounds("icon-catalog-search").unwrap();
        view.simulate_click(search.center(), Default::default());
        view.simulate_input("message-spark");
        view.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert_eq!(gallery.read(cx).icon.page, 1);
        });
        assert!(view.debug_bounds("pagination-next").is_none());
        let spark = view.debug_bounds("icon-grid-cell-message-spark").unwrap();
        view.simulate_click(spark.center(), Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            view.update(|_, cx| gallery.read(cx).icon.copied),
            Some("message-spark")
        );
        view.simulate_keystrokes("right");
        view.update(|window, cx| window.draw(cx).clear(cx));
        let keystroke = gpui::Keystroke::parse("enter").unwrap();
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.simulate_event(gpui::KeyUpEvent { keystroke });
        assert_eq!(
            view.update(|_, cx| gallery.read(cx).icon.copied),
            Some("message-sparkle")
        );
    }

    #[gpui::test]
    fn tabler_category_survives_fast_scroll_and_reopens_on_the_translated_selection(
        cx: &mut gpui::TestAppContext,
    ) {
        let (gallery, view) = cx.add_window_view(|_, cx| {
            cx.set_reduce_motion(true);
            Locale::English.set(cx);
            IconPack::Tabler.set(cx);
            Gallery {
                page: crate::Page::Icon,
                ..Gallery::default()
            }
        });
        view.simulate_resize(gpui::size(px(1040.), px(840.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let category = view.debug_bounds("icon-catalog-category").unwrap().center();
        view.simulate_click(category, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("select-popup").unwrap();
        for (delta, expected) in [
            (-20_000., "select-option-41"),
            (20_000., "select-option-0"),
            (-20_000., "select-option-41"),
        ] {
            view.update(|window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::Scroll(gpui::ScrollEvent {
                        position: popup.center(),
                        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(delta))),
                        modifiers: Default::default(),
                        touch_phase: gpui::TouchPhase::Moved,
                        source: gpui::ScrollSource::Pointer,
                    }),
                    cx,
                );
                window.draw(cx).clear(cx);
            });
            let row = view.debug_bounds(expected).unwrap();
            assert!(
                popup.contains(&row.center()),
                "{expected} not visible after wheel"
            );
        }
        let last = view.debug_bounds("select-option-41").unwrap();
        view.simulate_click(last.center(), Default::default());
        view.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert_eq!(gallery.read(cx).icon.category.as_ref(), "Zodiac");
            Locale::SimplifiedChinese.set(cx);
            window.draw(cx).clear(cx);
        });
        let category = view.debug_bounds("icon-catalog-category").unwrap().center();
        view.simulate_click(category, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("select-popup").unwrap();
        let last = view.debug_bounds("select-option-41").unwrap();
        assert!(popup.contains(&last.center()));

        let row = view.debug_bounds("select-option-36").unwrap();
        view.simulate_click(row.center(), Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_click(category, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("select-popup").unwrap();
        let selected = view.debug_bounds("select-option-36").unwrap();
        assert!((selected.center().y - popup.center().y).abs() <= px(1.));
        assert!(popup.contains(&view.debug_bounds("select-option-38").unwrap().center()));
        let checkmark = view.debug_bounds("select-checkmark-36").unwrap();
        assert!(selected.contains(&checkmark.center()));
        assert!(checkmark.left() > selected.center().x);
        assert!(view.debug_bounds("select-checkmark-37").is_none());
    }

    #[test]
    fn pagination_never_drops_or_pads_results() {
        for width in [400., 768., 992., 1200., 1201.] {
            let size = GridMetrics::for_viewport(width).page_size();
            let total = IconPack::Tabler.names().count();
            let all: Vec<_> = (1..=total.div_ceil(size))
                .flat_map(|page| page_range(total, size, page).1)
                .collect();
            assert_eq!(all, (0..total).collect::<Vec<_>>());
            let (last, range) = page_range(size + 1, size, usize::MAX);
            assert_eq!((last, range), (2, size..size + 1));
            assert_eq!(page_range(0, size, 9), (1, 0..0));
        }
    }

    #[test]
    fn results_include_all_categories_and_reset_page_on_filter_changes() {
        let mut state = State::default();
        let pack = IconPack::Tabler;
        assert_eq!(state.select_results(pack, String::new()).len(), 6545);
        state.page = 11;
        let first = state.select_results(pack, String::new());
        assert_eq!(state.page, 11);
        assert!(Rc::ptr_eq(
            &first,
            &state.select_results(pack, String::new())
        ));
        state.category = "Communication".into();
        let filtered = state.select_results(pack, "messagespark".into());
        assert_eq!(&*filtered, &["message-spark", "message-sparkle"]);
        assert_eq!(state.page, 1);
        assert!(state.select_results(pack, "nonexistent".into()).is_empty());
        state.category = SharedString::default();
        assert_eq!(
            state
                .select_results(IconPack::ElementPlus, String::new())
                .len(),
            293
        );
    }
}

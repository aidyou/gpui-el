use std::{ops::Range, rc::Rc};

use gpui::{AppContext, ClipboardItem, Context, Entity, SharedString, Window, div, prelude::*, px};
use gpui_el::{
    IconPack, Locale, SelectOption, SelectValue, Space, el_pagination, el_select, tokens,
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
        let group_name = |group: &catalog::Group| {
            if locale == Locale::SimplifiedChinese {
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
        let sample_name = pack.names().next().unwrap_or("Plus");
        stack(tokens::spacing::DEFAULT)
            .child(self.section(
                cx,
                "icon-catalog",
                &s.named_icons,
                || catalog::snippet(pack, sample_name),
                catalog,
            ))
            .child(self.section(
                cx,
                "icon-explicit",
                &s.specific_icons,
                || {
                    r#"el_space()
    .child(el_icon("Plus").size(24.))
    .child(Icon::from_pack(IconPack::ElementPlus, "Plus").size(24.));
// Custom SVG: register_icon_pack(APP_ICONS); IconPack::Custom.set(cx); el_icon("app-icon")
// Icon font: register_icon_font(cx, APP_FONT); register_icon_font_pack("App Icons", APP_GLYPHS);
//            IconPack::CustomFont.set(cx); el_icon("app-chat")"#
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
    fn gallery_element_plus_searches_copies_and_uses_the_keyboard(cx: &mut gpui::TestAppContext) {
        let (gallery, view) = cx.add_window_view(|_, cx| {
            cx.set_reduce_motion(true);
            Locale::English.set(cx);
            IconPack::ElementPlus.set(cx);
            Gallery {
                page: crate::Page::Icon,
                ..Gallery::default()
            }
        });
        view.simulate_resize(gpui::size(px(1040.), px(1000.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let first_name = IconPack::ElementPlus
            .names()
            .next()
            .expect("Element Plus icons");
        let first_selector = Box::leak(format!("icon-grid-cell-{first_name}").into_boxed_str());
        assert!(view.debug_bounds(first_selector).is_some());

        let results: Vec<_> = IconPack::ElementPlus
            .names()
            .filter(|name| catalog::matches(name, "arrow"))
            .take(2)
            .collect();
        assert_eq!(results.len(), 2);
        let search = view.debug_bounds("icon-catalog-search").unwrap();
        view.simulate_click(search.center(), Default::default());
        view.simulate_input("arrow");
        view.update(|window, cx| window.draw(cx).clear(cx));
        let first_selector = Box::leak(format!("icon-grid-cell-{}", results[0]).into_boxed_str());
        let first = view.debug_bounds(first_selector).unwrap();
        view.simulate_click(first.center(), Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            view.update(|_, cx| gallery.read(cx).icon.copied),
            Some(results[0])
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
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            view.update(|_, cx| gallery.read(cx).icon.copied),
            Some(results[1])
        );
    }

    #[test]
    fn pagination_never_drops_or_pads_results() {
        for width in [400., 768., 992., 1200., 1201.] {
            let size = GridMetrics::for_viewport(width).page_size();
            let total = IconPack::ElementPlus.names().count();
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
        let pack = IconPack::ElementPlus;
        assert_eq!(
            state.select_results(pack, String::new()).len(),
            pack.names().count()
        );
        state.page = 2;
        let first = state.select_results(pack, String::new());
        assert_eq!(state.page, 2);
        assert!(Rc::ptr_eq(
            &first,
            &state.select_results(pack, String::new())
        ));
        state.category = "Arrow".into();
        let filtered = state.select_results(pack, "arrowdown".into());
        assert!(!filtered.is_empty());
        assert!(filtered.iter().all(|name| name.contains("arrow")));
        assert_eq!(state.page, 1);
        assert!(state.select_results(pack, "nonexistent".into()).is_empty());
    }
}

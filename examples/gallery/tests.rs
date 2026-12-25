use std::time::Duration;

use super::*;

/// A missing name renders as a blank gutter instead of failing, so the catalog
/// icons are checked against the pack the chrome pins them to.
#[test]
fn catalog_icons_exist_in_the_chrome_pack() {
    for name in [
        nav_icon::INIT,
        nav_icon::BASICS,
        nav_icon::ANIMATION,
        nav_icon::DATA,
        nav_icon::NAVIGATION,
        nav_icon::FEEDBACK,
        nav_icon::FORM,
        "hide",
        "view",
        "sunny",
        "moon",
        "close",
        "video-pause",
    ] {
        assert!(
            catalog::names().any(|candidate| candidate == name),
            "{name} is missing from the embedded gallery pack"
        );
    }
}

#[test]
fn component_search_matches_titles_keys_and_descriptions() {
    let en = copy::strings(Locale::English);
    assert!(page_matches(Page::Marquee, "marquee", en));
    assert!(page_matches(Page::Marquee, "text marquee", en));
    assert!(page_matches(Page::Loading, "loading", en));
    assert!(page_matches(Page::Marquee, "", en));
    assert!(!page_matches(Page::Marquee, "checkbox", en));

    let zh = copy::strings(Locale::SimplifiedChinese);
    assert!(page_matches(Page::Marquee, "走马灯", zh));
    assert!(page_matches(Page::Loading, "加载", zh));
    assert!(!page_matches(Page::Marquee, "复选框", zh));
}

#[test]
fn component_search_ranks_title_matches_before_description_matches() {
    let en = copy::strings(Locale::English);
    assert_eq!(
        search_pages("Switch", en),
        [Page::Switch, Page::Tabs, Page::Dialog, Page::ScenarioTable]
    );
}

#[gpui::test]
fn gallery_titlebar_reserves_height_for_macos_controls(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, _| Gallery::default());
    view.simulate_resize(size(px(1040.), px(760.)));
    view.update(|window, cx| window.draw(cx).clear(cx));

    let bar = view.debug_bounds("titlebar").expect("gallery titlebar");
    let expected = if cfg!(target_os = "windows") {
        32.
    } else {
        40.
    };
    assert_eq!(bar.size.height, px(expected));
}

#[gpui::test]
fn reduced_motion_notice_appears_only_on_animation_pages(cx: &mut gpui::TestAppContext) {
    const NOTICE: &str = "gallery-reduced-motion-notice";
    let (gallery, view) = cx.add_window_view(|_, cx| {
        cx.set_reduce_motion(false);
        let gallery = Gallery {
            page: Page::Loading,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(760.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds(NOTICE).is_none());

    for page in [
        Page::Loading,
        Page::Skeleton,
        Page::Progress,
        Page::Carousel,
        Page::Marquee,
        Page::Button,
    ] {
        gallery.update(view, |gallery, cx| {
            gallery.page = page;
            gallery.reduced_motion = true;
            gallery.apply_theme(cx);
            cx.notify();
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(view.debug_bounds(NOTICE).is_some(), page != Page::Button);
    }

    gallery.update(view, |gallery, cx| {
        gallery.page = Page::Loading;
        gallery.reduced_motion = false;
        gallery.apply_theme(cx);
        cx.set_reduce_motion(true);
        cx.notify();
    });
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds(NOTICE).is_some());

    gallery.update(view, |_, cx| {
        cx.set_reduce_motion(false);
        cx.notify();
    });
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds(NOTICE).is_none());
}

#[gpui::test]
fn command_palette_filters_and_navigates(cx: &mut gpui::TestAppContext) {
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            command_palette_open: true,
            component_search: "marquee".into(),
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(760.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("command-palette").is_some());
    let result = view
        .debug_bounds("command-palette-result-0")
        .expect("command palette result");
    view.simulate_click(result.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(gallery.read_with(view, |gallery, _| gallery.page == Page::Marquee));
    assert!(!gallery.read_with(view, |gallery, _| gallery.command_palette_open));
}

#[gpui::test]
fn command_palette_enter_navigates(cx: &mut gpui::TestAppContext) {
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            command_palette_open: true,
            component_search: "marquee".into(),
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(760.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    view.simulate_keystrokes("enter");
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(gallery.read_with(view, |gallery, _| gallery.page == Page::Marquee));
    assert!(!gallery.read_with(view, |gallery, _| gallery.command_palette_open));
}

#[gpui::test]
fn command_palette_down_and_enter_navigates(cx: &mut gpui::TestAppContext) {
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            command_palette_open: true,
            component_search: "text".into(),
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(760.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let results = gallery.read_with(view, |gallery, _| {
        gallery.command_results(strings(Locale::English))
    });
    assert!(results.len() > 1, "query should match more than one page");
    view.simulate_keystrokes("down enter");
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(gallery.read_with(view, |gallery, _| gallery.page == results[1]));
}

#[gpui::test]
fn command_palette_opens_with_shortcut(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        cx.bind_keys([KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-shift-p"
            } else {
                "ctrl-shift-p"
            },
            command_palette::Open,
            Some("Gallery"),
        )]);
    });
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        let gallery = Gallery::default();
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(760.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let focus = gallery
        .read_with(view, |gallery, _| gallery.focus.clone())
        .expect("gallery focus");
    view.update(|window, cx| window.focus(&focus, cx));
    view.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-shift-p"
    } else {
        "ctrl-shift-p"
    });
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(gallery.read_with(view, |gallery, _| gallery.command_palette_open));
}

#[gpui::test]
fn command_palette_escape_closes(cx: &mut gpui::TestAppContext) {
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        let gallery = Gallery {
            command_palette_open: true,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(760.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    view.simulate_keystrokes("escape");
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(!gallery.read_with(view, |gallery, _| gallery.command_palette_open));
}

#[gpui::test]
fn command_palette_reopens_after_escape(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        cx.bind_keys([KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-shift-p"
            } else {
                "ctrl-shift-p"
            },
            command_palette::Open,
            Some("Gallery"),
        )]);
    });
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        let gallery = Gallery::default();
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(760.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let focus = gallery
        .read_with(view, |gallery, _| gallery.focus.clone())
        .expect("gallery focus");
    view.update(|window, cx| window.focus(&focus, cx));
    view.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-shift-p"
    } else {
        "ctrl-shift-p"
    });
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(gallery.read_with(view, |gallery, _| gallery.command_palette_open));
    view.simulate_keystrokes("escape");
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(!gallery.read_with(view, |gallery, _| gallery.command_palette_open));
    view.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-shift-p"
    } else {
        "ctrl-shift-p"
    });
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(gallery.read_with(view, |gallery, _| gallery.command_palette_open));
}

#[test]
fn gallery_avatar_assets_are_embedded_and_listed() {
    use gpui::AssetSource;

    let assets = GalleryAssets;
    let ada = assets.load("avatars/ada.svg").unwrap().unwrap();
    assert!(ada.starts_with(b"<svg"));
    assert!(assets.load("avatars/missing.svg").unwrap().is_none());
    assert_eq!(
        assets.list("avatars/").unwrap(),
        ["avatars/ada.svg", "avatars/grace.svg"]
    );
    assert!(assets.load("images/landscape.svg").unwrap().is_some());
    assert_eq!(
        assets.list("images/").unwrap(),
        ["images/landscape.svg", "images/detail.svg"]
    );
}

#[gpui::test]
fn gallery_dark_theme_follows_the_platform_preset(cx: &mut gpui::TestAppContext) {
    let gallery = Gallery {
        dark: true,
        platform: PlatformPreset::LinuxKde,
        ..Gallery::default()
    };
    cx.update(|cx| gallery.apply_theme(cx));
    let colors = cx.update(|cx| Theme::current(cx).colors());
    assert_eq!(gpui_el::SemanticColors::to_u32(colors.brand), 0x3daee9);
    assert_eq!(gpui_el::SemanticColors::to_u32(colors.surface), 0x141414);
}

#[gpui::test]
fn gallery_avatar_page_renders_character_and_group(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Avatar,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let avatar = view
        .debug_bounds("avatar-character")
        .expect("avatar character bounds");
    assert_eq!(avatar.size.width, px(40.));
    assert_eq!(avatar.size.height, px(40.));
    assert!(view.debug_bounds("avatar-group").is_some());
}

#[gpui::test]
fn gallery_badge_page_renders_marker(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Badge,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let badge = view
        .debug_bounds("badge-content")
        .expect("badge marker bounds");
    assert_eq!(badge.size.height, px(18.));
}

#[gpui::test]
fn gallery_card_page_renders_regions(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Card,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("card").is_some());
    assert!(view.debug_bounds("card-header").is_some());
    assert!(view.debug_bounds("card-body").is_some());
    assert!(view.debug_bounds("card-footer").is_some());
}

#[gpui::test]
fn gallery_statistic_page_renders_values(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Statistic,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("statistic").is_some());
}

#[gpui::test]
fn gallery_skeleton_page_renders_placeholders(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Skeleton,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("skeleton").is_some());
    assert!(view.debug_bounds("skeleton-item").is_some());
    for width in [1040., 400.] {
        view.simulate_resize(size(px(width), px(1000.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let transcript = view.debug_bounds("skeleton-chat-transcript").unwrap();
        let first = view.debug_bounds("skeleton-chat-assistant-first").unwrap();
        let user = view.debug_bounds("skeleton-chat-user").unwrap();
        let last = view.debug_bounds("skeleton-chat-assistant-last").unwrap();
        assert_eq!(first.left(), transcript.left());
        assert_eq!(last.left(), transcript.left());
        assert!((user.right() - transcript.right()).abs() <= px(1.));
        assert!(user.left() > transcript.left());
        assert!(first.bottom() < user.top() && user.bottom() < last.top());
    }
}

#[gpui::test]
fn gallery_timeline_page_renders_entries(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Timeline,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("timeline").is_some());
    assert!(view.debug_bounds("timeline-item").is_some());
}

#[gpui::test]
fn gallery_result_page_renders_feedback(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Result,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("result").is_some());
}

#[gpui::test]
fn gallery_collapse_page_renders_and_toggles(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Collapse,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("collapse-content").is_some());
    let header = view
        .debug_bounds("collapse-header-more")
        .expect("more header");
    view.simulate_click(header.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("collapse-content").is_some());
}

#[gpui::test]
fn gallery_image_page_opens_preview(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Image,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(1400.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let image = view
        .debug_bounds("image-preview-demo")
        .expect("image preview trigger");
    assert!(
        image.size.width > px(0.) && image.size.height > px(0.),
        "trigger={image:?}"
    );
    view.simulate_click(image.center(), gpui::Modifiers::default());
    view.run_until_parked();
    view.update(|window, cx| window.draw(cx).clear(cx));
    view.run_until_parked();
    assert!(view.debug_bounds("dialog-panel").is_some());
}

#[gpui::test]
fn gallery_carousel_page_switches_slides(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Carousel,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(900.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let next = view.debug_bounds("carousel-next").expect("next arrow");
    view.simulate_click(next.center(), gpui::Modifiers::default());
    let indicator = view
        .debug_bounds("carousel-indicator-2")
        .expect("third indicator");
    view.simulate_click(indicator.center(), gpui::Modifiers::default());
    assert!(view.debug_bounds("carousel").is_some());
}

#[gpui::test]
fn gallery_calendar_page_selects_and_navigates(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Calendar,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(1000.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let day = view.debug_bounds("calendar-day-14").expect("calendar day");
    view.simulate_click(day.center(), gpui::Modifiers::default());
    let next = view
        .debug_bounds("calendar-next-month")
        .expect("next month button");
    view.simulate_click(next.center(), gpui::Modifiers::default());
    assert!(view.debug_bounds("calendar").is_some());
}

#[gpui::test]
fn gallery_tour_page_opens_and_finishes(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Tour,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(760.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let open = view.debug_bounds("tour-open").expect("open tour button");
    view.simulate_click(open.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("tour-content").is_some());
    let next = view.debug_bounds("tour-next").expect("next tour button");
    view.simulate_click(next.center(), gpui::Modifiers::default());
    let finish = view.debug_bounds("tour-next").expect("finish tour button");
    view.simulate_click(finish.center(), gpui::Modifiers::default());
    assert!(view.debug_bounds("tour-content").is_none());
}

#[gpui::test]
fn gallery_infinite_scroll_page_loads_short_content(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::InfiniteScroll,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(760.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    view.run_until_parked();
    assert!(view.debug_bounds("infinite-scroll").is_some());
}

#[gpui::test]
fn gallery_tree_page_supports_checkbox_and_filter(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Tree,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(1600.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let checkbox = view
        .debug_bounds("tree-checkbox-src")
        .expect("tree checkbox");
    view.simulate_click(checkbox.center(), gpui::Modifiers::default());
    assert!(view.debug_bounds("tree-filter").is_some());
}

#[gpui::test]
fn gallery_file_tree_can_toggle_directory_lines(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::SimplifiedChinese.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Tree,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(480.), px(2600.)));
    let draw = |view: &mut gpui::VisualTestContext| {
        view.update(|window, cx| window.draw(cx).clear(cx));
    };
    draw(view);
    let toggle = view
        .debug_bounds("tree-show-lines")
        .expect("connector option");
    let nested = view
        .debug_bounds("tree-connector-tokens.rs")
        .expect("enabled in the directory demo");
    assert!(view.debug_bounds("tree-file-row-tokens.rs").is_some());
    // The directory demo hides the triangle, so the folder row itself toggles.
    let theme_row = view
        .debug_bounds("tree-file-row-theme")
        .expect("folder row content");
    view.simulate_click(theme_row.center(), gpui::Modifiers::default());
    draw(view);
    assert!(view.debug_bounds("tree-file-row-tokens.rs").is_none());
    assert!(view.debug_bounds("tree-connector-tokens.rs").is_none());
    let theme_row = view
        .debug_bounds("tree-file-row-theme")
        .expect("collapsed folder row");
    view.simulate_click(theme_row.center(), gpui::Modifiers::default());
    draw(view);
    assert!(view.debug_bounds("tree-file-row-tokens.rs").is_some());
    assert_eq!(view.debug_bounds("tree-connector-tokens.rs"), Some(nested));
    let label_point = gpui::point(toggle.left() + px(12.), toggle.center().y);
    view.simulate_click(label_point, gpui::Modifiers::default());
    draw(view);
    assert!(view.debug_bounds("tree-connector-tokens.rs").is_none());
    assert!(view.debug_bounds("tree-file-row-tokens.rs").is_some());
    let enter = view
        .update(|_, cx| gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap());
    view.simulate_event(gpui::KeyDownEvent {
        keystroke: enter.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    view.simulate_event(gpui::KeyUpEvent { keystroke: enter });
    draw(view);
    assert_eq!(view.debug_bounds("tree-connector-tokens.rs"), Some(nested));
}

#[gpui::test]
fn gallery_dense_demo_zooms_a_line_chart(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        let gallery = Gallery {
            page: Page::Chart,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1600.), px(2400.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let slider = view
        .debug_bounds("native-chart-data-zoom")
        .expect("dense demo renders the data zoom slider");
    assert!(slider.size.width > px(0.));
    // A line has no density limit: the whole series fits one viewport, so the
    // window starts spanning the full track and can still be zoomed in.
    let content = view
        .debug_bounds("native-chart-zoom-content")
        .expect("dense demo renders its plot");
    assert_eq!(content.size.width, slider.size.width);
}

#[gpui::test]
fn gallery_chart_page_draws_native_plots(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        let gallery = Gallery {
            page: Page::Chart,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    // The page now holds five chart sections; the shorter pie demo needs a
    // taller window for its plot to stay inside the hit-testable viewport.
    view.simulate_resize(size(px(1040.), px(2400.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    for selector in ["native-line-chart", "native-bar-chart", "native-pie-chart"] {
        let bounds = view.debug_bounds(selector).expect(selector);
        assert!(bounds.size.width > px(0.), "{selector}: {bounds:?}");
        // The last pie demo deliberately asks for 180 px to show a shorter
        // chart, so this checks that each kind has real height rather than
        // the 220 px default.
        assert!(bounds.size.height >= px(180.), "{selector}: {bounds:?}");
    }
    let axis = view
        .debug_bounds("native-chart-secondary-axis")
        .expect("secondary axis");
    let plot = view
        .debug_bounds("native-chart-combined-plot")
        .expect("combined plot");
    assert!(axis.origin.x >= plot.origin.x + plot.size.width);
    assert_eq!(plot.size.height, px(220.));
    for (tick, selector) in [
        "native-chart-secondary-tick-0",
        "native-chart-secondary-tick-1",
        "native-chart-secondary-tick-2",
        "native-chart-secondary-tick-3",
        "native-chart-secondary-tick-4",
    ]
    .into_iter()
    .enumerate()
    {
        let label = view.debug_bounds(selector).expect(selector);
        assert_eq!(
            label.center().y,
            plot.origin.y + plot.size.height * (tick as f32 / 4.)
        );
    }
    let center = view
        .debug_bounds("native-pie-plot")
        .expect("pie plot")
        .center();
    view.simulate_mouse_move(
        center + gpui::point(px(75.), px(0.)),
        None,
        Default::default(),
    );
    view.update(|window, cx| window.draw(cx).clear(cx));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("tooltip-popup").is_some());
    view.simulate_mouse_move(center, None, Default::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("tooltip-popup").is_none());
}

#[gpui::test]
fn gallery_cartesian_tooltip_follows_pointer_and_hides_on_exit(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        let gallery = Gallery {
            page: Page::Chart,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(1800.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let plot = view
        .debug_bounds("native-chart-combined-plot")
        .expect("combined plot");
    view.simulate_mouse_move(plot.center(), None, Default::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let popup = view.debug_bounds("tooltip-popup").expect("tooltip popup");
    assert!(popup.origin.x >= plot.center().x - px(1.));
    assert!(popup.origin.y > plot.center().y);

    let moved = plot.center() + gpui::point(px(40.), px(10.));
    view.simulate_mouse_move(moved, None, Default::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let followed = view.debug_bounds("tooltip-popup").expect("tooltip popup");
    assert!(followed.origin.x > popup.origin.x);
    assert!(followed.origin.y > popup.origin.y);

    view.simulate_mouse_move(
        plot.origin - gpui::point(px(20.), px(0.)),
        None,
        Default::default(),
    );
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("tooltip-popup").is_none());
}

#[gpui::test]
fn gallery_progress_page_renders_static_motion_modes(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Progress,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(1000.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("progress").is_some());
}

#[gpui::test]
fn gallery_pagination_page_renders_extended_layout(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Pagination,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1100.), px(900.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("pagination").is_some());
    assert!(view.debug_bounds("pagination-sizes").is_some());
    assert!(view.debug_bounds("pagination-jumper-input").is_some());
}

#[gpui::test]
fn gallery_table_page_renders_merged_and_virtual_demos(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Table,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1100.), px(900.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("table").is_some());
}

#[gpui::test]
fn gallery_fixed_table_can_reorder_the_right_date_column(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Table,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(480.), px(1000.)));
    let draw = |view: &mut gpui::VisualTestContext| {
        view.update(|window, cx| window.draw(cx).clear(cx));
    };
    draw(view);
    let grip = "table-column-false-3";
    let target_header = "table-header-4";
    // Scroll from the page gutter, outside tables that own vertical wheel events.
    let gutter = gpui::point(px(30.), px(190.));
    view.simulate_mouse_move(gutter, None, Default::default());
    for _ in 0..8 {
        let target = view.debug_bounds(target_header).expect("right-pane header");
        if target.bottom() < px(800.) {
            break;
        }
        view.simulate_event(gpui::ScrollEvent {
            position: gutter,
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-280.))),
            modifiers: Default::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        draw(view);
    }
    let date = view.debug_bounds(grip).expect("Date move grip");
    let target = view
        .debug_bounds(target_header)
        .expect("right-pane drop target");
    let viewport = view.update(|window, _| window.viewport_size());
    assert!(
        date.right() < target.left(),
        "date={date:?}, target={target:?}"
    );
    assert!(
        target.center().x < viewport.width
            && target.top() > px(110.)
            && target.bottom() < viewport.height,
        "target={target:?}, viewport={viewport:?}"
    );
    view.simulate_mouse_move(date.center(), None, Default::default());
    draw(view);
    view.simulate_mouse_down(date.center(), gpui::MouseButton::Left, Default::default());
    view.simulate_mouse_move(
        target.center(),
        Some(gpui::MouseButton::Left),
        Default::default(),
    );
    draw(view);
    assert_eq!(view.debug_bounds("table-column-false-3"), Some(date));
    view.simulate_mouse_up(target.center(), gpui::MouseButton::Left, Default::default());
    draw(view);
    let date = view
        .debug_bounds("table-column-false-3")
        .expect("moved Date grip");
    let target = view
        .debug_bounds("table-column-false-4")
        .expect("new first right grip");
    assert!(date.left() > target.right());
}

#[gpui::test]
fn gallery_empty_page_shows_default_illustration(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Empty,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(900.), px(700.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("empty-illustration").is_some());
}

#[gpui::test]
fn gallery_avatar_page_renders_generated_text_avatars(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Avatar,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(900.), px(800.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("avatar").is_some());
}

#[test]
fn dynamic_tags_are_removed_by_stable_id_not_label() {
    let mut state = pages::tag::State::default();
    // Close "Tag 2", then add a tag that reuses the label "Tag 3".
    state.close_dynamic(1);
    state.add_dynamic(format!("Tag {}", state.dynamic_labels().len() + 1).into());
    assert_eq!(
        state
            .dynamic_labels()
            .iter()
            .map(|label| label.to_string())
            .collect::<Vec<_>>(),
        ["Tag 1", "Tag 3", "Tag 3"]
    );
    // Closing the original "Tag 3" must leave the newly added one in place.
    state.close_dynamic(2);
    assert_eq!(
        state
            .dynamic_labels()
            .iter()
            .map(|label| label.to_string())
            .collect::<Vec<_>>(),
        ["Tag 1", "Tag 3"]
    );
}

#[test]
fn sidebar_titles_are_english_only_in_english_mode() {
    let english = strings(Locale::English);
    for page in Page::ALL {
        let title = page.title(english);
        assert!(
            title.bytes().all(|byte| byte.is_ascii()),
            "English sidebar title contains non-ASCII text: {title}"
        );
    }
}

#[test]
fn sidebar_titles_keep_chinese_suffixes_in_chinese_mode() {
    let chinese = strings(Locale::SimplifiedChinese);
    for page in Page::ALL {
        let title = page.title(chinese);
        assert!(
            title
                .chars()
                .any(|character| ('\u{4e00}'..='\u{9fff}').contains(&character)),
            "Chinese sidebar title is missing Chinese text: {title}"
        );
    }
}

#[gpui::test]
fn gallery_select_opens_and_selects_with_pointer_and_keyboard(cx: &mut gpui::TestAppContext) {
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Select,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let target = view
        .debug_bounds("select-basic")
        .expect("gallery select bounds");
    view.simulate_click(target.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let popup = view
        .debug_bounds("select-popup")
        .expect("gallery select popup");
    assert!(
        popup.top() >= target.bottom() && popup.top() < target.bottom() + px(20.),
        "popup={popup:?}, target={target:?}"
    );
    view.simulate_keystrokes("down");
    view.simulate_keystrokes("enter");
    gallery.update(cx, |gallery, _| {
        assert_eq!(
            pages::select::basic_value(&gallery.select).map(|value| value.as_ref()),
            Some("interval")
        );
    });
}

#[gpui::test]
fn gallery_select_popup_grows_for_long_labels(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Select,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let target = view
        .debug_bounds("select-long-popup")
        .expect("long-label select bounds");
    view.simulate_click(target.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let popup = view
        .debug_bounds("select-popup")
        .expect("long-label select popup");
    assert!(
        popup.size.width > target.size.width,
        "popup={popup:?} should grow past target={target:?}"
    );
}

#[gpui::test]
fn gallery_time_picker_panel_is_visible_and_selects_hours(cx: &mut gpui::TestAppContext) {
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::TimePicker,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let target = view
        .debug_bounds("time-picker-basic")
        .expect("gallery time picker bounds");
    view.simulate_click(target.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let panel = view
        .debug_bounds("time-picker-panel")
        .expect("gallery time picker panel");
    assert!(
        panel.top() >= target.bottom() && panel.top() < target.bottom() + px(20.),
        "panel={panel:?}, target={target:?}"
    );
    // Click the hour the panel reports for 10 rather than assuming a row
    // height, so a density change cannot silently break this check.
    let hour = view
        .debug_bounds("time-picker-0-hour-10")
        .expect("hour 10 cell");
    view.simulate_click(hour.center(), gpui::Modifiers::default());
    gallery.update(cx, |gallery, _| {
        assert_eq!(
            pages::time_picker::basic_value(&gallery.time_picker).map(|value| value.as_ref()),
            Some("10:30")
        );
    });
}

#[gpui::test]
fn gallery_time_picker_range_selects_both_sides(cx: &mut gpui::TestAppContext) {
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::TimePicker,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let end_input = view
        .debug_bounds("time-picker-range-end")
        .expect("gallery end time input");
    view.simulate_click(end_input.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        view.debug_bounds("time-picker-panel").is_some(),
        "clicking the end input opens the panel"
    );
    view.simulate_keystrokes("escape");
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("time-picker-panel").is_none());
    let target = view
        .debug_bounds("time-picker-range-start")
        .expect("gallery start time input");
    view.simulate_click(target.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let panel = view
        .debug_bounds("time-picker-panel")
        .expect("gallery time range panel");
    assert!(panel.size.width > px(300.), "range panel={panel:?}");
    let start = view
        .debug_bounds("time-picker-0-hour-8")
        .expect("start hour cell");
    view.simulate_click(start.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let end = view
        .debug_bounds("time-picker-1-hour-9")
        .expect("end hour cell");
    view.simulate_click(end.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let confirm = view
        .debug_bounds("time-picker-confirm")
        .expect("range confirm");
    view.simulate_click(confirm.center(), gpui::Modifiers::default());
    gallery.update(cx, |gallery, _| {
        let (start, end) = pages::time_picker::range_value(&gallery.time_picker);
        assert_eq!(start.as_ref().map(|value| value.as_ref()), Some("08:00"));
        assert_eq!(end.as_ref().map(|value| value.as_ref()), Some("09:30"));
    });
}

#[gpui::test]
fn gallery_cascader_and_tree_select_panels_are_anchored(cx: &mut gpui::TestAppContext) {
    for (page, target_selector, panel_selector) in [
        (Page::Cascader, "cascader-basic", "cascader-panel"),
        (Page::TreeSelect, "tree-select-basic", "tree-select-panel"),
    ] {
        let (_, view) = cx.add_window_view(|_, cx| {
            Locale::English.set(cx);
            cx.set_reduce_motion(true);
            let gallery = Gallery {
                page,
                ..Gallery::default()
            };
            gallery.apply_theme(cx);
            gallery
        });
        view.simulate_resize(size(px(1040.), px(660.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let target = view
            .debug_bounds(target_selector)
            .expect("complex selector bounds");
        view.simulate_click(target.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let panel = view
            .debug_bounds(panel_selector)
            .expect("complex selector panel");
        assert!(
            panel.top() >= target.bottom() && panel.top() < target.bottom() + px(20.),
            "panel={panel_selector}, panel={panel:?}, target={target:?}"
        );
    }
}

#[gpui::test]
fn gallery_color_picker_panel_opens(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::ColorPicker,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let target = view
        .debug_bounds("color-picker-basic")
        .expect("gallery color picker bounds");
    view.simulate_click(target.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("color-picker-panel").is_some());
}

#[gpui::test]
fn gallery_color_picker_text_input_commits(cx: &mut gpui::TestAppContext) {
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::ColorPicker,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let target = view
        .debug_bounds("color-picker-basic")
        .expect("gallery color picker bounds");
    view.simulate_click(target.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let input = view
        .debug_bounds("color-picker-text-input")
        .expect("color picker text input");
    view.simulate_mouse_down(
        input.center(),
        gpui::MouseButton::Left,
        gpui::Modifiers::default(),
    );
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("color-picker-panel").is_some());
    let select_all = if view.update(|_, cx| cx.platform_info().is_mac()) {
        "cmd-a"
    } else {
        "ctrl-a"
    };
    let select_all = view
        .update(|_, cx| gpui::Keystroke::parse_with_os(select_all, cx.platform_info().os).unwrap());
    view.simulate_event(gpui::KeyDownEvent {
        keystroke: select_all,
        is_held: false,
        prefer_character_input: false,
    });
    view.simulate_input("#112233");
    view.simulate_keystrokes("tab");
    view.update(|window, cx| window.draw(cx).clear(cx));
    let confirm = view
        .debug_bounds("color-picker-confirm")
        .expect("color picker confirm");
    view.simulate_click(confirm.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    gallery.update(cx, |gallery, _| {
        assert_eq!(
            pages::color_picker::basic_value(&gallery.color_picker).map(|value| value.as_ref()),
            Some("#112233")
        );
    });
}

#[gpui::test]
fn gallery_dialog_and_drawer_overlays_open(cx: &mut gpui::TestAppContext) {
    let (dialog, dialog_view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let mut gallery = Gallery {
            page: Page::Dialog,
            ..Gallery::default()
        };
        gallery.dialog.open = true;
        gallery.apply_theme(cx);
        gallery
    });
    dialog_view.simulate_resize(size(px(1040.), px(660.)));
    dialog_view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(dialog_view.debug_bounds("dialog-panel").is_some());
    dialog_view.simulate_keystrokes("escape");
    dialog.update(cx, |dialog, _| assert!(!dialog.dialog.open));

    let (drawer, drawer_view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let mut gallery = Gallery {
            page: Page::Drawer,
            ..Gallery::default()
        };
        gallery.drawer.open = true;
        gallery.drawer.direction = gpui_el::DrawerDirection::Left;
        gallery.apply_theme(cx);
        gallery
    });
    drawer_view.simulate_resize(size(px(1040.), px(660.)));
    drawer_view.update(|window, cx| window.draw(cx).clear(cx));
    let panel = drawer_view
        .debug_bounds("drawer-panel")
        .expect("drawer panel");
    assert!((panel.left() - px(0.)).abs() < px(1.));
    drawer_view.simulate_keystrokes("ctrl-right");
    drawer_view.update(|window, cx| window.draw(cx).clear(cx));
    let resized = drawer_view
        .debug_bounds("drawer-panel")
        .expect("resized drawer panel");
    assert!(resized.size.width > panel.size.width);
    drawer_view.simulate_keystrokes("escape");
    drawer.update(cx, |drawer, _| assert!(!drawer.drawer.open));
}

#[gpui::test]
fn gallery_message_and_notification_stacks_render_and_clear(cx: &mut gpui::TestAppContext) {
    let (message, message_view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Message,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    message_view.simulate_resize(size(px(1040.), px(660.)));
    let state = message_view.update(|window, cx| {
        let state = message
            .read(cx)
            .message
            .as_ref()
            .cloned()
            .expect("message state");
        state.update(cx, |state, cx| {
            state.push(
                gpui_el::MessageOptions::new("Persistent").duration(std::time::Duration::ZERO),
                cx,
            );
        });
        window.draw(cx).clear(cx);
        state
    });
    assert!(message_view.debug_bounds("message-stack").is_some());
    message_view.update(|window, cx| {
        state.update(cx, |state, cx| state.close_all(cx));
        window.draw(cx).clear(cx);
    });
    assert!(message_view.debug_bounds("message-stack").is_none());

    let (notification, notification_view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Notification,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    notification_view.simulate_resize(size(px(1040.), px(660.)));
    let state = notification_view.update(|window, cx| {
        let state = notification
            .read(cx)
            .notification
            .as_ref()
            .cloned()
            .expect("notification state");
        state.update(cx, |state, cx| {
            state.push(
                gpui_el::NotificationOptions::new("Persistent").duration(std::time::Duration::ZERO),
                cx,
            );
        });
        window.draw(cx).clear(cx);
        state
    });
    assert!(
        notification_view
            .debug_bounds("notification-stack")
            .is_some()
    );
    notification_view.update(|window, cx| {
        state.update(cx, |state, cx| state.close_all(cx));
        window.draw(cx).clear(cx);
    });
    assert!(
        notification_view
            .debug_bounds("notification-stack")
            .is_none()
    );
}

#[gpui::test]
fn gallery_radio_demos_stay_operable(cx: &mut gpui::TestAppContext) {
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Radio,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(900.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let demo = view
        .debug_bounds("radio-disabled-demo")
        .expect("radio demo");
    // Rows are 32 LP tall with a 12 LP gap: the third row selects it.
    view.simulate_click(
        gpui::point(demo.left() + px(8.), demo.top() + px(104.)),
        gpui::Modifiers::default(),
    );
    assert_eq!(
        gallery.read_with(view, |gallery, _| pages::radio::disabled_value(
            &gallery.radio
        )),
        2
    );
    // The disabled middle row does not take the selection.
    view.simulate_click(
        gpui::point(demo.left() + px(8.), demo.top() + px(60.)),
        gpui::Modifiers::default(),
    );
    assert_eq!(
        gallery.read_with(view, |gallery, _| pages::radio::disabled_value(
            &gallery.radio
        )),
        2
    );
}

#[gpui::test]
fn gallery_navigation_group_renders_and_interacts(cx: &mut gpui::TestAppContext) {
    let (_, breadcrumb_view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Breadcrumb,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    breadcrumb_view.simulate_resize(size(px(1040.), px(900.)));
    breadcrumb_view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(breadcrumb_view.debug_bounds("breadcrumb").is_some());

    let (_, dropdown_view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Dropdown,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    dropdown_view.simulate_resize(size(px(1040.), px(900.)));
    dropdown_view.update(|window, cx| window.draw(cx).clear(cx));
    let trigger = dropdown_view
        .debug_bounds("dropdown-basic-area")
        .expect("dropdown area");
    dropdown_view.simulate_mouse_move(trigger.center(), None, Default::default());
    dropdown_view.run_until_parked();
    dropdown_view
        .executor()
        .advance_clock(Duration::from_millis(170));
    dropdown_view.run_until_parked();
    dropdown_view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(dropdown_view.debug_bounds("dropdown-menu").is_some());
    let item = dropdown_view
        .debug_bounds("dropdown-item-0")
        .expect("dropdown item");
    dropdown_view.simulate_click(item.center(), gpui::Modifiers::default());
    dropdown_view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(dropdown_view.debug_bounds("dropdown-menu").is_none());

    let (_, steps_view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Steps,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    steps_view.simulate_resize(size(px(1040.), px(900.)));
    steps_view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(steps_view.debug_bounds("step-0").is_some());
    assert!(steps_view.debug_bounds("step-2").is_some());

    let (_, tabs_view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Tabs,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    tabs_view.simulate_resize(size(px(1040.), px(1800.)));
    tabs_view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(tabs_view.debug_bounds("tabs-nav").is_some());
    assert!(tabs_view.debug_bounds("pane-active-0").is_some());
    let close = tabs_view
        .debug_bounds("tab-close-0")
        .expect("editable close button");
    tabs_view.simulate_click(close.center(), gpui::Modifiers::default());
    tabs_view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(tabs_view.debug_bounds("tab-close-1").is_none());
    let add = tabs_view
        .debug_bounds("tab-add")
        .expect("editable add button");
    tabs_view.simulate_click(add.center(), gpui::Modifiers::default());
    tabs_view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(tabs_view.debug_bounds("tab-close-1").is_some());
}

#[gpui::test]
fn gallery_tooltip_family_opens_and_closes(cx: &mut gpui::TestAppContext) {
    let (_, tooltip_view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Tooltip,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    tooltip_view.simulate_resize(size(px(1040.), px(900.)));
    tooltip_view.update(|window, cx| window.draw(cx).clear(cx));
    let trigger = tooltip_view
        .debug_bounds("tooltip-basic-area")
        .expect("tooltip area");
    tooltip_view.simulate_mouse_move(trigger.center(), None, Default::default());
    tooltip_view.run_until_parked();
    tooltip_view
        .executor()
        .advance_clock(Duration::from_millis(100));
    tooltip_view.run_until_parked();
    tooltip_view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(tooltip_view.debug_bounds("tooltip-popup").is_some());
    tooltip_view.simulate_click(gpui::point(px(1000.), px(850.)), gpui::Modifiers::default());
    tooltip_view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(tooltip_view.debug_bounds("tooltip-popup").is_none());

    let (_, popover_view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Popover,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    popover_view.simulate_resize(size(px(1040.), px(900.)));
    popover_view.update(|window, cx| window.draw(cx).clear(cx));
    let trigger = popover_view
        .debug_bounds("popover-basic-area")
        .expect("popover area");
    popover_view.simulate_click(trigger.center(), gpui::Modifiers::default());
    popover_view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(popover_view.debug_bounds("popover-title").is_some());

    let (_, popconfirm_view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Popconfirm,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    popconfirm_view.simulate_resize(size(px(1040.), px(900.)));
    popconfirm_view.update(|window, cx| window.draw(cx).clear(cx));
    let trigger = popconfirm_view
        .debug_bounds("popconfirm-basic-area")
        .expect("popconfirm area");
    popconfirm_view.simulate_click(trigger.center(), gpui::Modifiers::default());
    popconfirm_view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(popconfirm_view.debug_bounds("popconfirm-content").is_some());
    let cancel = popconfirm_view
        .debug_bounds("popconfirm-cancel")
        .expect("cancel action");
    popconfirm_view.simulate_click(cancel.center(), gpui::Modifiers::default());
    popconfirm_view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(popconfirm_view.debug_bounds("popconfirm-content").is_none());
}

#[gpui::test]
fn gallery_long_tooltip_wraps_within_its_measure(cx: &mut gpui::TestAppContext) {
    let (_, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Tooltip,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(900.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let area = view
        .debug_bounds("tooltip-long-area")
        .expect("long tooltip area");
    view.simulate_mouse_move(area.center(), None, Default::default());
    view.run_until_parked();
    view.executor().advance_clock(Duration::from_millis(100));
    view.run_until_parked();
    view.update(|window, cx| window.draw(cx).clear(cx));
    let popup = view
        .debug_bounds("tooltip-popup")
        .expect("long tooltip popup");
    assert!(
        popup.size.width <= px(320.),
        "long tooltip should keep the reading measure, got {}",
        popup.size.width
    );
    assert!(
        popup.size.height > px(40.),
        "long tooltip copy should wrap onto several lines, got {}",
        popup.size.height
    );
}

#[gpui::test]
fn gallery_select_can_create_a_new_option(cx: &mut gpui::TestAppContext) {
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::Select,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    // The creatable-select demo sits below 900 LP once the page gained its
    // later sections, so give the window enough room to include it.
    view.simulate_resize(size(px(1040.), px(1400.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let target = view
        .debug_bounds("select-create")
        .expect("gallery creatable select bounds");
    view.simulate_click(target.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        view.debug_bounds("select-popup").is_some(),
        "select popup opens on click; target={target:?}"
    );
    view.simulate_input("new");
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        view.debug_bounds("select-create-option").is_some(),
        "typing offers a create row"
    );
    let create = view
        .debug_bounds("select-create-option")
        .expect("create option row");
    view.simulate_click(create.center(), gpui::Modifiers::default());
    gallery.update(cx, |gallery, _| {
        assert_eq!(
            pages::select::created_value(&gallery.select).map(|value| value.as_ref()),
            Some("new")
        );
    });
}

#[gpui::test]
fn gallery_autocomplete_popup_is_anchored_and_selects(cx: &mut gpui::TestAppContext) {
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::AutoComplete,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let target = view
        .debug_bounds("auto-complete-basic")
        .expect("gallery autocomplete bounds");
    view.simulate_click(target.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let popup = view
        .debug_bounds("autocomplete-popup")
        .expect("autocomplete popup");
    assert!(
        popup.top() >= target.bottom() && popup.top() < target.bottom() + px(20.),
        "popup={popup:?}, target={target:?}"
    );
    view.simulate_keystrokes("down");
    view.simulate_keystrokes("enter");
    gallery.update(cx, |gallery, _| {
        assert_eq!(
            pages::auto_complete::basic_value(&gallery.auto_complete).as_ref(),
            "gpui"
        );
    });
}

#[gpui::test]
fn gallery_date_picker_switches_views_and_range_selects(cx: &mut gpui::TestAppContext) {
    let (gallery, view) = cx.add_window_view(|_, cx| {
        Locale::English.set(cx);
        cx.set_reduce_motion(true);
        let gallery = Gallery {
            page: Page::DatePicker,
            ..Gallery::default()
        };
        gallery.apply_theme(cx);
        gallery
    });
    view.simulate_resize(size(px(1040.), px(660.)));
    view.update(|window, cx| window.draw(cx).clear(cx));
    let basic = view
        .debug_bounds("date-picker-basic")
        .expect("gallery date picker bounds");
    view.simulate_click(basic.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let date_panel = view.debug_bounds("date-picker-panel").expect("date panel");
    let year_label = view
        .debug_bounds("date-picker-year-label-left")
        .expect("year label");
    view.simulate_click(year_label.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let year_panel = view.debug_bounds("date-picker-panel").expect("year panel");
    assert!(
        year_panel.size.height < date_panel.size.height,
        "date={date_panel:?}, year={year_panel:?}"
    );
    let year = view
        .debug_bounds("date-picker-left-Year-6")
        .expect("2026 year cell");
    view.simulate_click(year.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let month = view
        .debug_bounds("date-picker-left-Month-10")
        .expect("November month cell");
    view.simulate_click(month.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("date-picker-month-label-left").is_some());
    view.simulate_keystrokes("escape");

    view.simulate_click(basic.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let shortcut = view
        .debug_bounds("date-picker-shortcut-1")
        .expect("date picker shortcut");
    view.simulate_click(shortcut.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        view.debug_bounds("date-picker-panel").is_none(),
        "shortcut should close the date panel"
    );

    let end_input = view
        .debug_bounds("date-picker-range-end")
        .expect("gallery end date input");
    view.simulate_click(end_input.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        view.debug_bounds("date-picker-panel").is_some(),
        "clicking the end input opens the panel"
    );
    view.simulate_keystrokes("escape");
    view.update(|window, cx| window.draw(cx).clear(cx));
    assert!(view.debug_bounds("date-picker-panel").is_none());
    let range = view
        .debug_bounds("date-picker-range-start")
        .expect("gallery start date input");
    view.simulate_click(range.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let range_panel = view
        .debug_bounds("date-picker-panel")
        .expect("date range panel");
    assert!(range_panel.size.width > px(500.), "range={range_panel:?}");
    let start = view
        .debug_bounds("date-picker-left-day-3")
        .expect("range start cell");
    view.simulate_click(start.center(), gpui::Modifiers::default());
    view.update(|window, cx| window.draw(cx).clear(cx));
    let end = view
        .debug_bounds("date-picker-left-day-28")
        .expect("range end cell");
    view.simulate_click(end.center(), gpui::Modifiers::default());
    gallery.update(cx, |gallery, _| {
        let (start, end) = pages::date_picker::range_value(&gallery.date_picker);
        assert_eq!(
            start.as_ref().map(|value| value.as_ref()),
            Some("2026-11-04")
        );
        assert_eq!(end.as_ref().map(|value| value.as_ref()), Some("2026-11-29"));
        assert_eq!(
            pages::date_picker::basic_value(&gallery.date_picker)
                .as_ref()
                .map(|value| value.as_ref()),
            Some("2026-11-01")
        );
    });
}

#[gpui::test]
fn all_pages_draw_at_audit_widths_in_both_languages_and_themes(cx: &mut gpui::TestAppContext) {
    for high_contrast in [false, true] {
        for locale in [Locale::English, Locale::SimplifiedChinese] {
            for (dark, width) in [(true, 480.), (false, 800.), (true, 1200.)] {
                for page in Page::ALL {
                    let window = cx.add_window(move |_, cx| {
                        locale.set(cx);
                        cx.set_reduce_motion(true);
                        let gallery = Gallery {
                            page,
                            dark,
                            high_contrast,
                            expanded: HashSet::from([
                                "solid",
                                "plain",
                                "dashed",
                                "text-samples",
                                "sizes",
                                "icons",
                                "activation",
                                "button-group",
                                "button-custom",
                                "icon-catalog",
                                "icon-explicit",
                                "init-example",
                                "container",
                                "grid-basic",
                                "grid-gutter",
                                "grid-mixed",
                                "grid-offset",
                                "grid-alignment",
                                "grid-responsive",
                                "space-presets",
                                "space-wrap",
                                "table-basic",
                                "table-stripe",
                                "table-fixed",
                                "table-status",
                                "table-empty",
                                "link-basic",
                                "link-disabled",
                                "link-underline",
                                "link-with-icon",
                                "text-basic",
                                "text-sizes",
                                "text-truncated",
                                "text-clamp",
                                "text-decorations",
                                "text-mixed",
                                "scrollbar-basic",
                                "scrollbar-horizontal",
                                "scrollbar-max-height",
                                "scrollbar-manual",
                                "scrollbar-infinite",
                                "splitter-basic",
                                "splitter-vertical",
                                "splitter-collapsible",
                                "splitter-disabled",
                                "splitter-size",
                                "splitter-lazy",
                                "tag-basic",
                                "tag-removable",
                                "tag-editable",
                                "tag-sizes",
                                "tag-theme",
                                "tag-rounded",
                                "tag-checkable",
                                "menu-vertical",
                                "menu-nested",
                                "menu-horizontal",
                                "mask",
                            ]),
                            loading: pages::loading::State { masked: true },
                            menu: pages::menu::State::with_collapse(dark),
                            ..Gallery::default()
                        };
                        gallery.apply_theme(cx);
                        gallery
                    });
                    cx.simulate_window_resize(window.into(), size(px(width), px(660.)));
                    let window_handle: gpui::AnyWindowHandle = window.into();
                    window_handle
                        .update(cx, |_, window, cx| {
                            assert_eq!(window.viewport_size().width, px(width));
                            for _ in 0..2 {
                                window.draw(cx).clear(cx);
                            }
                            window.remove_window();
                        })
                        .unwrap();
                }
            }
        }
    }
}

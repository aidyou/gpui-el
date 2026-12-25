//! Native file and directory picker.
//!
//! GPUI's platform prompt only exposes files/directories/multiple/prompt, so it
//! cannot start in a caller directory or restrict file types. This component
//! opens an in-window modal browser with places, a clickable breadcrumb, an
//! icon-triggered search field, keyboard navigation and multi-select.

use std::{
    collections::{BTreeSet, VecDeque},
    path::{Path, PathBuf},
    rc::Rc,
    time::Duration,
};

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Entity, FocusHandle, Hsla, IntoElement, KeyDownEvent,
    Render, RenderOnce, ScrollHandle, SharedString, Task, Window, div, prelude::*, px, rgb,
};

use crate::{
    DialogWindowState, Locale, Theme, el_button, el_component_icon, el_dialog, el_dialog_window,
    el_input, theme::Fill,
};

const PICKER_HEIGHT: f32 = 640.;
const PICKER_CHROME: f32 = 144.;

/// What the picker returns when the user confirms.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum FilePickerMode {
    /// Select one or more files.
    #[default]
    Files,
    /// Select the current directory, or a selected directory search result.
    Directories,
}

type PickHandler = Rc<dyn Fn(Vec<PathBuf>, &mut Window, &mut App)>;

#[derive(Clone)]
struct Entry {
    path: PathBuf,
    /// File name for the current directory, or a root-relative path for search
    /// results so two files with the same name stay distinguishable.
    name: String,
    is_dir: bool,
}

#[derive(Clone)]
struct Location {
    label: SharedString,
    path: PathBuf,
}

#[derive(Clone)]
struct DialogSpec {
    scrollbar_always: bool,
    mode: FilePickerMode,
    initial: Option<PathBuf>,
    extensions: Vec<String>,
    multiple: bool,
    onpick: Option<PickHandler>,
}

struct FilePickerDialog {
    scrollbar_always: bool,
    open: bool,
    native_window: bool,
    mode: FilePickerMode,
    extensions: Vec<String>,
    multiple: bool,
    onpick: Option<PickHandler>,
    current: PathBuf,
    entries: Vec<Entry>,
    selected: BTreeSet<PathBuf>,
    focused: Option<usize>,
    anchor: Option<usize>,
    query: SharedString,
    search_open: bool,
    search_focused: bool,
    search_generation: u64,
    creating_dir: bool,
    new_dir_name: SharedString,
    new_dir_focused: bool,
    new_dir_generation: u64,
    new_dir_error: Option<SharedString>,
    loading: bool,
    error: Option<SharedString>,
    generation: u64,
    focus_after_load: Option<PathBuf>,
    task: Option<Task<()>>,
    locations: Vec<Location>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    focus_pending: bool,
}

impl FilePickerDialog {
    fn new(cx: &mut gpui::Context<Self>, spec: DialogSpec) -> Self {
        let current = resolve_initial(spec.initial.as_deref());
        let locations = common_locations(Locale::current(cx));
        Self {
            open: false,
            native_window: false,
            mode: spec.mode,
            scrollbar_always: spec.scrollbar_always,
            extensions: spec.extensions,
            multiple: spec.multiple,
            onpick: spec.onpick,
            current,
            entries: Vec::new(),
            selected: BTreeSet::new(),
            focused: None,
            anchor: None,
            query: SharedString::default(),
            search_open: false,
            search_focused: false,
            search_generation: 0,
            creating_dir: false,
            new_dir_name: SharedString::default(),
            new_dir_focused: false,
            new_dir_generation: 0,
            new_dir_error: None,
            loading: false,
            error: None,
            generation: 0,
            focus_after_load: None,
            task: None,
            locations,
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
            focus_pending: true,
        }
    }

    fn open_picker(&mut self, cx: &mut gpui::Context<Self>) {
        self.open = true;
        self.focus_pending = true;
        self.search_open = false;
        self.search_focused = false;
        self.query = SharedString::default();
        self.reset_new_dir();
        self.focus_after_load = None;
        self.selected.clear();
        self.load(cx, false);
    }

    fn close_picker(&mut self, cx: &mut gpui::Context<Self>) {
        self.open = false;
        self.search_open = false;
        self.search_focused = false;
        self.query = SharedString::default();
        self.reset_new_dir();
        self.focus_after_load = None;
        self.selected.clear();
        self.loading = false;
        self.task = None;
        cx.notify();
    }

    fn finish_picker(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        self.close_picker(cx);
        if self.native_window {
            window.remove_window();
        }
    }

    fn toggle_search(&mut self, cx: &mut gpui::Context<Self>) {
        if self.search_open {
            self.close_search(cx);
        } else {
            self.reset_new_dir();
            self.search_open = true;
            self.search_focused = false;
            self.search_generation = self.search_generation.wrapping_add(1);
            cx.notify();
        }
    }

    fn close_search(&mut self, cx: &mut gpui::Context<Self>) {
        self.search_open = false;
        self.search_focused = false;
        self.focus_after_load = None;
        if !self.query.is_empty() {
            self.query = SharedString::default();
            self.selected.clear();
            self.focused = None;
            self.anchor = None;
            self.load(cx, false);
        } else {
            cx.notify();
        }
    }

    fn reset_new_dir(&mut self) {
        self.creating_dir = false;
        self.new_dir_name = SharedString::default();
        self.new_dir_focused = false;
        self.new_dir_error = None;
    }

    fn toggle_new_dir(&mut self, cx: &mut gpui::Context<Self>) {
        if self.creating_dir {
            self.close_new_dir(cx);
            return;
        }
        self.search_open = false;
        self.search_focused = false;
        self.focus_after_load = None;
        if !self.query.is_empty() {
            self.query = SharedString::default();
            self.selected.clear();
            self.focused = None;
            self.anchor = None;
            self.load(cx, false);
        }
        self.reset_new_dir();
        self.creating_dir = true;
        self.new_dir_generation = self.new_dir_generation.wrapping_add(1);
        cx.notify();
    }

    fn close_new_dir(&mut self, cx: &mut gpui::Context<Self>) {
        self.reset_new_dir();
        self.focus_pending = true;
        cx.notify();
    }

    fn set_new_dir_name(&mut self, value: SharedString, cx: &mut gpui::Context<Self>) {
        if self.new_dir_name == value {
            return;
        }
        self.new_dir_name = value;
        self.new_dir_error = None;
        cx.notify();
    }

    fn create_directory(&mut self, cx: &mut gpui::Context<Self>) {
        let locale = Locale::current(cx);
        match create_subdirectory(&self.current, &self.new_dir_name) {
            Ok(path) => {
                self.reset_new_dir();
                self.focus_pending = true;
                self.search_open = false;
                self.search_focused = false;
                if !self.query.is_empty() {
                    self.query = SharedString::default();
                    self.selected.clear();
                    self.focused = None;
                    self.anchor = None;
                }
                self.focus_after_load = Some(path);
                self.load(cx, false);
            }
            Err(error) => {
                self.new_dir_error = Some(error.message(locale).into());
                cx.notify();
            }
        }
    }

    /// Drops the previous read so a slow directory or search cannot replace a
    /// newer result. The task handle also cancels the old background job.
    fn load(&mut self, cx: &mut gpui::Context<Self>, debounce: bool) {
        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        let current = self.current.clone();
        let extensions = self.extensions.clone();
        let query = self.query.trim().to_string();
        let mode = self.mode;
        let locale = Locale::current(cx);
        self.loading = true;
        self.entries.clear();
        self.error = None;
        let task = cx.spawn(async move |this, cx| {
            if debounce {
                cx.background_executor()
                    .timer(Duration::from_millis(140))
                    .await;
            }
            let result = cx
                .background_executor()
                .spawn(async move {
                    if query.is_empty() {
                        list_entries(&current, &extensions, mode == FilePickerMode::Directories)
                    } else {
                        search_entries(&current, &query, &extensions, mode)
                    }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                this.loading = false;
                let focus_after_load = this.focus_after_load.take();
                match result {
                    Ok(entries) => {
                        this.entries = entries;
                        this.error = None;
                        this.selected.retain(|selected| {
                            this.entries.iter().any(|entry| &entry.path == selected)
                        });
                        this.focused = if this.entries.is_empty() {
                            None
                        } else {
                            this.focused
                                .map(|index| index.min(this.entries.len() - 1))
                                .or(Some(0))
                        };
                        if let Some(path) = focus_after_load
                            && let Some(index) =
                                this.entries.iter().position(|entry| entry.path == path)
                        {
                            this.focused = Some(index);
                            this.scroll.scroll_to_item(index);
                        }
                    }
                    Err(_) => {
                        this.entries.clear();
                        this.focused = None;
                        this.error = Some(locale.file_picker_error().into());
                    }
                }
                cx.notify();
            });
        });
        self.task = Some(task);
        cx.notify();
    }

    fn navigate(&mut self, path: PathBuf, cx: &mut gpui::Context<Self>) {
        if !path.is_dir() {
            return;
        }
        let current = std::fs::canonicalize(&path).unwrap_or(path);
        if current == self.current && self.query.is_empty() {
            return;
        }
        self.current = current;
        self.query = SharedString::default();
        self.selected.clear();
        self.focused = None;
        self.anchor = None;
        self.focus_after_load = None;
        self.load(cx, false);
    }

    fn go_up(&mut self, cx: &mut gpui::Context<Self>) {
        if let Some(parent) = self.current.parent() {
            self.navigate(parent.to_path_buf(), cx);
        }
    }

    fn set_query(&mut self, query: SharedString, cx: &mut gpui::Context<Self>) {
        if self.query == query {
            return;
        }
        self.query = query;
        self.selected.clear();
        self.focused = None;
        self.anchor = None;
        self.focus_after_load = None;
        self.load(cx, true);
    }

    fn move_focus(&mut self, delta: isize, cx: &mut gpui::Context<Self>) {
        if self.entries.is_empty() {
            return;
        }
        let next = match self.focused {
            Some(index) => (index as isize + delta)
                .clamp(0, self.entries.len().saturating_sub(1) as isize)
                as usize,
            None if delta >= 0 => 0,
            None => self.entries.len() - 1,
        };
        self.focused = Some(next);
        self.scroll.scroll_to_item(next);
        cx.notify();
    }

    fn focus_entry(&mut self, index: usize, cx: &mut gpui::Context<Self>) {
        self.focused = Some(index);
        self.scroll.scroll_to_item(index);
        cx.notify();
    }

    fn toggle_selection(&mut self, index: usize, cx: &mut gpui::Context<Self>) {
        let Some(entry) = self.entries.get(index) else {
            return;
        };
        if entry.is_dir {
            if self.mode == FilePickerMode::Directories && !self.query.trim().is_empty() {
                self.selected.clear();
                self.selected.insert(entry.path.clone());
            }
            self.anchor = Some(index);
            self.focus_entry(index, cx);
            return;
        }
        if !self.multiple {
            self.selected.clear();
            self.selected.insert(entry.path.clone());
        } else if !self.selected.remove(&entry.path) {
            self.selected.insert(entry.path.clone());
        }
        self.anchor = Some(index);
        self.focus_entry(index, cx);
    }

    fn select_range(&mut self, index: usize, cx: &mut gpui::Context<Self>) {
        let anchor = self.anchor.unwrap_or(index);
        let (start, end) = if anchor <= index {
            (anchor, index)
        } else {
            (index, anchor)
        };
        self.selected.clear();
        for entry in self.entries.iter().take(end.saturating_add(1)).skip(start) {
            if !entry.is_dir {
                self.selected.insert(entry.path.clone());
            }
        }
        self.focus_entry(index, cx);
    }

    fn activate_focused(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        let Some(index) = self.focused else {
            return;
        };
        let Some(entry) = self.entries.get(index).cloned() else {
            return;
        };
        if entry.is_dir {
            self.navigate(entry.path, cx);
        } else if self.multiple {
            self.toggle_selection(index, cx);
        } else {
            self.selected.clear();
            self.selected.insert(entry.path);
            if self.confirm(window, cx) {
                self.finish_picker(window, cx);
            }
        }
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> bool {
        let picked = if self.mode == FilePickerMode::Directories {
            let selected = self.selected.iter().next().cloned();
            if self.query.trim().is_empty() {
                vec![self.current.clone()]
            } else {
                selected.into_iter().collect()
            }
        } else {
            self.selected.iter().cloned().collect::<Vec<_>>()
        };
        if picked.is_empty() {
            self.error = Some(Locale::current(cx).file_picker_empty().into());
            cx.notify();
            return false;
        }
        if let Some(handler) = self.onpick.clone() {
            handler(picked, window, cx);
        }
        true
    }

    fn handle_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        // Input owns every editing key while the search field has focus. In
        // particular, intercepting Space or Enter here would break IME
        // candidate commits and make the field look unresponsive.
        if self.search_focused {
            if key == "escape" {
                self.close_search(cx);
                window.prevent_default();
                cx.stop_propagation();
                cx.notify();
            }
            return;
        }
        if self.new_dir_focused {
            if key == "escape" {
                self.close_new_dir(cx);
                window.prevent_default();
                cx.stop_propagation();
                cx.notify();
            }
            return;
        }
        match key {
            "f" if modifiers.control || modifiers.platform => self.toggle_search(cx),
            "up" if modifiers.alt => self.go_up(cx),
            "up" => self.move_focus(-1, cx),
            "down" => self.move_focus(1, cx),
            "home" => {
                if !self.entries.is_empty() {
                    self.focused = Some(0);
                    self.scroll.scroll_to_item(0);
                    cx.notify();
                }
            }
            "end" => {
                if !self.entries.is_empty() {
                    let last = self.entries.len() - 1;
                    self.focused = Some(last);
                    self.scroll.scroll_to_item(last);
                    cx.notify();
                }
            }
            "enter" => self.activate_focused(window, cx),
            "space" if self.focused.is_some() => {
                if let Some(index) = self.focused {
                    self.toggle_selection(index, cx);
                }
            }
            "backspace" if self.query.is_empty() => self.go_up(cx),
            "backspace" => self.set_query(SharedString::default(), cx),
            "escape" if self.search_open => self.close_search(cx),
            "escape" => self.finish_picker(window, cx),
            _ => return,
        }
        window.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    fn handle_entry_click(
        &mut self,
        index: usize,
        event: &ClickEvent,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let Some(entry) = self.entries.get(index).cloned() else {
            return;
        };
        self.focus.focus(window, cx);
        if event.click_count() >= 2 {
            if entry.is_dir {
                self.navigate(entry.path, cx);
            } else {
                self.selected.clear();
                self.selected.insert(entry.path);
                self.anchor = Some(index);
                if self.confirm(window, cx) {
                    self.finish_picker(window, cx);
                }
            }
            return;
        }
        let modifiers = event.modifiers();
        if self.mode == FilePickerMode::Directories && !self.query.trim().is_empty() {
            self.selected.clear();
            self.selected.insert(entry.path);
            self.focus_entry(index, cx);
        } else if modifiers.shift {
            self.select_range(index, cx);
        } else if modifiers.control || modifiers.platform {
            self.toggle_selection(index, cx);
        } else {
            self.selected.clear();
            if !entry.is_dir {
                self.selected.insert(entry.path);
            }
            self.anchor = Some(index);
            self.focus_entry(index, cx);
        }
    }

    fn render_breadcrumb(&self, cx: &mut gpui::Context<Self>) -> AnyElement {
        let muted: Hsla = rgb(Theme::current(cx).secondary_text()).into();
        let text: Hsla = rgb(Theme::current(cx).regular_text()).into();
        let mut row = div().flex().flex_none().items_center().gap(px(2.));
        let parts = breadcrumb_parts(&self.current);
        let last = parts.len().saturating_sub(1);
        for (index, (label, path)) in parts.into_iter().enumerate() {
            if index > 0 {
                row = row.child(
                    div()
                        .flex_none()
                        .text_size(px(12.))
                        .text_color(muted)
                        .child("›"),
                );
            }
            let active = index == last;
            let view = cx.entity();
            let target = path;
            row = row.child(
                div()
                    .id(SharedString::from(format!("file-picker-crumb-{index}")))
                    .flex_none()
                    .max_w(px(180.))
                    .truncate()
                    .text_size(px(12.))
                    .text_color(if active { text } else { muted })
                    .when(!active, |el| {
                        el.cursor_pointer()
                            .hover(move |style| style.text_color(text))
                    })
                    .child(label)
                    .on_click(move |_, _, cx| {
                        if !active {
                            view.update(cx, |this, cx| this.navigate(target.clone(), cx));
                        }
                    }),
            );
        }
        div()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .child(row)
            .into_any_element()
    }
}

impl Render for FilePickerDialog {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        if self.focus_pending {
            self.focus_pending = false;
            let focus = self.focus.clone();
            window.defer(cx, move |window, cx| focus.focus(window, cx));
        }
        let locale = Locale::current(cx);
        let theme = Theme::current(cx);
        let body_height = (f32::from(window.viewport_size().height) - PICKER_CHROME)
            .clamp(0., PICKER_HEIGHT - PICKER_CHROME);
        let accent = theme.colors().brand;
        let danger = theme.colors().danger;
        let text: Hsla = rgb(theme.regular_text()).into();
        let muted: Hsla = rgb(theme.secondary_text()).into();
        let hover: Hsla = rgb(theme.fill(Fill::Light)).into();
        let selected_bg = accent.opacity(0.12);
        let focused_border = accent.opacity(0.55);

        let up = el_button()
            .id("file-picker-up")
            .text()
            .circle()
            .icon(el_component_icon("ArrowUp"))
            .accessibility_label(locale.file_picker_up())
            .onclick(cx.listener(|this, _, _, cx| this.go_up(cx)));
        let new_folder = el_button()
            .id("file-picker-new-folder")
            .text()
            .circle()
            .when(self.creating_dir, |button| button.primary())
            .icon(el_component_icon("Plus"))
            .accessibility_label(locale.file_picker_new_folder())
            .onclick(cx.listener(|this, _, _, cx| this.toggle_new_dir(cx)));
        let search = el_button()
            .id("file-picker-search-button")
            .text()
            .circle()
            .when(self.search_open, |button| button.primary())
            .icon(el_component_icon("Search"))
            .accessibility_label(locale.file_picker_search())
            .onclick(cx.listener(|this, _, _, cx| this.toggle_search(cx)));
        let search_panel = self.search_open.then(|| {
            let focus_view = cx.entity();
            let blur_view = cx.entity();
            let input = el_input()
                .id(SharedString::from(format!(
                    "file-picker-search-{}",
                    self.search_generation
                )))
                .value(self.query.clone())
                .placeholder(locale.file_picker_search())
                .autofocus(true)
                .clearable(true)
                .oninput(cx.processor(|this, value, _, cx| this.set_query(value, cx)))
                .onfocus(move |_, cx| {
                    focus_view.update(cx, |this, _| this.search_focused = true);
                })
                .onblur(move |_, cx| {
                    blur_view.update(cx, |this, _| this.search_focused = false);
                });
            div()
                .flex_none()
                .w_full()
                .min_w_0()
                .child(input)
                .into_any_element()
        });
        let new_dir_panel = self.creating_dir.then(|| {
            let focus_view = cx.entity();
            let blur_view = cx.entity();
            let key_view = cx.entity();
            let input = el_input()
                .id(SharedString::from(format!(
                    "file-picker-new-folder-{}",
                    self.new_dir_generation
                )))
                .value(self.new_dir_name.clone())
                .placeholder(locale.file_picker_folder_name())
                .accessibility_label(locale.file_picker_folder_name())
                .autofocus(true)
                .oninput(cx.processor(|this, value, _, cx| this.set_new_dir_name(value, cx)))
                .onfocus(move |_, cx| {
                    focus_view.update(cx, |this, _| this.new_dir_focused = true);
                })
                .onblur(move |_, cx| {
                    blur_view.update(cx, |this, _| this.new_dir_focused = false);
                })
                .onkeydown(move |event, _, cx| match event.keystroke.key.as_str() {
                    "enter" => {
                        key_view.update(cx, |this, cx| this.create_directory(cx));
                        true
                    }
                    "escape" => {
                        key_view.update(cx, |this, cx| this.close_new_dir(cx));
                        true
                    }
                    _ => false,
                });
            let mut panel = div().flex().flex_col().flex_none().gap(px(4.)).child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().flex_1().min_w_0().child(input))
                    .child(
                        el_button()
                            .id("file-picker-new-folder-create")
                            .primary()
                            .label(locale.file_picker_create())
                            .onclick(cx.listener(|this, _, _, cx| this.create_directory(cx))),
                    )
                    .child(
                        el_button()
                            .id("file-picker-new-folder-cancel")
                            .label(locale.file_picker_cancel())
                            .onclick(cx.listener(|this, _, _, cx| this.close_new_dir(cx))),
                    ),
            );
            if let Some(error) = self.new_dir_error.clone() {
                panel = panel.child(div().text_size(px(12.)).text_color(danger).child(error));
            }
            panel.into_any_element()
        });

        let mut sidebar = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(156.))
            .min_h_0()
            .gap(px(1.))
            .pr(px(8.))
            .border_r_1()
            .border_color(rgb(theme.border_lighter()))
            .child(
                div()
                    .flex_none()
                    .px(px(8.))
                    .pb(px(4.))
                    .text_size(px(11.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(muted)
                    .child(locale.file_picker_places()),
            );
        for location in self.locations.clone() {
            let active = location.path == self.current;
            let view = cx.entity();
            let path = location.path.clone();
            sidebar = sidebar.child(
                div()
                    .id(SharedString::from(format!(
                        "file-picker-place-{}",
                        location.label
                    )))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(6.))
                    .h(px(28.))
                    .px(px(8.))
                    .rounded(px(theme.radii().small_control))
                    .cursor_pointer()
                    .when(active, |el| el.bg(selected_bg))
                    .hover(move |style| style.bg(hover))
                    .child(el_component_icon("Folder").size(14.).color(if active {
                        accent
                    } else {
                        muted
                    }))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(px(12.))
                            .text_color(if active { text } else { muted })
                            .child(location.label.clone()),
                    )
                    .on_click(move |_, _, cx| {
                        view.update(cx, |this, cx| this.navigate(path.clone(), cx));
                    }),
            );
        }

        let mut list = crate::el_scrollbar()
            .id("file-picker-list")
            .flex()
            .axis(gpui::Axis::Vertical)
            .always(self.scrollbar_always)
            .keyboard(false)
            .handle(self.scroll.clone());
        if self.loading {
            list = list.child(
                div()
                    .py(px(24.))
                    .text_center()
                    .text_size(px(12.))
                    .text_color(muted)
                    .child(locale.file_picker_loading()),
            );
        } else if let Some(error) = &self.error {
            list = list.child(
                div()
                    .py(px(24.))
                    .text_center()
                    .text_size(px(12.))
                    .text_color(theme.colors().danger)
                    .child(error.clone()),
            );
        } else if self.entries.is_empty() {
            list = list.child(
                div()
                    .py(px(24.))
                    .text_center()
                    .text_size(px(12.))
                    .text_color(muted)
                    .child(locale.file_picker_empty()),
            );
        }
        for (index, entry) in self.entries.iter().cloned().enumerate() {
            let row_selected = self.selected.contains(&entry.path);
            let row_focused = self.focused == Some(index);
            let view = cx.entity();
            list = list.child(
                div()
                    .id(SharedString::from(format!("file-picker-row-{index}")))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .h(px(30.))
                    .px(px(8.))
                    .rounded(px(theme.radii().small_control))
                    .border_1()
                    .border_color(if row_focused {
                        focused_border
                    } else {
                        gpui::transparent_black()
                    })
                    .cursor_pointer()
                    .when(row_selected, |el| el.bg(selected_bg))
                    .hover(move |style| style.bg(hover))
                    .child(
                        el_component_icon(if entry.is_dir { "Folder" } else { "Document" })
                            .size(14.)
                            .color(if entry.is_dir { accent } else { text }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(12.))
                            .text_color(text)
                            .child(entry.name.clone()),
                    )
                    .when(entry.is_dir, |el| {
                        el.child(el_component_icon("ArrowRight").size(12.).color(muted))
                    })
                    .on_click(move |event, window, cx| {
                        view.update(cx, |this, cx| {
                            this.handle_entry_click(index, event, window, cx);
                        });
                    }),
            );
        }

        div()
            .id("file-picker-dialog")
            .relative()
            .h(px(body_height))
            .flex()
            .flex_col()
            .gap(px(8.))
            .track_focus(&self.focus)
            .focusable()
            .tab_stop(true)
            .on_key_down(cx.listener(|this, event, window, cx| {
                this.handle_key(event, window, cx);
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(search)
                    .child(up)
                    .child(new_folder)
                    .child(div().flex_1().min_w_0().child(self.render_breadcrumb(cx))),
            )
            .when_some(search_panel, |el, panel| el.child(panel))
            .when_some(new_dir_panel, |el, panel| el.child(panel))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap(px(8.))
                    .when(window.viewport_size().width >= px(420.), |el| {
                        el.child(sidebar)
                    })
                    .child(list),
            )
    }
}

fn resolve_initial(initial: Option<&Path>) -> PathBuf {
    let mut directory = initial
        .map(Path::to_path_buf)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    if directory.is_file()
        && let Some(parent) = directory.parent()
    {
        directory = parent.to_path_buf();
    }
    if !directory.is_dir() {
        directory = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    }
    std::fs::canonicalize(&directory).unwrap_or(directory)
}

fn normalize_extensions<I, S>(extensions: I) -> Vec<String>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    extensions
        .into_iter()
        .map(|extension| {
            extension
                .into()
                .trim()
                .trim_start_matches('.')
                .to_ascii_lowercase()
        })
        .filter(|extension| !extension.is_empty())
        .collect()
}

fn matches_extension(path: &Path, extensions: &[String]) -> bool {
    if extensions.is_empty() {
        return true;
    }
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.to_ascii_lowercase())
        .is_some_and(|extension| extensions.iter().any(|allowed| allowed == &extension))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum NewFolderError {
    Required,
    Invalid,
    Exists,
    Failed,
}

impl NewFolderError {
    fn message(self, locale: Locale) -> &'static str {
        match self {
            Self::Required => locale.file_picker_name_required(),
            Self::Invalid => locale.file_picker_name_invalid(),
            Self::Exists => locale.file_picker_name_exists(),
            Self::Failed => locale.file_picker_create_error(),
        }
    }
}

/// Creates one directory directly under `current`. Dot-prefixed names are
/// rejected because the browser omits hidden entries; separators and `.`/`..`
/// are rejected so a name cannot escape the browsed directory.
fn create_subdirectory(current: &Path, name: &str) -> Result<PathBuf, NewFolderError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(NewFolderError::Required);
    }
    if name == "."
        || name == ".."
        || name.starts_with('.')
        || name.contains('/')
        || name.contains('\\')
        || name.contains('\0')
    {
        return Err(NewFolderError::Invalid);
    }
    let path = current.join(name);
    match std::fs::create_dir(&path) {
        Ok(()) => Ok(path),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            Err(NewFolderError::Exists)
        }
        Err(_) => Err(NewFolderError::Failed),
    }
}

fn list_entries(
    current: &Path,
    extensions: &[String],
    directories_only: bool,
) -> Result<Vec<Entry>, ()> {
    let read = std::fs::read_dir(current).map_err(|_| ())?;
    let mut entries = Vec::new();
    for entry in read.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let is_dir = path.is_dir();
        if directories_only && !is_dir {
            continue;
        }
        if !is_dir && !matches_extension(&path, extensions) {
            continue;
        }
        entries.push(Entry { path, name, is_dir });
    }
    sort_entries(&mut entries);
    Ok(entries)
}

fn search_entries(
    root: &Path,
    query: &str,
    extensions: &[String],
    mode: FilePickerMode,
) -> Result<Vec<Entry>, ()> {
    let needle = query.to_lowercase();
    if needle.is_empty() {
        return list_entries(root, extensions, mode == FilePickerMode::Directories);
    }
    const MAX_RESULTS: usize = 300;
    const MAX_DEPTH: usize = 8;
    const MAX_VISITED: usize = 4_000;
    let mut results = Vec::new();
    let mut pending = VecDeque::from([(root.to_path_buf(), 0usize)]);
    let mut visited = 0usize;
    'walk: while let Some((directory, depth)) = pending.pop_front() {
        let read = match std::fs::read_dir(&directory) {
            Ok(read) => read,
            Err(_) if depth == 0 => return Err(()),
            Err(_) => continue,
        };
        for entry in read.flatten() {
            if visited >= MAX_VISITED || results.len() >= MAX_RESULTS {
                break 'walk;
            }
            visited += 1;
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let is_dir = kind.is_dir() || (kind.is_symlink() && path.is_dir());
            // Do not recurse through symlinks: they can leave the search root or loop.
            if kind.is_dir() && depth < MAX_DEPTH {
                pending.push_back((path.clone(), depth + 1));
            }
            if name.to_lowercase().contains(&needle)
                && (is_dir
                    || (mode == FilePickerMode::Files && matches_extension(&path, extensions)))
            {
                results.push(Entry {
                    name: relative_label(root, &path),
                    path,
                    is_dir,
                });
            }
        }
    }
    sort_entries(&mut results);
    Ok(results)
}

fn relative_label(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

fn sort_entries(entries: &mut [Entry]) {
    entries.sort_by(|a, b| {
        b.is_dir.cmp(&a.is_dir).then_with(|| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
        })
    });
}

fn breadcrumb_parts(path: &Path) -> Vec<(SharedString, PathBuf)> {
    let mut parts: Vec<_> = path
        .ancestors()
        .map(|ancestor| {
            let label = ancestor
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| ancestor.display().to_string());
            (SharedString::from(label), ancestor.to_path_buf())
        })
        .collect();
    parts.reverse();
    parts
}

fn common_locations(locale: Locale) -> Vec<Location> {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    let mut locations = Vec::new();
    let mut push = |path: PathBuf, label: &str| {
        if path.is_dir() && !locations.iter().any(|entry: &Location| entry.path == path) {
            locations.push(Location {
                label: SharedString::from(label.to_string()),
                path,
            });
        }
    };
    if let Some(home) = home {
        push(home.clone(), locale.file_picker_home());
        let videos_folder = if cfg!(target_os = "macos") {
            "Movies"
        } else {
            "Videos"
        };
        for (variable, folder, label) in [
            ("XDG_DESKTOP_DIR", "Desktop", locale.file_picker_desktop()),
            (
                "XDG_DOCUMENTS_DIR",
                "Documents",
                locale.file_picker_documents(),
            ),
            (
                "XDG_DOWNLOAD_DIR",
                "Downloads",
                locale.file_picker_downloads(),
            ),
            (
                "XDG_PICTURES_DIR",
                "Pictures",
                locale.file_picker_pictures(),
            ),
            ("XDG_MUSIC_DIR", "Music", locale.file_picker_music()),
            ("XDG_VIDEOS_DIR", videos_folder, locale.file_picker_videos()),
        ] {
            let path = std::env::var_os(variable)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .unwrap_or_else(|| home.join(folder));
            push(path, label);
        }
        #[cfg(windows)]
        if let Some(drive) = home.ancestors().last() {
            push(drive.to_path_buf(), locale.file_picker_computer());
        }
    }
    #[cfg(not(windows))]
    push(PathBuf::from("/"), locale.file_picker_computer());
    locations
}

/// A button that opens an in-window file or directory browser.
#[derive(IntoElement)]
#[must_use]
pub struct FilePicker {
    scrollbar_always: bool,
    id: ElementId,
    label: Option<SharedString>,
    title: Option<SharedString>,
    mode: FilePickerMode,
    initial_directory: Option<PathBuf>,
    extensions: Vec<String>,
    multiple: bool,
    width: f32,
    native_window: bool,
    disabled: bool,
    loading: bool,
    onpick: Option<PickHandler>,
}

/// Creates a file picker button with a call-site ID.
#[track_caller]
pub fn el_file_picker() -> FilePicker {
    FilePicker::new()
}

impl Default for FilePicker {
    fn default() -> Self {
        Self::new()
    }
}

impl FilePicker {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    #[track_caller]
    pub fn new() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            label: None,
            title: None,
            mode: FilePickerMode::Files,
            initial_directory: None,
            extensions: Vec::new(),
            multiple: false,
            width: 760.,
            native_window: false,
            disabled: false,
            loading: false,
            onpick: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Replaces the trigger label. The localized "Choose file/folder" is used
    /// when omitted.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Replaces the dialog title.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn mode(mut self, mode: FilePickerMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn files(self) -> Self {
        self.mode(FilePickerMode::Files)
    }

    pub fn directories(self) -> Self {
        self.mode(FilePickerMode::Directories)
    }

    /// Starts the first open in this directory. A file path uses its parent.
    pub fn initial_directory(mut self, directory: impl Into<PathBuf>) -> Self {
        self.initial_directory = Some(directory.into());
        self
    }

    /// Restricts file mode to these extensions. A leading dot is optional.
    pub fn extensions<I, S>(mut self, extensions: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.extensions = normalize_extensions(extensions);
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Dialog width in logical pixels.
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0. {
            self.width = width;
        }
        self
    }

    /// Opens the same browser in a separate native dialog window. The default
    /// is an in-window modal; a native window that fails to open falls back to it.
    pub fn native_window(mut self, native: bool) -> Self {
        self.native_window = native;
        self
    }

    /// Prevents opening the picker from its trigger.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Displays the button's busy indicator and prevents opening the picker.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn onpick(
        mut self,
        handler: impl Fn(Vec<PathBuf>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onpick = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for FilePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = Locale::current(cx);
        let label = self.label.unwrap_or_else(|| {
            if self.mode == FilePickerMode::Directories {
                locale.file_picker_open_directory().into()
            } else {
                locale.file_picker_open_file().into()
            }
        });
        let title = self.title.unwrap_or_else(|| {
            if self.mode == FilePickerMode::Directories {
                locale.file_picker_title_directory().into()
            } else {
                locale.file_picker_title_file().into()
            }
        });
        let spec = DialogSpec {
            scrollbar_always: self.scrollbar_always,
            mode: self.mode,
            initial: self.initial_directory,
            extensions: self.extensions,
            multiple: self.multiple,
            onpick: self.onpick,
        };
        let width = self.width;
        let native = self.native_window;
        let native_title = title.clone();
        let trigger_id = self.id;
        let state = window.use_keyed_state(trigger_id.clone(), cx, |_, cx| {
            FilePickerDialog::new(cx, spec.clone())
        });
        if state.read(cx).scrollbar_always != self.scrollbar_always {
            state.update(cx, |state, cx| {
                state.scrollbar_always = self.scrollbar_always;
                cx.notify();
            });
        }
        let open = state.read(cx).open;
        let trigger_state = state.clone();
        let trigger = el_button()
            .id(trigger_id.clone())
            .label(label)
            .disabled(self.disabled)
            .loading(self.loading)
            .icon(el_component_icon(
                if self.mode == FilePickerMode::Directories {
                    "Folder"
                } else {
                    "Document"
                },
            ))
            .onclick(move |_, window, cx| {
                let task = native.then(|| {
                    open_native_picker(spec.clone(), native_title.clone(), width, window, cx)
                });
                let spec = spec.clone();
                let trigger_state = trigger_state.clone();
                let open_overlay = move |cx: &mut App| {
                    trigger_state.update(cx, |state, cx| {
                        state.mode = spec.mode;
                        state.extensions = spec.extensions;
                        state.multiple = spec.multiple;
                        state.onpick = spec.onpick;
                        if let Some(initial) = &spec.initial {
                            state.current = resolve_initial(Some(initial));
                        }
                        state.open_picker(cx);
                    });
                };
                if let Some(task) = task {
                    window
                        .spawn(cx, async move |cx| {
                            if task.await.is_err() {
                                let _ = cx.update(|_, cx| open_overlay(cx));
                            }
                        })
                        .detach();
                } else {
                    open_overlay(cx);
                }
            });
        let footer = picker_footer(state.clone(), cx);
        let close_state = state.clone();
        div().child(trigger).child(
            el_dialog()
                .id(ElementId::NamedChild(
                    std::sync::Arc::new(trigger_id),
                    "dialog".into(),
                ))
                .open(open)
                .modal(true)
                .floating()
                .align_center(true)
                .width(width)
                .title(title)
                .close_on_press_escape(false)
                .child(state)
                .footer(footer)
                .onclose(move |_, cx| {
                    close_state.update(cx, |dialog, cx| dialog.close_picker(cx));
                }),
        )
    }
}

fn picker_footer(state: Entity<FilePickerDialog>, cx: &App) -> impl IntoElement + use<> {
    let locale = Locale::current(cx);
    let cancel = state.clone();
    div()
        .flex()
        .flex_wrap()
        .w_full()
        .justify_end()
        .gap(px(8.))
        .child(
            el_button()
                .id("file-picker-cancel")
                .label(locale.file_picker_cancel())
                .onclick(move |_, window, cx| {
                    cancel.update(cx, |dialog, cx| dialog.finish_picker(window, cx));
                }),
        )
        .child(
            el_button()
                .id("file-picker-confirm")
                .primary()
                .label(locale.file_picker_select())
                .onclick(move |_, window, cx| {
                    state.update(cx, |dialog, cx| {
                        if dialog.confirm(window, cx) {
                            dialog.finish_picker(window, cx);
                        }
                    });
                }),
        )
}

fn open_native_picker(
    mut spec: DialogSpec,
    title: SharedString,
    width: f32,
    parent: &mut Window,
    cx: &mut App,
) -> gpui::Task<crate::Result<gpui::WindowHandle<crate::DialogWindowView>>> {
    let parent_handle = parent.window_handle();
    spec.onpick = spec.onpick.map(|handler| {
        Rc::new(move |paths, _: &mut Window, cx: &mut App| {
            cx.defer({
                let handler = handler.clone();
                move |cx| {
                    let _ = parent_handle.update(cx, |_, window, cx| handler(paths, window, cx));
                }
            });
        }) as PickHandler
    });
    let state = cx.new(|cx| {
        let mut picker = FilePickerDialog::new(cx, spec);
        picker.native_window = true;
        picker.open_picker(cx);
        picker
    });
    let body = state.clone();
    let dismiss = state.clone();
    let confirm = state.clone();
    let dialog = cx.new(|_| DialogWindowState::default());
    let (width, height) = parent
        .display(cx)
        .map_or((width, PICKER_HEIGHT), |display| {
            let size = display.visible_bounds().size;
            (
                width.min(f32::from(size.width)),
                PICKER_HEIGHT.min(f32::from(size.height)),
            )
        });
    el_dialog_window(dialog)
        .title(title)
        .size(width, height)
        .auto_close(false)
        .body(move |_, _| body.clone())
        .footer(move |_, cx| picker_footer(state.clone(), cx))
        .ondismiss(move |window, cx| {
            dismiss.update(cx, |picker, cx| picker.finish_picker(window, cx));
        })
        .onconfirm(move |window, cx| {
            confirm.update(cx, |picker, cx| {
                if picker.confirm(window, cx) {
                    picker.finish_picker(window, cx);
                }
            });
        })
        .open(cx, parent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions_are_normalized_and_filter_candidates() {
        assert_eq!(
            normalize_extensions([" .PNG ", "jpg", "", "."]),
            ["png", "jpg"]
        );
        assert!(matches_extension(Path::new("a.PNG"), &["png".into()]));
        assert!(!matches_extension(Path::new("a.txt"), &["png".into()]));
        assert!(matches_extension(Path::new("a.txt"), &[]));
    }

    #[test]
    #[cfg(unix)]
    fn breadcrumb_starts_at_the_filesystem_root() {
        let parts = breadcrumb_parts(Path::new("/home/user/project"));
        assert_eq!(parts[0].1, PathBuf::from("/"));
        assert_eq!(parts.last().map(|part| part.0.as_ref()), Some("project"));
    }

    #[test]
    fn list_entries_puts_directories_first_and_honors_filters() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir(temp.path().join("folder")).unwrap();
        std::fs::write(temp.path().join("note.txt"), "x").unwrap();
        std::fs::write(temp.path().join("image.PNG"), "x").unwrap();
        let entries = list_entries(temp.path(), &["png".into()], false).unwrap();
        assert_eq!(entries[0].name, "folder");
        assert!(entries.iter().any(|entry| entry.name == "image.PNG"));
        assert!(!entries.iter().any(|entry| entry.name == "note.txt"));
    }

    #[test]
    fn search_finds_nested_files_and_keeps_relative_labels() {
        let temp = tempfile::tempdir().unwrap();
        let nested = temp.path().join("src").join("ui");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(nested.join("main.rs"), "fn main() {}").unwrap();
        let entries =
            search_entries(temp.path(), "main", &["rs".into()], FilePickerMode::Files).unwrap();
        let entry = entries.iter().find(|entry| entry.name.ends_with("main.rs"));
        assert!(entry.is_some_and(|entry| !entry.is_dir));
        assert!(entry.unwrap().name.contains("src"));
        assert_eq!(
            entries.len(),
            1,
            "unmatched top-level folders are not results"
        );
    }

    #[gpui::test]
    fn typing_in_the_picker_runs_directory_search(cx: &mut gpui::TestAppContext) {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("project").join("needle");
        std::fs::create_dir_all(&target).unwrap();
        let spec = DialogSpec {
            scrollbar_always: false,
            mode: FilePickerMode::Directories,
            initial: Some(temp.path().to_path_buf()),
            extensions: Vec::new(),
            multiple: false,
            onpick: None,
        };
        let executor = cx.executor();
        let (picker, view) = cx.add_window_view(|_, cx| {
            let mut picker = FilePickerDialog::new(cx, spec);
            picker.open_picker(cx);
            picker
        });
        view.simulate_resize(gpui::size(px(320.), px(240.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        picker.update(view, |picker, cx| picker.toggle_search(cx));
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_input("needle");
        executor.advance_clock(Duration::from_millis(150));
        view.run_until_parked();
        picker.read_with(view, |picker, _| {
            assert_eq!(picker.query.as_ref(), "needle");
            assert_eq!(picker.entries.len(), 1);
            assert_eq!(picker.entries[0].path, target);
        });
    }

    #[test]
    fn directory_search_returns_only_matching_directories() {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("projects").join("自动化");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(temp.path().join("自动化.txt"), "x").unwrap();
        let entries =
            search_entries(temp.path(), "自动化", &[], FilePickerMode::Directories).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, target);
        assert!(entries[0].is_dir);
    }

    #[test]
    fn new_folder_names_stay_inside_the_current_directory() {
        assert_eq!(
            create_subdirectory(Path::new("."), "   "),
            Err(NewFolderError::Required)
        );
        for invalid in [".", "..", ".hidden", "a/b", "a\\b", "a\0b"] {
            assert_eq!(
                create_subdirectory(Path::new("."), invalid),
                Err(NewFolderError::Invalid),
                "name {invalid:?} should be rejected"
            );
        }
        let temp = tempfile::tempdir().unwrap();
        let created = create_subdirectory(temp.path(), " 新建目录 ").unwrap();
        assert_eq!(created, temp.path().join("新建目录"));
        assert!(created.is_dir());
        assert_eq!(
            create_subdirectory(temp.path(), "新建目录"),
            Err(NewFolderError::Exists)
        );
    }

    #[gpui::test]
    fn new_folder_panel_creates_folder_and_focuses_it(cx: &mut gpui::TestAppContext) {
        let temp = tempfile::tempdir().unwrap();
        let spec = DialogSpec {
            scrollbar_always: false,
            mode: FilePickerMode::Directories,
            initial: Some(temp.path().to_path_buf()),
            extensions: Vec::new(),
            multiple: false,
            onpick: None,
        };
        let executor = cx.executor();
        let (picker, view) = cx.add_window_view(|_, cx| {
            Locale::English.set(cx);
            let mut picker = FilePickerDialog::new(cx, spec);
            picker.open_picker(cx);
            picker
        });
        view.simulate_resize(gpui::size(px(320.), px(240.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        executor.advance_clock(Duration::from_millis(10));
        view.run_until_parked();

        picker.update(view, |picker, cx| {
            picker.toggle_new_dir(cx);
            picker.set_new_dir_name(" 新建目录 ".into(), cx);
            picker.create_directory(cx);
        });
        let target = temp.path().join("新建目录");
        assert!(target.is_dir());
        executor.advance_clock(Duration::from_millis(10));
        view.run_until_parked();

        picker.read_with(view, |picker, _| {
            assert!(!picker.creating_dir);
            assert!(picker.new_dir_error.is_none());
            assert!(picker.focus_after_load.is_none());
            let index = picker
                .entries
                .iter()
                .position(|entry| entry.path == target)
                .expect("created folder should be listed");
            assert_eq!(picker.focused, Some(index));
        });
    }

    #[gpui::test]
    fn new_folder_errors_keep_the_panel_open(cx: &mut gpui::TestAppContext) {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir(temp.path().join("existing")).unwrap();
        let spec = DialogSpec {
            scrollbar_always: false,
            mode: FilePickerMode::Directories,
            initial: Some(temp.path().to_path_buf()),
            extensions: Vec::new(),
            multiple: false,
            onpick: None,
        };
        let (picker, view) = cx.add_window_view(|_, cx| {
            Locale::English.set(cx);
            let mut picker = FilePickerDialog::new(cx, spec);
            picker.open_picker(cx);
            picker
        });
        view.simulate_resize(gpui::size(px(320.), px(240.)));
        view.update(|window, cx| window.draw(cx).clear(cx));

        picker.update(view, |picker, cx| {
            picker.toggle_new_dir(cx);
            picker.set_new_dir_name("   ".into(), cx);
            picker.create_directory(cx);
        });
        picker.read_with(view, |picker, _| {
            assert!(picker.creating_dir);
            assert_eq!(picker.new_dir_error.as_deref(), Some("Enter a folder name"));
        });

        picker.update(view, |picker, cx| {
            picker.set_new_dir_name("existing".into(), cx);
            picker.create_directory(cx);
        });
        picker.read_with(view, |picker, _| {
            assert!(picker.creating_dir);
            assert_eq!(
                picker.new_dir_error.as_deref(),
                Some("A file or folder with this name already exists")
            );
        });
    }
}

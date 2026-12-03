//! Native file and directory picker.
//!
//! GPUI's platform prompt only exposes files/directories/multiple/prompt, so it
//! cannot start in a caller directory or restrict file types. This component
//! keeps that contract in-window: a button opens a dialog browsing the local
//! filesystem, the dialog starts at `initial_directory`, and file mode filters
//! entries by extension.

use std::{
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

use gpui::{
    App, ElementId, Hsla, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px, rgb,
};

use crate::{Locale, Theme, el_button, el_dialog, el_icon, theme::Fill};

/// What the picker returns when the user confirms.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum FilePickerMode {
    /// Select one or more files.
    #[default]
    Files,
    /// Select the directory currently open in the dialog.
    Directories,
}

type PickHandler = Rc<dyn Fn(Vec<PathBuf>, &mut Window, &mut App)>;

#[derive(Clone)]
struct Entry {
    path: PathBuf,
    name: SharedString,
    is_dir: bool,
}

#[derive(Default)]
struct FilePickerState {
    open: bool,
    initialized: bool,
    current: PathBuf,
    entries: Vec<Entry>,
    selected: Vec<PathBuf>,
    error: Option<SharedString>,
}

impl FilePickerState {
    fn initialize(&mut self, initial: Option<&Path>, extensions: &[String], locale: Locale) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        self.current = resolve_initial(initial);
        self.reload(extensions, locale);
    }

    fn reload(&mut self, extensions: &[String], locale: Locale) {
        self.error = None;
        let mut entries = Vec::new();
        match std::fs::read_dir(&self.current) {
            Ok(read) => {
                for entry in read.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with('.') {
                        continue;
                    }
                    let path = entry.path();
                    let is_dir = path.is_dir();
                    if !is_dir && !matches_extension(&path, extensions) {
                        continue;
                    }
                    entries.push(Entry {
                        path,
                        name: name.into(),
                        is_dir,
                    });
                }
            }
            Err(_) => {
                self.error = Some(locale.file_picker_error().into());
            }
        }
        entries.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        self.entries = entries;
        self.selected
            .retain(|selected| selected.parent() == Some(self.current.as_path()));
    }

    fn navigate(&mut self, path: PathBuf, extensions: &[String], locale: Locale) {
        if !path.is_dir() {
            return;
        }
        self.current = path;
        self.selected.clear();
        self.reload(extensions, locale);
    }

    fn select(&mut self, path: PathBuf, multiple: bool) {
        if multiple {
            if let Some(index) = self.selected.iter().position(|selected| selected == &path) {
                self.selected.remove(index);
            } else {
                self.selected.push(path);
            }
        } else {
            self.selected = vec![path];
        }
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

/// A button that opens an in-window file or directory browser.
#[derive(IntoElement)]
#[must_use]
pub struct FilePicker {
    id: ElementId,
    label: Option<SharedString>,
    title: Option<SharedString>,
    mode: FilePickerMode,
    initial_directory: Option<PathBuf>,
    extensions: Vec<String>,
    multiple: bool,
    width: f32,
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
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            label: None,
            title: None,
            mode: FilePickerMode::Files,
            initial_directory: None,
            extensions: Vec::new(),
            multiple: false,
            width: 560.,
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
        let theme = Theme::current(cx);
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| FilePickerState::default());
        let open = state.read(cx).open;
        let current = state.read(cx).current.clone();
        let entries = state.read(cx).entries.clone();
        let selected = state.read(cx).selected.clone();
        let error = state.read(cx).error.clone();
        let mode = self.mode;
        let multiple = self.multiple;
        let extensions = self.extensions.clone();
        let initial = self.initial_directory.clone();
        let label = self.label.unwrap_or_else(|| {
            if mode == FilePickerMode::Directories {
                locale.file_picker_open_directory().into()
            } else {
                locale.file_picker_open_file().into()
            }
        });
        let title = self.title.unwrap_or_else(|| {
            if mode == FilePickerMode::Directories {
                locale.file_picker_title_directory().into()
            } else {
                locale.file_picker_title_file().into()
            }
        });
        let accent = theme.colors().brand;
        let text: Hsla = rgb(theme.regular_text()).into();
        let muted: Hsla = rgb(theme.secondary_text()).into();
        let hover: Hsla = rgb(theme.fill(Fill::Light)).into();
        let selected_bg = accent.opacity(0.12);

        let trigger_state = state.clone();
        let trigger_extensions = extensions.clone();
        let trigger_initial = initial.clone();
        let trigger = el_button()
            .id(ElementId::NamedChild(
                Arc::new(self.id.clone()),
                "trigger".into(),
            ))
            .label(label)
            .icon(el_icon(if mode == FilePickerMode::Directories {
                "Folder"
            } else {
                "Document"
            }))
            .onclick(move |_, window, cx| {
                trigger_state.update(cx, |state, _| {
                    state.open = true;
                    state.initialize(trigger_initial.as_deref(), &trigger_extensions, locale);
                });
                window.refresh();
            });

        let cancel_state = state.clone();
        let cancel = el_button()
            .id(ElementId::NamedChild(
                Arc::new(self.id.clone()),
                "cancel".into(),
            ))
            .label(locale.file_picker_cancel())
            .onclick(move |_, window, cx| {
                cancel_state.update(cx, |state, _| {
                    state.open = false;
                    state.selected.clear();
                });
                window.refresh();
            });

        let confirm_state = state.clone();
        let confirm_pick = self.onpick.clone();
        let confirm = el_button()
            .id(ElementId::NamedChild(
                Arc::new(self.id.clone()),
                "confirm".into(),
            ))
            .primary()
            .label(locale.file_picker_select())
            .disabled(mode == FilePickerMode::Files && selected.is_empty())
            .onclick(move |_, window, cx| {
                let picked = confirm_state.update(cx, |state, _| {
                    let picked = if mode == FilePickerMode::Directories {
                        vec![state.current.clone()]
                    } else {
                        state.selected.clone()
                    };
                    state.open = false;
                    state.selected.clear();
                    picked
                });
                if picked.is_empty() {
                    return;
                }
                if let Some(handler) = &confirm_pick {
                    handler(picked, window, cx);
                }
                window.refresh();
            });

        let close_state = state.clone();
        let close = move |window: &mut Window, cx: &mut App| {
            close_state.update(cx, |state, _| {
                state.open = false;
                state.selected.clear();
            });
            window.refresh();
        };

        let mut body = div().flex().flex_col().gap(px(8.)).h(px(360.));
        let parent = current.parent().map(Path::to_path_buf);
        let up_state = state.clone();
        let up_extensions = extensions.clone();
        let up = el_button()
            .id(ElementId::NamedChild(
                Arc::new(self.id.clone()),
                "up".into(),
            ))
            .small()
            .label(locale.file_picker_up())
            .disabled(parent.is_none())
            .onclick(move |_, window, cx| {
                let Some(parent) = parent.clone() else {
                    return;
                };
                up_state.update(cx, |state, _| {
                    state.navigate(parent, &up_extensions, locale)
                });
                window.refresh();
            });
        let path_label = div()
            .flex_1()
            .min_w_0()
            .text_size(px(12.))
            .text_color(muted)
            .whitespace_nowrap()
            .text_ellipsis()
            .child(current.display().to_string());
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .child(up)
            .child(path_label);
        body = body.child(header);

        if let Some(error) = error {
            body = body.child(
                div()
                    .flex_none()
                    .text_size(px(12.))
                    .text_color(theme.colors().danger)
                    .child(error),
            );
        }

        let mut list = div()
            .id(ElementId::NamedChild(
                Arc::new(self.id.clone()),
                "list".into(),
            ))
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        if entries.is_empty() {
            list = list.child(
                div()
                    .py(px(24.))
                    .text_size(px(12.))
                    .text_color(muted)
                    .child(locale.file_picker_empty()),
            );
        }
        for (index, entry) in entries.into_iter().enumerate() {
            let row_state = state.clone();
            let row_extensions = extensions.clone();
            let row_selected = selected.iter().any(|path| path == &entry.path);
            let row_id = ElementId::NamedChild(
                Arc::new(self.id.clone()),
                SharedString::from(format!("row-{index}")),
            );
            list = list.child(
                div()
                    .id(row_id)
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .h(px(28.))
                    .px(px(8.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .when(row_selected, |el| el.bg(selected_bg))
                    .hover(move |style| style.bg(hover))
                    .child(
                        el_icon(if entry.is_dir { "Folder" } else { "Document" })
                            .size(14.)
                            .color(text),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(px(12.))
                            .text_color(text)
                            .child(entry.name.clone()),
                    )
                    .on_click(move |_, window, cx| {
                        let path = entry.path.clone();
                        row_state.update(cx, |state, _| {
                            if entry.is_dir {
                                state.navigate(path, &row_extensions, locale);
                            } else {
                                state.select(path, multiple);
                            }
                        });
                        window.refresh();
                    }),
            );
        }
        body = body.child(list);

        let footer = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(8.))
            .child(cancel)
            .child(confirm);

        div().child(trigger).child(
            el_dialog()
                .id(ElementId::NamedChild(
                    Arc::new(self.id.clone()),
                    "dialog".into(),
                ))
                .open(open)
                .title(title)
                .width(self.width)
                .child(body)
                .footer(footer)
                .onclose(close),
        )
    }
}

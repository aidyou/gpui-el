use std::path::PathBuf;

use gpui::{Context, div, prelude::*, px};
use gpui_el::{Space, el_file_picker};

use crate::{
    Gallery,
    copy::Copy,
    demo::{row, stack},
};

#[derive(Default)]
pub(crate) struct State {
    directory: Option<PathBuf>,
    files: Vec<PathBuf>,
}

impl Gallery {
    pub(crate) fn file_pickers(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let initial = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let directory_view = cx.entity();
        let file_view = cx.entity();
        let directory = el_file_picker()
            .id("gallery-directory-picker")
            .directories()
            .label(s.file_picker_directory.as_str())
            .title(s.file_picker_directory.as_str())
            .initial_directory(initial.clone())
            .onpick(move |paths, _, cx| {
                directory_view.update(cx, |this, cx| {
                    this.file_picker.directory = paths.first().cloned();
                    cx.notify();
                });
            });
        let files = el_file_picker()
            .id("gallery-file-picker")
            .files()
            .native_window(true)
            .multiple(true)
            .extensions(["toml", "json", "rs"])
            .label(s.file_picker_file.as_str())
            .title(s.file_picker_file.as_str())
            .initial_directory(initial)
            .onpick(move |paths, _, cx| {
                file_view.update(cx, |this, cx| {
                    this.file_picker.files = paths;
                    cx.notify();
                });
            });
        let result = |paths: &[PathBuf]| {
            if paths.is_empty() {
                return "-".to_string();
            }
            paths
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        };
        stack(16.)
            .child(self.section(
                cx,
                "file-picker-directory",
                &s.file_picker_directory,
                || {
                    "el_file_picker().directories()\n    .initial_directory(\"/home/me/projects\")\n    .onpick(|paths, _, _| { /* paths */ });\n// In-window modal: places, breadcrumb, search, new folder, double-click and keyboard.".into()
                },
                stack(8.)
                    .child(row().child(directory))
                    .child(
                        div()
                            .text_size(px(12.))
                            .child(s.file_picker_result.replace(
                                "{value}",
                                &self.file_picker.directory.as_deref().map_or_else(
                                    || "-".to_string(),
                                    |path| path.display().to_string(),
                                ),
                            )),
                    ),
            ))
            .child(self.section(
                cx,
                "file-picker-files",
                &s.file_picker_file,
                || {
                    "el_file_picker().files().native_window(true).multiple(true)\n    .extensions([\"toml\", \"json\", \"rs\"])\n    .initial_directory(\"/home/me/projects\");".into()
                },
                stack(8.)
                    .child(row().child(files))
                    .child(
                        div()
                            .text_size(px(12.))
                            .child(s.file_picker_result.replace(
                                "{value}",
                                &result(&self.file_picker.files),
                            )),
                    ),
            ))
    }
}

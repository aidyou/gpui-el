use gpui::{AnyElement, Context, SharedString, div, prelude::*, px, rgb};
use gpui_el::{
    DialogPresentation, DialogWindowResult, DialogWindowState, Space, WINDOW_SHADOW_SIZE,
    el_button, el_dialog, el_dialog_window, tokens,
};

use crate::{Gallery, copy::Copy, dark_shell, demo::stack};

#[derive(Default)]
pub(crate) struct State {
    pub(crate) open: bool,
    pub(crate) draggable: bool,
    pub(crate) fullscreen: bool,
    pub(crate) align_center: bool,
    pub(crate) modal: bool,
    pub(crate) floating: bool,
    pub(crate) native_result: Option<DialogWindowResult>,
    pub(crate) native_error: Option<SharedString>,
    long: bool,
}

#[derive(Clone, Copy)]
enum Demo {
    Basic,
    Draggable,
    Fullscreen,
    Centered,
    Modeless,
    Long,
}

impl Gallery {
    pub(crate) fn dialogs(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let muted = rgb(if self.dark {
            dark_shell::MUTED
        } else {
            0x909399
        });
        let danger = rgb(if self.dark { 0xf89898 } else { 0xf56c6c });
        let open = |id: &'static str, label: &str, primary: bool, demo: Demo| {
            let mut button = el_button().id(id).label(label);
            if primary {
                button = button.primary();
            }
            button.onclick(cx.listener(move |this, _, _, cx| {
                this.dialog.open = true;
                this.dialog.draggable = matches!(demo, Demo::Draggable);
                this.dialog.fullscreen = matches!(demo, Demo::Fullscreen);
                this.dialog.align_center = matches!(demo, Demo::Centered);
                this.dialog.modal = !matches!(demo, Demo::Modeless);
                this.dialog.floating = matches!(demo, Demo::Centered);
                this.dialog.long = matches!(demo, Demo::Long | Demo::Fullscreen);
                cx.notify();
            }))
        };
        stack(16.)
            .child(
                self.section(
                    cx,
                    "dialog-basic",
                    &s.dialog_basic,
                    || {
                        "el_dialog().open(open).title(\"Confirm\").child(\"Body\").footer(actions);\n// modal tasks default to a top-attached sheet"
                            .into()
                    },
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(12.))
                        .child(open(
                            "dialog-open",
                            s.dialog_open.as_str(),
                            true,
                            Demo::Basic,
                        ))
                        .child(open(
                            "dialog-open-draggable",
                            s.dialog_draggable.as_str(),
                            false,
                            Demo::Draggable,
                        ))
                        .child(open(
                            "dialog-open-long",
                            s.dialog_long.as_str(),
                            false,
                            Demo::Long,
                        )),
                ),
            )
            .child(
                self.section(
                    cx,
                    "dialog-options",
                    &s.dialog_options,
                    || "el_dialog().sheet(); el_dialog().floating(); el_dialog().fullscreen(true).align_center(true).modal(false);".into(),
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(12.))
                        .child(open(
                            "dialog-open-fullscreen",
                            s.dialog_fullscreen.as_str(),
                            false,
                            Demo::Fullscreen,
                        ))
                        .child(open(
                            "dialog-open-centered",
                            s.dialog_center.as_str(),
                            false,
                            Demo::Centered,
                        ))
                        .child(open(
                            "dialog-open-modeless",
                            s.dialog_modeless.as_str(),
                            false,
                            Demo::Modeless,
                        )),
                ),
            )
            .child(
                self.section(
                    cx,
                    "dialog-native-window",
                    &s.dialog_native_window,
                    || {
                        "let state = cx.new(|_| DialogWindowState::default());\nel_dialog_window(state).modal(modal).title(\"Confirm\").message(body).fit_content(true).titlebar_separator(false).footer_separator(false).open(cx, window).await?;"
                            .into()
                    },
                    stack(10.)
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(px(8.))
                                .child(
                                    el_button()
                                        .id("dialog-open-native")
                                        .primary()
                                        .label(s.dialog_open_native.as_str())
                                        .onclick(cx.listener(move |this, _, window, cx| {
                                            this.open_native_dialog(true, s, window, cx)
                                        })),
                                )
                                .child(
                                    el_button()
                                        .id("dialog-open-native-modeless")
                                        .label(format!(
                                            "{} · {}",
                                            s.dialog_open_native, s.dialog_modeless
                                        ))
                                        .onclick(cx.listener(move |this, _, window, cx| {
                                            this.open_native_dialog(false, s, window, cx)
                                        })),
                                )
                                .child(
                                    el_button()
                                        .id("dialog-open-native-controlled")
                                        .label(s.dialog_open_native_controlled.as_str())
                                        .onclick(cx.listener(move |this, _, window, cx| {
                                            this.open_native_controlled(s, window, cx)
                                        })),
                                ),
                        )
                        .when_some(self.dialog.native_result, |el, result| {
                            let outcome = match result {
                                DialogWindowResult::Confirmed => s.dialog_confirm.as_str(),
                                DialogWindowResult::Cancelled => s.dialog_cancel.as_str(),
                                DialogWindowResult::Pending => "-",
                            };
                            el.child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(muted)
                                    .child(format!("{} {}", s.dialog_native_result, outcome)),
                            )
                        })
                        .when_some(self.dialog.native_error.clone(), |el, error| {
                            el.child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(danger)
                                    .child(error),
                            )
                        }),
                ),
            )
    }

    fn open_native_dialog(
        &mut self,
        modal: bool,
        s: &'static Copy,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        self.dialog.native_error = None;
        let state = cx.new(|_| DialogWindowState::default());
        let confirm_state = state.clone();
        let cancel_state = state.clone();
        let gallery = cx.entity();
        let confirm_gallery = gallery.clone();
        let cancel_gallery = gallery;
        let result = el_dialog_window(state)
            .modal(modal)
            .title(s.dialog_title.as_str())
            .message(s.dialog_native_body.as_str())
            .fit_content(true)
            .titlebar_separator(false)
            .footer_separator(false)
            .confirm_text(s.dialog_confirm.as_str())
            .cancel_text(s.dialog_cancel.as_str())
            .onconfirm(move |_, cx| {
                let result = confirm_state.read(cx).result;
                confirm_gallery.update(cx, |this, cx| {
                    this.dialog.native_result = Some(result);
                    cx.notify();
                });
            })
            .oncancel(move |_, cx| {
                let result = cancel_state.read(cx).result;
                cancel_gallery.update(cx, |this, cx| {
                    this.dialog.native_result = Some(result);
                    cx.notify();
                });
            })
            .open(cx, window);
        cx.spawn(async move |view, cx| {
            if let Err(error) = result.await {
                let _ = view.update(cx, |this, cx| {
                    this.dialog.native_error = Some(format!("{error}").into());
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn open_native_controlled(
        &mut self,
        s: &'static Copy,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        self.dialog.native_error = None;
        let state = cx.new(|_| DialogWindowState::default());
        let footer_state = state.clone();
        let gallery = cx.entity();
        let footer_gallery = gallery;
        let result = el_dialog_window(state)
            .title(s.dialog_title.as_str())
            .message(s.dialog_native_controlled_body.as_str())
            .auto_close(false)
            .dismissible(false)
            .footer(move |_, _cx| {
                let footer_state = footer_state.clone();
                let footer_gallery = footer_gallery.clone();
                el_button()
                    .id("dialog-controlled-close")
                    .primary()
                    .label(s.dialog_confirm.as_str())
                    .onclick(move |_, window, cx| {
                        footer_state.update(cx, |state, _| {
                            state.result = DialogWindowResult::Confirmed;
                        });
                        footer_gallery.update(cx, |this, cx| {
                            this.dialog.native_result = Some(DialogWindowResult::Confirmed);
                            cx.notify();
                        });
                        window.remove_window();
                    })
            })
            .open(cx, window);
        cx.spawn(async move |view, cx| {
            if let Err(error) = result.await {
                let _ = view.update(cx, |this, cx| {
                    this.dialog.native_error = Some(format!("{error}").into());
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(crate) fn dialog_overlay(&self, s: &'static Copy, cx: &Context<Self>) -> AnyElement {
        let view = cx.entity();
        el_dialog()
            .id("dialog-demo")
            .open(self.dialog.open)
            .inset(if cfg!(target_os = "linux") {
                WINDOW_SHADOW_SIZE
            } else {
                0.
            })
            .chrome_inset(tokens::titlebar::HEIGHT)
            .backdrop_radius(tokens::radius::WINDOW)
            .presentation(if self.dialog.floating {
                DialogPresentation::Floating
            } else {
                DialogPresentation::Auto
            })
            .title(s.dialog_title.as_str())
            .draggable(self.dialog.draggable)
            .fullscreen(self.dialog.fullscreen)
            .align_center(self.dialog.align_center)
            .modal(self.dialog.modal)
            .child(if self.dialog.long {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .children((1..=36).map(|n| div().child(format!("{n}. {}", s.dialog_long_body))))
            } else {
                div().child(s.dialog_body.as_str())
            })
            .footer(
                div().flex().gap(px(8.)).children([
                    el_button()
                        .id("dialog-cancel")
                        .label(s.dialog_cancel.as_str())
                        .onclick(cx.listener(|this, _, _, cx| {
                            this.dialog.open = false;
                            cx.notify();
                        })),
                    el_button()
                        .id("dialog-confirm")
                        .primary()
                        .label(s.dialog_confirm.as_str())
                        .onclick(cx.listener(|this, _, _, cx| {
                            this.dialog.open = false;
                            cx.notify();
                        })),
                ]),
            )
            .onclose(move |_, cx| {
                view.update(cx, |this, cx| {
                    this.dialog.open = false;
                    cx.notify();
                });
            })
            .into_any_element()
    }
}

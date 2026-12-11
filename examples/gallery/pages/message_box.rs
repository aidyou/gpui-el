use gpui::{AnyElement, Context, SharedString, div, prelude::*, px, rgb};
use gpui_el::{
    DialogWindowResult, MessageBoxKind, Space, WINDOW_SHADOW_SIZE, el_button, el_message_box,
    el_space, tokens,
};

use crate::{Gallery, copy::Copy, dark_shell, demo::stack};

#[derive(Default)]
pub(crate) struct State {
    pub(crate) open: bool,
    pub(crate) kind: MessageBoxKind,
    pub(crate) native_result: Option<DialogWindowResult>,
    pub(crate) native_error: Option<SharedString>,
}

impl Gallery {
    pub(crate) fn message_boxes(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let muted = rgb(if self.dark {
            dark_shell::MUTED
        } else {
            0x909399
        });
        let danger = rgb(if self.dark { 0xf89898 } else { 0xf56c6c });
        let open = |id: &'static str, label: &str, kind: MessageBoxKind| {
            el_button()
                .id(id)
                .label(label.to_owned())
                .onclick(cx.listener(move |this, _, _, cx| {
                    this.message_box.open = true;
                    this.message_box.kind = kind;
                    cx.notify();
                }))
        };
        stack(16.)
            .child(
                self.section(
                    cx,
                    "message-box-basic",
                    &s.message_box_basic,
                    || {
                        "el_message_box().open(open).message(\"Continue?\").onconfirm(confirm);"
                            .into()
                    },
                    el_space()
                        .wrap(true)
                        .child(open(
                            "message-box-info",
                            s.message_box_basic.as_str(),
                            MessageBoxKind::Info,
                        ))
                        .child(open(
                            "message-box-warning",
                            s.message_box_warning.as_str(),
                            MessageBoxKind::Warning,
                        ))
                        .child(open(
                            "message-box-error",
                            s.message_box_confirm.as_str(),
                            MessageBoxKind::Error,
                        ))
                        .child(
                            el_button()
                                .id("message-box-native")
                                .label(s.dialog_open_native.as_str())
                                .onclick(cx.listener(move |this, _, window, cx| {
                                    this.message_box.native_error = None;
                                    let gallery = cx.entity();
                                    let confirm = gallery.clone();
                                    let cancel = gallery.clone();
                                    let close = gallery;
                                    let result = el_message_box()
                                        .id("message-box-native-demo")
                                        .kind(MessageBoxKind::Info)
                                        .title(s.message_box_page.as_str())
                                        .message(s.dialog_native_body.as_str())
                                        .onconfirm(move |_, cx| {
                                            confirm.update(cx, |this, cx| {
                                                this.message_box.native_result =
                                                    Some(DialogWindowResult::Confirmed);
                                                cx.notify();
                                            });
                                        })
                                        .oncancel(move |_, cx| {
                                            cancel.update(cx, |this, cx| {
                                                this.message_box.native_result =
                                                    Some(DialogWindowResult::Cancelled);
                                                cx.notify();
                                            });
                                        })
                                        .onclose(move |_, cx| {
                                            close.update(cx, |this, cx| {
                                                this.message_box.native_result =
                                                    Some(DialogWindowResult::Cancelled);
                                                cx.notify();
                                            });
                                        })
                                        .open_window(cx, window);
                                    cx.spawn(async move |view, cx| {
                                        if let Err(error) = result.await {
                                            let _ = view.update(cx, |this, cx| {
                                                this.message_box.native_error =
                                                    Some(format!("{error}").into());
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .detach();
                                })),
                        ),
                ),
            )
            .when_some(self.message_box.native_result, |el, result| {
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
            .when_some(self.message_box.native_error.clone(), |el, error| {
                el.child(div().text_size(px(12.)).text_color(danger).child(error))
            })
    }

    pub(crate) fn message_box_overlay(&self, s: &'static Copy, cx: &Context<Self>) -> AnyElement {
        let view = cx.entity();
        let confirm = view.clone();
        let cancel = view.clone();
        let close = view;
        el_message_box()
            .id("message-box-demo")
            .open(self.message_box.open)
            .inset(if cfg!(target_os = "linux") {
                WINDOW_SHADOW_SIZE
            } else {
                0.
            })
            .chrome_inset(tokens::titlebar::HEIGHT)
            .backdrop_radius(tokens::radius::WINDOW)
            .kind(self.message_box.kind)
            .title(s.message_box_page.as_str())
            .message(if s.message_box_basic == "Basic confirmation" {
                "This action cannot be undone. Continue?"
            } else {
                "此操作无法撤销，是否继续？"
            })
            .onconfirm(move |_, cx| {
                confirm.update(cx, |this, cx| {
                    this.message_box.open = false;
                    cx.notify();
                });
            })
            .oncancel(move |_, cx| {
                cancel.update(cx, |this, cx| {
                    this.message_box.open = false;
                    cx.notify();
                });
            })
            .onclose(move |_, cx| {
                close.update(cx, |this, cx| {
                    this.message_box.open = false;
                    cx.notify();
                });
            })
            .into_any_element()
    }
}

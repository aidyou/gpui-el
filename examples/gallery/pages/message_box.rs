use gpui::{AnyElement, Context, Div, div, prelude::*, px};
use gpui_el::{MessageBoxKind, el_button, el_message_box};

use crate::{Gallery, copy::Copy};

#[derive(Default)]
pub(crate) struct State {
    pub(crate) open: bool,
    pub(crate) kind: MessageBoxKind,
}

impl Gallery {
    pub(crate) fn message_boxes(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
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
        div().flex().flex_col().gap(px(16.)).child(
            self.section(
                cx,
                "message-box-basic",
                &s.message_box_basic,
                || "el_message_box().open(open).message(\"Continue?\").onconfirm(confirm);".into(),
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(12.))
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
                    )),
            ),
        )
    }

    pub(crate) fn message_box_overlay(&self, s: &'static Copy, cx: &Context<Self>) -> AnyElement {
        let view = cx.entity();
        let confirm = view.clone();
        let cancel = view.clone();
        let close = view;
        el_message_box()
            .id("message-box-demo")
            .open(self.message_box.open)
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

use gpui::{App, Context, Div, Window, div, prelude::*, px};
use gpui_el::{ButtonType, el_button, el_popconfirm};

use crate::{Gallery, copy::Copy};

#[derive(Default)]
pub(crate) struct State {
    /// The outcome of the last confirmation, shown under the demos so the
    /// destructive action has visible feedback.
    outcome: Option<bool>,
}

impl Gallery {
    pub(crate) fn popconfirms(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        // The component reports the decision without an event argument, so the
        // demo handler updates the page and repaints.
        fn outcome(
            view: gpui::Entity<Gallery>,
            confirmed: bool,
        ) -> impl Fn(&mut Window, &mut App) + 'static {
            move |_, cx| {
                view.update(cx, |this, cx| {
                    this.popconfirm.outcome = Some(confirmed);
                    cx.notify();
                });
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(self.section(
                cx,
                "popconfirm-basic",
                &s.popconfirm_basic,
                || "el_popconfirm().title(\"Delete this item?\").child(el_button().label(\"Delete\"));".into(),
                div()
                    .debug_selector(|| "popconfirm-basic-area".into())
                    .child(
                        el_popconfirm()
                            .id("popconfirm-basic-demo")
                            .title(s.popconfirm_title.as_str())
                            .onconfirm(outcome(cx.entity(), true))
                            .oncancel(outcome(cx.entity(), false))
                            .child(el_button().id("popconfirm-basic-trigger").label(s.popconfirm_delete.as_str())),
                    ),
            ))
            .child(self.section(
                cx,
                "popconfirm-danger",
                &s.popconfirm_danger,
                || "el_popconfirm().confirm_type(ButtonType::Danger).title(\"Delete permanently?\");".into(),
                el_popconfirm()
                    .id("popconfirm-danger-demo")
                    .title(s.popconfirm_danger_title.as_str())
                    .confirm_type(ButtonType::Danger)
                    .onconfirm(outcome(cx.entity(), true))
                    .oncancel(outcome(cx.entity(), false))
                    .child(el_button().id("popconfirm-danger-trigger").label(s.popconfirm_delete.as_str())),
            ))
            .child(self.section(
                cx,
                "popconfirm-custom",
                &s.popconfirm_custom,
                || "el_popconfirm().hide_icon(true).confirm_text(\"Yes\").cancel_text(\"No\");".into(),
                el_popconfirm()
                    .id("popconfirm-custom-demo")
                    .title(s.popconfirm_title.as_str())
                    .hide_icon(true)
                    .confirm_text(s.popconfirm_yes.as_str())
                    .cancel_text(s.popconfirm_no.as_str())
                    .onconfirm(outcome(cx.entity(), true))
                    .oncancel(outcome(cx.entity(), false))
                    .child(el_button().id("popconfirm-custom-trigger").label(s.popconfirm_delete.as_str())),
            ))
            .child(
                div()
                    .debug_selector(|| "popconfirm-outcome".into())
                    .text_size(px(12.))
                    .child(match self.popconfirm.outcome {
                        Some(true) => s.popconfirm_confirmed.clone(),
                        Some(false) => s.popconfirm_cancelled.clone(),
                        None => String::new(),
                    }),
            )
    }
}

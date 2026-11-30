use gpui::{Context, Div, div, prelude::*, px};
use gpui_el::{SkeletonVariant, el_button, el_skeleton, el_skeleton_item};

use crate::{Gallery, copy::Copy, demo::row};

pub(crate) struct State {
    loading: bool,
}

impl Default for State {
    fn default() -> Self {
        Self { loading: true }
    }
}

impl Gallery {
    pub(crate) fn skeletons(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(section(
                "skeleton-basic",
                &s.skeleton_basic,
                r#"el_skeleton().rows(3);
el_skeleton().rows(1).count(2);"#,
                div()
                    .flex()
                    .flex_col()
                    .gap(px(24.))
                    .child(el_skeleton().id("skeleton-default").rows(3))
                    .child(el_skeleton().id("skeleton-count").rows(1).count(2)),
            ))
            .child(section(
                "skeleton-animated",
                &s.skeleton_animated,
                r#"el_skeleton().animated(true).rows(4);"#,
                div().child(el_skeleton().id("skeleton-animated").animated(true).rows(4)),
            ))
            .child(section(
                "skeleton-custom",
                &s.skeleton_custom,
                r#"el_skeleton().template(|_| {
    row()
        .child(el_skeleton_item().variant(SkeletonVariant::Circle))
        .child(el_skeleton_item().variant(SkeletonVariant::Button))
        .child(el_skeleton_item().variant(SkeletonVariant::Image))
});"#,
                div().child(el_skeleton().id("skeleton-custom").template(|_| {
                    row()
                        .child(
                            el_skeleton_item()
                                .id("skeleton-circle")
                                .variant(SkeletonVariant::Circle),
                        )
                        .child(
                            el_skeleton_item()
                                .id("skeleton-button")
                                .variant(SkeletonVariant::Button),
                        )
                        .child(
                            div().w(px(160.)).child(
                                el_skeleton_item()
                                    .id("skeleton-image")
                                    .variant(SkeletonVariant::Image),
                            ),
                        )
                        .into_any_element()
                })),
            ))
            .child(section(
                "skeleton-loading",
                &s.skeleton_loading,
                r#"el_skeleton()
    .loading(loading)
    .content(div().child("Loaded content"));"#,
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        el_button()
                            .id("skeleton-toggle")
                            .label(if self.skeleton.loading {
                                "Show content"
                            } else {
                                "Show skeleton"
                            })
                            .onclick(cx.listener(move |this, _, _, cx| {
                                this.skeleton.loading = !this.skeleton.loading;
                                cx.notify();
                            })),
                    )
                    .child(
                        el_skeleton()
                            .id("skeleton-state")
                            .loading(self.skeleton.loading)
                            .content(div().child("Loaded content")),
                    ),
            ))
    }
}

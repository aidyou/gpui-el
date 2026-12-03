use gpui::{Context, div, prelude::*, px};
use gpui_el::{SkeletonVariant, Space, el_button, el_skeleton, el_skeleton_item};

use crate::{
    Gallery,
    copy::Copy,
    demo::{row, stack},
};

pub(crate) struct State {
    loading: bool,
}

impl Default for State {
    fn default() -> Self {
        Self { loading: true }
    }
}

impl Gallery {
    pub(crate) fn skeletons(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        stack(16.)
            .child(section(
                "skeleton-basic",
                &s.skeleton_basic,
                r#"el_skeleton().rows(3);
el_skeleton().rows(1).count(2);"#,
                stack(24.)
                    .child(el_skeleton().id("skeleton-default").rows(3))
                    .child(el_skeleton().id("skeleton-count").rows(1).count(2)),
            ))
            .child(section(
                "skeleton-animated",
                &s.skeleton_animated,
                r#"el_skeleton().animated(true).rows(4);"#,
                stack(0.).child(el_skeleton().id("skeleton-animated").animated(true).rows(4)),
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
                stack(0.).child(el_skeleton().id("skeleton-custom").template(|_| {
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
                "skeleton-sized",
                &s.skeleton_sized,
                r#"el_skeleton_item().variant(SkeletonVariant::Rect)
    .width(0.72).max_width(240.)
    .height(12.).radius(4.);"#,
                stack(0.).child(
                    div().w(px(240.)).child(
                        el_skeleton_item()
                            .id("skeleton-sized")
                            .variant(SkeletonVariant::Rect)
                            .width(0.72)
                            .max_width(240.)
                            .height(12.)
                            .radius(4.),
                    ),
                ),
            ))
            .child(section(
                "skeleton-chat",
                &s.skeleton_chat,
                r#"el_skeleton().template(|_| {
    let line = |width| div().w(relative(width))
        .child(el_skeleton_item().animated(true));
    div().flex().flex_col().gap(px(16.))
        .child(line(0.72))
        .child(line(0.40).self_end())
        .child(line(0.64))
        .into_any_element()
});"#,
                stack(0.).child(el_skeleton().id("skeleton-chat-demo").template(|_| {
                    let line = |id, width, limit, variant| {
                        div()
                            .w(gpui::relative(width))
                            .max_w(px(limit))
                            .child(el_skeleton_item().id(id).variant(variant).animated(true))
                    };
                    let assistant = |selector: &'static str, lines: &[(&'static str, f32, f32)]| {
                        div()
                            .debug_selector(move || selector.into())
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .children(lines.iter().map(|&(id, width, limit)| {
                                line(id, width, limit, SkeletonVariant::Text)
                            }))
                    };
                    div()
                        .debug_selector(|| "skeleton-chat-transcript".into())
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(20.))
                        .child(assistant(
                            "skeleton-chat-assistant-first",
                            &[
                                ("chat-ai-1a", 0.72, 480.),
                                ("chat-ai-1b", 0.58, 384.),
                                ("chat-ai-1c", 0.32, 224.),
                            ],
                        ))
                        .child(
                            div().flex().justify_end().child(
                                line("chat-user-1", 0.40, 256., SkeletonVariant::H1)
                                    .debug_selector(|| "skeleton-chat-user".into()),
                            ),
                        )
                        .child(assistant(
                            "skeleton-chat-assistant-last",
                            &[("chat-ai-2a", 0.64, 416.), ("chat-ai-2b", 0.36, 240.)],
                        ))
                        .into_any_element()
                })),
            ))
            .child(section(
                "skeleton-loading",
                &s.skeleton_loading,
                r#"el_skeleton()
    .loading(loading)
    .content(div().child("Loaded content"));"#,
                stack(12.)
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

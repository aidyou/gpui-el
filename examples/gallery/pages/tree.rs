use gpui::{Context, Div, SharedString, div, prelude::*, px};
use gpui_el::{CascaderOption, el_icon, el_tree};

use crate::{Gallery, copy::Copy, demo::row};

#[derive(Default)]
pub(crate) struct State {
    first: Vec<SharedString>,
    multiple: Vec<SharedString>,
}

fn nodes() -> Vec<CascaderOption> {
    vec![
        CascaderOption::new("src", "src").children([
            CascaderOption::new("main.rs", "main.rs"),
            CascaderOption::new("lib.rs", "lib.rs"),
            CascaderOption::new("theme", "theme").children([
                CascaderOption::new("theme.rs", "theme.rs"),
                CascaderOption::new("tokens.rs", "tokens.rs"),
            ]),
        ]),
        CascaderOption::new("examples", "examples").children([
            CascaderOption::new("gallery.rs", "gallery.rs"),
            CascaderOption::new("basic.rs", "basic.rs"),
        ]),
        CascaderOption::new("README.md", "README.md"),
    ]
}

fn large_nodes() -> Vec<CascaderOption> {
    (0..60)
        .map(|index| {
            CascaderOption::new(format!("folder-{index}"), format!("folder-{index:02}")).children([
                CascaderOption::new(format!("file-{index}"), format!("file-{index:02}.rs")),
                CascaderOption::new(format!("test-{index}"), format!("test-{index:02}.rs")),
            ])
        })
        .collect()
}

impl Gallery {
    pub(crate) fn trees(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let view = cx.entity();
        let basic = row().child(
            div().w(px(360.)).child(
                el_tree()
                    .id("tree-basic")
                    .nodes(nodes())
                    .default_expanded(["src", "theme"])
                    .selected(self.tree.first.clone())
                    .onselectionchange({
                        let view = view.clone();
                        move |keys, _, cx| {
                            view.update(cx, |this, cx| {
                                this.tree.first = keys.to_vec();
                                cx.notify();
                            });
                        }
                    }),
            ),
        );
        let multiple = row().child(
            div().w(px(360.)).child(
                el_tree()
                    .id("tree-multiple")
                    .nodes(nodes())
                    .multiple(true)
                    .default_expanded(["src"])
                    .selected(self.tree.multiple.clone())
                    .onselectionchange({
                        let view = view.clone();
                        move |keys, _, cx| {
                            view.update(cx, |this, cx| {
                                this.tree.multiple = keys.to_vec();
                                cx.notify();
                            });
                        }
                    }),
            ),
        );
        let custom = row().child(
            div().w(px(360.)).child(
                el_tree()
                    .id("tree-custom")
                    .nodes(nodes())
                    .default_expanded(["src", "theme"])
                    .node_render(|node| {
                        let icon = if node.child_options().is_empty() {
                            "document"
                        } else {
                            "folder"
                        };
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(el_icon(icon).size(13.))
                            .child(node.label().clone())
                            .into_any_element()
                    }),
            ),
        );
        let large = row().child(
            div().w(px(360.)).child(
                el_tree()
                    .id("tree-large")
                    .nodes(large_nodes())
                    .height(220.)
                    .default_expanded((0..10).map(|index| format!("folder-{index}"))),
            ),
        );
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(self.section(
                cx,
                "tree-basic",
                &s.tree_basic,
                || "el_tree().nodes(nodes()).selected(selected).onselectionchange(handler);".into(),
                basic.into_any_element(),
            ))
            .child(self.section(
                cx,
                "tree-multiple",
                &s.tree_multiple,
                || "el_tree().nodes(nodes()).multiple(true);".into(),
                multiple.into_any_element(),
            ))
            .child(self.section(
                cx,
                "tree-custom",
                &s.tree_custom,
                || "el_tree().node_render(|node| icon(node).into_any_element());".into(),
                custom.into_any_element(),
            ))
            .child(self.section(
                cx,
                "tree-large",
                &s.tree_large,
                || "el_tree().nodes(hundreds).height(220.).default_expanded(roots);".into(),
                large.into_any_element(),
            ))
    }
}

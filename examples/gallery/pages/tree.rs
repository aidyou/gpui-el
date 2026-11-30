use gpui::{Context, Div, SharedString, div, prelude::*, px};
use gpui_el::{CascaderOption, el_icon, el_tree};

use crate::{Gallery, copy::Copy, demo::row};

#[derive(Default)]
pub(crate) struct State {
    first: Vec<SharedString>,
    multiple: Vec<SharedString>,
    checked: Vec<SharedString>,
    last_move: Option<(SharedString, SharedString)>,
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
        let checkbox = row().child(
            div().w(px(360.)).child(
                el_tree()
                    .id("tree-checkbox")
                    .nodes(nodes())
                    .multiple(true)
                    .show_checkbox(true)
                    .default_expanded(["src"])
                    .selected(self.tree.checked.clone())
                    .onselectionchange({
                        let view = view.clone();
                        move |keys, _, cx| {
                            view.update(cx, |this, cx| {
                                this.tree.checked = keys.to_vec();
                                cx.notify();
                            });
                        }
                    }),
            ),
        );
        let filter = row().child(
            div().w(px(360.)).child(
                el_tree()
                    .id("tree-filter")
                    .nodes(nodes())
                    .filterable(true)
                    .default_expanded(["src", "theme"]),
            ),
        );
        let lazy = row().child(
            div().w(px(360.)).child(
                el_tree()
                    .id("tree-lazy")
                    .nodes([CascaderOption::new("lazy", "Lazy folder")])
                    .lazy(true)
                    .load(|node, _, _| {
                        if node.value().as_ref() == "lazy" {
                            vec![
                                CascaderOption::new("child-a", "child-a.rs"),
                                CascaderOption::new("child-b", "child-b.rs"),
                            ]
                        } else {
                            Vec::new()
                        }
                    }),
            ),
        );
        let drag = row().child(
            div()
                .w(px(360.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    el_tree()
                        .id("tree-drag")
                        .nodes(nodes())
                        .default_expanded(["src"])
                        .draggable(true)
                        .onmove({
                            let view = view.clone();
                            move |from, to, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.tree.last_move = Some((from.clone(), to.clone()));
                                    cx.notify();
                                });
                            }
                        }),
                )
                .child(
                    self.tree
                        .last_move
                        .as_ref()
                        .map(|(from, to)| format!("{from} → {to}"))
                        .unwrap_or_else(|| s.tree_drag_idle.as_str().into()),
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
                "tree-checkbox",
                &s.tree_checkbox,
                || {
                    "el_tree().multiple(true).show_checkbox(true).onselectionchange(handler);"
                        .into()
                },
                checkbox.into_any_element(),
            ))
            .child(self.section(
                cx,
                "tree-filter",
                &s.tree_filter,
                || "el_tree().filterable(true).default_expanded(roots);".into(),
                filter.into_any_element(),
            ))
            .child(self.section(
                cx,
                "tree-lazy",
                &s.tree_lazy,
                || "el_tree().lazy(true).load(|node, _, _| children(node));".into(),
                lazy.into_any_element(),
            ))
            .child(self.section(
                cx,
                "tree-drag",
                &s.tree_drag,
                || "el_tree().draggable(true).onmove(|from, to, _, _| report(from, to));".into(),
                drag.into_any_element(),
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

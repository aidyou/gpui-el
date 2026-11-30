use std::rc::Rc;

use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, px};
use gpui_el::{
    Column, FormHandle, FormRule, FormValidateTrigger, Table, TableRowSelection, WINDOW_SHADOW_SIZE,
    el_button, el_dialog, el_form, el_form_item, el_input, tokens,
};

use crate::{Gallery, copy::Copy};

thread_local! {
    static SCENARIO_ROWS: Rc<Vec<usize>> = Rc::new((0..5_000).collect());
}

pub(crate) struct State {
    pub(crate) nested_open: bool,
    pub(crate) query: SharedString,
    pub(crate) selected: usize,
    pub(crate) submitted: bool,
    form: FormHandle,
}

impl Default for State {
    fn default() -> Self {
        let form = FormHandle::default();
        form.borrow_mut().set_model(
            [
                ("name".into(), "Ada".into()),
                ("email".into(), "ada@example.com".into()),
            ]
            .into(),
        );
        form.borrow_mut().set_rules([
            FormRule::new("name").required(true).min(2).max(20),
            FormRule::new("email")
                .required(true)
                .validator(|value| {
                    value
                        .contains('@')
                        .then_some(())
                        .ok_or_else(|| "Invalid email".into())
                })
                .message("Enter a valid email"),
        ]);
        Self {
            nested_open: false,
            query: SharedString::default(),
            selected: 0,
            submitted: false,
            form,
        }
    }
}

fn matches_filter(index: usize, query: &str) -> bool {
    query.is_empty()
        || format!("row {index}")
            .to_ascii_lowercase()
            .contains(&query.to_ascii_lowercase())
}

impl Gallery {
    pub(crate) fn scenario_form(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let view = cx.entity();
        let form = self.scenario.form.clone();
        let open = cx.entity();
        let field = |prop: &'static str, id: &'static str, width: f32| {
            let form = form.clone();
            let view = view.clone();
            let value = form
                .borrow()
                .field(&SharedString::from(prop))
                .cloned()
                .unwrap_or_default();
            div()
                .w(px(width))
                .child(el_input().id(id).value(value).oninput(move |value, _, cx| {
                    form.borrow_mut().set_field_and_validate(
                        prop,
                        value,
                        FormValidateTrigger::Change,
                        cx,
                    );
                    view.update(cx, |_, cx| cx.notify());
                }))
        };
        let form_box = el_form(form.clone())
            .id("scenario-form")
            .label_width(80.)
            .show_actions(true)
            .onsubmit(cx.listener(|this, _, _, cx| {
                this.scenario.submitted = true;
                this.scenario.nested_open = false;
                cx.notify();
            }))
            .child(
                el_form_item(form.clone(), "name")
                    .id("scenario-name")
                    .label("Name")
                    .child(field("name", "scenario-name-input", 280.)),
            )
            .child(
                el_form_item(form.clone(), "email")
                    .id("scenario-email")
                    .label("Email")
                    .child(field("email", "scenario-email-input", 280.)),
            );
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(
                self.section(
                    cx,
                    "scenario-nested",
                    &s.scenario_nested,
                    || "el_dialog().open(open).child(el_form(form).show_actions(true));".into(),
                    div().child(
                        el_button()
                            .id("scenario-open-dialog")
                            .primary()
                            .label(s.scenario_nested.clone())
                            .onclick({
                                let view = open.clone();
                                move |_, _, cx| {
                                    view.update(cx, |this, cx| {
                                        this.scenario.nested_open = true;
                                        this.scenario.submitted = false;
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
                ),
            )
            .when(self.scenario.submitted, |el| {
                el.child(div().text_size(px(12.)).child(s.scenario_submit.clone()))
            })
            .child(self.section(
                cx,
                "scenario-form",
                &s.form_page,
                || "el_form(form).show_actions(true);".into(),
                form_box.into_any_element(),
            ))
    }

    pub(crate) fn scenario_table(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let view = cx.entity();
        let rows = if self.scenario.query.is_empty() {
            SCENARIO_ROWS.with(Rc::clone)
        } else {
            Rc::new(
                (0..5_000)
                    .filter(|index| matches_filter(*index, self.scenario.query.as_ref()))
                    .collect::<Vec<_>>(),
            )
        };
        let count = rows.len();
        let table = Table::from_shared_rows(rows)
            .id("scenario-table")
            .row_key(|index| SharedString::from(format!("row-{index}")))
            .row_selection(TableRowSelection::Multiple)
            .selectable(true)
            .copyable(true)
            .virtualized(true)
            .height(280.)
            .column(
                Column::new("Row")
                    .width(100.)
                    .text(|index, _| SharedString::from(format!("row {index}"))),
            )
            .column(
                Column::new("Owner")
                    .width(120.)
                    .text(|index, _| if index % 2 == 0 { "Ada" } else { "Grace" }.into()),
            )
            .column(
                Column::new("Status")
                    .min_width(120.)
                    .text(|index, _| if index % 3 == 0 { "Blocked" } else { "Ready" }.into()),
            )
            .onselectionchange({
                let view = view.clone();
                move |keys, _, cx| {
                    view.update(cx, |this, cx| {
                        this.scenario.selected = keys.len();
                        cx.notify();
                    });
                }
            });
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(self.section(
                cx,
                "scenario-table",
                &s.scenario_table,
                || {
                    "el_table(rows).virtualized(true).row_selection(TableRowSelection::Multiple).copyable(true);"
                        .into()
                },
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(div().w(px(220.)).child(
                                el_input()
                                    .id("scenario-filter")
                                    .placeholder(s.scenario_filter.clone())
                                    .value(self.scenario.query.clone())
                                    .oninput({
                                        let view = view.clone();
                                        move |value, _, cx| {
                                            view.update(cx, |this, cx| {
                                                this.scenario.query = value;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ))
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(gpui::rgb(0x909399))
                                    .child(format!(
                                        "{}: {count} · {}: {}",
                                        s.scenario_table, s.scenario_selected, self.scenario.selected
                                    )),
                            ),
                    )
                    .child(table),
            ))
    }

    pub(crate) fn scenario_overlay(&self, s: &'static Copy, cx: &Context<Self>) -> AnyElement {
        let view = cx.entity();
        let form = self.scenario.form.clone();
        let field = |prop: &'static str, id: &'static str| {
            let form = form.clone();
            let view = view.clone();
            let value = form
                .borrow()
                .field(&SharedString::from(prop))
                .cloned()
                .unwrap_or_default();
            div()
                .w(px(280.))
                .child(el_input().id(id).value(value).oninput(move |value, _, cx| {
                    form.borrow_mut().set_field_and_validate(
                        prop,
                        value,
                        FormValidateTrigger::Change,
                        cx,
                    );
                    view.update(cx, |_, cx| cx.notify());
                }))
        };
        let form_box = el_form(form.clone())
            .id("scenario-dialog-form")
            .label_width(72.)
            .show_actions(true)
            .onsubmit(cx.listener(|this, _, _, cx| {
                this.scenario.submitted = true;
                this.scenario.nested_open = false;
                cx.notify();
            }))
            .child(
                el_form_item(form.clone(), "name")
                    .id("scenario-dialog-name")
                    .label("Name")
                    .child(field("name", "scenario-dialog-name-input")),
            )
            .child(
                el_form_item(form.clone(), "email")
                    .id("scenario-dialog-email")
                    .label("Email")
                    .child(field("email", "scenario-dialog-email-input")),
            );
        let close = view.clone();
        let dialog_close = view.clone();
        el_dialog()
            .id("scenario-dialog")
            .open(self.scenario.nested_open)
            .inset(if cfg!(target_os = "linux") {
                WINDOW_SHADOW_SIZE
            } else {
                0.
            })
            .chrome_inset(tokens::titlebar::HEIGHT)
            .backdrop_radius(tokens::radius::WINDOW as f32)
            .title(s.scenario_nested.as_str())
            .child(form_box)
            .footer(
                el_button()
                    .id("scenario-dialog-close")
                    .label(if s.scenario_submit == "Submitted." {
                        "Cancel"
                    } else {
                        "取消"
                    })
                    .onclick(move |_, _, cx| {
                        close.update(cx, |this, cx| {
                            this.scenario.nested_open = false;
                            cx.notify();
                        });
                    }),
            )
            .onclose(move |_, cx| {
                dialog_close.update(cx, |this, cx| {
                    this.scenario.nested_open = false;
                    cx.notify();
                });
            })
            .into_any_element()
    }
}

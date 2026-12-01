use std::{rc::Rc, time::Duration};

use gpui::{AnyElement, Context, Div, SharedString, Task, div, prelude::*, px};
use gpui_el::{
    Column, FormHandle, FormRule, FormValidateTrigger, SelectOption, SelectValue, Table,
    TableRowSelection, Theme, WINDOW_SHADOW_SIZE, el_button, el_dialog, el_form, el_form_item,
    el_input, el_select, tokens,
};

use crate::{Gallery, copy::Copy};

const DEFAULT_ROWS: usize = 5_000;
const SIZES: [(usize, &str); 4] = [
    (DEFAULT_ROWS, "5,000"),
    (10_000, "10,000 × 10"),
    (100_000, "100,000 × 10"),
    (300_000, "300,000 × 10"),
];

thread_local! {
    static SCENARIO_ROWS: Rc<Vec<usize>> = Rc::new(build_rows(DEFAULT_ROWS, ""));
}

pub(crate) struct State {
    pub(crate) nested_open: bool,
    query: SharedString,
    selected: usize,
    size: usize,
    displayed_size: usize,
    rows: Rc<Vec<usize>>,
    refresh: Option<Task<()>>,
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
            size: DEFAULT_ROWS,
            displayed_size: DEFAULT_ROWS,
            rows: SCENARIO_ROWS.with(Rc::clone),
            refresh: None,
            submitted: false,
            form,
        }
    }
}

fn build_rows(size: usize, query: &str) -> Vec<usize> {
    let query = query.to_ascii_lowercase();
    if query.is_empty() {
        return (0..size).collect();
    }
    (0..size)
        .filter(|index| format!("row {index}").contains(&query))
        .collect()
}

impl Gallery {
    fn refresh_scenario_rows(&mut self, cx: &mut Context<Self>) {
        // Dropping the old task prevents a stale result from reaching the table.
        self.scenario.refresh.take();
        let size = self.scenario.size;
        let query = self.scenario.query.to_string();
        self.scenario.refresh = Some(cx.spawn(async move |view, cx| {
            if !query.is_empty() {
                cx.background_executor()
                    .timer(Duration::from_millis(120))
                    .await;
            }
            let rows = cx
                .background_executor()
                .spawn(async move { build_rows(size, &query) })
                .await;
            let _ = view.update(cx, |this, cx| {
                let table = &mut this.scenario;
                if size != table.displayed_size {
                    table.selected = 0;
                }
                table.rows = Rc::new(rows);
                table.displayed_size = size;
                table.refresh = None;
                cx.notify();
            });
        }));
        cx.notify();
    }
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
        let scenario = &self.scenario;
        let colors = cx
            .try_global::<Theme>()
            .cloned()
            .unwrap_or_default()
            .colors();
        let count = scenario.rows.len();
        let mut table = Table::from_shared_rows(scenario.rows.clone())
            .id(("scenario-table", scenario.displayed_size))
            .row_key(|index| *index)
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
        if scenario.displayed_size != DEFAULT_ROWS {
            for number in 4..=10 {
                let column = Column::new(format!("{} {number}", s.scenario_column))
                    .width(if number == 4 { 360. } else { 120. })
                    .text(move |row: &usize, _| {
                        if number == 4 {
                            format!("{} {row}", s.scenario_long_text).into()
                        } else {
                            format!("{row} / {number}").into()
                        }
                    });
                table = table.column(if number == 10 {
                    column.render(|row, _| {
                        div()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(row.to_string())
                            .into_any_element()
                    })
                } else {
                    column
                });
            }
        }
        let size_picker = el_select()
            .id("scenario-size")
            .accessibility_label(s.scenario_dataset.as_str())
            .value(Some(scenario.size.to_string().into()))
            .options(SIZES.map(|(size, label)| SelectOption::new(size.to_string(), label)))
            .onchange({
                let view = view.clone();
                move |value, _, cx| {
                    if let SelectValue::Single(Some(value)) = value
                        && let Ok(size) = value.parse::<usize>()
                        && SIZES.iter().any(|(allowed, _)| *allowed == size)
                    {
                        view.update(cx, |this, cx| {
                            if this.scenario.size != size {
                                this.scenario.size = size;
                                this.refresh_scenario_rows(cx);
                            }
                        });
                    }
                }
            });
        div().flex().flex_col().gap(px(16.)).child(
            self.section(
                cx,
                "scenario-table",
                &s.scenario_table,
                || {
                    r#"Table::from_shared_rows(rows)
    .height(280.).virtualized(true).row_key(|row: &usize| *row)
    .row_selection(TableRowSelection::Multiple).selectable(true).copyable(true);"#
                        .into()
                },
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .w(px(180.))
                                    .max_w_full()
                                    .debug_selector(|| "scenario-size".into())
                                    .child(size_picker),
                            )
                            .child(
                                div()
                                    .w(px(220.))
                                    .max_w_full()
                                    .debug_selector(|| "scenario-filter".into())
                                    .child(
                                        el_input()
                                            .id("scenario-filter")
                                            .placeholder(s.scenario_filter.clone())
                                            .value(self.scenario.query.clone())
                                            .oninput({
                                                let view = view.clone();
                                                move |value, _, cx| {
                                                    view.update(cx, |this, cx| {
                                                        if this.scenario.query != value {
                                                            this.scenario.query = value;
                                                            this.refresh_scenario_rows(cx);
                                                        }
                                                    });
                                                }
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(colors.text_regular)
                                    .child(if scenario.refresh.is_some() {
                                        s.select_loading.clone()
                                    } else {
                                        format!(
                                            "{}: {count} · {}: {}",
                                            s.scenario_table,
                                            s.scenario_selected,
                                            scenario.selected
                                        )
                                    }),
                            ),
                    )
                    .child(table),
            ),
        )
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
            .backdrop_radius(tokens::radius::WINDOW)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Page;

    #[gpui::test]
    fn large_table_dataset_switch_and_latest_filter(cx: &mut gpui::TestAppContext) {
        let (gallery, view) = cx.add_window_view(|_, cx| {
            gpui_el::Locale::English.set(cx);
            cx.set_reduce_motion(true);
            let gallery = Gallery {
                page: Page::ScenarioTable,
                ..Gallery::default()
            };
            gallery.apply_theme(cx);
            gallery
        });
        view.simulate_resize(gpui::size(px(1040.), px(660.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.update(|_, cx| {
            gallery.update(cx, |gallery, _| {
                assert_eq!(gallery.scenario.rows.len(), DEFAULT_ROWS)
            });
        });
        let size = view.debug_bounds("scenario-size").expect("dataset picker");
        view.simulate_click(size.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("select-popup").is_some());
        view.simulate_keystrokes("end");
        view.simulate_keystrokes("enter");
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.update(|_, cx| {
            gallery.update(cx, |gallery, _| {
                assert_eq!(gallery.scenario.displayed_size, 300_000);
                assert_eq!(gallery.scenario.rows.len(), 300_000);
            });
        });
        assert!(view.debug_bounds("table-header-9").is_some());

        let filter = view.debug_bounds("scenario-filter").expect("row filter");
        view.simulate_click(filter.center(), gpui::Modifiers::default());
        view.simulate_input("ROW 29999");
        view.simulate_input("9");
        view.run_until_parked();
        view.executor().advance_clock(Duration::from_millis(120));
        view.run_until_parked();
        view.update(|_, cx| {
            gallery.update(cx, |gallery, _| {
                assert_eq!(gallery.scenario.rows.as_slice(), [299_999]);
                assert!(gallery.scenario.refresh.is_none());
            });
        });
    }
}

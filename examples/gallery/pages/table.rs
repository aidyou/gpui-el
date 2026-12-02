use std::rc::Rc;

use gpui::{Context, ElementId, div, prelude::*, px, rgba};
use gpui_el::{CellSpan, Column, Space, Table, el_table};

thread_local! {
    static LARGE_ROWS: Rc<Vec<usize>> = Rc::new((1..=30_000).collect());
}

use crate::{Gallery, copy::Copy, demo::stack};

type Row = (&'static str, &'static str, &'static str);

#[derive(Clone)]
struct TreeDemoRow {
    id: usize,
    parent: Option<usize>,
    name: &'static str,
    amount: usize,
}

fn tree_demo_rows() -> Vec<TreeDemoRow> {
    vec![
        TreeDemoRow {
            id: 1,
            parent: None,
            name: "Workspace",
            amount: 0,
        },
        TreeDemoRow {
            id: 2,
            parent: Some(1),
            name: "Design",
            amount: 12,
        },
        TreeDemoRow {
            id: 3,
            parent: Some(1),
            name: "Engineering",
            amount: 18,
        },
        TreeDemoRow {
            id: 4,
            parent: Some(3),
            name: "Desktop",
            amount: 7,
        },
    ]
}

fn flat_amount_rows() -> Vec<TreeDemoRow> {
    vec![
        TreeDemoRow {
            id: 10,
            parent: None,
            name: "Design",
            amount: 12,
        },
        TreeDemoRow {
            id: 11,
            parent: None,
            name: "Engineering",
            amount: 18,
        },
        TreeDemoRow {
            id: 12,
            parent: None,
            name: "Desktop",
            amount: 7,
        },
    ]
}

const ROWS: &[Row] = &[
    ("2016-05-03", "Tom", "No. 189, Grove St, Los Angeles"),
    ("2016-05-02", "Tom", "No. 189, Grove St, Los Angeles"),
    ("2016-05-04", "Linda", "No. 189, Grove St, Los Angeles"),
    ("2016-05-01", "Tom", "No. 189, Grove St, Los Angeles"),
    ("2016-05-08", "Linda", "No. 189, Grove St, Los Angeles"),
    ("2016-05-06", "Tom", "No. 189, Grove St, Los Angeles"),
    ("2016-05-07", "Linda", "No. 189, Grove St, Los Angeles"),
];

/// The shared snippet prologue: the row type and the data every demo below
/// feeds into `el_table`. Shown once, then referenced by the later demos.
const ROWS_SNIPPET: &str = r#"// A table renders any row type; columns read the fields out of it.
type Row = (&'static str, &'static str, &'static str);

let rows: Vec<Row> = vec![
    ("2016-05-03", "Tom", "No. 189, Grove St, Los Angeles"),
    ("2016-05-02", "Tom", "No. 189, Grove St, Los Angeles"),
    ("2016-05-04", "Linda", "No. 189, Grove St, Los Angeles"),
    ("2016-05-01", "Tom", "No. 189, Grove St, Los Angeles"),
    ("2016-05-08", "Linda", "No. 189, Grove St, Los Angeles"),
    ("2016-05-06", "Tom", "No. 189, Grove St, Los Angeles"),
    ("2016-05-07", "Linda", "No. 189, Grove St, Los Angeles"),
];

fn columns(rows: Vec<Row>) -> Table<Row> {
    el_table(rows)
        .column(Column::new("Date").width(120.).text(|row, _| row.0.into()))
        .column(Column::new("Name").width(100.).text(|row, _| row.1.into()))
        .column(Column::new("Address").text(|row, _| row.2.into()))
}"#;

impl Gallery {
    pub(crate) fn tables(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        let columns = |key: &'static str, size_rows: &[Row]| {
            el_table(size_rows.iter().copied())
                .id(key)
                .column(
                    Column::new(s.table_date.as_str())
                        .width(120.)
                        .text(|row: &Row, _| row.0.into()),
                )
                .column(
                    Column::new(s.table_name.as_str())
                        .width(100.)
                        .text(|row: &Row, _| row.1.into()),
                )
                .column(Column::new(s.table_address.as_str()).text(|row: &Row, _| row.2.into()))
        };
        let basic = columns("table-basic", ROWS);
        let striped = columns("table-stripe", ROWS).stripe(true).border(true);
        let fixed = columns("table-fixed", ROWS).height(220.);
        let fixed_columns = el_table(ROWS.iter().copied())
            .id("table-fixed-columns")
            .columns_resizable(true)
            .columns_reorderable(true)
            .height(220.)
            .stripe(true)
            .border(true)
            .column(
                Column::new(s.table_date.as_str())
                    .width(120.)
                    .fixed_left()
                    .text(|row: &Row, _| row.0.into()),
            )
            .column(
                Column::new(s.table_name.as_str())
                    .width(140.)
                    .text(|row: &Row, _| row.1.into()),
            )
            .column(
                Column::new(s.table_address.as_str())
                    .width(600.)
                    .text(|row: &Row, _| row.2.into()),
            )
            .column(
                Column::new(s.table_date.as_str())
                    .width(128.)
                    .fixed_right()
                    .text(|row: &Row, _| row.0.into()),
            )
            .column(
                Column::new("#")
                    .width(64.)
                    .fixed_right()
                    .text(|_: &Row, index| (index + 1).to_string().into()),
            );
        let amount_column = || {
            Column::<TreeDemoRow>::new("Amount")
                .width(120.)
                .align(gpui_el::TableAlign::Right)
                .text(|row: &TreeDemoRow, _| row.amount.to_string().into())
        };
        // Hierarchy only: the tree arrow lives with the name column and starts
        // collapsed, so opening a parent is an explicit act.
        let tree = el_table(tree_demo_rows())
            .id("table-tree")
            .height(220.)
            .row_key(|row: &TreeDemoRow| ElementId::Name(format!("tree-{}", row.id).into()))
            .tree_parent(|row: &TreeDemoRow| {
                row.parent
                    .map(|id| ElementId::Name(format!("tree-{id}").into()))
            })
            .column(
                Column::<TreeDemoRow>::new(s.table_name.as_str()).text(|row, _| row.name.into()),
            )
            .column(amount_column());
        // Details only: the leading caret is a named disclosure, independent
        // of any tree state.
        let details = el_table(flat_amount_rows())
            .id("table-detail")
            .height(220.)
            .row_key(|row: &TreeDemoRow| ElementId::Name(format!("detail-{}", row.id).into()))
            .expand_row(|row: &TreeDemoRow, _| {
                div()
                    .text_size(px(12.))
                    .child(format!("Details for {}", row.name))
                    .into_any_element()
            })
            .column(
                Column::<TreeDemoRow>::new(s.table_name.as_str()).text(|row, _| row.name.into()),
            )
            .column(amount_column());
        // Summary only: the band stays visible below the body and right-aligns
        // the total against the amount column.
        let summary = el_table(flat_amount_rows())
            .id("table-summary")
            .height(180.)
            .row_key(|row: &TreeDemoRow| ElementId::Name(format!("summary-{}", row.id).into()))
            .summary(|column, rows| {
                let total: usize = rows.iter().map(|row| row.amount).sum();
                div()
                    .child(match column {
                        0 => s.table_summary_total.clone(),
                        1 => total.to_string(),
                        _ => String::new(),
                    })
                    .into_any_element()
            })
            .column(
                Column::<TreeDemoRow>::new(s.table_name.as_str()).text(|row, _| row.name.into()),
            )
            .column(amount_column());
        // The named combination: tree expansion, row details, and the summary
        // band still operate independently.
        let combined = el_table(tree_demo_rows())
            .id("table-combined")
            .height(240.)
            .row_key(|row: &TreeDemoRow| ElementId::Name(format!("combined-{}", row.id).into()))
            .tree_parent(|row: &TreeDemoRow| {
                row.parent
                    .map(|id| ElementId::Name(format!("combined-{id}").into()))
            })
            .expand_row(|row: &TreeDemoRow, _| {
                div()
                    .text_size(px(12.))
                    .child(format!("Details for {}", row.name))
                    .into_any_element()
            })
            .summary(|column, rows| {
                let total: usize = rows.iter().map(|row| row.amount).sum();
                div()
                    .child(match column {
                        0 => s.table_summary_total.clone(),
                        1 => total.to_string(),
                        _ => String::new(),
                    })
                    .into_any_element()
            })
            .column(
                Column::<TreeDemoRow>::new(s.table_name.as_str()).text(|row, _| row.name.into()),
            )
            .column(amount_column());
        let status = columns("table-status", ROWS).row_background(|_, index| match index {
            1 => Some(rgba(0xf56c6c1a).into()),
            2 => Some(rgba(0xe6a23c1a).into()),
            3 => Some(rgba(0x67c23a1a).into()),
            _ => None,
        });
        let empty = columns("table-empty", &[]).empty_text(s.table_empty.as_str());
        let copyable = columns("table-copy", ROWS).copyable(true);
        stack(24.)
            .child(section(
                "table-basic",
                &s.table_basic,
                &format!("{ROWS_SNIPPET}\n\ncolumns(rows).id(\"table-basic\");"),
                basic.into_any_element(),
            ))
            .child(section(
                "table-sort",
                &s.table_sort_section,
                r#"// Click a heading, or focus it and press Enter or Space.
el_table(rows).id("table-sort").row_key(|row: &Row| row.0)
    .column(Column::<Row>::new("Date").width(120.)
        .sortable("date", |a, b| a.0.cmp(b.0)).text(|row, _| row.0.into()))
    .column(Column::<Row>::new("Name").width(100.)
        .sortable("name", |a, b| a.1.cmp(b.1)).text(|row, _| row.1.into()))
    .column(Column::new("Address").text(|row: &Row, _| row.2.into()));"#,
                el_table(ROWS.iter().copied())
                    .id("table-sort")
                    .row_key(|row| row.0)
                    .column(
                        Column::<Row>::new(s.table_date.as_str())
                            .width(120.)
                            .sortable("date", |a, b| a.0.cmp(b.0))
                            .text(|row, _| row.0.into()),
                    )
                    .column(
                        Column::<Row>::new(s.table_name.as_str())
                            .width(100.)
                            .sortable("name", |a, b| a.1.cmp(b.1))
                            .text(|row, _| row.1.into()),
                    )
                    .column(Column::new(s.table_address.as_str()).text(|row: &Row, _| row.2.into()))
                    .into_any_element(),
            ))
            .child(section(
                "table-stripe",
                &s.table_stripe,
                r#"// `rows` and `columns` come from the first example.
columns(rows).id("table-stripe").stripe(true).border(true);"#,
                striped.into_any_element(),
            ))
            .child(section(
                "table-fixed",
                &s.table_fixed,
                r#"// A fixed height keeps the header visible while the body scrolls; the
// body also consumes wheel deltas so the page never scrolls with it.
columns(rows).id("table-fixed").height(220.);"#,
                fixed.into_any_element(),
            ))
            .child(section(
                "table-fixed-columns",
                &s.table_fixed_columns,
                r#"// Fixed columns need a width. Left and right columns stay pinned while the
// center scrolls. Drag a move grip and drop on another column in its pane.
div().w_full().max_w(px(560.)).child(
    el_table(rows).id("table-fixed-columns").height(220.)
        .columns_resizable(true).columns_reorderable(true)
        .stripe(true).border(true)
        .column(Column::new("Date").width(120.).fixed_left()
            .text(|row: &Row, _| row.0.into()))
        .column(Column::new("Name").width(140.)
            .text(|row: &Row, _| row.1.into()))
        .column(Column::new("Address").width(600.)
            .text(|row: &Row, _| row.2.into()))
        .column(Column::new("Date").width(128.).fixed_right()
            .text(|row: &Row, _| row.0.into()))
        .column(Column::new("No.").width(64.).fixed_right()
            .text(|_: &Row, index| (index + 1).to_string().into())),
);"#,
                div()
                    .w_full()
                    .max_w(px(560.))
                    .child(fixed_columns)
                    .into_any_element(),
            ))
            .child(section(
                "table-tree",
                &s.table_tree_section,
                r#"// Hierarchy only: a flat parent-key model, collapsed by default.
el_table(rows).id("table-tree").height(220.)
    .row_key(|row: &Row| ElementId::Name(format!("tree-{}", row.id).into()))
    .tree_parent(|row: &Row| {
        row.parent.map(|id| ElementId::Name(format!("tree-{id}").into()))
    })
    .column(Column::new("Name").text(|row, _| row.name.into()))
    .column(Column::new("Amount").width(120.).align(TableAlign::Right)
        .text(|row, _| row.amount.to_string().into()));"#,
                tree.into_any_element(),
            ))
            .child(section(
                "table-detail",
                &s.table_detail_section,
                r#"// Details only: the leading caret is a named disclosure row action.
el_table(rows).id("table-detail").height(220.)
    .expand_row(|row: &Row, _| {
        div().child(format!("Details for {}", row.name)).into_any_element()
    })
    .column(Column::new("Name").text(|row, _| row.name.into()))
    .column(Column::new("Amount").width(120.).align(TableAlign::Right)
        .text(|row, _| row.amount.to_string().into()));"#,
                details.into_any_element(),
            ))
            .child(section(
                "table-summary",
                &s.table_summary_section,
                r#"// Summary only: an always-visible band below the body, right-aligned
// with the amount column and labelled with its scope.
el_table(rows).id("table-summary").height(180.)
    .summary(|column, rows| {
        let total: usize = rows.iter().map(|row| row.amount).sum();
        div().child(match column { 0 => "Total (all rows)", 1 => &total.to_string(), _ => "" })
            .into_any_element()
    })
    .column(Column::new("Name").text(|row, _| row.name.into()))
    .column(Column::new("Amount").width(120.).align(TableAlign::Right)
        .text(|row, _| row.amount.to_string().into()));"#,
                summary.into_any_element(),
            ))
            .child(section(
                "table-combined",
                &s.table_combined_section,
                r#"// The combination, with each part still independent: clicking details does
// not change tree state, and the summary total follows the source rows.
el_table(rows).id("table-combined").height(240.)
    .tree_parent(|row: &Row| row.parent.map(|id| ElementId::Name(format!("combined-{id}").into())))
    .expand_row(|row: &Row, _| div().child(format!("Details for {}", row.name)).into_any_element())
    .summary(|column, rows| { /* ... */ });"#,
                combined.into_any_element(),
            ))
            .child(section(
                "table-status",
                &s.table_status,
                r#"// row_background replaces the upstream row-class-name status classes.
el_table(rows).id("table-status")
    .row_background(|_, index| match index {
        1 => Some(rgba(0xf56c6c1a).into()),
        2 => Some(rgba(0xe6a23c1a).into()),
        3 => Some(rgba(0x67c23a1a).into()),
        _ => None,
    })
    .column(Column::new("Date").width(120.).text(|row, _| row.0.into()))
    .column(Column::new("Name").width(100.).text(|row, _| row.1.into()))
    .column(Column::new("Address").text(|row, _| row.2.into()));"#,
                status.into_any_element(),
            ))
            .child(section(
                "table-empty",
                &s.table_empty_section,
                r#"// The same columns over no rows at all.
columns(Vec::new()).id("table-empty").empty_text("No Data");"#,
                empty.into_any_element(),
            ))
            .child(section(
                "table-copy",
                &s.table_copy_section,
                r#"// While the pointer is over the table, a control sits in the top-right
// corner. Hovering it labels the action, and clicking it puts the table on
// the clipboard as Markdown, confirming next to the icon for three seconds.
columns(rows).id("table-copy").copyable(true);"#,
                copyable.into_any_element(),
            ))
            .child(section(
                "table-merged",
                &s.table_merged_section,
                r#"el_table([0usize, 1, 2]).id("table-merged")
    .row_height(|row, _| if *row == 1 { 60. } else { 40. })
    .span_method(|_, row, column| {
        (row == 0 && column == 0).then(|| CellSpan::new(2, 2))
    })
    .column(Column::<usize>::new("A").width(80.).text(|row, _| row.to_string().into()))
    .column(Column::<usize>::new("B").width(80.).text(|row, _| row.to_string().into()))
    .column(Column::<usize>::new("C").width(80.).text(|row, _| row.to_string().into()));"#,
                el_table([0usize, 1, 2])
                    .id("table-merged")
                    .row_height(|row, _| if *row == 1 { 60. } else { 40. })
                    .span_method(|_, row, column| {
                        (row == 0 && column == 0).then(|| CellSpan::new(2, 2))
                    })
                    .column(
                        Column::<usize>::new("A")
                            .width(80.)
                            .text(|row, _| row.to_string().into()),
                    )
                    .column(
                        Column::<usize>::new("B")
                            .width(80.)
                            .text(|row, _| row.to_string().into()),
                    )
                    .column(
                        Column::<usize>::new("C")
                            .width(80.)
                            .text(|row, _| row.to_string().into()),
                    )
                    .into_any_element(),
            ))
            .child(section(
                "table-virtual",
                &s.table_virtual_section,
                r##"// Keep the shared data snapshot between renders.
let rows = Rc::new((1..=30_000).collect());
Table::from_shared_rows(rows).id("table-virtual")
    .height(280.).virtualized(true).stripe(true).copyable(true)
    .row_key(|row: &usize| *row)
    .column(Column::<usize>::new("#").width(100.)
        .sortable("number", usize::cmp).text(|row, _| row.to_string().into()));"##,
                Table::from_shared_rows(LARGE_ROWS.with(Rc::clone))
                    .id("table-virtual")
                    .height(280.)
                    .virtualized(true)
                    .stripe(true)
                    .copyable(true)
                    .row_key(|row| *row)
                    .column(
                        Column::<usize>::new("#")
                            .width(100.)
                            .sortable("number", usize::cmp)
                            .text(|row, _| row.to_string().into()),
                    )
                    .into_any_element(),
            ))
    }
}

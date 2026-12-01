use std::rc::Rc;

use gpui::{Context, Div, ElementId, div, prelude::*, px, rgba};
use gpui_el::{CellSpan, Column, Table, el_table};

thread_local! {
    static LARGE_ROWS: Rc<Vec<usize>> = Rc::new((1..=30_000).collect());
}

use crate::{Gallery, copy::Copy};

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
    pub(crate) fn tables(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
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
                    .width(140.)
                    .fixed_left()
                    .text(|row: &Row, _| row.0.into()),
            )
            .column(
                Column::new(s.table_name.as_str())
                    .width(220.)
                    .text(|row: &Row, _| row.1.into()),
            )
            .column(
                Column::new(s.table_address.as_str())
                    .width(600.)
                    .text(|row: &Row, _| row.2.into()),
            )
            .column(
                Column::new(s.table_date.as_str())
                    .width(140.)
                    .fixed_right()
                    .text(|row: &Row, _| row.0.into()),
            );
        let tree = el_table(tree_demo_rows())
            .id("table-tree")
            .height(260.)
            .row_key(|row: &TreeDemoRow| ElementId::Name(format!("tree-{}", row.id).into()))
            .tree_parent(|row: &TreeDemoRow| {
                row.parent
                    .map(|id| ElementId::Name(format!("tree-{id}").into()))
            })
            .default_expand_all(true)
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
                        0 => "Total".to_string(),
                        1 => total.to_string(),
                        _ => String::new(),
                    })
                    .into_any_element()
            })
            .column(
                Column::<TreeDemoRow>::new(s.table_name.as_str()).text(|row, _| row.name.into()),
            )
            .column(
                Column::<TreeDemoRow>::new("Amount")
                    .width(120.)
                    .align(gpui_el::TableAlign::Right)
                    .text(|row, _| row.amount.to_string().into()),
            );
        let status = columns("table-status", ROWS).row_background(|_, index| match index {
            1 => Some(rgba(0xf56c6c1a).into()),
            2 => Some(rgba(0xe6a23c1a).into()),
            3 => Some(rgba(0x67c23a1a).into()),
            _ => None,
        });
        let empty = columns("table-empty", &[]).empty_text(s.table_empty.as_str());
        let copyable = columns("table-copy", ROWS).copyable(true);
        div()
            .flex()
            .flex_col()
            .gap(px(24.))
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
// center scrolls; row selection, when enabled, stays with the left pane.
div().w(px(560.)).child(
    el_table(rows).id("table-fixed-columns").height(220.)
        .columns_resizable(true).columns_reorderable(true)
        .column(Column::new("Date").width(140.).fixed_left()
            .text(|row: &Row, _| row.0.into()))
        .column(Column::new("Name").width(220.)
            .text(|row: &Row, _| row.1.into()))
        .column(Column::new("Address").width(600.)
            .text(|row: &Row, _| row.2.into()))
        .column(Column::new("Date").width(140.).fixed_right()
            .text(|row: &Row, _| row.0.into())),
);"#,
                div().w(px(560.)).child(fixed_columns).into_any_element(),
            ))
            .child(section(
                "table-tree",
                &s.table_tree_section,
                r#"// A flat parent-key model keeps tree rows keyed by stable ids. The detail
// column is a separate render path, and the summary receives all source rows.
el_table(rows).id("table-tree").height(260.)
    .row_key(|row: &Row| ElementId::Name(format!("tree-{}", row.id).into()))
    .tree_parent(|row: &Row| {
        row.parent.map(|id| ElementId::Name(format!("tree-{id}").into()))
    })
    .default_expand_all(true)
    .expand_row(|row: &Row, _| {
        div().child(format!("Details for {}", row.name)).into_any_element()
    })
    .summary(|column, rows| {
        let total: usize = rows.iter().map(|row| row.amount).sum();
        div().child(if column == 1 { total.to_string() } else { "Total".into() })
            .into_any_element()
    })
    .column(Column::new("Name").text(|row, _| row.name.into()))
    .column(Column::new("Amount").width(120.)
        .text(|row, _| row.amount.to_string().into()));"#,
                tree.into_any_element(),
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

//! Element Plus Table, basic subset.
//!
//! Follows `table.md`, `components/table/src`, and Theme Chalk `table.scss`:
//! columns with fixed or distributed widths, header and cell alignment,
//! striped rows, borders, three sizes, a scrolling body with a fixed header,
//! status row backgrounds, row clicks, and an empty state. Text selection and
//! wheel containment are native additions: dragging inside text cells selects
//! and copies plain text, and the scrolling body never forwards wheel deltas to
//! an outer scroll container. `copyable` adds a top-right Markdown copy or file export control.
//! It only serializes rows after activation and never copies a partial table.
//! The control sits outside the table's horizontal scroll area, and Enter or
//! Space invokes it when it holds focus. Narrow hosts scroll the shared header
//! and body horizontally instead of pushing the control off screen.
//! Headers use the bold face and the body text color instead of Theme Chalk's
//! weight 600 on secondary text, which native font stacks render as plain,
//! faded labels. Like the other components, the table renders in the theme's
//! resolved font family, because a weight only reaches the screen when that
//! family has a bold face. Single/multiple row selection, a current row with
//! pointer and keyboard navigation (disabled rows skipped), host-side
//! filtering, and server-side paging through a host-supplied row slice are
//! supported. Left and right fixed columns are pinned in a shared header/body
//! scroll layout; split tables use the row's minimum height so the three panes
//! stay aligned. A flat parent-key tree model adds depth-first rows, lazy
//! chevrons, and controlled/uncontrolled expansion; independent detail rows
//! and a summary footer have their own render paths. Selection and current-row
//! keys are row identities; set [`Table::row_key`] so they stay valid across
//! sorting and paging.
//!
//! Accessibility: the surface exposes `Role::Table` with row/column counts,
//! each row `Role::Row` with its index, headers `Role::ColumnHeader` named by
//! the column label, and body cells `Role::Cell` with row and column indices.
//! Selection checkboxes expose `Role::CheckBox` with the toggled state. Cell
//! values come from their content; there is no separate cell-value API.

use std::{
    any::Any,
    cell::{Cell as BoundsCell, Cell as FlagCell, RefCell},
    cmp::Ordering,
    collections::{HashMap, HashSet},
    io::{self, BufWriter, Write},
    ops::Range,
    panic::Location,
    path::Path,
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Div, ElementId, Entity, FocusHandle, Hsla, IntoElement,
    KeyDownEvent, MouseButton, MouseMoveEvent, Pixels, Point, RenderOnce, ScrollHandle,
    SharedString, StyledText, Task, TextLayout, UniformListScrollHandle, Window, div, prelude::*,
    px, rgb,
};

use crate::{Locale, Theme, tokens};

/// Cell padding and font size, from `$table-padding` and `$table-font-size`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableSize {
    Large,
    #[default]
    Default,
    Small,
}

impl TableSize {
    fn vertical_padding(self) -> f32 {
        match self {
            TableSize::Large => 12.,
            TableSize::Default => 8.,
            TableSize::Small => 4.,
        }
    }
    fn font_size(self) -> f32 {
        match self {
            TableSize::Large | TableSize::Default => tokens::font_size::BASE,
            TableSize::Small => tokens::font_size::SMALL,
        }
    }
}

/// Horizontal alignment of cell content, from `align` and `header-align`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableAlign {
    #[default]
    Left,
    Center,
    Right,
}

fn aligned(align: TableAlign, el: Div) -> Div {
    match align {
        TableAlign::Left => el,
        TableAlign::Center => el.text_center(),
        TableAlign::Right => el.text_right(),
    }
}

fn justified(align: TableAlign, el: Div) -> Div {
    match align {
        TableAlign::Left => el,
        TableAlign::Center => el.justify_center(),
        TableAlign::Right => el.justify_end(),
    }
}

/// Direction of a table's active sort.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TableSortOrder {
    Ascending,
    Descending,
}

/// An active sort, identified by the column's stable, non-localized key.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableSort {
    pub column: SharedString,
    pub order: TableSortOrder,
}

impl TableSort {
    pub fn new(column: impl Into<SharedString>, order: TableSortOrder) -> Self {
        Self {
            column: column.into(),
            order,
        }
    }
}

fn next_sort(column: &SharedString, active: Option<&TableSort>) -> Option<TableSort> {
    match active
        .filter(|sort| sort.column == *column)
        .map(|sort| sort.order)
    {
        Some(TableSortOrder::Ascending) => {
            Some(TableSort::new(column.clone(), TableSortOrder::Descending))
        }
        Some(TableSortOrder::Descending) => None,
        None => Some(TableSort::new(column.clone(), TableSortOrder::Ascending)),
    }
}

/// A view into a data snapshot. Only sorted tables allocate an index order.
struct Rows<T> {
    source: Rc<Vec<T>>,
    order: Option<Rc<Vec<usize>>>,
}

impl<T> Clone for Rows<T> {
    fn clone(&self) -> Self {
        Self {
            source: self.source.clone(),
            order: self.order.clone(),
        }
    }
}

impl<T> Rows<T> {
    fn new(source: Rc<Vec<T>>) -> Self {
        Self {
            source,
            order: None,
        }
    }

    fn with_order(mut self, order: Rc<Vec<usize>>) -> Self {
        self.order = Some(order);
        self
    }

    fn len(&self) -> usize {
        self.source.len()
    }

    fn get(&self, index: usize) -> Option<&T> {
        let source_index = match &self.order {
            Some(order) => *order.get(index)?,
            None => index,
        };
        self.source.get(source_index)
    }

    fn iter(&self) -> impl Iterator<Item = (usize, &T)> {
        (0..self.len()).filter_map(|index| self.get(index).map(|row| (index, row)))
    }

    fn same_view(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.source, &other.source)
            && match (&self.order, &other.order) {
                (Some(left), Some(right)) => Rc::ptr_eq(left, right),
                (None, None) => true,
                _ => false,
            }
    }
}

type Compare<T> = Rc<dyn Fn(&T, &T) -> Ordering>;

/// A disclosure toggle shared by the pointer and keyboard handlers.
type DisclosureAction = Rc<dyn Fn(&mut Window, &mut App)>;
type RowKey<T> = Rc<dyn Fn(&T) -> ElementId>;
type SortChange = Rc<dyn Fn(Option<TableSort>, &mut Window, &mut App)>;
type SelectionChange = Rc<dyn Fn(&[ElementId], &mut Window, &mut App)>;
type CurrentChange = Rc<dyn Fn(Option<&ElementId>, &mut Window, &mut App)>;
type RowDisabled<T> = Rc<dyn Fn(&T) -> bool>;
type TreeParent<T> = Rc<dyn Fn(&T) -> Option<ElementId>>;
type TreeHasChildren<T> = Rc<dyn Fn(&T) -> bool>;
type ExpandChange = Rc<dyn Fn(&ElementId, bool, &mut Window, &mut App)>;
type DetailRow<T> = Rc<dyn Fn(&T, usize) -> AnyElement>;
type SummaryRow<T> = Rc<dyn Fn(usize, &[T]) -> AnyElement>;

/// Which tree rows are open. The layout is rebuilt every frame, so this state
/// is keyed by row identity rather than source index.
#[derive(Default)]
struct ExpansionState {
    expanded: HashSet<ElementId>,
    initialized: bool,
}

/// One visible tree row, in display order.
#[derive(Clone, Debug, Eq, PartialEq)]
struct TreeRow {
    source_index: usize,
    depth: usize,
    has_children: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct TreeLayout {
    rows: Vec<TreeRow>,
}

/// Builds the visible depth-first order from a flat parent-key model. Rows
/// whose parent is absent, themselves, or otherwise unreachable become roots,
/// so a filtered host slice does not hide orphaned children. The iterative
/// walk handles 10k-node trees without recursion and visits each row once even
/// when the parent keys contain a cycle.
fn tree_layout<T>(
    rows: &[T],
    keys: &[ElementId],
    parent: &dyn Fn(&T) -> Option<ElementId>,
    extra_children: Option<&dyn Fn(&T) -> bool>,
    expanded: &HashSet<ElementId>,
) -> TreeLayout {
    let mut index_by_key = HashMap::with_capacity(keys.len());
    for (index, key) in keys.iter().enumerate() {
        index_by_key.entry(key.clone()).or_insert(index);
    }
    let mut children: HashMap<ElementId, Vec<usize>> = HashMap::new();
    let mut roots = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let Some(key) = keys.get(index) else {
            continue;
        };
        match parent(row) {
            Some(parent_key)
                if parent_key != *key
                    && index_by_key
                        .get(&parent_key)
                        .is_some_and(|parent_index| *parent_index != index) =>
            {
                children.entry(parent_key).or_default().push(index);
            }
            _ => roots.push(index),
        }
    }
    let mut visible = Vec::with_capacity(rows.len());
    let mut visited = HashSet::with_capacity(rows.len());
    let mut reachable = HashSet::with_capacity(rows.len());
    let mut reach_stack = roots.clone();
    while let Some(index) = reach_stack.pop() {
        if !reachable.insert(index) {
            continue;
        }
        if let Some(child_indices) = keys.get(index).and_then(|key| children.get(key)) {
            reach_stack.extend(child_indices.iter().copied());
        }
    }
    let mut effective_expanded = expanded.clone();
    let mut stack: Vec<(usize, usize)> = roots.into_iter().rev().map(|index| (index, 0)).collect();
    loop {
        while let Some((index, depth)) = stack.pop() {
            if !visited.insert(index) {
                continue;
            }
            let Some(key) = keys.get(index) else {
                continue;
            };
            let child_indices = children.get(key);
            let has_children = child_indices.is_some_and(|children| !children.is_empty())
                || extra_children
                    .is_some_and(|has_children| rows.get(index).is_some_and(has_children));
            visible.push(TreeRow {
                source_index: index,
                depth,
                has_children,
            });
            if let Some(child_indices) = child_indices
                && effective_expanded.contains(key)
            {
                for child in child_indices.iter().rev() {
                    stack.push((*child, depth + 1));
                }
            }
        }
        // A parent cycle has no natural root. Seed its first unreachable node
        // and force it open once so malformed data stays inspectable.
        match (0..rows.len()).find(|index| !visited.contains(index) && !reachable.contains(index)) {
            Some(index) => {
                if let Some(key) = keys.get(index) {
                    effective_expanded.insert(key.clone());
                }
                stack.push((index, 0));
            }
            None => break,
        }
    }
    TreeLayout { rows: visible }
}

/// How pointer selection and checkboxes behave for table rows.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableRowSelection {
    /// No row selection column or state.
    #[default]
    None,
    /// Selecting a row replaces the previous selection.
    Single,
    /// Selecting toggles rows and a header checkbox selects all enabled rows.
    Multiple,
}

/// Row selection and current-row state, keyed by stable row keys.
struct RowSelectionState {
    selected: Vec<ElementId>,
    current: Option<ElementId>,
    focus: FocusHandle,
}

impl RowSelectionState {
    fn new(cx: &mut App) -> Self {
        Self {
            selected: Vec::new(),
            current: None,
            focus: cx.focus_handle(),
        }
    }

    fn set_selected(&mut self, keys: Vec<ElementId>) -> bool {
        if self.selected == keys {
            return false;
        }
        self.selected = keys;
        true
    }

    /// Returns true when the selection changed.
    fn select(&mut self, key: ElementId, mode: TableRowSelection) -> bool {
        match mode {
            TableRowSelection::None => false,
            TableRowSelection::Single => {
                let changed = self.selected.first() != Some(&key) || self.selected.len() != 1;
                self.selected = vec![key];
                changed
            }
            TableRowSelection::Multiple => {
                if let Some(index) = self.selected.iter().position(|selected| selected == &key) {
                    self.selected.remove(index);
                    true
                } else {
                    self.selected.push(key);
                    true
                }
            }
        }
    }
}

struct Sortable<T> {
    key: SharedString,
    compare: Option<Compare<T>>,
}

struct SortState<T> {
    requested: Option<TableSort>,
    output: Option<(TableSort, Rows<T>)>,
    pending: Option<PendingSort<T>>,
}

type PendingSort<T> = (TableSort, Rc<Vec<T>>, Task<()>);
const SORT_BATCH: usize = 1024;
const INLINE_SORT_LIMIT: usize = 4096;

fn compare_rows<T>(
    data: &[T],
    compare: &Compare<T>,
    order: TableSortOrder,
    a: usize,
    b: usize,
) -> Ordering {
    let result = match (data.get(a), data.get(b)) {
        (Some(a), Some(b)) => compare(a, b),
        _ => a.cmp(&b),
    };
    match order {
        TableSortOrder::Ascending => result,
        TableSortOrder::Descending => result.reverse(),
    }
}

/// Stable merge sort over indexes. UI-bound comparators stay on the UI
/// thread, but large snapshots yield between bounded batches.
async fn sort_large<T>(
    data: &[T],
    compare: Compare<T>,
    direction: TableSortOrder,
    executor: &gpui::BackgroundExecutor,
) -> Vec<usize> {
    let cmp = |a, b| compare_rows(data, &compare, direction, a, b);
    let mut order = Vec::with_capacity(data.len());
    let mut since = std::time::Instant::now();
    for start in (0..data.len()).step_by(SORT_BATCH) {
        let mut batch: Vec<_> = (start..(start + SORT_BATCH).min(data.len())).collect();
        batch.sort_by(|a, b| cmp(*a, *b));
        order.extend(batch);
        if since.elapsed() >= Duration::from_millis(2) {
            executor.timer(Duration::from_millis(1)).await;
            since = std::time::Instant::now();
        }
    }
    let mut next = Vec::with_capacity(data.len());
    let mut width = SORT_BATCH;
    while width < order.len() {
        next.clear();
        for pair in order.chunks(width.saturating_mul(2)) {
            let (left, right) = pair.split_at(width.min(pair.len()));
            let (mut left, mut right) = (left.iter().peekable(), right.iter().peekable());
            loop {
                let item = match (left.peek(), right.peek()) {
                    (Some(a), Some(b)) if cmp(**a, **b).is_gt() => right.next(),
                    (Some(_), _) => left.next(),
                    (None, Some(_)) => right.next(),
                    (None, None) => break,
                };
                next.extend(item.copied());
                if next.len() % SORT_BATCH == 0 && since.elapsed() >= Duration::from_millis(2) {
                    executor.timer(Duration::from_millis(1)).await;
                    since = std::time::Instant::now();
                }
            }
        }
        std::mem::swap(&mut order, &mut next);
        width = width.saturating_mul(2);
    }
    order
}

impl<T: 'static> SortState<T> {
    fn rows(
        entity: &Entity<Self>,
        rows: Rc<Vec<T>>,
        active: Option<(&TableSort, &Compare<T>)>,
        window: &mut Window,
        cx: &mut App,
    ) -> (Rows<T>, bool) {
        let Some((sort, compare)) = active else {
            if entity.read(cx).pending.is_some() || entity.read(cx).output.is_some() {
                entity.update(cx, |state, _| {
                    state.pending = None;
                    state.output = None;
                });
            }
            return (Rows::new(rows), false);
        };
        if let Some((_, result)) = entity
            .read(cx)
            .output
            .as_ref()
            .filter(|(last_sort, result)| last_sort == sort && Rc::ptr_eq(&result.source, &rows))
            .cloned()
        {
            if entity.read(cx).pending.is_some() {
                entity.update(cx, |state, _| state.pending = None);
            }
            return (result, false);
        }
        if rows.len() <= INLINE_SORT_LIMIT {
            let mut order: Vec<_> = (0..rows.len()).collect();
            order.sort_by(|a, b| compare_rows(&rows, compare, sort.order, *a, *b));
            let result = Rows {
                source: rows,
                order: Some(Rc::new(order)),
            };
            entity.update(cx, |state, _| {
                state.pending = None;
                state.output = Some((sort.clone(), result.clone()));
            });
            return (result, false);
        }
        if !entity
            .read(cx)
            .pending
            .as_ref()
            .is_some_and(|(pending, data, _)| pending == sort && Rc::ptr_eq(data, &rows))
        {
            let data = rows.clone();
            let compare = compare.clone();
            let requested = sort.clone();
            let weak = entity.downgrade();
            let task = window.spawn(cx, async move |cx| {
                let order =
                    sort_large(&data, compare, requested.order, cx.background_executor()).await;
                let _ = cx.update(|window, cx| {
                    if let Some(entity) = weak.upgrade() {
                        entity.update(cx, |state, cx| {
                            state.output = Some((
                                requested,
                                Rows {
                                    source: data,
                                    order: Some(Rc::new(order)),
                                },
                            ));
                            cx.notify();
                        });
                        window.refresh();
                    }
                });
            });
            entity.update(cx, |state, _| {
                state.pending = Some((sort.clone(), rows.clone(), task))
            });
        }
        // Keep the previous order while the new one is being computed.
        let previous = entity
            .read(cx)
            .output
            .as_ref()
            .and_then(|(_, view)| Rc::ptr_eq(&view.source, &rows).then(|| view.clone()));
        (previous.unwrap_or_else(|| Rows::new(rows)), true)
    }

    fn new(requested: Option<TableSort>) -> Self {
        Self {
            requested,
            output: None,
            pending: None,
        }
    }
}

/// A byte offset inside one text cell. Ordered row-major so selection
/// endpoints compare directly and ranges span cells in reading order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct CellPos {
    row: usize,
    column: usize,
    offset: usize,
}

/// One rendered text cell: its text, measured layout, and painted bounds.
struct CellText {
    row: usize,
    column: usize,
    text: SharedString,
    layout: TextLayout,
    bounds: Rc<BoundsCell<Option<Bounds<Pixels>>>>,
}

/// Selected text, focus, and drag state for one table.
struct Selection {
    focus: FocusHandle,
    anchor: Option<CellPos>,
    head: Option<CellPos>,
    dragging: bool,
    /// Set once a drag produced a non-empty range. The row click is suppressed
    /// for that gesture so dragging text does not also activate the row.
    dragged: bool,
    cells: Rc<RefCell<Vec<CellText>>>,
    row_identity: Option<ElementId>,
    source: Option<Rc<dyn Any>>,
    order: Option<Rc<Vec<usize>>>,
    sort: Option<TableSort>,
}

impl Selection {
    fn new(cx: &mut App) -> Self {
        Self {
            focus: cx.focus_handle(),
            anchor: None,
            head: None,
            dragging: false,
            dragged: false,
            cells: Rc::new(RefCell::new(Vec::new())),
            row_identity: None,
            source: None,
            order: None,
            sort: None,
        }
    }

    fn clear(&mut self) {
        self.anchor = None;
        self.head = None;
        self.row_identity = None;
        self.dragging = false;
        self.dragged = false;
    }

    fn reconcile<T: 'static>(
        &mut self,
        rows: &Rows<T>,
        key: Option<&RowKey<T>>,
        sort: Option<&TableSort>,
        shared: bool,
    ) {
        let previous = self
            .source
            .as_ref()
            .and_then(|source| source.clone().downcast::<Vec<T>>().ok())
            .map(|source| Rows {
                source,
                order: self.order.clone(),
            });
        let sort_changed = self.sort.as_ref() != sort;
        if let (Some(anchor), Some(head), Some(previous)) = (self.anchor, self.head, previous)
            && !previous.same_view(rows)
        {
            if let (Some(key), Some(identity)) = (key, self.row_identity.as_ref())
                && anchor.row == head.row
            {
                if !rows
                    .get(anchor.row)
                    .is_some_and(|row| key(row) == *identity)
                {
                    match rows.iter().find(|(_, row)| key(row) == *identity) {
                        Some((index, _)) => {
                            self.anchor = Some(CellPos {
                                row: index,
                                ..anchor
                            });
                            self.head = Some(CellPos { row: index, ..head });
                            self.dragging = false;
                        }
                        None => self.clear(),
                    }
                }
            } else if sort_changed
                || (key.is_none() && (shared || previous.order.is_some() != rows.order.is_some()))
            {
                self.clear();
            } else if let Some(key) = key {
                let first = anchor.row.min(head.row);
                let last = anchor.row.max(head.row);
                if (first..=last).any(|index| match (previous.get(index), rows.get(index)) {
                    (Some(old), Some(new)) => key(old) != key(new),
                    _ => true,
                }) {
                    self.clear();
                }
            }
        }
        self.source = Some(rows.source.clone());
        self.order = rows.order.clone();
        self.sort = sort.cloned();
    }

    /// Selection endpoints in reading order.
    fn range(&self) -> Option<(CellPos, CellPos)> {
        let anchor = self.anchor?;
        let head = self.head?;
        Some(if anchor <= head {
            (anchor, head)
        } else {
            (head, anchor)
        })
    }

    /// Maps a window position back to the cell and byte offset under it. Cells
    /// without recorded paint bounds are skipped, so an event that arrives
    /// before the first paint cannot reach an unmeasured layout.
    fn position_at(&self, position: Point<Pixels>) -> Option<CellPos> {
        let cells = self.cells.borrow();
        for cell in cells.iter().rev() {
            let Some(bounds) = cell.bounds.get() else {
                continue;
            };
            if !bounds.contains(&position) {
                continue;
            }
            let offset = cell
                .layout
                .index_for_position(position)
                .unwrap_or_else(|edge| edge)
                .min(cell.text.len());
            return Some(CellPos {
                row: cell.row,
                column: cell.column,
                offset: cell.text.floor_char_boundary(offset),
            });
        }
        None
    }

    /// Selected text as tab-separated cells and newline-separated rows.
    fn selected_text<T>(&self, rows: &Rows<T>, columns: &[Column<T>]) -> Option<String> {
        let (start, end) = self.range()?;
        if start == end {
            return None;
        }
        let mut out = BoundedMarkdown {
            bytes: Vec::new(),
            limit: COPY_LIMIT,
        };
        let mut previous = None;
        for index in start.row..=end.row {
            let row = rows.get(index)?;
            for (col, column) in columns.iter().enumerate() {
                let Some(text) = column.text.as_ref().filter(|_| column.render.is_none()) else {
                    continue;
                };
                if (index, col) < (start.row, start.column) || (index, col) > (end.row, end.column)
                {
                    continue;
                }
                let text = text(row, index);
                if let Some(range) = local_range(Some((start, end)), index, col, text.len()) {
                    if let Some(previous) = previous {
                        out.write_all(if previous == index { b"\t" } else { b"\n" })
                            .ok()?;
                    }
                    out.write_all(slice_text(&text, range).as_bytes()).ok()?;
                    previous = Some(index);
                }
            }
        }
        (!out.bytes.is_empty())
            .then(|| String::from_utf8(out.bytes).ok())
            .flatten()
    }
}

/// Default hard limit on the UTF-8 Markdown payload sent to the clipboard.
const COPY_LIMIT: usize = 4 * 1024 * 1024;
/// Gutter reserved to the right of table content when `outside_scrollbar` is set.
const OUTSIDE_SCROLLBAR_GUTTER: f32 = 16.;
const COPY_CELL_LIMIT: usize = 10_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum CopyFeedback {
    Copied,
    TooLarge,
    Exported,
    Failed,
}

struct CopyState {
    hovered: bool,
    focus: FocusHandle,
    feedback: Option<CopyFeedback>,
    export_only: bool,
    exporting: bool,
    generation: u32,
    task: Option<Task<()>>,
    export: Option<Task<()>>,
}

impl CopyState {
    fn new(cx: &mut App) -> Self {
        Self {
            hovered: false,
            focus: cx.focus_handle().tab_stop(true),
            feedback: None,
            export_only: false,
            exporting: false,
            generation: 0,
            task: None,
            export: None,
        }
    }
}

struct BoundedMarkdown {
    bytes: Vec<u8>,
    limit: usize,
}

impl Write for BoundedMarkdown {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.limit.saturating_sub(self.bytes.len()) {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

// Write runs of unescaped UTF-8 as slices, without copying an oversized cell.
fn markdown_cell(out: &mut impl Write, text: &str) -> io::Result<()> {
    let mut start = 0;
    for (index, ch) in text.match_indices(['|', '\n', '\r']) {
        if let Some(run) = text.as_bytes().get(start..index) {
            out.write_all(run)?;
        }
        out.write_all(if ch == "|" { b"\\|" } else { b" " })?;
        start = index + 1;
    }
    out.write_all(text.as_bytes().get(start..).unwrap_or_default())
}

fn markdown_line(
    out: &mut impl Write,
    cells: impl Iterator<Item = SharedString>,
) -> io::Result<()> {
    out.write_all(b"|")?;
    for cell in cells {
        out.write_all(b" ")?;
        markdown_cell(out, &cell)?;
        out.write_all(b" |")?;
    }
    out.write_all(b"\n")
}

fn markdown_header<T>(out: &mut impl Write, columns: &[Column<T>]) -> io::Result<()> {
    markdown_line(out, columns.iter().map(|column| column.label.clone()))?;
    markdown_delimiter(out, columns.len())
}

fn markdown_delimiter(out: &mut impl Write, count: usize) -> io::Result<()> {
    out.write_all(b"|")?;
    for _ in 0..count {
        out.write_all(b" --- |")?;
    }
    out.write_all(b"\n")
}

fn markdown_values<'a, T>(
    columns: &'a [Column<T>],
    row: &'a T,
    index: usize,
) -> impl Iterator<Item = SharedString> + 'a {
    columns.iter().map(move |column| {
        column
            .text
            .as_ref()
            .map(|text| text(row, index))
            .unwrap_or_default()
    })
}

fn markdown_row<T>(
    out: &mut impl Write,
    columns: &[Column<T>],
    row: &T,
    index: usize,
) -> io::Result<()> {
    markdown_line(out, markdown_values(columns, row, index))
}

fn markdown<'a, T: 'static>(
    columns: &[Column<T>],
    rows: impl Iterator<Item = (usize, &'a T)>,
    limit: usize,
) -> io::Result<String> {
    let mut out = BoundedMarkdown {
        bytes: Vec::new(),
        limit,
    };
    markdown_header(&mut out, columns)?;
    for (index, row) in rows {
        markdown_row(&mut out, columns, row, index)?;
    }
    String::from_utf8(out.bytes).map_err(io::Error::other)
}

async fn export_markdown<T>(
    path: &Path,
    columns: &[Column<T>],
    rows: &Rows<T>,
    executor: &gpui::BackgroundExecutor,
) -> io::Result<()> {
    let path = path.to_owned();
    let labels: Vec<_> = columns.iter().map(|column| column.label.clone()).collect();
    let mut file = executor
        .spawn(async move {
            let parent = path
                .parent()
                .filter(|path| !path.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new("."));
            let mut file = BufWriter::new(tempfile::NamedTempFile::new_in(parent)?);
            markdown_line(&mut file, labels.iter().cloned())?;
            markdown_delimiter(&mut file, labels.len())?;
            Ok::<_, io::Error>((file, path))
        })
        .await?;
    for start in (0..rows.len()).step_by(64) {
        // Formatters may capture UI state. Only one batch crosses to the IO
        // worker at a time, and we never build an escaped copy of a whole cell.
        let values: Vec<Vec<_>> = (start..start.saturating_add(64).min(rows.len()))
            .filter_map(|index| {
                rows.get(index)
                    .map(|row| markdown_values(columns, row, index).collect())
            })
            .collect();
        file = executor
            .spawn(async move {
                for record in values {
                    markdown_line(&mut file.0, record.into_iter())?;
                }
                Ok::<_, io::Error>(file)
            })
            .await?;
    }
    // Flush away from the UI; only publish after this task is still alive and
    // has received the finished temporary file.
    let (file, path) = executor
        .spawn(async move {
            let flushed = file.0.into_inner().map_err(|error| error.into_error())?;
            Ok::<_, io::Error>((flushed, file.1))
        })
        .await?;
    file.persist(path).map_err(|error| error.error)?;
    Ok(())
}

fn copy_feedback(
    state: &Entity<CopyState>,
    result: CopyFeedback,
    window: &mut Window,
    cx: &mut App,
) {
    let generation = state.update(cx, |state, cx| {
        state.feedback = Some(result);
        state.generation = state.generation.wrapping_add(1);
        cx.notify();
        state.generation
    });
    let weak = state.downgrade();
    let task = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(Duration::from_secs(3)).await;
        let _ = cx.update(|_, cx| {
            if let Some(state) = weak
                .upgrade()
                .filter(|state| state.read(cx).generation == generation)
            {
                state.update(cx, |state, cx| {
                    state.feedback = None;
                    cx.notify();
                });
            }
        });
    });
    state.update(cx, |state, _| state.task = Some(task));
}

fn start_export<T: 'static>(
    state: &Entity<CopyState>,
    columns: Rc<Vec<Column<T>>>,
    rows: Rows<T>,
    window: &mut Window,
    cx: &mut App,
) {
    let directory = std::env::current_dir().unwrap_or_else(|_| std::env::temp_dir());
    let path = cx.prompt_for_new_path(&directory, Some("table.md"));
    state.update(cx, |state, cx| {
        state.feedback = None;
        state.task.take();
        state.exporting = true;
        cx.notify();
    });
    let weak = state.downgrade();
    let task = window.spawn(cx, async move |cx| {
        let feedback = match path.await {
            Ok(Ok(Some(path))) => {
                let executor = cx.background_executor();
                match export_markdown(&path, &columns, &rows, executor).await {
                    Ok(()) => Some(CopyFeedback::Exported),
                    Err(_) => Some(CopyFeedback::Failed),
                }
            }
            Ok(Ok(None)) => None,
            _ => Some(CopyFeedback::Failed),
        };
        let _ = cx.update(|window, cx| {
            if let Some(state) = weak.upgrade() {
                state.update(cx, |state, cx| {
                    state.exporting = false;
                    cx.notify();
                });
                if let Some(feedback) = feedback {
                    copy_feedback(&state, feedback, window, cx);
                }
            }
        });
    });
    state.update(cx, |state, _| state.export = Some(task));
}

/// Selected byte range inside one cell, or `None` when the cell is outside the
/// selection.
fn local_range(
    range: Option<(CellPos, CellPos)>,
    row: usize,
    column: usize,
    len: usize,
) -> Option<Range<usize>> {
    let (start, end) = range?;
    let (first, last) = ((start.row, start.column), (end.row, end.column));
    if (row, column) < first || (row, column) > last {
        return None;
    }
    let from = if (row, column) == first {
        start.offset
    } else {
        0
    };
    let to = if (row, column) == last {
        end.offset
    } else {
        len
    };
    let from = from.min(len);
    let to = to.min(len).max(from);
    (from < to).then_some(from..to)
}

/// Slices a cell at layout-reported byte offsets, widening to character
/// boundaries so a mid-glyph offset never panics.
fn slice_text(text: &str, range: Range<usize>) -> &str {
    let mut start = range.start.min(text.len());
    let mut end = range.end.min(text.len());
    while start > 0 && !text.is_char_boundary(start) {
        start -= 1;
    }
    while end < text.len() && !text.is_char_boundary(end) {
        end += 1;
    }
    if end < start {
        end = start;
    }
    &text[start..end]
}

/// Per-table wiring shared by the text cells (ids, selection, highlight).
#[derive(Clone)]
struct Cells {
    selection: Option<Entity<Selection>>,
    registry: Option<Rc<RefCell<Vec<CellText>>>>,
    range: Option<(CellPos, CellPos)>,
    highlight: Hsla,
}

type Text<T> = Box<dyn Fn(&T, usize) -> SharedString>;
type Cell<T> = Box<dyn Fn(&T, usize) -> AnyElement>;
type Header = Box<dyn Fn() -> AnyElement>;
type RowBackground<T> = Box<dyn Fn(&T, usize) -> Option<Hsla>>;
type RowClick<T> = Rc<dyn Fn(&T, usize, &ClickEvent, &mut Window, &mut App)>;
type RowHeight<T> = Rc<dyn Fn(&T, usize) -> f32>;
type SpanMethod<T> = Rc<dyn Fn(&T, usize, usize) -> Option<CellSpan>>;

/// A native table-cell span. Values are clamped to at least one cell.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CellSpan {
    pub row_span: usize,
    pub col_span: usize,
}

impl CellSpan {
    pub fn new(row_span: usize, col_span: usize) -> Self {
        Self {
            row_span: row_span.max(1),
            col_span: col_span.max(1),
        }
    }
}

/// A pinned edge for a table column.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TableFixed {
    Left,
    Right,
}

/// One table column, like `el-table-column`.
///
/// Columns with `width` keep that size; columns with `min_width` share the
/// remaining space proportionally, as upstream does; columns with neither grow
/// equally. Cell content comes from `text` or, for custom content, `render`.
pub struct Column<T: 'static> {
    label: SharedString,
    width: Option<f32>,
    min_width: Option<f32>,
    fixed: Option<TableFixed>,
    align: TableAlign,
    header_align: Option<TableAlign>,
    text: Option<Text<T>>,
    render: Option<Cell<T>>,
    header: Option<Header>,
    sortable: Option<Sortable<T>>,
}

impl<T: 'static> Column<T> {
    /// Creates a column with the given header label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            width: None,
            min_width: None,
            fixed: None,
            align: TableAlign::Left,
            header_align: None,
            text: None,
            render: None,
            header: None,
            sortable: None,
        }
    }

    /// Sorts locally with a pure comparator, like Element Plus `sort-method`.
    /// `key` must be unique among sortable columns and independent of the label.
    /// Comparators must be fast and define a total order for the lifetime of a
    /// snapshot. Above 4,096 rows, local sort controls are disabled unless you
    /// use [`Table::from_shared_rows`]; the same snapshot should be reused until
    /// its data or comparison rules change. Sorting is stable in both directions.
    pub fn sortable(
        mut self,
        key: impl Into<SharedString>,
        compare: impl Fn(&T, &T) -> Ordering + 'static,
    ) -> Self {
        self.sortable = Some(Sortable {
            key: key.into(),
            compare: Some(Rc::new(compare)),
        });
        self
    }

    /// Requests sorting from the host instead of reordering rows locally.
    /// Use [`Table::sort`] for the active indicator and [`Table::onsortchange`]
    /// to receive requests. Keys use the same rules as [`Self::sortable`].
    pub fn sortable_custom(mut self, key: impl Into<SharedString>) -> Self {
        self.sortable = Some(Sortable {
            key: key.into(),
            compare: None,
        });
        self
    }

    /// Fixes the column width in logical pixels.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Pins this column to one table edge while the center columns scroll
    /// horizontally. A fixed column needs [`Self::width`]; fixed columns are
    /// grouped at their edge in declaration order. When any column is pinned,
    /// the row-selection column stays with the left pane and rows use their
    /// minimum height so all panes remain aligned.
    pub fn fixed(mut self, fixed: TableFixed) -> Self {
        self.fixed = Some(fixed);
        self
    }

    /// Pins this column to the left edge. See [`Self::fixed`].
    pub fn fixed_left(self) -> Self {
        self.fixed(TableFixed::Left)
    }

    /// Pins this column to the right edge. See [`Self::fixed`].
    pub fn fixed_right(self) -> Self {
        self.fixed(TableFixed::Right)
    }

    /// Sets the minimum width; leftover space is distributed proportionally.
    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = Some(min_width);
        self
    }

    /// Aligns this column's cells. Defaults to left.
    pub fn align(mut self, align: TableAlign) -> Self {
        self.align = align;
        self
    }

    /// Aligns this column's header; cells fall back to `align`.
    pub fn header_align(mut self, align: TableAlign) -> Self {
        self.header_align = Some(align);
        self
    }

    /// Renders the cell text. The default when neither `text` nor `render`
    /// is set is an empty cell.
    pub fn text(mut self, text: impl Fn(&T, usize) -> SharedString + 'static) -> Self {
        self.text = Some(Box::new(text));
        self
    }

    /// Renders custom cell content, replacing `text`.
    pub fn render(mut self, render: impl Fn(&T, usize) -> AnyElement + 'static) -> Self {
        self.render = Some(Box::new(render));
        self
    }

    /// Replaces the header label with custom content.
    pub fn header(mut self, header: impl Fn() -> AnyElement + 'static) -> Self {
        self.header = Some(Box::new(header));
        self
    }
}

/// An Element Plus table over typed rows.
///
/// Native differences: there is no DOM, so `span-method`, `row-class-name`,
/// and CSS class props become the `row_background` color hook; checkbox
/// selection, filtering, fixed columns, and server-side paging are supported.
/// A flat parent-key tree, lazy children, independent detail rows, and a
/// summary footer are available. `copyable` has
/// no upstream counterpart: it adds a top-right control that copies the table
/// as Markdown; the control is pointer- and keyboard-operable and stays fixed
/// while the header and body scroll horizontally at narrow widths.
/// `show-overflow-tooltip` is unnecessary because text cells clip
/// with an ellipsis by default.
#[derive(IntoElement)]
pub struct Table<T: 'static> {
    rows: Rc<Vec<T>>,
    shared: bool,
    columns: Vec<Column<T>>,
    virtualized: bool,
    copy_limit: usize,
    size: TableSize,
    stripe: bool,
    border: bool,
    show_header: bool,
    columns_resizable: bool,
    columns_reorderable: bool,
    height: Option<f32>,
    max_height: Option<f32>,
    outside_scrollbar: bool,
    scrollbar_always: bool,
    empty: Option<AnyElement>,
    row_background: Option<RowBackground<T>>,
    row_height: Option<RowHeight<T>>,
    span_method: Option<SpanMethod<T>>,
    onrowclick: Option<RowClick<T>>,
    onrowdblclick: Option<RowClick<T>>,
    onrowcontextmenu: Option<RowClick<T>>,
    row_key: Option<RowKey<T>>,
    default_sort: Option<TableSort>,
    controlled_sort: Option<Option<TableSort>>,
    onsortchange: Option<SortChange>,
    key: ElementId,
    selectable: bool,
    copyable: bool,
    row_selection: TableRowSelection,
    selected_rows: Option<Rc<Vec<ElementId>>>,
    on_selection_change: Option<SelectionChange>,
    on_current_change: Option<CurrentChange>,
    row_disabled: Option<RowDisabled<T>>,
    tree_parent: Option<TreeParent<T>>,
    tree_has_children: Option<TreeHasChildren<T>>,
    default_expand_all: bool,
    expanded_tree_rows: Option<Rc<Vec<ElementId>>>,
    on_tree_expand: Option<ExpandChange>,
    expand_row: Option<DetailRow<T>>,
    detail_height: Option<f32>,
    expanded_detail_rows: Option<Rc<Vec<ElementId>>>,
    on_row_expand: Option<ExpandChange>,
    summary: Option<SummaryRow<T>>,
}

/// Creates a table with the given rows, mirroring the other `el_*`
/// constructors.
#[track_caller]
pub fn el_table<T: 'static>(rows: impl IntoIterator<Item = T>) -> Table<T> {
    Table::new(rows)
}

impl<T: 'static> Table<T> {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    /// Creates a table with the given rows.
    ///
    /// The construction site doubles as the table's element key, so several
    /// tables created at the same source location should call [`Self::id`] to
    /// keep their hover and selection state apart.
    #[track_caller]
    pub fn new(rows: impl IntoIterator<Item = T>) -> Self {
        Self {
            rows: Rc::new(rows.into_iter().collect()),
            shared: false,
            columns: Vec::new(),
            virtualized: false,
            copy_limit: COPY_LIMIT,
            size: TableSize::Default,
            stripe: false,
            border: false,
            show_header: true,
            columns_resizable: false,
            columns_reorderable: false,
            height: None,
            max_height: None,
            outside_scrollbar: true,
            scrollbar_always: false,
            empty: None,
            row_background: None,
            row_height: None,
            span_method: None,
            onrowclick: None,
            onrowdblclick: None,
            onrowcontextmenu: None,
            row_key: None,
            default_sort: None,
            controlled_sort: None,
            onsortchange: None,
            key: ElementId::CodeLocation(*Location::caller()),
            selectable: true,
            copyable: false,
            row_selection: TableRowSelection::None,
            selected_rows: None,
            on_selection_change: None,
            on_current_change: None,
            row_disabled: None,
            tree_parent: None,
            tree_has_children: None,
            default_expand_all: false,
            expanded_tree_rows: None,
            on_tree_expand: None,
            expand_row: None,
            detail_height: None,
            expanded_detail_rows: None,
            on_row_expand: None,
            summary: None,
        }
    }

    /// Sets a stable element key; required when several tables are built at
    /// one call site or need distinct hover and selection state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.key = id.into();
        self
    }

    /// Allows dragging to select cell text and `Ctrl+C`/`Cmd+C` to copy it.
    /// Enabled by default; custom `render` cells are not selectable.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Adds a top-right Markdown action (off by default). Hover the table or
    /// Tab to the action, then activate with a click, Enter, or Space to copy
    /// or save. The action stays outside the horizontal scroll area at narrow
    /// widths. See [`Self::copy_limit`].
    pub fn copyable(mut self, copyable: bool) -> Self {
        self.copyable = copyable;
        self
    }

    /// Share an existing data snapshot without collecting or cloning its rows.
    #[track_caller]
    pub fn from_shared_rows(rows: Rc<Vec<T>>) -> Self {
        let mut table = Self::new(std::iter::empty());
        table.rows = rows;
        table.shared = true;
        table
    }

    /// A unique business key for each row, independent of its display index.
    /// Keeps row element identity and single-row text selections across reorders.
    /// Changing the table `id` still resets all interaction state.
    pub fn row_key<K: Into<ElementId>>(mut self, key: impl Fn(&T) -> K + 'static) -> Self {
        self.row_key = Some(Rc::new(move |row| key(row).into()));
        self
    }

    /// Initial sort in uncontrolled mode. Changes to this option after mount
    /// do not replace the user's choice.
    pub fn default_sort(mut self, sort: TableSort) -> Self {
        self.default_sort = Some(sort);
        self
    }

    /// Enables row selection: a leading checkbox column, click selection, and
    /// keyboard navigation. Supply [`Self::row_key`] so selection survives
    /// sorting and server-side paging.
    pub fn row_selection(mut self, mode: TableRowSelection) -> Self {
        self.row_selection = mode;
        self
    }

    /// Controls the selected row keys. When set, the host owns the set and
    /// updates it from [`Self::onselectionchange`].
    pub fn selected_rows(mut self, keys: impl IntoIterator<Item = ElementId>) -> Self {
        self.selected_rows = Some(Rc::new(keys.into_iter().collect()));
        self
    }

    /// Marks a row as not selectable; keyboard navigation skips it.
    pub fn row_disabled(mut self, predicate: impl Fn(&T) -> bool + 'static) -> Self {
        self.row_disabled = Some(Rc::new(predicate));
        self
    }

    /// Reports the selected keys in selection order after every change.
    pub fn onselectionchange(
        mut self,
        handler: impl Fn(&[ElementId], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(handler));
        self
    }

    /// Reports the current row key when pointer or keyboard navigation moves it.
    pub fn oncurrentchange(
        mut self,
        handler: impl Fn(Option<&ElementId>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_current_change = Some(Rc::new(handler));
        self
    }

    /// Controls the current sort. `None` means source order. Remote columns
    /// never reorder rows internally; pass the ordered results from the host.
    pub fn sort(mut self, sort: Option<TableSort>) -> Self {
        self.controlled_sort = Some(sort);
        self
    }

    /// Reports a header activation: ascending, descending, then `None`.
    /// In controlled mode the callback requests a change; the caller applies it.
    pub fn onsortchange(
        mut self,
        handler: impl Fn(Option<TableSort>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onsortchange = Some(Rc::new(handler));
        self
    }

    /// Use fixed-height virtual rows. Set `height` or `max_height` to choose
    /// the viewport; otherwise the body is capped at 320 logical pixels.
    /// Content taller than the row is clipped. Indexes passed to cell and
    /// row callbacks are display indexes, not original source indexes.
    pub fn virtualized(mut self, virtualized: bool) -> Self {
        self.virtualized = virtualized;
        self
    }

    /// Maximum UTF-8 Markdown clipboard payload in bytes (default 4 MiB).
    /// Zero always uses file export. Tables over 10,000 cells export directly
    /// without probing each cell; smaller tables also switch to export if the
    /// selected limit is exceeded. Text selection is independent of this option.
    pub fn copy_limit(mut self, bytes: usize) -> Self {
        self.copy_limit = bytes.min(COPY_LIMIT);
        self
    }

    pub fn column(mut self, column: Column<T>) -> Self {
        self.columns.push(column);
        self
    }

    pub fn size(mut self, size: TableSize) -> Self {
        self.size = size;
        self
    }

    /// Alternates row backgrounds, like `stripe`.
    pub fn stripe(mut self, stripe: bool) -> Self {
        self.stripe = stripe;
        self
    }

    /// Draws vertical cell borders, like `border`.
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    /// Enables per-table column width adjustment by dragging the header edge.
    /// The edge is also keyboard accessible with Left/Right. Merged-cell
    /// tables retain their declared widths.
    pub fn columns_resizable(mut self, enabled: bool) -> Self {
        self.columns_resizable = enabled;
        self
    }

    /// Enables reordering via a header grip or its Left/Right keys. Fixed
    /// columns stay in their pane; tree tables keep the first column in place.
    /// While dragging, a dashed outline follows the grabbed column, and only a
    /// release on another column in the same pane commits the move.
    /// Visual order does not change callback indices, selection, or export.
    pub fn columns_reorderable(mut self, enabled: bool) -> Self {
        self.columns_reorderable = enabled;
        self
    }

    pub fn show_header(mut self, show_header: bool) -> Self {
        self.show_header = show_header;
        self
    }

    /// Fixes the table height and keeps the header visible while the body
    /// scrolls, like `height`.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Caps the body height so the header stays visible while it scrolls,
    /// like `max-height`.
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = Some(max_height);
        self
    }

    /// Keeps vertical chrome in a right-edge gutter and horizontal chrome in a
    /// bottom row instead of overlaying the last column or row. This is the
    /// default so row text never sits under a scrollbar.
    pub fn outside_scrollbar(mut self, outside: bool) -> Self {
        self.outside_scrollbar = outside;
        self
    }

    /// Sets the text shown when there are no rows.
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = Some(
            div()
                .py(px(20.))
                .text_center()
                .child(text.into())
                .into_any_element(),
        );
        self
    }

    /// Replaces the empty state with custom content.
    pub fn empty(mut self, empty: impl IntoElement) -> Self {
        self.empty = Some(empty.into_any_element());
        self
    }

    /// Paints a status background for chosen rows, like `row-class-name`.
    pub fn row_background(
        mut self,
        row_background: impl Fn(&T, usize) -> Option<Hsla> + 'static,
    ) -> Self {
        self.row_background = Some(Box::new(row_background));
        self
    }

    /// Sets a logical minimum row height. Variable-height rows disable fixed
    /// row virtualization and fixed-column split panes so geometry stays aligned.
    pub fn row_height(mut self, height: impl Fn(&T, usize) -> f32 + 'static) -> Self {
        self.row_height = Some(Rc::new(height));
        self
    }

    /// Merges body cells. The callback receives the row, display row index,
    /// and column index; returning `None` leaves the cell unmerged. Covered
    /// cells are omitted. Row spans use the summed row heights and disable
    /// virtualization/fixed split panes.
    pub fn span_method(
        mut self,
        span: impl Fn(&T, usize, usize) -> Option<CellSpan> + 'static,
    ) -> Self {
        self.span_method = Some(Rc::new(span));
        self
    }

    /// Handles a pointer double-click without changing the single-click contract.
    pub fn onrowdblclick(
        mut self,
        handler: impl Fn(&T, usize, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onrowdblclick = Some(Rc::new(handler));
        self
    }

    /// Requests a host-owned context menu on secondary click or the menu key
    /// (Shift+F10). For a keyboard request `event.mouse_position()` is `None`.
    pub fn onrowcontextmenu(
        mut self,
        handler: impl Fn(&T, usize, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onrowcontextmenu = Some(Rc::new(handler));
        self
    }

    /// Handles a row click.
    pub fn onrowclick(
        mut self,
        handler: impl Fn(&T, usize, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onrowclick = Some(Rc::new(handler));
        self
    }

    /// Switches the table to a flat tree model: every row reports its parent's
    /// stable key and those keys must match [`Self::row_key`]. Rows whose
    /// parent is missing become roots, so filtered host slices remain usable.
    ///
    /// The tree rebuilds its visible depth-first order from the current row
    /// slice. Local sort controls are disabled in tree mode; pass a host-sorted
    /// slice and use [`Table::sort`] for a remote indicator. Fixed columns are
    /// not combined with tree mode, because their panes cannot share one
    /// variable-depth leading gutter.
    pub fn tree_parent(mut self, parent: impl Fn(&T) -> Option<ElementId> + 'static) -> Self {
        self.tree_parent = Some(Rc::new(parent));
        self
    }

    /// Marks a row as having children before they are present in the data.
    /// Use this for lazy loading: expand calls [`Self::on_tree_expand`], then
    /// append the loaded children to the table's row slice. The expand chevron
    /// remains visible while the children are still loading.
    pub fn tree_has_children(mut self, has_children: impl Fn(&T) -> bool + 'static) -> Self {
        self.tree_has_children = Some(Rc::new(has_children));
        self
    }

    /// Expands every row that has children on first render. Uncontrolled
    /// expansion state is then remembered by stable row key.
    pub fn default_expand_all(mut self, expand_all: bool) -> Self {
        self.default_expand_all = expand_all;
        self
    }

    /// Controls the expanded tree keys. In controlled mode the callback still
    /// reports the request and the caller must update this list.
    pub fn expanded_tree_rows(mut self, keys: impl IntoIterator<Item = ElementId>) -> Self {
        self.expanded_tree_rows = Some(Rc::new(keys.into_iter().collect()));
        self
    }

    /// Reports a tree chevron activation with the row key and requested state.
    /// The host can use it to load lazy children and then update the rows.
    pub fn on_tree_expand(
        mut self,
        handler: impl Fn(&ElementId, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_tree_expand = Some(Rc::new(handler));
        self
    }

    /// Adds an expand column. The returned content is rendered below the row,
    /// and the body switches to non-virtualized rows so detail heights can
    /// differ. Fixed columns can share the table when [`Self::detail_height`]
    /// makes every detail block uniform.
    pub fn expand_row(mut self, content: impl Fn(&T, usize) -> AnyElement + 'static) -> Self {
        self.expand_row = Some(Rc::new(content));
        self
    }

    /// Gives every detail row a fixed height. This lets fixed columns and
    /// detail rows share one scrollable table; the detail spans the full row
    /// under the pinned cells instead of leaving a blank fixed column.
    pub fn detail_height(mut self, height: f32) -> Self {
        self.detail_height = (height.is_finite() && height > 0.).then_some(height);
        self
    }

    /// Controls which detail rows are open. Uncontrolled detail state is
    /// remembered by stable row key.
    pub fn expanded_detail_rows(mut self, keys: impl IntoIterator<Item = ElementId>) -> Self {
        self.expanded_detail_rows = Some(Rc::new(keys.into_iter().collect()));
        self
    }

    /// Reports a detail-row chevron activation.
    pub fn on_row_expand(
        mut self,
        handler: impl Fn(&ElementId, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_row_expand = Some(Rc::new(handler));
        self
    }

    /// Adds a summary row below the body. The closure receives the visible
    /// column index and the complete source rows, and can return any element
    /// for that column. It is rendered once per table frame; fixed columns are
    /// not combined with it.
    pub fn summary(mut self, summary: impl Fn(usize, &[T]) -> AnyElement + 'static) -> Self {
        self.summary = Some(Rc::new(summary));
        self
    }
}

struct SortHeader<T> {
    state: Entity<SortState<T>>,
    active: Option<TableSort>,
    controlled: bool,
    change: Option<SortChange>,
    table_key: Arc<ElementId>,
    local_enabled: bool,
    pending: bool,
    applied: Option<TableSort>,
    locale: Locale,
}

fn sort_control<T: 'static>(
    column: &Column<T>,
    sortable: &Sortable<T>,
    header: &SortHeader<T>,
    theme: &Theme,
    content: Option<Div>,
    align: TableAlign,
) -> gpui::Stateful<Div> {
    let full = content.is_some();
    let key = sortable.key.clone();
    let active = header.active.as_ref().filter(|sort| sort.column == key);
    let order = header
        .applied
        .as_ref()
        .filter(|sort| sort.column == key)
        .map(|sort| sort.order);
    let messages = header.locale.table_messages();
    let blocked = sortable.compare.is_some() && !header.local_enabled;
    let status = if blocked {
        &messages.sort_needs_snapshot
    } else if active.is_some() && header.pending {
        &messages.sorting
    } else {
        match order {
            Some(TableSortOrder::Ascending) => &messages.sort_ascending,
            Some(TableSortOrder::Descending) => &messages.sort_descending,
            None => &messages.sort_none,
        }
    };
    let colors = theme.colors();
    let primary = colors.brand.to_rgb();
    let neutral = rgb(theme.disabled_text());
    let caret = |name, direction| {
        div()
            .h(px(7.))
            .flex()
            .items_center()
            .justify_center()
            .text_color(if order == Some(direction) {
                primary
            } else {
                neutral
            })
            .when(order.is_some_and(|order| order != direction), |el| {
                el.opacity(0.)
            })
            .child(crate::el_component_icon(name).size(10.))
    };
    let state = header.state.clone();
    let controlled = header.controlled;
    let displayed = header.active.clone();
    let change = header.change.clone();
    let id = ElementId::NamedChild(header.table_key.clone(), key.clone());
    let label = format!("{}: {status}", column.label);
    div()
        .id(id)
        .debug_selector({
            let key = key.clone();
            move || format!("table-sort-{key}")
        })
        .role(gpui::Role::Button)
        .aria_label(label.clone())
        .flex()
        .items_center()
        .min_w_0()
        .when(full, |el| el.size_full())
        .when(!full, |el| el.flex_none())
        .tooltip(move |_, cx| cx.new(|_| TableHint(label.clone().into())).into())
        .when(!blocked, |el| {
            el.focusable()
                .tab_stop(true)
                .focus_visible(move |style| {
                    style.shadow(vec![gpui::BoxShadow {
                        color: primary.into(),
                        offset: Point::default(),
                        blur_radius: px(0.),
                        spread_radius: px(2.),
                        inset: true,
                    }])
                })
                .on_click(move |event, window, cx| {
                    if !event.standard_click() {
                        return;
                    }
                    let current = if controlled {
                        displayed.as_ref()
                    } else {
                        state.read(cx).requested.as_ref()
                    };
                    let next = next_sort(&key, current);
                    if !controlled {
                        state.update(cx, |state, cx| {
                            state.requested = next.clone();
                            state.pending = None;
                            cx.notify();
                        });
                        window.refresh();
                    }
                    if let Some(change) = &change {
                        change(next, window, cx);
                    }
                    cx.stop_propagation();
                })
        })
        .when(full, |el| match align {
            TableAlign::Left => el.justify_start(),
            TableAlign::Center => el.justify_center(),
            TableAlign::Right => el.justify_end(),
        })
        .children(content)
        .child(
            div()
                .w(px(24.))
                .flex_none()
                .flex()
                .flex_col()
                .items_center()
                .child(caret("caret-top", TableSortOrder::Ascending))
                .child(caret("caret-bottom", TableSortOrder::Descending)),
        )
}

/// A native Element Plus selection checkbox. Disabled boxes lose their accent.
fn selection_box(
    id: ElementId,
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    theme: &Theme,
) -> impl IntoElement {
    let active = checked || indeterminate;
    let colors = theme.colors();
    let border = if disabled || !active {
        rgb(theme.border(false))
    } else {
        colors.brand.to_rgb()
    };
    let background = if disabled {
        rgb(theme.fill(crate::theme::Fill::Light))
    } else if active {
        colors.brand.to_rgb()
    } else {
        rgb(theme.background())
    };
    let mark: Hsla = if disabled {
        rgb(theme.disabled_text()).into()
    } else {
        colors.on_brand
    };
    div()
        .id(id)
        .flex_none()
        .w(px(14.))
        .h(px(14.))
        .rounded(px(theme.radii().small_control))
        .border_1()
        .border_color(border)
        .bg(background)
        .flex()
        .items_center()
        .justify_center()
        .role(gpui::Role::CheckBox)
        .aria_toggled(if indeterminate {
            gpui::Toggled::Mixed
        } else if checked {
            gpui::Toggled::True
        } else {
            gpui::Toggled::False
        })
        .when(indeterminate && !disabled, |el| {
            el.child(div().w(px(8.)).h(px(2.)).bg(mark))
        })
        .when(checked && !indeterminate, |el| {
            el.child(crate::el_component_icon("check").size(10.).color(mark))
        })
}

#[derive(Clone, PartialEq)]
struct ColumnSpec(SharedString, Option<f32>, Option<f32>, Option<TableFixed>);

#[derive(Default)]
struct ColumnLayout {
    schema: Vec<ColumnSpec>,
    widths: HashMap<usize, f32>,
    order: Vec<usize>,
    drag: Option<ColumnDrag>,
}

#[derive(Clone, Copy)]
enum ColumnDrag {
    Resize {
        index: usize,
        x: Pixels,
        width: f32,
        original: Option<f32>,
        direction: f32,
        min: f32,
        max: f32,
    },
    Reorder {
        index: usize,
        part: &'static str,
        /// Pointer x where the drag began, used for the movement threshold.
        start: Pixels,
        /// Pointer x of the latest captured move, used by the drag preview.
        current: Pixels,
        /// Width of the dragged column, so the preview matches that column.
        width: f32,
    },
}

type ColumnBounds = Rc<RefCell<HashMap<usize, ColumnGeometry>>>;

struct ColumnGeometry {
    part: &'static str,
    visible: Bounds<Pixels>,
    width: Pixels,
}

impl ColumnLayout {
    fn move_to(&mut self, source: usize, target: usize) {
        if source != target
            && let (Some(from), Some(to)) = (
                self.order.iter().position(|i| *i == source),
                self.order.iter().position(|i| *i == target),
            )
        {
            self.order.remove(from);
            self.order.insert(to, source);
        }
    }

    fn cancel(&mut self) -> bool {
        let drag = self.drag.take();
        if let Some(ColumnDrag::Resize {
            index, original, ..
        }) = drag
        {
            if let Some(width) = original {
                self.widths.insert(index, width);
            } else {
                self.widths.remove(&index);
            }
        }
        drag.is_some()
    }
}

#[derive(Clone)]
struct ColumnControls {
    layout: Entity<ColumnLayout>,
    bounds: ColumnBounds,
    resize: bool,
    reorder: bool,
    lock_first: bool,
    locale: Locale,
    owner: gpui::EntityId,
    /// One stable focus handle per column so a pointer press can focus the
    /// grip and keep Escape and the arrow keys on it.
    focuses: Rc<Vec<FocusHandle>>,
}

/// Space reserved in a header cell on the side that owns the resize/reorder
/// grips, so the grip never draws over the column label.
#[derive(Clone, Copy, Default)]
struct HeaderControlSpace {
    left: f32,
    right: f32,
}

/// Paints the dashed outline that follows a column while it is reordered.
/// It spans the header and the visible body, stays inside this table and the
/// window, and is drawn from the table's paint layer, so it never takes hits
/// away from headers, rows, or the drag grips.
fn paint_reorder_preview(
    bounds: Bounds<Pixels>,
    layout: &Entity<ColumnLayout>,
    columns: &ColumnBounds,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(ColumnDrag::Reorder {
        index,
        start,
        current,
        width,
        ..
    }) = layout.read(cx).drag
    else {
        return;
    };
    let delta = f32::from(current - start);
    if delta.abs() < 4. {
        return;
    }
    let (column_left, column_top) = {
        let columns = columns.borrow();
        let Some(geometry) = columns.get(&index) else {
            return;
        };
        (
            f32::from(geometry.visible.left()),
            f32::from(geometry.visible.top()),
        )
    };
    let table_left = f32::from(bounds.left());
    let table_top = f32::from(bounds.top());
    let table_width = f32::from(bounds.size.width);
    let table_height = f32::from(bounds.size.height);
    let width = width.min(table_width).max(0.);
    if width <= 0. || table_height <= 0. {
        return;
    }
    let left = (column_left - table_left + delta).clamp(0., (table_width - width).max(0.));
    let top = (column_top - table_top).clamp(0., table_height);
    let frame = Bounds::new(
        gpui::point(px(table_left + left), px(table_top + top)),
        gpui::size(px(width), px((table_height - top).max(0.))),
    );
    let visible = frame
        .intersect(&bounds)
        .intersect(&window.content_mask().bounds);
    if visible.size.width > px(0.) && visible.size.height > px(0.) {
        window.paint_quad(gpui::outline(visible, color, gpui::BorderStyle::Dashed));
    }
}

fn column_control(
    table: &ElementId,
    index: usize,
    part: &'static str,
    label: &SharedString,
    minimum: f32,
    controls: &ColumnControls,
    theme: &Theme,
) -> impl IntoElement {
    let focus = theme.colors().focus;
    let direction = if part == "right" { -1. } else { 1. };
    let mut root = div().absolute().inset_0().child(
        gpui::canvas(
            {
                let bounds = controls.bounds.clone();
                move |area, window, _| {
                    let visible = area.intersect(&window.content_mask().bounds);
                    if visible.size.width > px(0.) && visible.size.height > px(0.) {
                        bounds.borrow_mut().insert(
                            index,
                            ColumnGeometry {
                                part,
                                visible,
                                width: area.size.width,
                            },
                        );
                    }
                }
            },
            |_, _, _, _| {},
        )
        .size_full(),
    );
    for resize in [true, false] {
        if (resize && !controls.resize)
            || (!resize && (!controls.reorder || controls.lock_first && index == 0))
        {
            continue;
        }
        let labels = controls.locale.table_messages();
        let name = if resize {
            &labels.resize_column
        } else {
            &labels.move_column
        };
        let id = ElementId::NamedChild(
            Arc::new(table.clone()),
            format!("column-{resize}-{index}").into(),
        );
        let controls = controls.clone();
        let mouse = controls.clone();
        let grip_focus = controls.focuses.get(index).cloned();
        let grip = div()
            .id(id)
            .debug_selector(move || format!("table-column-{resize}-{index}"))
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(if resize { 8. } else { 16. }))
            .when(direction > 0., |el| {
                el.right(px(if resize { 0. } else { 8. }))
            })
            .when(direction < 0., |el| {
                el.left(px(if resize { 0. } else { 8. }))
            })
            .flex()
            .items_center()
            .justify_center()
            .role(if resize {
                gpui::Role::Splitter
            } else {
                gpui::Role::Button
            })
            .aria_label(format!("{name}: {label}"))
            .aria_keyshortcuts("ArrowLeft ArrowRight")
            .when_some(grip_focus, |el, focus| el.track_focus(&focus))
            .tab_stop(true)
            .when(resize, |el| {
                el.cursor(gpui::CursorStyle::ResizeLeftRight).child(
                    div()
                        .w(px(2.))
                        .h(px(12.))
                        .rounded_full()
                        .bg(theme.colors().text_secondary.opacity(0.35)),
                )
            })
            .when(!resize, |el| {
                el.cursor(gpui::CursorStyle::OpenHand)
                    .child(crate::el_component_icon("rank").size(12.))
            })
            .hover(move |style| style.bg(focus.opacity(0.15)))
            .focus_visible(move |style| style.bg(focus.opacity(0.25)))
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                let Some(actual_width) = mouse
                    .bounds
                    .borrow()
                    .get(&index)
                    .map(|geometry| geometry.width)
                else {
                    return;
                };
                let width = mouse
                    .layout
                    .read(cx)
                    .widths
                    .get(&index)
                    .copied()
                    .unwrap_or_else(|| f32::from(actual_width));
                let max = f32::from(window.viewport_size().width)
                    .max(width)
                    .max(minimum);
                mouse.layout.update(cx, |state, _| {
                    state.cancel();
                    state.drag = Some(if resize {
                        ColumnDrag::Resize {
                            index,
                            x: event.position.x,
                            width,
                            original: state.widths.get(&index).copied(),
                            direction,
                            min: minimum,
                            max,
                        }
                    } else {
                        ColumnDrag::Reorder {
                            index,
                            part,
                            start: event.position.x,
                            current: event.position.x,
                            width,
                        }
                    });
                });
                if let Some(focus) = mouse.focuses.get(index) {
                    window.focus(focus, cx);
                }
                cx.stop_propagation();
            })
            .on_key_down(move |event, window, cx| {
                let step = match event.keystroke.key.as_str() {
                    "left" => -1.,
                    "right" => 1.,
                    _ => return,
                };
                let bounds = controls.bounds.borrow();
                let Some(geometry) = bounds.get(&index) else {
                    return;
                };
                let max = f32::from(window.viewport_size().width).max(minimum);
                controls.layout.update(cx, |state, _| {
                    if resize {
                        let width = state
                            .widths
                            .get(&index)
                            .copied()
                            .unwrap_or_else(|| f32::from(geometry.width));
                        state.widths.insert(
                            index,
                            (width + step * direction * 8.).clamp(minimum, max.max(width)),
                        );
                    } else {
                        let group: Vec<_> = state
                            .order
                            .iter()
                            .copied()
                            .filter(|i| {
                                !(controls.lock_first && *i == 0)
                                    && bounds.get(i).is_some_and(|geometry| geometry.part == part)
                            })
                            .collect();
                        if let Some(position) = group.iter().position(|i| *i == index)
                            && let Some(target) = position
                                .checked_add_signed(step as isize)
                                .and_then(|at| group.get(at))
                        {
                            state.move_to(index, *target);
                        }
                    }
                });
                cx.notify(controls.owner);
                window.prevent_default();
                cx.stop_propagation();
                window.refresh();
            });
        root = root.child(grip);
    }
    root
}

#[derive(Clone, Copy)]
struct HeaderCellStyle<'a> {
    border: bool,
    size: TableSize,
    theme: &'a Theme,
    control_space: HeaderControlSpace,
}

fn header_cell<T: 'static>(
    table: &ElementId,
    column_index: usize,
    column: &Column<T>,
    style: HeaderCellStyle<'_>,
    sorting: Option<&SortHeader<T>>,
) -> gpui::Stateful<Div> {
    let HeaderCellStyle {
        border,
        size,
        theme,
        control_space,
    } = style;
    let line = rgb(theme.border_lighter());
    let align = column.header_align.unwrap_or(column.align);
    // Theme Chalk uses weight 600 in `--el-text-color-secondary`; native font
    // stacks often have no semibold face, so 600 snapped to the regular face
    // and the header read as plain, washed-out text. BOLD maps to the real bold
    // face and the regular text color keeps the header above body text.
    let inner = div()
        .flex_1()
        .min_w_0()
        .px(px(theme.spacing_tokens().default))
        .when(control_space.left > 0., |el| {
            el.pl(px(theme.spacing_tokens().default + control_space.left))
        })
        .when(control_space.right > 0., |el| {
            el.pr(px(theme.spacing_tokens().default + control_space.right))
        })
        .line_height(px(23.))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(rgb(theme.regular_text()));
    let sort = sorting.zip(column.sortable.as_ref());
    let inner: AnyElement = match (&column.header, sort) {
        (Some(header), Some((sorting, sortable))) => justified(
            align,
            inner
                .flex()
                .items_center()
                .child(div().min_w_0().child(header()))
                .child(sort_control(column, sortable, sorting, theme, None, align)),
        )
        .into_any_element(),
        (Some(header), None) => justified(
            align,
            inner
                .flex()
                .items_center()
                .child(div().min_w_0().child(header())),
        )
        .into_any_element(),
        (None, Some((sorting, sortable))) => inner
            .child(sort_control(
                column,
                sortable,
                sorting,
                theme,
                Some(div().min_w_0().truncate().child(column.label.clone())),
                align,
            ))
            .into_any_element(),
        (None, None) => {
            let label = div()
                .id(ElementId::NamedChild(
                    Arc::new(table.clone()),
                    format!("header-label-{column_index}").into(),
                ))
                .debug_selector(move || format!("table-header-label-{column_index}"))
                .flex_1()
                .min_w_0()
                .truncate()
                .child(column.label.clone());
            inner
                .child(match align {
                    TableAlign::Left => label,
                    TableAlign::Center => label.text_center(),
                    TableAlign::Right => label.text_right(),
                })
                .into_any_element()
        }
    };
    div()
        .id(ElementId::NamedChild(
            Arc::new(table.clone()),
            format!("header-{column_index}").into(),
        ))
        .debug_selector(move || format!("table-header-{column_index}"))
        .flex()
        .items_center()
        .min_w_0()
        .role(gpui::Role::ColumnHeader)
        .aria_label(column.label.clone())
        .aria_column_index(column_index)
        .when_some(column.width, |el, width| el.w(px(width)).flex_none())
        .when_some(column.min_width, |el, min| el.flex_1().min_w(px(min)))
        .when(column.width.is_none() && column.min_width.is_none(), |el| {
            el.flex_1()
        })
        .when(border, |el| el.border_r_1().border_color(line))
        .overflow_hidden()
        .py(px(size.vertical_padding()))
        .child(inner)
}

/// Shared geometry and colors for one table's cells.
struct CellStyle<'a> {
    border: bool,
    size: TableSize,
    theme: &'a Theme,
}

fn body_cell<T: 'static>(
    id: ElementId,
    column: &Column<T>,
    row: &T,
    index: usize,
    column_index: usize,
    style: &CellStyle<'_>,
    cells: &Cells,
) -> gpui::Stateful<Div> {
    let CellStyle {
        border,
        size,
        theme,
    } = *style;
    let line = rgb(theme.border_lighter());
    let inner = div()
        .flex_1()
        .min_w_0()
        .px(px(theme.spacing_tokens().default))
        .line_height(px(23.));
    let selectable = cells.selection.is_some();
    let inner = match (&column.render, &column.text) {
        (Some(render), _) => justified(
            column.align,
            inner
                .flex()
                .items_center()
                // Constrain custom content so it wraps inside the cell instead
                // of drawing over the next column.
                .child(div().min_w_0().child(render(row, index))),
        ),
        (None, Some(text)) => {
            let text = text(row, index);
            let highlights = local_range(cells.range, index, column_index, text.len())
                .map(|range| {
                    vec![(
                        range,
                        gpui::HighlightStyle {
                            background_color: Some(cells.highlight),
                            ..gpui::HighlightStyle::default()
                        },
                    )]
                })
                .unwrap_or_default();
            let styled = StyledText::new(text.clone()).with_highlights(highlights);
            let bounds = Rc::new(BoundsCell::new(None));
            if let Some(registry) = &cells.registry {
                registry.borrow_mut().push(CellText {
                    row: index,
                    column: column_index,
                    text,
                    layout: styled.layout().clone(),
                    bounds: bounds.clone(),
                });
            }
            aligned(
                column.align,
                inner
                    .child(styled)
                    .when(selectable, |el| el.relative())
                    .when(selectable, |el| {
                        el.child(
                            gpui::canvas(
                                move |painted, window, _| {
                                    bounds.set(
                                        painted.intersect(&window.content_mask().bounds).into(),
                                    );
                                },
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .inset_0(),
                        )
                    }),
            )
        }
        (None, None) => inner,
    };
    div()
        .id(id)
        .debug_selector(move || format!("table-cell-{index}-{column_index}"))
        .flex()
        .items_center()
        .min_w_0()
        .role(gpui::Role::Cell)
        .aria_row_index(index)
        .aria_column_index(column_index)
        .when_some(column.width, |el, width| el.w(px(width)).flex_none())
        .when_some(column.min_width, |el, min| el.flex_1().min_w(px(min)))
        .when(column.width.is_none() && column.min_width.is_none(), |el| {
            el.flex_1()
        })
        .when(border, |el| el.border_r_1().border_color(line))
        .overflow_hidden()
        .py(px(size.vertical_padding()))
        .child(inner)
}

/// Keeps vertical wheel deltas inside a table body while letting horizontal
/// deltas reach the center pane's shared horizontal scroll owner.
fn stop_table_vertical_scroll(event: &gpui::ScrollEvent, _: &mut Window, cx: &mut App) {
    let (x, y) = match event.delta {
        gpui::ScrollDelta::Pixels(delta) => (delta.x, delta.y),
        gpui::ScrollDelta::Lines(delta) => (px(delta.x * 20.), px(delta.y * 20.)),
    };
    if y.abs() >= x.abs() {
        cx.stop_propagation();
    }
}

#[derive(Clone, Copy, Debug)]
struct MergeInfo {
    hidden: bool,
    row_span: usize,
    col_span: usize,
}

impl Default for MergeInfo {
    fn default() -> Self {
        Self {
            hidden: false,
            row_span: 1,
            col_span: 1,
        }
    }
}

fn merge_layout<T: 'static>(
    rows: &Rows<T>,
    column_count: usize,
    span_method: Option<&SpanMethod<T>>,
) -> Vec<Vec<MergeInfo>> {
    let Some(span_method) = span_method else {
        return Vec::new();
    };
    let mut layout = vec![vec![MergeInfo::default(); column_count]; rows.len()];
    let covered = vec![vec![FlagCell::new(false); column_count]; rows.len()];
    let mut origins = vec![vec![None; column_count]; rows.len()];
    for (row_index, covered_row) in covered.iter().enumerate() {
        let Some(row) = rows.get(row_index) else {
            continue;
        };
        for (column_index, is_covered) in covered_row.iter().enumerate() {
            if is_covered.get() {
                continue;
            }
            let Some(span) = span_method(row, row_index, column_index) else {
                continue;
            };
            let row_span = span.row_span.max(1).min(rows.len() - row_index);
            let col_span = span.col_span.max(1).min(column_count - column_index);
            if let Some(origin) = origins
                .get_mut(row_index)
                .and_then(|row| row.get_mut(column_index))
            {
                *origin = Some(CellSpan::new(row_span, col_span));
            }
            for target_row in covered.iter().skip(row_index).take(row_span) {
                for target_column in target_row.iter().skip(column_index).take(col_span) {
                    target_column.set(true);
                }
            }
        }
    }
    for (row_index, (layout_row, covered_row)) in layout.iter_mut().zip(covered.iter()).enumerate()
    {
        for (column_index, (info, is_covered)) in
            layout_row.iter_mut().zip(covered_row.iter()).enumerate()
        {
            if let Some(Some(span)) = origins.get(row_index).and_then(|row| row.get(column_index)) {
                info.row_span = span.row_span;
                info.col_span = span.col_span;
            } else if is_covered.get() {
                info.hidden = true;
            }
        }
    }
    layout
}

impl<T: 'static> RenderOnce for Table<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Table {
            scrollbar_always,
            rows,
            shared,
            columns,
            size,
            stripe: striped,
            border: bordered,
            show_header,
            columns_resizable,
            columns_reorderable,
            height,
            max_height,
            outside_scrollbar,
            empty,
            row_background,
            row_height,
            span_method,
            onrowclick,
            onrowdblclick,
            onrowcontextmenu,
            row_key,
            default_sort,
            controlled_sort,
            onsortchange,
            key,
            selectable,
            copyable,
            virtualized,
            copy_limit,
            row_selection: row_mode,
            selected_rows,
            on_selection_change,
            on_current_change,
            row_disabled,
            tree_parent,
            tree_has_children,
            default_expand_all,
            expanded_tree_rows,
            on_tree_expand,
            expand_row,
            detail_height,
            expanded_detail_rows,
            on_row_expand,
            summary,
        } = self;
        let tree_on = tree_parent.is_some();
        let detail_on = expand_row.is_some();
        let summary_on = summary.is_some();
        let virtualized =
            virtualized && !detail_on && row_height.is_none() && span_method.is_none();
        let row_scope = Arc::new(ElementId::NamedChild(Arc::new(key.clone()), "rows".into()));
        let owner = window.current_view();
        let columns = Rc::new(columns);
        let split = columns
            .iter()
            .any(|column| column.fixed.is_some() && column.width.is_some())
            && !tree_on
            && (!detail_on || detail_height.is_some())
            && !summary_on
            && row_height.is_none()
            && span_method.is_none();
        let resize_columns = show_header && columns_resizable && span_method.is_none();
        let reorder_columns = show_header && columns_reorderable && span_method.is_none();
        let controls = (resize_columns || reorder_columns).then(|| {
            let layout = window.use_keyed_state(
                ElementId::NamedChild(Arc::new(key.clone()), "column-layout".into()),
                cx,
                |window, cx: &mut gpui::Context<ColumnLayout>| {
                    cx.observe_window_activation(window, move |state, window, cx| {
                        if !window.is_window_active() && state.cancel() {
                            App::notify(cx, owner);
                            window.refresh();
                        }
                    })
                    .detach();
                    ColumnLayout::default()
                },
            );
            let schema = columns
                .iter()
                .map(|c| ColumnSpec(c.label.clone(), c.width, c.min_width, c.fixed))
                .collect::<Vec<_>>();
            layout.update(cx, |state, _| {
                if state.schema != schema {
                    *state = ColumnLayout {
                        order: (0..schema.len()).collect(),
                        schema,
                        ..Default::default()
                    };
                }
                if !resize_columns {
                    state.widths.clear();
                }
                if !reorder_columns {
                    state.order.sort_unstable();
                }
            });
            let focuses = Rc::new(
                (0..columns.len())
                    .map(|index| {
                        window
                            .use_keyed_state(
                                ElementId::NamedChild(
                                    Arc::new(key.clone()),
                                    format!("column-focus-{index}").into(),
                                ),
                                cx,
                                |_, cx: &mut gpui::Context<FocusHandle>| cx.focus_handle(),
                            )
                            .read(cx)
                            .clone()
                    })
                    .collect::<Vec<_>>(),
            );
            ColumnControls {
                layout,
                bounds: Rc::default(),
                resize: resize_columns,
                reorder: reorder_columns,
                lock_first: tree_on,
                locale: Locale::current(cx),
                owner,
                focuses,
            }
        });
        let overrides = Rc::new(
            controls
                .as_ref()
                .map(|c| c.layout.read(cx).widths.clone())
                .unwrap_or_default(),
        );
        let all_indices: Vec<usize> = controls
            .as_ref()
            .map(|c| c.layout.read(cx).order.clone())
            .unwrap_or_else(|| (0..columns.len()).collect());
        let summary_indices = all_indices.clone();
        let left_indices: Vec<usize> = all_indices
            .iter()
            .copied()
            .filter(|index| {
                columns.get(*index).is_some_and(|column| {
                    column.fixed == Some(TableFixed::Left) && column.width.is_some()
                })
            })
            .collect();
        let right_indices: Vec<usize> = all_indices
            .iter()
            .copied()
            .filter(|index| {
                columns.get(*index).is_some_and(|column| {
                    column.fixed == Some(TableFixed::Right) && column.width.is_some()
                })
            })
            .collect();
        let center_indices: Vec<usize> = all_indices
            .iter()
            .copied()
            .filter(|index| !left_indices.contains(index) && !right_indices.contains(index))
            .collect();
        let selection_on_left = split && row_mode != TableRowSelection::None;
        let left_width = left_indices
            .iter()
            .filter_map(|index| {
                overrides
                    .get(index)
                    .copied()
                    .or_else(|| columns.get(*index).and_then(|column| column.width))
            })
            .sum::<f32>()
            + if detail_on { 40. } else { 0. }
            + if selection_on_left { 40. } else { 0. };
        let right_width = right_indices
            .iter()
            .filter_map(|index| {
                overrides
                    .get(index)
                    .copied()
                    .or_else(|| columns.get(*index).and_then(|column| column.width))
            })
            .sum::<f32>();
        let center_width = center_indices
            .iter()
            .filter_map(|index| {
                columns.get(*index).map(|c| {
                    overrides
                        .get(index)
                        .copied()
                        .or(c.width)
                        .or(c.min_width)
                        .unwrap_or(0.)
                })
            })
            .sum::<f32>();
        let split_row_height = 24. + size.vertical_padding() * 2.;
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let local_enabled = shared || rows.len() <= INLINE_SORT_LIMIT;
        let source_keys: Option<Vec<ElementId>> = tree_on.then(|| {
            (0..rows.len())
                .filter_map(|index| match &row_key {
                    Some(key) => rows.get(index).map(|row| key(row)),
                    None => Some(ElementId::NamedChild(
                        row_scope.clone(),
                        format!("row-{index}").into(),
                    )),
                })
                .collect()
        });
        let tree_state = tree_on.then(|| {
            window.use_keyed_state(
                ElementId::NamedChild(Arc::new(key.clone()), "tree-expansion".into()),
                cx,
                |_, _| ExpansionState::default(),
            )
        });
        let all_tree_parents = tree_on.then(|| {
            let keys = source_keys.as_deref().unwrap_or_default();
            let present: HashSet<&ElementId> = keys.iter().collect();
            let Some(parent) = tree_parent.as_deref() else {
                return HashSet::new();
            };
            rows.iter()
                .filter_map(parent)
                .filter(|parent| present.contains(parent))
                .collect::<HashSet<_>>()
        });
        if let (Some(state), Some(parents)) = (&tree_state, &all_tree_parents) {
            state.update(cx, |state, _| {
                if !state.initialized {
                    state.initialized = true;
                    if default_expand_all {
                        state.expanded = parents.clone();
                    }
                }
            });
        }
        let expanded_tree: HashSet<ElementId> = expanded_tree_rows
            .as_ref()
            .map(|keys| keys.iter().cloned().collect())
            .or_else(|| {
                tree_state
                    .as_ref()
                    .map(|state| state.read(cx).expanded.clone())
            })
            .unwrap_or_default();
        let tree_layout = tree_on.then(|| {
            let Some(parent) = tree_parent.as_deref() else {
                return TreeLayout::default();
            };
            tree_layout(
                &rows,
                source_keys.as_deref().unwrap_or_default(),
                parent,
                tree_has_children.as_deref(),
                &expanded_tree,
            )
        });
        let (rows, sorting) = if !tree_on && columns.iter().any(|column| column.sortable.is_some())
        {
            let state = window.use_keyed_state(
                ElementId::NamedChild(Arc::new(key.clone()), "sort-state".into()),
                cx,
                |_, _| SortState::new(default_sort),
            );
            let controlled = controlled_sort.is_some();
            let active = controlled_sort.unwrap_or_else(|| state.read(cx).requested.clone());
            let column = active.as_ref().and_then(|sort| {
                columns
                    .iter()
                    .filter_map(|column| column.sortable.as_ref())
                    .find(|column| column.key == sort.column)
            });
            let active = active
                .filter(|_| column.is_some_and(|column| column.compare.is_none() || local_enabled));
            let (rows, pending) = SortState::rows(
                &state,
                rows,
                active
                    .as_ref()
                    .zip(column.and_then(|column| column.compare.as_ref())),
                window,
                cx,
            );
            let applied = if pending {
                state
                    .read(cx)
                    .output
                    .as_ref()
                    .filter(|(_, result)| result.same_view(&rows))
                    .map(|(sort, _)| sort.clone())
            } else {
                active.clone()
            };
            (
                rows,
                Some(SortHeader {
                    state,
                    active,
                    controlled,
                    change: onsortchange,
                    applied,
                    table_key: Arc::new(ElementId::NamedChild(
                        Arc::new(key.clone()),
                        "sort-header".into(),
                    )),
                    local_enabled,
                    pending,
                    locale,
                }),
            )
        } else {
            (Rows::new(rows), None)
        };
        let rows = match &tree_layout {
            Some(layout) => rows.with_order(Rc::new(
                layout.rows.iter().map(|row| row.source_index).collect(),
            )),
            None => rows,
        };
        let tree_depths: Vec<usize> = tree_layout
            .as_ref()
            .map(|layout| layout.rows.iter().map(|row| row.depth).collect())
            .unwrap_or_default();
        let tree_children: Vec<bool> = tree_layout
            .as_ref()
            .map(|layout| layout.rows.iter().map(|row| row.has_children).collect())
            .unwrap_or_default();
        let tree_display_keys: Vec<ElementId> = tree_layout
            .as_ref()
            .map(|layout| {
                let keys = source_keys.as_deref().unwrap_or_default();
                layout
                    .rows
                    .iter()
                    .filter_map(|row| keys.get(row.source_index).cloned())
                    .collect()
            })
            .unwrap_or_default();
        let border = rgb(theme.border_lighter());
        // One step stronger than the web value so pointer feedback reads on
        // a white surface, close to KDE's row highlight.
        let hover = rgb(theme.fill(crate::theme::Fill::Base));
        let stripe = rgb(theme.fill(crate::theme::Fill::Lighter));
        let highlight: Hsla = theme
            .colors()
            .brand
            .opacity(if theme.dark { 0.4 } else { 0.25 });
        let selection = selectable.then(|| {
            window.use_keyed_state(
                ElementId::NamedChild(Arc::new(key.clone()), "selection".into()),
                cx,
                |_, cx| Selection::new(cx),
            )
        });
        let row_state =
            (row_mode != TableRowSelection::None || onrowcontextmenu.is_some()).then(|| {
                window.use_keyed_state(
                    ElementId::NamedChild(Arc::new(key.clone()), "row-selection".into()),
                    cx,
                    |_, cx| RowSelectionState::new(cx),
                )
            });
        if let (Some(state), Some(controlled)) = (&row_state, &selected_rows) {
            state.update(cx, |state, _| {
                state.set_selected(controlled.as_ref().clone());
            });
        }
        let (range, registry) = match selection.as_ref() {
            Some(selection) => selection.update(cx, |state, _| {
                state.reconcile(
                    &rows,
                    row_key.as_ref(),
                    sorting.as_ref().and_then(|sort| sort.applied.as_ref()),
                    shared,
                );
                // Layouts are rebuilt every frame; stale entries would map
                // pointer positions to cells that no longer exist.
                state.cells.borrow_mut().clear();
                (state.range(), Some(state.cells.clone()))
            }),
            None => (None, None),
        };
        let text_selection = selection.clone();
        let cells = Cells {
            selection: selection.clone(),
            registry,
            range,
            highlight,
        };
        let count = rows.len();
        let default_row_height = split_row_height;
        let row_heights: Rc<Vec<f32>> = Rc::new(
            (0..count)
                .map(|index| {
                    rows.get(index)
                        .and_then(|row| row_height.as_ref().map(|height| height(row, index)))
                        .filter(|height| height.is_finite() && *height > 0.)
                        .unwrap_or(default_row_height)
                })
                .collect(),
        );
        let merges = Rc::new(merge_layout(&rows, columns.len(), span_method.as_ref()));
        let data = rows.clone();
        let key_for_row = row_key.clone();
        let key_at: Rc<dyn Fn(usize) -> Option<ElementId>> = {
            let data = data.clone();
            let key_for_row = key_for_row.clone();
            let row_scope = row_scope.clone();
            Rc::new(move |index| {
                let row = data.get(index)?;
                Some(match &key_for_row {
                    Some(key) => ElementId::NamedChild(Arc::new(key(row)), "record".into()),
                    None => ElementId::NamedChild(row_scope.clone(), format!("row-{index}").into()),
                })
            })
        };
        let enabled_rows: Option<Vec<ElementId>> = row_disabled.as_ref().map(|disabled| {
            (0..count)
                .filter(|index| data.get(*index).is_some_and(|row| !disabled(row)))
                .filter_map(|index| key_at(index))
                .collect()
        });
        let enabled_total = enabled_rows.as_ref().map_or(count, Vec::len);
        let selected_count = row_state
            .as_ref()
            .map_or(0, |state| state.read(cx).selected.len());
        let all_selected = enabled_total > 0 && selected_count >= enabled_total;
        let some_selected = selected_count > 0 && !all_selected;
        let detail_state = detail_on.then(|| {
            window.use_keyed_state(
                ElementId::NamedChild(Arc::new(key.clone()), "detail-expansion".into()),
                cx,
                |_, _| ExpansionState::default(),
            )
        });
        let expanded_detail: HashSet<ElementId> = expanded_detail_rows
            .as_ref()
            .map(|keys| keys.iter().cloned().collect())
            .or_else(|| {
                detail_state
                    .as_ref()
                    .map(|state| state.read(cx).expanded.clone())
            })
            .unwrap_or_default();
        let mac_inactive = cfg!(target_os = "macos") && !window.is_window_active();
        let selected_bg = if mac_inactive {
            rgb(theme.fill(crate::theme::Fill::Base))
        } else {
            rgb(theme.tint(theme.colors().brand_u32(), 9))
        };
        let current_bg = rgb(theme.fill(crate::theme::Fill::Light));
        let build_header = |header_columns: &[usize],
                            include_selection: bool,
                            part: &'static str,
                            height: Option<f32>| {
            let mut row = div()
                .id(ElementId::NamedChild(
                    Arc::new(key.clone()),
                    format!("{part}-header-row").into(),
                ))
                .flex()
                .flex_none()
                .w_full()
                .role(gpui::Role::Row)
                .aria_row_index(0)
                .border_b_1()
                .border_color(border)
                .when_some(height, |el, height| el.h(px(height)));
            let detail_owner = if split && left_width > 0. {
                "left"
            } else {
                "center"
            };
            if detail_on && (part == detail_owner || part == "full") {
                row = row.child(div().w(px(40.)).h_full().flex_none());
            }
            if tree_on {
                row = row.child(div().w(px(24.)).h_full().flex_none());
            }
            if include_selection && let Some(state) = row_state.as_ref() {
                let click_state = state.clone();
                let click_handler = on_selection_change.clone();
                let click_keys = enabled_rows.clone();
                let click_data = data.clone();
                let click_disabled = row_disabled.clone();
                let click_key_at = key_at.clone();
                row = row.child(
                    div()
                        .id(ElementId::NamedChild(
                            Arc::new(key.clone()),
                            format!("{part}-select-all").into(),
                        ))
                        .debug_selector(move || {
                            if part == "full" {
                                "table-select-all".into()
                            } else {
                                format!("table-fixed-{part}-select-all")
                            }
                        })
                        .h_full()
                        .w(px(40.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(selection_box(
                            ElementId::NamedChild(
                                Arc::new(key.clone()),
                                format!("{part}-select-all-box").into(),
                            ),
                            all_selected,
                            some_selected,
                            false,
                            &theme,
                        ))
                        .on_click(move |_, window, cx| {
                            let keys = if let Some(keys) = &click_keys {
                                keys.clone()
                            } else {
                                (0..click_data.len())
                                    .filter(|index| {
                                        click_disabled.as_ref().is_none_or(|disabled| {
                                            click_data.get(*index).is_some_and(|row| !disabled(row))
                                        })
                                    })
                                    .filter_map(|index| click_key_at(index))
                                    .collect()
                            };
                            let next = if all_selected { Vec::new() } else { keys };
                            click_state.update(cx, |state, cx| {
                                state.selected = next;
                                cx.notify();
                            });
                            if let Some(handler) = &click_handler {
                                let selected = click_state.read(cx).selected.clone();
                                handler(&selected, window, cx);
                            }
                            cx.stop_propagation();
                            window.refresh();
                        }),
                );
            }
            row.children(header_columns.iter().filter_map(|column_index| {
                let column = columns.get(*column_index)?;
                let grip_space = controls.as_ref().map_or(0., |controls| {
                    if controls.reorder && !(controls.lock_first && *column_index == 0) {
                        // Resize (8) and reorder (16) grips share the edge.
                        24.
                    } else if controls.resize {
                        8.
                    } else {
                        0.
                    }
                });
                let control_space = if part == "right" {
                    HeaderControlSpace {
                        left: grip_space,
                        right: 0.,
                    }
                } else {
                    HeaderControlSpace {
                        left: 0.,
                        right: grip_space,
                    }
                };
                Some(
                    header_cell(
                        &key,
                        *column_index,
                        column,
                        HeaderCellStyle {
                            border: bordered,
                            size,
                            theme: &theme,
                            control_space,
                        },
                        sorting.as_ref(),
                    )
                    .when_some(overrides.get(column_index), |el, width| {
                        el.w(px(*width)).min_w_0().flex_none()
                    })
                    .when_some(controls.as_ref(), |el, controls| {
                        el.relative().child(column_control(
                            &key,
                            *column_index,
                            part,
                            &column.label,
                            column.min_width.unwrap_or(48.).max(48.),
                            controls,
                            &theme,
                        ))
                    }),
                )
            }))
        };
        let has_row_selection = row_mode != TableRowSelection::None;
        // Narrow hosts must be able to reach every column without scrolling
        // the page (which would carry the copy control out of view). The
        // shared header and body scroll horizontally inside this minimum.
        let full_min_width = all_indices
            .iter()
            .filter_map(|index| {
                columns.get(*index).map(|column| {
                    overrides
                        .get(index)
                        .copied()
                        .or(column.width)
                        .or(column.min_width)
                        .unwrap_or(0.)
                })
            })
            .sum::<f32>()
            + tree_layout.as_ref().map_or(0., |layout| {
                layout.rows.iter().map(|row| row.depth).max().unwrap_or(0) as f32 * 16.
            })
            + if detail_on { 40. } else { 0. }
            + if tree_on { 24. } else { 0. }
            + if has_row_selection { 40. } else { 0. };
        let header = (show_header && !split)
            .then(|| build_header(&all_indices, has_row_selection, "full", None));
        let row_theme = theme.clone();
        let row_state_cell = row_state.clone();
        let selected_snapshot = Rc::new(
            row_state
                .as_ref()
                .map(|state| state.read(cx).selected.clone())
                .unwrap_or_default(),
        );
        let current_snapshot = row_state
            .as_ref()
            .and_then(|state| state.read(cx).current.clone());
        let split_hover = split.then(|| {
            window.use_keyed_state(
                ElementId::NamedChild(Arc::new(key.clone()), "fixed-hover".into()),
                cx,
                |_, _| None::<(usize, &'static str)>,
            )
        });
        let hovered_row = split_hover.as_ref().and_then(|state| *state.read(cx));
        let row_selection_handler = on_selection_change.clone();
        let row_current_handler = on_current_change.clone();
        let row_click_handler = onrowclick.clone();
        let body_row_height = (virtualized || split).then_some(split_row_height);
        let variable_row_height = row_height.is_some();
        let build_row = {
            let row_data = data.clone();
            let row_disabled_filter = row_disabled.clone();
            let row_key_at = key_at.clone();
            let row_columns = columns.clone();
            let overrides = overrides.clone();
            let selected_snapshot = selected_snapshot.clone();
            let current_snapshot = current_snapshot.clone();
            let row_state_cell = row_state_cell.clone();
            let row_selection_handler = row_selection_handler.clone();
            let row_current_handler = row_current_handler.clone();
            let row_click_handler = row_click_handler.clone();
            let row_double_click_handler = onrowdblclick.clone();
            let row_context_handler = onrowcontextmenu.clone();
            let row_text_selection = text_selection.clone();
            let split_hover = split_hover.clone();
            let row_theme = row_theme.clone();
            let row_heights = row_heights.clone();
            let merges = merges.clone();
            let tree_state_cell = tree_state.clone();
            let tree_controlled = expanded_tree_rows.is_some();
            let tree_expanded = expanded_tree.clone();
            let tree_depths = Rc::new(tree_depths.clone());
            let tree_children = Rc::new(tree_children.clone());
            let tree_display_keys = Rc::new(tree_display_keys.clone());
            let tree_expand_handler = on_tree_expand.clone();
            let detail_state_cell = detail_state.clone();
            let detail_controlled = expanded_detail_rows.is_some();
            let detail_expanded = expanded_detail.clone();
            let detail_render = expand_row.clone();
            let row_expand_handler = on_row_expand.clone();
            let external_detail = split && detail_on && detail_height.is_some();
            Rc::new(
                move |index: usize,
                      visible_columns: &[usize],
                      include_selection: bool,
                      part: &'static str,
                      row_height: Option<f32>|
                      -> Option<AnyElement> {
                    let row = row_data.get(index)?;
                    let row_height = if variable_row_height {
                        row_heights.get(index).copied()
                    } else {
                        row_height
                    };
                    let row_disabled_row = row_disabled_filter
                        .as_ref()
                        .is_some_and(|disabled| disabled(row));
                    let status = row_background.as_ref().and_then(|paint| paint(row, index));
                    let is_striped = striped && index % 2 == 1;
                    let row_id = row_key_at(index)?;
                    let is_selected = selected_snapshot.iter().any(|key| key == &row_id);
                    let is_current = current_snapshot.as_ref() == Some(&row_id);
                    // GPUI applies hover styles through hitboxes, which need an id.
                    let row_base = div()
                        .id(ElementId::NamedChild(
                            Arc::new(row_id.clone()),
                            format!("{part}-row").into(),
                        ))
                        .debug_selector(move || {
                            if part == "full" {
                                format!("table-row-{index}")
                            } else {
                                format!("table-fixed-{part}-row-{index}")
                            }
                        })
                        .flex()
                        .w_full()
                        .flex_none()
                        .role(gpui::Role::Row)
                        .aria_row_index(index + usize::from(show_header))
                        .border_b_1()
                        .border_color(border)
                        .when(is_selected, |el| el.bg(selected_bg))
                        .when(is_current && !is_selected, |el| el.bg(current_bg))
                        .when_some(status, |el, color| el.bg(color))
                        .when(is_striped && status.is_none() && !is_selected, |el| {
                            el.bg(stripe)
                        });
                    let style = CellStyle {
                        border: bordered,
                        size,
                        theme: &row_theme,
                    };
                    let mut row_base = row_base
                        .when_some(row_height, |el, height| el.h(px(height)).overflow_hidden());
                    let detail_owner = if split && left_width > 0. {
                        "left"
                    } else {
                        "center"
                    };
                    if detail_on && (part == detail_owner || part == "full") {
                        let expanded = detail_expanded.contains(&row_id);
                        let click_state = detail_state_cell.clone();
                        let click_key = row_id.clone();
                        let click_handler = row_expand_handler.clone();
                        // One action serves pointer and keyboard, with its own
                        // name and expanded state for assistive technology.
                        let action: DisclosureAction = Rc::new(move |window, cx| {
                            let next = !expanded;
                            if !detail_controlled && let Some(state) = &click_state {
                                state.update(cx, |state, cx| {
                                    if next {
                                        state.expanded.insert(click_key.clone());
                                    } else {
                                        state.expanded.remove(&click_key);
                                    }
                                    cx.notify();
                                });
                            }
                            if let Some(handler) = &click_handler {
                                handler(&click_key, next, window, cx);
                            }
                            cx.stop_propagation();
                            cx.notify(owner);
                            window.refresh();
                        });
                        let click_action = action.clone();
                        let focus_color = row_theme.colors().focus;
                        row_base = row_base.child(
                            div()
                                .id(ElementId::NamedChild(
                                    Arc::new(row_id.clone()),
                                    format!("{part}-detail-toggle").into(),
                                ))
                                .debug_selector(move || format!("table-row-expand-{index}"))
                                .w(px(40.))
                                .h_full()
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .role(gpui::Role::Button)
                                .aria_label(locale.table_messages().row_details.clone())
                                .aria_expanded(expanded)
                                .focusable()
                                .tab_stop(true)
                                .cursor(gpui::CursorStyle::Arrow)
                                .focus_visible(move |style| {
                                    style.shadow(vec![gpui::BoxShadow {
                                        color: focus_color,
                                        offset: gpui::point(px(0.), px(0.)),
                                        blur_radius: px(0.),
                                        spread_radius: px(1.),
                                        inset: false,
                                    }])
                                })
                                .child(crate::el_component_icon("caret-right").size(12.).rotate(
                                    if expanded {
                                        std::f32::consts::FRAC_PI_2
                                    } else {
                                        0.
                                    },
                                ))
                                .on_click(move |_, window, cx| click_action(window, cx))
                                .on_key_down(move |event, window, cx| {
                                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                        action(window, cx);
                                        window.prevent_default();
                                        cx.stop_propagation();
                                    }
                                }),
                        );
                    }
                    if tree_on {
                        let has_children = tree_children.get(index).copied().unwrap_or(false);
                        let tree_key = tree_display_keys
                            .get(index)
                            .cloned()
                            .unwrap_or_else(|| row_id.clone());
                        let expanded = tree_expanded.contains(&tree_key);
                        if has_children {
                            let click_state = tree_state_cell.clone();
                            let click_key = tree_key.clone();
                            let click_handler = tree_expand_handler.clone();
                            let action: DisclosureAction = Rc::new(move |window, cx| {
                                let next = !expanded;
                                if !tree_controlled && let Some(state) = &click_state {
                                    state.update(cx, |state, cx| {
                                        if next {
                                            state.expanded.insert(click_key.clone());
                                        } else {
                                            state.expanded.remove(&click_key);
                                        }
                                        cx.notify();
                                    });
                                }
                                if let Some(handler) = &click_handler {
                                    handler(&click_key, next, window, cx);
                                }
                                cx.stop_propagation();
                                cx.notify(owner);
                                window.refresh();
                            });
                            let click_action = action.clone();
                            let focus_color = row_theme.colors().focus;
                            row_base = row_base.child(
                                div()
                                    .id(ElementId::NamedChild(
                                        Arc::new(row_id.clone()),
                                        format!("{part}-tree-toggle").into(),
                                    ))
                                    .debug_selector(move || format!("table-tree-toggle-{index}"))
                                    .w(px(24.))
                                    .h_full()
                                    .flex_none()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .role(gpui::Role::Button)
                                    .aria_label(locale.table_messages().child_rows.clone())
                                    .aria_expanded(expanded)
                                    .focusable()
                                    .tab_stop(true)
                                    .focus_visible(move |style| {
                                        style.shadow(vec![gpui::BoxShadow {
                                            color: focus_color,
                                            offset: gpui::point(px(0.), px(0.)),
                                            blur_radius: px(0.),
                                            spread_radius: px(1.),
                                            inset: false,
                                        }])
                                    })
                                    .child(
                                        crate::el_component_icon("caret-right").size(12.).rotate(
                                            if expanded {
                                                std::f32::consts::FRAC_PI_2
                                            } else {
                                                0.
                                            },
                                        ),
                                    )
                                    .on_click(move |_, window, cx| click_action(window, cx))
                                    .on_key_down(move |event, window, cx| {
                                        if matches!(event.keystroke.key.as_str(), "enter" | "space")
                                        {
                                            action(window, cx);
                                            window.prevent_default();
                                            cx.stop_propagation();
                                        }
                                    }),
                            );
                        } else {
                            row_base = row_base.child(div().w(px(24.)).h_full().flex_none());
                        }
                    }
                    if include_selection && let Some(state) = row_state_cell.as_ref() {
                        let click_state = state.clone();
                        let click_handler = row_selection_handler.clone();
                        let click_current = row_current_handler.clone();
                        let click_id = row_id.clone();
                        let click_mode = row_mode;
                        row_base = row_base.child(
                            div()
                                .id(ElementId::NamedChild(
                                    Arc::new(row_id.clone()),
                                    format!("{part}-select").into(),
                                ))
                                .debug_selector(move || {
                                    if part == "full" {
                                        format!("table-row-check-{index}")
                                    } else {
                                        format!("table-fixed-{part}-row-check-{index}")
                                    }
                                })
                                .w(px(40.))
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(selection_box(
                                    ElementId::NamedChild(
                                        Arc::new(row_id.clone()),
                                        format!("{part}-select-box").into(),
                                    ),
                                    is_selected,
                                    false,
                                    row_disabled_row,
                                    &row_theme,
                                ))
                                .when(!row_disabled_row, |el| {
                                    el.on_click(move |_, window, cx| {
                                        let changed = click_state.update(cx, |state, cx| {
                                            state.current = Some(click_id.clone());
                                            let changed =
                                                state.select(click_id.clone(), click_mode);
                                            cx.notify();
                                            changed
                                        });
                                        if changed && let Some(handler) = &click_handler {
                                            let selected = click_state.read(cx).selected.clone();
                                            handler(&selected, window, cx);
                                        }
                                        if let Some(handler) = &click_current {
                                            handler(Some(&click_id), window, cx);
                                        }
                                        cx.stop_propagation();
                                        window.refresh();
                                    })
                                }),
                        );
                    }
                    row_base =
                        row_base.children(visible_columns.iter().filter_map(|column_index| {
                            let column = row_columns.get(*column_index)?;
                            let merge = merges
                                .get(index)
                                .and_then(|row| row.get(*column_index))
                                .copied()
                                .unwrap_or_default();
                            if merge.hidden {
                                return None;
                            }
                            let cell_id = ElementId::NamedChild(
                                Arc::new(row_id.clone()),
                                format!("{part}-cell-{column_index}").into(),
                            );
                            let mut cell = body_cell(
                                cell_id,
                                column,
                                row,
                                index,
                                *column_index,
                                &style,
                                &cells,
                            );
                            if let Some(width) = overrides.get(column_index) {
                                cell = cell.w(px(*width)).min_w_0().flex_none();
                            }
                            if merge.col_span > 1 {
                                if let Some(width) = column.width {
                                    cell = cell.w(px(width * merge.col_span as f32)).flex_none();
                                } else if let Some(min_width) = column.min_width {
                                    cell = cell.min_w(px(min_width * merge.col_span as f32));
                                }
                            }
                            if merge.row_span > 1 {
                                let height = row_heights
                                    .iter()
                                    .skip(index)
                                    .take(merge.row_span)
                                    .sum::<f32>();
                                cell = cell.h(px(height));
                            }
                            Some(cell.when(tree_on && *column_index == 0, |el| {
                                let depth = tree_depths.get(index).copied().unwrap_or(0);
                                el.pl(px(depth as f32 * 16.))
                            }))
                        }));
                    let is_hovered = hovered_row.is_some_and(|(row, _)| row == index);
                    let row_base = row_base
                        .when(is_hovered, |el| el.bg(hover))
                        .when_some(split_hover.clone(), |el, state| {
                            el.on_hover(move |hovered, _, cx| {
                                state.update(cx, |current, cx| {
                                    let next = if *hovered {
                                        Some((index, part))
                                    } else if *current == Some((index, part)) {
                                        None
                                    } else {
                                        *current
                                    };
                                    if *current != next {
                                        *current = next;
                                        cx.notify();
                                    }
                                });
                            })
                        })
                        .when(split_hover.is_none(), |el| {
                            el.hover(move |style| style.bg(hover))
                        });
                    let row_base =
                        row_base.when_some(row_context_handler.clone(), |el, handler| {
                            let rows = row_data.clone();
                            el.on_aux_click(move |event, window, cx| {
                                if event.is_secondary()
                                    && !row_disabled_row
                                    && let Some(row) = rows.get(index)
                                {
                                    handler(row, index, event, window, cx);
                                    cx.stop_propagation();
                                }
                            })
                        });
                    let row_el: AnyElement = if has_row_selection
                        || row_click_handler.is_some()
                        || row_double_click_handler.is_some()
                    {
                        let click_state = row_state_cell.clone();
                        let click_handler = row_selection_handler.clone();
                        let click_current = row_current_handler.clone();
                        let click_id = row_id.clone();
                        let click_mode = row_mode;
                        let click_rows = row_data.clone();
                        let click_row = index;
                        let text = row_text_selection.clone();
                        let onrow = row_click_handler.clone();
                        let ondouble = row_double_click_handler.clone();
                        row_base
                            .on_click(move |event, window, cx| {
                                // A drag that selected text owns the gesture, so the
                                // row does not also activate.
                                if text
                                    .as_ref()
                                    .is_some_and(|selection| selection.read(cx).dragged)
                                {
                                    return;
                                }
                                if !row_disabled_row && let Some(state) = &click_state {
                                    let (changed, moved) = state.update(cx, |state, cx| {
                                        let moved = state.current.as_ref() != Some(&click_id);
                                        state.current = Some(click_id.clone());
                                        let changed = state.select(click_id.clone(), click_mode);
                                        cx.notify();
                                        (changed, moved)
                                    });
                                    if changed && let Some(handler) = &click_handler {
                                        let selected = state.read(cx).selected.clone();
                                        handler(&selected, window, cx);
                                    }
                                    if moved && let Some(handler) = &click_current {
                                        handler(Some(&click_id), window, cx);
                                    }
                                }
                                // Rows can change between render and click; a
                                // vanished row has nothing left to activate.
                                if !row_disabled_row && let Some(row) = click_rows.get(click_row) {
                                    if let Some(handler) = &onrow {
                                        handler(row, click_row, event, window, cx);
                                    }
                                    if let Some(handler) = &ondouble
                                        && matches!(event, ClickEvent::Mouse(_))
                                        && event.standard_click()
                                        && event.click_count() == 2
                                    {
                                        handler(row, click_row, event, window, cx);
                                    }
                                }
                                cx.stop_propagation();
                            })
                            .into_any_element()
                    } else {
                        row_base.into_any_element()
                    };
                    let row_el = if detail_on
                        && !external_detail
                        && detail_expanded.contains(&row_id)
                        && let Some(render) = &detail_render
                    {
                        let content_part = if split { "center" } else { "full" };
                        let detail = div()
                            .id(ElementId::NamedChild(
                                Arc::new(row_id.clone()),
                                format!("{part}-detail").into(),
                            ))
                            .debug_selector(move || format!("table-row-detail-{index}"))
                            .w_full()
                            .border_b_1()
                            .border_color(border)
                            .when_some(detail_height, |el, height| {
                                el.h(px(height)).overflow_hidden().p(px(12.))
                            })
                            .when(detail_height.is_none(), |el| {
                                let leading = 40.
                                    + if tree_on { 24. } else { 0. }
                                    + if include_selection { 40. } else { 0. };
                                el.p(px(12.)).pl(px(leading))
                            });
                        let detail = if part == content_part {
                            detail.child(render(row, index))
                        } else {
                            detail
                        };
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .child(row_el)
                            .child(detail)
                            .into_any_element()
                    } else {
                        row_el
                    };
                    Some(row_el)
                },
            )
        };
        let empty = Rc::new(RefCell::new(empty));
        let empty_body = |part: &str| -> AnyElement {
            if part != "center" && part != "full" {
                return div().into_any_element();
            }
            let custom = empty.borrow_mut().take();
            custom.unwrap_or_else(|| {
                div()
                    .py(px(20.))
                    .text_center()
                    .text_color(rgb(theme.secondary_text()))
                    .child(locale.table_messages().empty.as_str())
                    .into_any_element()
            })
        };
        let make_static_body = |part: &'static str,
                                visible_columns: &[usize],
                                include_selection: bool,
                                handle: &ScrollHandle,
                                show_scrollbar: bool|
         -> AnyElement {
            let columns = visible_columns.to_vec();
            let build = build_row.clone();
            let row_heights = row_heights.clone();
            let body_id =
                ElementId::NamedChild(Arc::new(key.clone()), format!("{part}-body").into());
            let body = div().flex().flex_col().w_full();
            let body = if count == 0 {
                body.child(empty_body(part))
            } else {
                body.children((0..count).filter_map(move |index| {
                    let height = if variable_row_height {
                        row_heights.get(index).copied()
                    } else {
                        body_row_height
                    };
                    build(index, &columns, include_selection, part, height)
                }))
            };
            let body = match (height, max_height) {
                (Some(_), _) => body.flex_1().min_h_0(),
                (_, Some(max)) => body.max_h(px(max)).min_h_0(),
                _ => body,
            };
            if height.is_some() || max_height.is_some() {
                let viewport = body
                    .id(body_id.clone())
                    .overflow_y_scroll()
                    .restrict_scroll_to_axis()
                    .track_scroll(handle)
                    .scrollbar_width(px(0.))
                    .on_scroll(stop_table_vertical_scroll);
                let frame = div()
                    .relative()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .when(height.is_some(), |el| el.flex_1());
                if show_scrollbar && outside_scrollbar {
                    frame
                        .child(
                            div()
                                .pr(px(OUTSIDE_SCROLLBAR_GUTTER))
                                .min_h_0()
                                .flex()
                                .flex_col()
                                .when(height.is_some(), |el| el.flex_1())
                                .child(viewport),
                        )
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .right_0()
                                .w(px(OUTSIDE_SCROLLBAR_GUTTER))
                                .child(
                                    crate::el_scrollbar()
                                        .id((body_id, "chrome"))
                                        .always(scrollbar_always)
                                        .overlay(handle.clone()),
                                ),
                        )
                        .into_any_element()
                } else {
                    frame
                        .child(viewport)
                        .when(show_scrollbar, |el| {
                            el.child(
                                crate::el_scrollbar()
                                    .id((body_id, "chrome"))
                                    .always(scrollbar_always)
                                    .overlay(handle.clone()),
                            )
                        })
                        .into_any_element()
                }
            } else {
                body.into_any_element()
            }
        };
        let make_virtual_body = |part: &'static str,
                                 visible_columns: &[usize],
                                 include_selection: bool,
                                 handle: &UniformListScrollHandle,
                                 show_scrollbar: bool|
         -> AnyElement {
            let columns = visible_columns.to_vec();
            let build = build_row.clone();
            let body_id =
                ElementId::NamedChild(Arc::new(key.clone()), format!("{part}-body").into());
            let viewport = gpui::uniform_list(body_id.clone(), count, move |range, _, _| {
                range
                    .filter_map(|index| {
                        build(index, &columns, include_selection, part, body_row_height)
                    })
                    .collect()
            })
            .track_scroll(handle)
            .w_full()
            .min_h_0()
            .when(height.is_some(), |el| el.flex_1())
            .when(height.is_none(), |el| {
                el.h(px(
                    (count as f32 * split_row_height).min(max_height.unwrap_or(320.))
                ))
            })
            .scrollbar_width(px(0.))
            .on_scroll(stop_table_vertical_scroll);
            let frame = div()
                .relative()
                .w_full()
                .min_h_0()
                .flex()
                .flex_col()
                .when(height.is_some(), |el| el.flex_1());
            if show_scrollbar && outside_scrollbar {
                frame
                    .child(
                        div()
                            .pr(px(OUTSIDE_SCROLLBAR_GUTTER))
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .when(height.is_some(), |el| el.flex_1())
                            .child(viewport),
                    )
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .right_0()
                            .w(px(OUTSIDE_SCROLLBAR_GUTTER))
                            .child(
                                crate::el_scrollbar()
                                    .id((body_id, "chrome"))
                                    .always(scrollbar_always)
                                    .overlay(handle.0.borrow().base_handle.clone()),
                            ),
                    )
                    .into_any_element()
            } else {
                frame
                    .child(viewport)
                    .when(show_scrollbar, |el| {
                        el.child(
                            crate::el_scrollbar()
                                .id((body_id, "chrome"))
                                .always(scrollbar_always)
                                .overlay(handle.0.borrow().base_handle.clone()),
                        )
                    })
                    .into_any_element()
            }
        };
        let static_scroll = window
            .use_keyed_state(
                ElementId::NamedChild(Arc::new(key.clone()), "static-scroll".into()),
                cx,
                |_, _| ScrollHandle::new(),
            )
            .read(cx)
            .clone();
        let virtual_scroll = window
            .use_keyed_state(
                ElementId::NamedChild(Arc::new(key.clone()), "virtual-scroll".into()),
                cx,
                |_, _| UniformListScrollHandle::new(),
            )
            .read(cx)
            .clone();
        let body: AnyElement = if split && detail_on && detail_height.is_some() {
            // Fixed columns and full-width detail rows need a row-wise body:
            // each row pins its leading cells, scrolls its center cells, and
            // the detail spans the whole table underneath instead of leaving
            // the fixed pane blank.
            let detail_block = detail_height.unwrap_or_default();
            let horizontal_handle = window
                .use_keyed_state(
                    ElementId::NamedChild(Arc::new(key.clone()), "fixed-detail-horizontal".into()),
                    cx,
                    |_, _| ScrollHandle::new(),
                )
                .read(cx)
                .clone();
            let left_header = (show_header && left_width > 0.).then(|| {
                build_header(
                    &left_indices,
                    selection_on_left,
                    "left",
                    Some(split_row_height),
                )
            });
            let center_header = show_header
                .then(|| build_header(&center_indices, false, "center", Some(split_row_height)));
            let right_header = (show_header && right_width > 0.)
                .then(|| build_header(&right_indices, false, "right", Some(split_row_height)));
            let header = div()
                .flex()
                .flex_row()
                .w_full()
                .pr(px(OUTSIDE_SCROLLBAR_GUTTER))
                .flex_none()
                .when_some(left_header, |el, header| {
                    el.child(
                        div()
                            .debug_selector(|| "table-fixed-left".into())
                            .w(px(left_width))
                            .flex_none()
                            .child(header),
                    )
                })
                .when_some(center_header, |el, header| {
                    el.child(
                        div()
                            .id(ElementId::NamedChild(
                                Arc::new(key.clone()),
                                "fixed-detail-header-scroll".into(),
                            ))
                            .debug_selector(|| "table-fixed-center".into())
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .overflow_x_scroll()
                            .restrict_scroll_to_axis()
                            .track_scroll(&horizontal_handle)
                            .scrollbar_width(px(0.))
                            .child(div().w(px(center_width)).child(header)),
                    )
                })
                .when_some(right_header, |el, header| {
                    el.child(div().w(px(right_width)).flex_none().child(header))
                });
            let row_groups = (0..count).filter_map(|index| {
                let row = data.source.get(index)?;
                let left_row = if left_width > 0. {
                    Some(build_row(
                        index,
                        &left_indices,
                        selection_on_left,
                        "left",
                        Some(split_row_height),
                    )?)
                } else {
                    None
                };
                let center_row = build_row(
                    index,
                    &center_indices,
                    false,
                    "center",
                    Some(split_row_height),
                );
                let right_row = if right_width > 0. {
                    Some(build_row(
                        index,
                        &right_indices,
                        false,
                        "right",
                        Some(split_row_height),
                    )?)
                } else {
                    None
                };
                let row_scroll_id = ElementId::NamedChild(
                    Arc::new(key.clone()),
                    format!("fixed-detail-row-scroll-{index}").into(),
                );
                let mut group = div().flex().flex_col().w_full().child(
                    div()
                        .flex()
                        .flex_row()
                        .w_full()
                        .pr(px(OUTSIDE_SCROLLBAR_GUTTER))
                        .h(px(split_row_height))
                        .when_some(left_row, |el, left| {
                            el.child(div().w(px(left_width)).flex_none().child(left))
                        })
                        .child(
                            div()
                                .id(row_scroll_id)
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .overflow_x_scroll()
                                .restrict_scroll_to_axis()
                                .track_scroll(&horizontal_handle)
                                .scrollbar_width(px(0.))
                                .when_some(center_row, |el, row| {
                                    el.child(div().w(px(center_width)).child(row))
                                }),
                        )
                        .when_some(right_row, |el, row| {
                            el.child(div().w(px(right_width)).flex_none().child(row))
                        }),
                );
                let expanded = key_at(index).is_some_and(|key| expanded_detail.contains(&key));
                if let (true, Some(render)) = (expanded, expand_row.as_ref()) {
                    group = group.child(
                        div()
                            .id(ElementId::NamedChild(
                                Arc::new(key.clone()),
                                format!("fixed-detail-row-{index}").into(),
                            ))
                            .debug_selector(move || format!("table-row-detail-{index}"))
                            .w_full()
                            .h(px(detail_block))
                            .flex_none()
                            .overflow_hidden()
                            .border_b_1()
                            .border_color(border)
                            .p(px(12.))
                            .pr(px(12. + OUTSIDE_SCROLLBAR_GUTTER))
                            .child(render(row, index)),
                    );
                }
                Some(group)
            });
            let body_id = ElementId::NamedChild(Arc::new(key.clone()), "fixed-detail-body".into());
            let viewport = div()
                .id(body_id.clone())
                .w_full()
                .flex()
                .flex_col()
                .min_h_0()
                .when(height.is_some(), |el| el.flex_1())
                .when(height.is_none(), |el| {
                    el.max_h(px(max_height.unwrap_or(320.)))
                })
                .overflow_y_scroll()
                .restrict_scroll_to_axis()
                .track_scroll(&static_scroll)
                .scrollbar_width(px(0.))
                .children(row_groups)
                .when(count == 0, |el| el.child(empty_body("full")));
            let body_frame = div()
                .relative()
                .w_full()
                .flex()
                .flex_col()
                .min_h_0()
                .when(height.is_some(), |el| el.flex_1())
                .child(viewport)
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .w(px(OUTSIDE_SCROLLBAR_GUTTER))
                        .child(
                            crate::el_scrollbar()
                                .id((body_id, "chrome"))
                                .always(scrollbar_always)
                                .overlay(static_scroll.clone()),
                        ),
                );
            let horizontal_bar = div()
                .w_full()
                .h(crate::scrollbar::TRACK_SIZE)
                .pr(px(OUTSIDE_SCROLLBAR_GUTTER))
                .flex_none()
                .child(
                    crate::el_scrollbar()
                        .id(ElementId::NamedChild(
                            Arc::new(key.clone()),
                            "fixed-detail-horizontal-bar".into(),
                        ))
                        .axis(gpui::Axis::Horizontal)
                        .height(16.)
                        .viewport_width_offset(left_width + right_width)
                        .always(scrollbar_always)
                        .overlay(horizontal_handle),
                );
            div()
                .w_full()
                .flex()
                .flex_col()
                .child(header)
                .child(body_frame)
                .child(horizontal_bar)
                .into_any_element()
        } else if split {
            let horizontal_handle = window
                .use_keyed_state(
                    ElementId::NamedChild(Arc::new(key.clone()), "fixed-horizontal".into()),
                    cx,
                    |_, _| ScrollHandle::new(),
                )
                .read(cx)
                .clone();
            let center_header = (show_header)
                .then(|| build_header(&center_indices, false, "center", Some(split_row_height)));
            let (left_body, center_body, right_body) = if virtualized && count > 0 {
                let handle = virtual_scroll.clone();
                (
                    make_virtual_body(
                        "left",
                        &left_indices,
                        selection_on_left,
                        &handle,
                        right_width <= 0.,
                    ),
                    make_virtual_body("center", &center_indices, false, &handle, false),
                    make_virtual_body("right", &right_indices, false, &handle, true),
                )
            } else {
                let handle = static_scroll.clone();
                (
                    make_static_body(
                        "left",
                        &left_indices,
                        selection_on_left,
                        &handle,
                        right_width <= 0.,
                    ),
                    make_static_body("center", &center_indices, false, &handle, false),
                    make_static_body("right", &right_indices, false, &handle, true),
                )
            };
            let left_header = (show_header && left_width > 0.).then(|| {
                build_header(
                    &left_indices,
                    selection_on_left,
                    "left",
                    Some(split_row_height),
                )
            });
            let right_header = (show_header && right_width > 0.)
                .then(|| build_header(&right_indices, false, "right", Some(split_row_height)));
            let left = (left_width > 0.).then(|| {
                div()
                    .id(ElementId::NamedChild(
                        Arc::new(key.clone()),
                        "fixed-left".into(),
                    ))
                    .debug_selector(|| "table-fixed-left".into())
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(left_width))
                    .overflow_hidden()
                    .when(height.is_some(), |el| el.h_full())
                    .when_some(left_header, |el, header| el.child(header))
                    .child(left_body)
                    .into_any_element()
            });
            let right = (right_width > 0.).then(|| {
                div()
                    .id(ElementId::NamedChild(
                        Arc::new(key.clone()),
                        "fixed-right".into(),
                    ))
                    .debug_selector(|| "table-fixed-right".into())
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(right_width))
                    .overflow_hidden()
                    .when(height.is_some(), |el| el.h_full())
                    .when_some(right_header, |el, header| el.child(header))
                    .child(right_body)
                    .into_any_element()
            });
            let center_content = div()
                .id(ElementId::NamedChild(
                    Arc::new(key.clone()),
                    "fixed-center-content".into(),
                ))
                .debug_selector(|| "table-fixed-center".into())
                .flex()
                .flex_col()
                .w_full()
                .when(center_width > 0., |el| el.min_w(px(center_width)))
                .when(height.is_some(), |el| el.h_full())
                .when_some(center_header, |el, header| el.child(header))
                .child(center_body);
            let center = div()
                .id(ElementId::NamedChild(
                    Arc::new(key.clone()),
                    "fixed-center-scroll".into(),
                ))
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .when(height.is_some(), |el| el.h_full())
                .overflow_x_scroll()
                .restrict_scroll_to_axis()
                .track_scroll(&horizontal_handle)
                .child(center_content)
                .into_any_element();
            let row = div()
                .flex()
                .flex_row()
                .w_full()
                .when(height.is_some(), |el| el.flex_1().min_h_0())
                .when_some(left, |el, left| el.child(left))
                .child(center)
                .when_some(right, |el, right| el.child(right));
            let horizontal_bar = div()
                .w_full()
                .h(crate::scrollbar::TRACK_SIZE)
                .pr(px(OUTSIDE_SCROLLBAR_GUTTER))
                .flex_none()
                .child(
                    crate::el_scrollbar()
                        .id((key.clone(), "center-scrollbar"))
                        .axis(gpui::Axis::Horizontal)
                        .height(16.)
                        .viewport_width_offset(left_width + right_width)
                        .always(scrollbar_always)
                        .overlay(horizontal_handle),
                );
            div()
                .flex()
                .flex_col()
                .w_full()
                .when(height.is_some(), |el| el.h_full())
                .child(row)
                .child(horizontal_bar)
                .into_any_element()
        } else {
            let body_id = ElementId::NamedChild(Arc::new(key.clone()), "body".into());
            if virtualized && count > 0 {
                let row_element = {
                    let build = build_row.clone();
                    move |index| build(index, &all_indices, true, "full", body_row_height)
                };
                let viewport = gpui::uniform_list(body_id.clone(), count, move |range, _, _| {
                    range.filter_map(&row_element).collect()
                })
                .track_scroll(&virtual_scroll)
                .w_full()
                .min_h_0()
                .when(height.is_some(), |el| el.flex_1())
                .when(height.is_none(), |el| {
                    el.h(px(
                        (count as f32 * split_row_height).min(max_height.unwrap_or(320.))
                    ))
                })
                .scrollbar_width(px(0.))
                .on_scroll(stop_table_vertical_scroll);
                let frame = div()
                    .relative()
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .when(height.is_some(), |el| el.flex_1());
                if outside_scrollbar {
                    frame
                        .child(
                            div()
                                .pr(px(OUTSIDE_SCROLLBAR_GUTTER))
                                .min_h_0()
                                .flex()
                                .flex_col()
                                .when(height.is_some(), |el| el.flex_1())
                                .child(viewport),
                        )
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .right_0()
                                .w(px(OUTSIDE_SCROLLBAR_GUTTER))
                                .child(
                                    crate::el_scrollbar()
                                        .id((body_id, "chrome"))
                                        .always(scrollbar_always)
                                        .overlay(virtual_scroll.0.borrow().base_handle.clone()),
                                ),
                        )
                        .into_any_element()
                } else {
                    frame
                        .child(viewport)
                        .child(
                            crate::el_scrollbar()
                                .id((body_id, "chrome"))
                                .always(scrollbar_always)
                                .overlay(virtual_scroll.0.borrow().base_handle.clone()),
                        )
                        .into_any_element()
                }
            } else {
                let body = div().flex().flex_col().w_full();
                let body = if count == 0 {
                    body.child(empty_body("full"))
                } else {
                    body.children((0..count).filter_map(|index| {
                        build_row(index, &all_indices, true, "full", body_row_height)
                    }))
                };
                let body = match (height, max_height) {
                    (Some(_), _) => body.flex_1().min_h_0(),
                    (_, Some(max)) => body.max_h(px(max)),
                    _ => body,
                };
                if height.is_some() || max_height.is_some() {
                    let viewport = body
                        .id(body_id.clone())
                        .overflow_y_scroll()
                        .restrict_scroll_to_axis()
                        .track_scroll(&static_scroll)
                        .scrollbar_width(px(0.))
                        .on_scroll(stop_table_vertical_scroll);
                    let frame = div()
                        .relative()
                        .flex()
                        .flex_col()
                        .min_h_0()
                        .when(height.is_some(), |el| el.flex_1());
                    if outside_scrollbar {
                        frame
                            .child(
                                div()
                                    .pr(px(OUTSIDE_SCROLLBAR_GUTTER))
                                    .min_h_0()
                                    .flex()
                                    .flex_col()
                                    .when(height.is_some(), |el| el.flex_1())
                                    .child(viewport),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .right_0()
                                    .w(px(OUTSIDE_SCROLLBAR_GUTTER))
                                    .child(
                                        crate::el_scrollbar()
                                            .id((body_id, "chrome"))
                                            .always(scrollbar_always)
                                            .overlay(static_scroll.clone()),
                                    ),
                            )
                            .into_any_element()
                    } else {
                        frame
                            .child(viewport)
                            .child(
                                crate::el_scrollbar()
                                    .id((body_id, "chrome"))
                                    .always(scrollbar_always)
                                    .overlay(static_scroll.clone()),
                            )
                            .into_any_element()
                    }
                } else {
                    body.into_any_element()
                }
            }
        };
        let summary_row = summary.as_ref().map(|render| {
            let line = border;
            let mut row = div()
                .id(ElementId::NamedChild(
                    Arc::new(key.clone()),
                    "summary-row".into(),
                ))
                .flex()
                .flex_none()
                .w_full()
                .role(gpui::Role::Row)
                .aria_row_index(count + usize::from(show_header))
                .border_b_1()
                .border_color(border);
            if detail_on {
                row = row.child(div().w(px(40.)).h_full().flex_none());
            }
            if tree_on {
                row = row.child(div().w(px(24.)).h_full().flex_none());
            }
            if has_row_selection {
                row = row.child(div().w(px(40.)).h_full().flex_none());
            }
            let rows = data.source.as_slice();
            for column_index in &summary_indices {
                let Some(column) = columns.get(*column_index) else {
                    continue;
                };
                row = row.child(
                    div()
                        .id(ElementId::NamedChild(
                            Arc::new(key.clone()),
                            format!("summary-cell-{column_index}").into(),
                        ))
                        .flex()
                        .items_center()
                        .min_w_0()
                        .role(gpui::Role::Cell)
                        .aria_row_index(count + usize::from(show_header))
                        .aria_column_index(*column_index)
                        .when_some(column.width, |el, width| el.w(px(width)).flex_none())
                        .when_some(column.min_width, |el, min| el.flex_1().min_w(px(min)))
                        .when(column.width.is_none() && column.min_width.is_none(), |el| {
                            el.flex_1()
                        })
                        .when_some(overrides.get(column_index), |el, width| {
                            el.w(px(*width)).min_w_0().flex_none()
                        })
                        .when(bordered, |el| el.border_r_1().border_color(line))
                        .overflow_hidden()
                        .py(px(size.vertical_padding()))
                        .px(px(theme.spacing_tokens().default))
                        .child(render(*column_index, rows)),
                );
            }
            row.into_any_element()
        });
        let mut table = div()
            .id(ElementId::NamedChild(
                Arc::new(key.clone()),
                "surface".into(),
            ))
            .debug_selector(|| "table".into())
            .w_full()
            .flex()
            .when(split, |el| el.flex_col().overflow_hidden())
            .when(!split, |el| el.flex_col())
            .role(gpui::Role::Table)
            .aria_row_count(count + usize::from(show_header) + usize::from(summary_on))
            .aria_column_count(columns.len())
            .text_size(px(size.font_size()))
            .text_color(rgb(theme.regular_text()))
            // Headers ask for the bold face, which only exists when the family
            // is resolved to an installed one; the platform default family can
            // silently land on a single-weight fallback.
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .bg(rgb(theme.background()))
            .when(bordered, |el| {
                el.border_1()
                    .border_color(border)
                    .rounded(px(theme.radii().table))
                    .overflow_hidden()
            })
            .when_some(height, |el, height| el.h(px(height)))
            .when_some(summary_row, |el, summary| el.child(summary));
        if let Some(selection) = selection {
            let focus = selection.read(cx).focus.clone();
            table = table
                .track_focus(&focus)
                .tab_stop(true)
                .cursor_text()
                .on_mouse_down(MouseButton::Left, {
                    let selection = selection.clone();
                    let rows = rows.clone();
                    let row_key = row_key.clone();
                    move |event, window, cx| {
                        let Some(position) = selection.read(cx).position_at(event.position) else {
                            return;
                        };
                        selection.update(cx, |state, cx| {
                            state.focus.focus(window, cx);
                            state.row_identity = row_key
                                .as_ref()
                                .zip(rows.get(position.row))
                                .map(|(key, row)| key(row));
                            state.anchor = Some(position);
                            state.head = Some(position);
                            state.dragging = true;
                            state.dragged = false;
                        });
                        cx.stop_propagation();
                        window.refresh();
                    }
                })
                .on_mouse_move({
                    let selection = selection.clone();
                    move |event, window, cx| {
                        if !selection.read(cx).dragging {
                            return;
                        }
                        let Some(position) = selection.read(cx).position_at(event.position) else {
                            return;
                        };
                        let changed = selection.update(cx, |state, _| {
                            if state.head == Some(position) {
                                return false;
                            }
                            state.head = Some(position);
                            state.dragged = state.range().is_some_and(|(start, end)| start != end);
                            true
                        });
                        cx.stop_propagation();
                        if changed {
                            window.refresh();
                        }
                    }
                })
                .on_mouse_up(MouseButton::Left, {
                    let selection = selection.clone();
                    move |_, _, cx| {
                        selection.update(cx, |state, _| state.dragging = false);
                        cx.stop_propagation();
                    }
                })
                .on_mouse_up_out(MouseButton::Left, {
                    let selection = selection.clone();
                    move |_, _, cx| {
                        selection.update(cx, |state, _| state.dragging = false);
                    }
                })
                .on_key_down({
                    let selection = selection.clone();
                    let rows = rows.clone();
                    let columns = columns.clone();
                    move |event: &KeyDownEvent, _, cx| {
                        let keystroke = &event.keystroke;
                        if keystroke.key == "c" && keystroke.modifiers.secondary(cx) {
                            if let Some(text) = selection.read(cx).selected_text(&rows, &columns) {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                            }
                            cx.stop_propagation();
                        } else if keystroke.key == "escape" {
                            selection.update(cx, |state, _| state.clear());
                            cx.stop_propagation();
                        }
                    }
                });
        }
        if let Some(state) = row_state.clone() {
            if !selectable {
                let focus = state.read(cx).focus.clone();
                table = table.track_focus(&focus).tab_stop(true);
            }
            let kb_rows = data.clone();
            let kb_key_at = key_at.clone();
            let kb_disabled = row_disabled.clone();
            let kb_mode = row_mode;
            let kb_selection = on_selection_change.clone();
            let kb_row_click = row_click_handler.clone();
            let kb_context = onrowcontextmenu;
            let kb_data = data.clone();
            let kb_current = on_current_change.clone();
            let kb_virtual = virtual_scroll.clone();
            let kb_static = static_scroll.clone();
            let kb_virtualized = virtualized;
            let kb_page = (max_height.unwrap_or(320.) / body_row_height.unwrap_or(40.))
                .floor()
                .max(1.) as usize;
            table = table.on_key_down(move |event, window, cx| {
                let scroll_to_row = |row: usize| {
                    if kb_virtualized {
                        kb_virtual.scroll_to_item(row, gpui::ScrollStrategy::Center);
                    } else {
                        kb_static.scroll_to_item(row);
                    }
                };
                let key = event.keystroke.key.as_str();
                let enabled = |index: usize| {
                    kb_rows.get(index).is_some_and(|row| {
                        kb_disabled.as_ref().is_none_or(|disabled| !disabled(row))
                    })
                };
                let current_index = state.read(cx).current.as_ref().and_then(|current| {
                    (0..kb_rows.len()).find(|index| kb_key_at(*index).as_ref() == Some(current))
                });
                let context_key = matches!(key, "contextmenu" | "menu")
                    || (key == "f10" && event.keystroke.modifiers.shift);
                if context_key && let Some(handler) = &kb_context {
                    if let Some(index) = current_index
                        .filter(|index| enabled(*index))
                        .or_else(|| (0..kb_rows.len()).find(|index| enabled(*index)))
                        && let Some(row) = kb_data.get(index)
                    {
                        handler(row, index, &ClickEvent::default(), window, cx);
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                    return;
                }
                match key {
                    "enter" => {
                        let target = current_index
                            .filter(|index| enabled(*index))
                            .or_else(|| (0..kb_rows.len()).find(|index| enabled(*index)));
                        let Some(target) = target else {
                            return;
                        };
                        if let (Some(handler), Some(row)) = (&kb_row_click, kb_data.get(target)) {
                            handler(row, target, &gpui::ClickEvent::default(), window, cx);
                        }
                        window.refresh();
                        cx.stop_propagation();
                    }
                    "down" | "up" | "home" | "end" | "pageup" | "pagedown" => {
                        let target = match key {
                            "down" => {
                                let start = current_index.map_or(0, |index| index + 1);
                                (start..kb_rows.len()).find(|index| enabled(*index))
                            }
                            "up" => {
                                let start = current_index
                                    .map_or(kb_rows.len().saturating_sub(1), |index| {
                                        index.saturating_sub(1)
                                    });
                                (0..=start).rev().find(|index| enabled(*index))
                            }
                            "pagedown" => {
                                let start = current_index.map_or(0, |index| index + kb_page);
                                (start.min(kb_rows.len())..kb_rows.len())
                                    .find(|index| enabled(*index))
                            }
                            "pageup" => {
                                let start =
                                    current_index.map_or(0, |index| index.saturating_sub(kb_page));
                                (0..=start).rev().find(|index| enabled(*index))
                            }
                            "home" => (0..kb_rows.len()).find(|index| enabled(*index)),
                            _ => (0..kb_rows.len()).rev().find(|index| enabled(*index)),
                        };
                        let Some(target) = target else {
                            return;
                        };
                        let Some(target_key) = kb_key_at(target) else {
                            return;
                        };
                        scroll_to_row(target);
                        state.update(cx, |state, cx| {
                            state.current = Some(target_key.clone());
                            cx.notify();
                        });
                        if let Some(handler) = &kb_current {
                            handler(Some(&target_key), window, cx);
                        }
                        window.refresh();
                        cx.stop_propagation();
                    }
                    "space" if kb_mode != TableRowSelection::None => {
                        let target = current_index
                            .filter(|index| enabled(*index))
                            .or_else(|| (0..kb_rows.len()).find(|index| enabled(*index)));
                        let Some(target) = target else {
                            return;
                        };
                        let Some(target_key) = kb_key_at(target) else {
                            return;
                        };
                        scroll_to_row(target);
                        let changed = state.update(cx, |state, cx| {
                            state.current = Some(target_key.clone());
                            let changed = state.select(target_key.clone(), kb_mode);
                            cx.notify();
                            changed
                        });
                        if changed && let Some(handler) = &kb_selection {
                            let selected = state.read(cx).selected.clone();
                            handler(&selected, window, cx);
                        }
                        if let Some(handler) = &kb_current {
                            handler(Some(&target_key), window, cx);
                        }
                        window.refresh();
                        cx.stop_propagation();
                    }
                    "a" if kb_mode == TableRowSelection::Multiple
                        && event.keystroke.modifiers.secondary(cx) =>
                    {
                        let keys: Vec<ElementId> = (0..kb_rows.len())
                            .filter(|index| enabled(*index))
                            .filter_map(|index| kb_key_at(index))
                            .collect();
                        state.update(cx, |state, cx| {
                            state.selected = keys;
                            cx.notify();
                        });
                        if let Some(handler) = &kb_selection {
                            let selected = state.read(cx).selected.clone();
                            handler(&selected, window, cx);
                        }
                        window.refresh();
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            });
        }
        let copy = (copyable && count > 0 && !columns.is_empty()).then(|| {
            window.use_keyed_state(
                ElementId::NamedChild(Arc::new(key.clone()), "copy".into()),
                cx,
                |_, cx| CopyState::new(cx),
            )
        });
        if let Some(copy) = copy.as_ref() {
            // The badge follows the pointer over the whole table. gpui-fast
            // only reports an element exit at the window edge, so leaving the
            // table is detected by the window-level move listener armed from
            // the canvas below, like the platform's own hover styling.
            let entered = copy.clone();
            table = table
                .relative()
                .on_mouse_move(move |_: &MouseMoveEvent, _, cx| {
                    if !entered.read(cx).hovered {
                        entered.update(cx, |state, cx| {
                            state.hovered = true;
                            cx.notify();
                        });
                    }
                });
        }
        let mut table = table;
        let outside_vertical = outside_scrollbar && (height.is_some() || max_height.is_some());
        // Split panes own their horizontal scrolling. A summary footer spans
        // the table outside the column panes, so keep it on the same full-width
        // layout as the header and body instead of the inner scroller.
        if split || summary_on {
            table = table
                .when_some(header, |el, header| el.child(header))
                .child(body);
        } else {
            // Keep the copy control outside this scroller. A page-level
            // horizontal scroll would otherwise move the control off screen
            // as the reader reaches the right-hand columns.
            let horizontal = window
                .use_keyed_state(
                    ElementId::NamedChild(Arc::new(key.clone()), "horizontal-scroll".into()),
                    cx,
                    |_, _| ScrollHandle::new(),
                )
                .read(cx)
                .clone();
            let content = div()
                .id(ElementId::NamedChild(
                    Arc::new(key.clone()),
                    "horizontal-content".into(),
                ))
                .flex()
                .flex_col()
                .w_full()
                .when(full_min_width > 0., |el| el.min_w(px(full_min_width)))
                .when(height.is_some(), |el| el.h_full())
                .when_some(header, |el, header| {
                    el.child(
                        div()
                            .w_full()
                            .flex_none()
                            .when(outside_vertical, |el| el.pr(px(OUTSIDE_SCROLLBAR_GUTTER)))
                            .child(header),
                    )
                })
                .child(body);
            let viewport = div()
                .id(ElementId::NamedChild(
                    Arc::new(key.clone()),
                    "horizontal-viewport".into(),
                ))
                .debug_selector(|| "table-horizontal".into())
                .flex()
                .flex_col()
                .w_full()
                .min_w_0()
                .when(height.is_some(), |el| el.flex_1().min_h_0())
                .overflow_x_scroll()
                .restrict_scroll_to_axis()
                .track_scroll(&horizontal)
                .child(content);
            table = table.child(
                div()
                    .relative()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .when(height.is_some(), |el| el.flex_1().min_h_0())
                    .child(viewport)
                    .when(!outside_scrollbar, |el| {
                        el.child(
                            crate::el_scrollbar()
                                .id((key.clone(), "horizontal-chrome"))
                                .always(scrollbar_always)
                                .overlay(horizontal.clone()),
                        )
                    })
                    .when(outside_scrollbar, |el| {
                        el.child(
                            div()
                                .relative()
                                .w_full()
                                .h(crate::scrollbar::TRACK_SIZE)
                                .child(
                                    crate::el_scrollbar()
                                        .id((key.clone(), "horizontal-chrome"))
                                        .always(scrollbar_always)
                                        .height(16.)
                                        .overlay(horizontal.clone()),
                                ),
                        )
                    }),
            );
        }
        if let Some(controls) = controls {
            let preview_layout = controls.layout.clone();
            let preview_bounds = controls.bounds.clone();
            let preview_color = theme.colors().focus;
            table = table
                .relative()
                .capture_key_down({
                    let controls = controls.clone();
                    move |event, window, cx| {
                        if event.keystroke.key == "escape"
                            && controls.layout.read(cx).drag.is_some()
                        {
                            controls.layout.update(cx, |state, _| {
                                state.cancel();
                            });
                            cx.notify(owner);
                            window.refresh();
                            window.prevent_default();
                            cx.stop_propagation();
                        }
                    }
                })
                .child(
                    gpui::canvas(
                        |_, _, _| {},
                        move |_, _, window, _| {
                            let layout = controls.layout.clone();
                            window.on_mouse_event(
                                move |event: &MouseMoveEvent, phase, window, cx| {
                                    if phase != gpui::DispatchPhase::Capture {
                                        return;
                                    }
                                    let Some(drag) = layout.read(cx).drag else {
                                        return;
                                    };
                                    if event.pressed_button != Some(MouseButton::Left) {
                                        layout.update(cx, |state, _| {
                                            state.cancel();
                                        });
                                    } else {
                                        match drag {
                                            ColumnDrag::Resize {
                                                index,
                                                x,
                                                width,
                                                direction,
                                                min,
                                                max,
                                                ..
                                            } => {
                                                let delta = f32::from(event.position.x - x);
                                                if delta == 0.
                                                    && !layout.read(cx).widths.contains_key(&index)
                                                {
                                                    return;
                                                }
                                                let next =
                                                    (width + delta * direction).clamp(min, max);
                                                if layout.read(cx).widths.get(&index) == Some(&next)
                                                {
                                                    return;
                                                }
                                                layout.update(cx, |state, _| {
                                                    state.widths.insert(index, next);
                                                });
                                            }
                                            ColumnDrag::Reorder { current, .. } => {
                                                if current == event.position.x {
                                                    return;
                                                }
                                                layout.update(cx, |state, _| {
                                                    if let Some(ColumnDrag::Reorder {
                                                        current,
                                                        ..
                                                    }) = &mut state.drag
                                                    {
                                                        *current = event.position.x;
                                                    }
                                                });
                                            }
                                        }
                                    }
                                    cx.notify(owner);
                                    window.refresh();
                                },
                            );
                            let controls = controls.clone();
                            window.on_mouse_event(
                                move |event: &gpui::MouseUpEvent, phase, window, cx| {
                                    if phase != gpui::DispatchPhase::Capture
                                        || event.button != MouseButton::Left
                                        || controls.layout.read(cx).drag.is_none()
                                    {
                                        return;
                                    }
                                    controls.layout.update(cx, |state, _| {
                                        if let Some(ColumnDrag::Reorder {
                                            index, part, start, ..
                                        }) = state.drag.take()
                                            && (event.position.x - start).abs() >= px(4.)
                                            && let Some(target) = controls
                                                .bounds
                                                .borrow()
                                                .iter()
                                                .find_map(|(target, geometry)| {
                                                    (geometry.part == part
                                                        && !(controls.lock_first && *target == 0)
                                                        && geometry
                                                            .visible
                                                            .contains(&event.position))
                                                    .then_some(*target)
                                                })
                                        {
                                            state.move_to(index, target);
                                        }
                                    });
                                    cx.notify(owner);
                                    window.refresh();
                                },
                            );
                        },
                    )
                    .absolute()
                    .size_0(),
                )
                .child(
                    gpui::canvas(
                        |_, _, _| {},
                        move |bounds, _, window, cx| {
                            paint_reorder_preview(
                                bounds,
                                &preview_layout,
                                &preview_bounds,
                                preview_color,
                                window,
                                cx,
                            );
                        },
                    )
                    .absolute()
                    .inset_0(),
                );
        }
        if let Some(copy) = copy {
            // Measures the surface and drops the hover once the pointer is
            // outside it, so the badge disappears when the pointer leaves the
            // table for another element.
            let left = copy.clone();
            table = table.child(
                gpui::canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        let state = left.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                            if phase == gpui::DispatchPhase::Bubble
                                && !bounds.contains(&event.position)
                                && state.read(cx).hovered
                            {
                                state.update(cx, |state, cx| {
                                    state.hovered = false;
                                    cx.notify();
                                });
                            }
                        });
                    },
                )
                .absolute()
                .inset_0(),
            );
            let messages = locale.table_messages();
            let status = copy.read(cx);
            let visible = status.hovered || status.focus.is_focused(window) || status.exporting;
            let exporting = status.exporting;
            let export = status.export_only
                || copy_limit == 0
                || count.saturating_mul(columns.len()) > COPY_CELL_LIMIT;
            let feedback = status.feedback;
            let hint: SharedString = if exporting {
                messages.cancel_export.as_str()
            } else if export {
                messages.export.as_str()
            } else {
                locale.table_copy()
            }
            .into();
            let label = match feedback {
                Some(CopyFeedback::Copied) => Some(locale.table_copied()),
                Some(CopyFeedback::TooLarge) => Some(messages.too_large.as_str()),
                Some(CopyFeedback::Exported) => Some(messages.exported.as_str()),
                Some(CopyFeedback::Failed) => Some(messages.export_failed.as_str()),
                None if exporting => Some(messages.exporting.as_str()),
                None => None,
            };
            {
                let activate = {
                    let state = copy.clone();
                    Rc::new(move |window: &mut Window, cx: &mut App| {
                        let status = state.read(cx);
                        if status.exporting {
                            state.update(cx, |state, cx| {
                                state.export.take();
                                state.exporting = false;
                                cx.notify();
                            });
                        } else if export {
                            start_export(&state, columns.clone(), rows.clone(), window, cx);
                        } else {
                            match markdown(&columns, rows.iter(), copy_limit) {
                                Ok(text) => {
                                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                                    copy_feedback(&state, CopyFeedback::Copied, window, cx);
                                }
                                Err(_) => {
                                    state.update(cx, |state, _| state.export_only = true);
                                    copy_feedback(&state, CopyFeedback::TooLarge, window, cx);
                                }
                            }
                        }
                    })
                };
                let clicking = copy.clone();
                let clicked = activate.clone();
                let keyed = activate;
                let brand = theme.colors().brand;
                let icon = div()
                    .id(ElementId::NamedChild(Arc::new(key.clone()), "copy".into()))
                    .debug_selector({
                        let selector = format!("table-copy-{key}");
                        move || selector.clone()
                    })
                    .track_focus(&status.focus)
                    .tab_stop(true)
                    .role(gpui::Role::Button)
                    .aria_label(hint.clone())
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(24.))
                    .rounded(px(theme.radii().small_control))
                    .text_color(rgb(theme.secondary_text()))
                    .hover(move |style| style.bg(hover).text_color(brand))
                    .focus_visible(move |style| style.border_1().border_color(brand))
                    .child(
                        crate::el_component_icon(if exporting {
                            "close"
                        } else if export {
                            "download"
                        } else {
                            "document-copy"
                        })
                        .size(14.),
                    )
                    .tooltip(move |_, cx| cx.new(|_| TableHint(hint.clone())).into())
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        let status = clicking.read(cx);
                        if matches!(event, ClickEvent::Mouse(_))
                            && !status.hovered
                            && !status.exporting
                        {
                            return;
                        }
                        clicked(window, cx);
                    })
                    // The control is a tab stop, so Enter and Space must invoke
                    // the same copy/export action as the pointer path.
                    .on_key_down(move |event, window, cx| {
                        if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                            window.prevent_default();
                            cx.stop_propagation();
                            keyed(window, cx);
                        }
                    });
                let badge = div()
                    .absolute()
                    .top(px(8.))
                    .right(px(8.))
                    .max_w_full()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .px(px(4.))
                    .py(px(2.))
                    .rounded(px(theme.radii().small_control))
                    .bg(rgb(theme.fill(crate::theme::Fill::Light)))
                    .when(!visible, |el| el.opacity(0.))
                    .child(icon)
                    .when_some(label, |el, label| {
                        el.child(
                            div()
                                .min_w_0()
                                .text_size(px(tokens::font_size::EXTRA_SMALL))
                                .child(label),
                        )
                    });
                table = table.child(badge);
            }
        }
        table
    }
}

/// The copy control's tooltip, styled like the button hint.
struct TableHint(SharedString);

impl gpui::Render for TableHint {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.colors();
        div()
            .px(px(theme.spacing_tokens().small))
            .py(px(theme.spacing_tokens().tiny))
            .rounded(px(theme.radii().control))
            .text_size(px(12.))
            .bg(colors.inverse_surface)
            .text_color(colors.inverse_text)
            .child(self.0.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree_key(id: usize) -> ElementId {
        ElementId::Name(format!("node-{id}").into())
    }

    #[test]
    fn tree_layout_orders_children_orphans_and_expansion() {
        let rows = vec![
            (1usize, None),
            (2, Some(1)),
            (3, Some(2)),
            (4, Some(99)),
            (5, Some(5)),
        ];
        let keys: Vec<ElementId> = rows.iter().map(|row| tree_key(row.0)).collect();
        let parent = |row: &(usize, Option<usize>)| row.1.map(tree_key);
        let mut expanded = HashSet::from([tree_key(1)]);
        let layout = tree_layout(&rows, &keys, &parent, None, &expanded);
        assert_eq!(
            layout
                .rows
                .iter()
                .map(|row| (row.source_index, row.depth, row.has_children))
                .collect::<Vec<_>>(),
            vec![(0, 0, true), (1, 1, true), (3, 0, false), (4, 0, false)]
        );
        expanded.extend([tree_key(2), tree_key(5)]);
        let layout = tree_layout(&rows, &keys, &parent, None, &expanded);
        assert_eq!(
            layout
                .rows
                .iter()
                .map(|row| (row.source_index, row.depth))
                .collect::<Vec<_>>(),
            vec![(0, 0), (1, 1), (2, 2), (3, 0), (4, 0)]
        );
        // A lazy row can advertise children before they exist in the data.
        let lazy = |row: &(usize, Option<usize>)| row.0 == 4;
        let layout = tree_layout(&rows, &keys, &parent, Some(&lazy), &HashSet::new());
        assert!(
            layout
                .rows
                .iter()
                .any(|row| row.source_index == 3 && row.has_children)
        );
    }

    #[test]
    fn tree_layout_keeps_cycles_visible_without_looping() {
        let rows = vec![(6usize, Some(7usize)), (7, Some(6))];
        let keys: Vec<ElementId> = rows.iter().map(|row| tree_key(row.0)).collect();
        let parent = |row: &(usize, Option<usize>)| row.1.map(tree_key);
        let layout = tree_layout(&rows, &keys, &parent, None, &HashSet::new());
        assert_eq!(layout.rows.len(), 2);
        assert_eq!(layout.rows[0].source_index, 0);
        assert_eq!(layout.rows[1].source_index, 1);
    }

    fn press(view: &mut gpui::VisualTestContext, key: &str) {
        let keystroke = view
            .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.simulate_event(gpui::KeyUpEvent { keystroke });
    }

    #[gpui::test]
    fn sortable_headers_cycle_with_pointer_and_keyboard_in_both_modes(
        cx: &mut gpui::TestAppContext,
    ) {
        type Record = (usize, i32);
        struct Harness {
            virtualized: bool,
            rows: Rc<Vec<Record>>,
            painted: Rc<RefCell<Vec<(usize, usize)>>>,
            events: Rc<RefCell<Vec<Option<TableSort>>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let painted = self.painted.clone();
                let events = self.events.clone();
                div().tab_group().w(px(400.)).child(
                    Table::from_shared_rows(self.rows.clone())
                        .id("sortable-test")
                        .virtualized(self.virtualized)
                        .row_key(|row| row.0)
                        .onsortchange(move |sort, _, _| events.borrow_mut().push(sort))
                        .column(
                            Column::<Record>::new("Score")
                                .sortable("score", |a, b| a.1.cmp(&b.1))
                                .text(move |row: &Record, index| {
                                    painted.borrow_mut().push((index, row.0));
                                    row.1.to_string().into()
                                }),
                        ),
                )
            }
        }
        for virtualized in [false, true] {
            let painted = Rc::new(RefCell::new(Vec::new()));
            let events = Rc::new(RefCell::new(Vec::new()));
            let (_, view) = cx.add_window_view(|_, _| Harness {
                virtualized,
                rows: Rc::new(vec![(10, 2), (20, 1), (30, 2)]),
                painted: painted.clone(),
                events: events.clone(),
            });
            let draw = |view: &mut gpui::VisualTestContext, expected: &[usize]| {
                painted.borrow_mut().clear();
                view.update(|window, cx| {
                    window.refresh();
                    window.draw(cx).clear(cx);
                });
                assert!(
                    !painted.borrow().is_empty(),
                    "virtualized={virtualized}, order={expected:?}"
                );
                for (index, row) in painted.borrow().iter() {
                    assert_eq!(expected.get(*index), Some(row));
                }
            };
            draw(view, &[10, 20, 30]);
            let header = view.debug_bounds("table-sort-score").unwrap();
            view.simulate_click(header.center(), gpui::Modifiers::default());
            draw(view, &[20, 10, 30]);
            press(view, "enter");
            draw(view, &[10, 30, 20]);
            press(view, "space");
            draw(view, &[10, 20, 30]);
            assert_eq!(
                events.borrow().as_slice(),
                &[
                    Some(TableSort::new("score", TableSortOrder::Ascending)),
                    Some(TableSort::new("score", TableSortOrder::Descending)),
                    None,
                ]
            );
        }
    }

    #[gpui::test]
    fn controlled_remote_sort_only_requests_and_copy_uses_supplied_order(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Harness {
            sort: Option<TableSort>,
            requests: Rc<RefCell<Vec<Option<TableSort>>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let requests = self.requests.clone();
                div().w(px(400.)).tab_group().child(
                    el_table([30, 10, 20])
                        .id("remote-test")
                        .copyable(true)
                        .sort(self.sort.clone())
                        .onsortchange(move |sort, _, _| requests.borrow_mut().push(sort))
                        .column(
                            Column::new("Score")
                                .sortable_custom("remote")
                                .text(|row: &i32, _| row.to_string().into()),
                        ),
                )
            }
        }
        let requests = Rc::new(RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view(|_, _| Harness {
            sort: None,
            requests: requests.clone(),
        });
        let draw = |view: &mut gpui::VisualTestContext| {
            view.update(|window, cx| window.draw(cx).clear(cx))
        };
        draw(view);
        let header = view.debug_bounds("table-sort-remote").unwrap().center();
        view.simulate_click(header, gpui::Modifiers::default());
        draw(view);
        view.simulate_click(header, gpui::Modifiers::default());
        let ascending = Some(TableSort::new("remote", TableSortOrder::Ascending));
        assert_eq!(
            requests.borrow().as_slice(),
            &[ascending.clone(), ascending.clone()]
        );
        view.update(|_, cx| {
            harness.update(cx, |state, cx| {
                state.sort = ascending;
                cx.notify();
            })
        });
        draw(view);
        press(view, "enter");
        assert_eq!(
            requests.borrow().last(),
            Some(&Some(TableSort::new("remote", TableSortOrder::Descending)))
        );
        view.update(|window, cx| {
            window.focus_next(cx);
            window.draw(cx).clear(cx);
        });
        press(view, "enter");
        assert_eq!(
            view.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("| Score |\n| --- |\n| 30 |\n| 10 |\n| 20 |\n")
        );
    }

    #[gpui::test]
    fn keyed_selection_follows_one_row_but_never_picks_up_unrelated_rows(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(|cx| {
            let rows = Rows::new(Rc::new(vec!["alpha", "bravo", "charlie"]));
            let sorted = Rows {
                source: rows.source.clone(),
                order: Some(Rc::new(vec![2, 0, 1])),
            };
            let key: RowKey<&str> = Rc::new(|row| SharedString::from(*row).into());
            let columns = [Column::new("Value").text(|row: &&str, _| (*row).into())];
            let mut selection = Selection::new(cx);
            selection.reconcile(&rows, Some(&key), None, true);
            let anchor = CellPos {
                row: 0,
                column: 0,
                offset: 0,
            };
            selection.anchor = Some(anchor);
            selection.head = Some(CellPos {
                offset: 5,
                ..anchor
            });
            selection.row_identity = Some("alpha".into());
            let sort = TableSort::new("value", TableSortOrder::Ascending);
            selection.reconcile(&sorted, Some(&key), Some(&sort), true);
            assert_eq!(selection.anchor.unwrap().row, 1);
            assert_eq!(
                selection.selected_text(&sorted, &columns).as_deref(),
                Some("alpha")
            );
            assert_eq!(
                markdown(&columns, sorted.iter(), COPY_LIMIT).unwrap(),
                "| Value |\n| --- |\n| charlie |\n| alpha |\n| bravo |\n"
            );
            selection.head = Some(CellPos {
                row: 2,
                offset: 5,
                ..anchor
            });
            selection.reconcile(&rows, Some(&key), None, true);
            assert!(selection.range().is_none());
            selection.anchor = Some(anchor);
            selection.head = Some(CellPos {
                offset: 5,
                ..anchor
            });
            selection.row_identity = Some("alpha".into());
            selection.reconcile(&Rows::new(Rc::new(vec!["other"])), Some(&key), None, true);
            assert!(selection.range().is_none());
        });
    }

    #[test]
    fn selection_ranges_span_cells_and_slice_on_char_boundaries() {
        let start = CellPos {
            row: 0,
            column: 0,
            offset: 2,
        };
        let end = CellPos {
            row: 1,
            column: 1,
            offset: 1,
        };
        let range = Some((start, end));
        assert_eq!(local_range(range, 0, 0, 5), Some(2..5));
        assert_eq!(local_range(range, 0, 1, 4), Some(0..4));
        assert_eq!(local_range(range, 0, 2, 4), Some(0..4));
        assert_eq!(local_range(range, 1, 0, 3), Some(0..3));
        assert_eq!(local_range(range, 1, 1, 6), Some(0..1));
        assert_eq!(local_range(range, 1, 2, 6), None);
        assert_eq!(local_range(range, 0, 0, 2), None, "empty start cell range");
        // Wide glyphs: offsets inside a character widen to the boundary.
        assert_eq!(slice_text("确认一下", 0..1), "确");
        assert_eq!(slice_text("确认一下", 1..4), "确认");
        assert_eq!(slice_text("确认一下", 4..13), "认一下");
    }

    #[test]
    fn sizes_map_to_upstream_padding_and_font() {
        assert_eq!(TableSize::Large.vertical_padding(), 12.);
        assert_eq!(TableSize::Default.vertical_padding(), 8.);
        assert_eq!(TableSize::Small.vertical_padding(), 4.);
        assert_eq!(TableSize::Small.font_size(), 12.);
        assert_eq!(TableSize::Default.font_size(), 13.);
    }

    #[test]
    fn markdown_escapes_pipes_and_joins_rows() {
        let columns = vec![
            Column::new("Date").text(|row: &(&str, &str), _| row.0.into()),
            Column::new("Name").text(|row: &(&str, &str), _| row.1.into()),
            Column::new("Note"),
        ];
        let rows = [("2016-05-03", "Tom| Jerry"), ("2016-05-02\nLater", "Tom")];
        assert_eq!(
            markdown(&columns, rows.iter().enumerate(), COPY_LIMIT).unwrap(),
            "| Date | Name | Note |\n| --- | --- | --- |\n\
             | 2016-05-03 | Tom\\| Jerry |  |\n\
             | 2016-05-02 Later | Tom |  |\n"
        );
    }

    #[test]
    fn markdown_limit_counts_escaped_utf8_without_formatting_remaining_rows() {
        let calls = BoundsCell::new(0);
        let observed = Rc::new(calls);
        let columns = [Column::new("标").text({
            let observed = observed.clone();
            move |text: &&str, _| {
                observed.set(observed.get() + 1);
                (*text).into()
            }
        })];
        let exact = markdown(&columns, ["中|文"].iter().enumerate(), COPY_LIMIT).unwrap();
        assert_eq!(
            markdown(&columns, ["中|文"].iter().enumerate(), exact.len()).unwrap(),
            exact
        );
        observed.set(0);
        assert_eq!(
            markdown(
                &columns,
                ["中|文", "never"].iter().enumerate(),
                exact.len() - 1
            )
            .unwrap_err()
            .kind(),
            io::ErrorKind::FileTooLarge
        );
        assert_eq!(observed.get(), 1);
    }

    #[gpui::test]
    fn oversized_copy_preserves_clipboard_and_can_export(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().tab_group().w(px(400.)).child(
                    Table::new(["长|正文"])
                        .id("save-table")
                        .copyable(true)
                        .copy_limit(10)
                        .column(Column::new("Data").text(|row: &&str, _| (*row).into())),
                )
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("export.md");
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string("keep".into()));
            window.draw(cx).clear(cx);
        });
        view.update(|window, cx| {
            window.focus_next(cx);
            window.draw(cx).clear(cx);
        });
        let enter = |view: &mut gpui::VisualTestContext| {
            let keystroke = view.update(|_, cx| {
                gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap()
            });
            view.simulate_event(gpui::KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            });
            view.simulate_event(gpui::KeyUpEvent { keystroke });
        };
        enter(view);
        assert_eq!(
            view.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("keep")
        );
        // Enter starts the export prompt without overwriting the clipboard.
        view.run_until_parked();
        view.simulate_new_path_selection(|_| Some(path.clone()));
        view.run_until_parked();
        assert_eq!(
            std::fs::read_to_string(path).unwrap(),
            "| Data |\n| --- |\n| 长\\|正文 |\n"
        );
    }

    #[gpui::test]
    fn virtual_table_builds_only_visible_rows_and_scrolls(cx: &mut gpui::TestAppContext) {
        struct Harness(Rc<Vec<usize>>, Rc<RefCell<Vec<usize>>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mut table = Table::from_shared_rows(self.0.clone())
                    .id("large-table")
                    .virtualized(true)
                    .height(200.)
                    .copyable(true);
                for column in 0..10 {
                    let seen = self.1.clone();
                    table = table.column(Column::new(format!("Data {column}")).text(
                        move |row: &usize, _| {
                            if column == 0 {
                                seen.borrow_mut().push(*row);
                            }
                            format!("项目 {row} / {column}").into()
                        },
                    ));
                }
                table
            }
        }
        for count in [10_000, 100_000, 300_000] {
            let seen = Rc::new(RefCell::new(Vec::new()));
            let (_, view) =
                cx.add_window_view(|_, _| Harness(Rc::new((0..count).collect()), seen.clone()));
            view.update(|window, cx| window.draw(cx).clear(cx));
            assert!(
                !seen.borrow().is_empty() && seen.borrow().len() < 100,
                "initial render for {count} rows"
            );
            seen.borrow_mut().clear();
            view.simulate_mouse_move(
                gpui::point(px(20.), px(90.)),
                None,
                gpui::Modifiers::default(),
            );
            view.simulate_event(gpui::ScrollEvent {
                position: gpui::point(px(20.), px(90.)),
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-4_000.))),
                modifiers: gpui::Modifiers::default(),
                touch_phase: gpui::TouchPhase::Moved,
                source: gpui::ScrollSource::Pointer,
            });
            view.update(|window, cx| window.draw(cx).clear(cx));
            assert!(
                seen.borrow().iter().any(|row| *row >= 90),
                "scroll for {count} rows"
            );
            assert!(seen.borrow().len() < 100, "scroll window for {count} rows");
        }
    }

    #[gpui::test]
    fn large_sort_publishes_latest_order_and_does_not_resort_on_scroll(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Harness {
            data: Rc<Vec<usize>>,
            seen: Rc<RefCell<Vec<(usize, usize)>>>,
            comparisons: Rc<BoundsCell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let seen = self.seen.clone();
                let comparisons = self.comparisons.clone();
                Table::from_shared_rows(self.data.clone())
                    .id("large-sort")
                    .virtualized(true)
                    .height(160.)
                    .column(
                        Column::<usize>::new("Number")
                            .sortable("number", move |a, b| {
                                comparisons.set(comparisons.get() + 1);
                                a.cmp(b)
                            })
                            .text(move |row, index| {
                                seen.borrow_mut().push((index, *row));
                                row.to_string().into()
                            }),
                    )
            }
        }
        let count = INLINE_SORT_LIMIT + 7;
        let seen = Rc::new(RefCell::new(Vec::new()));
        let comparisons = Rc::new(BoundsCell::new(0));
        let (_, view) = cx.add_window_view(|_, _| Harness {
            data: Rc::new((0..count).map(|value| (value + 20) % count).collect()),
            seen: seen.clone(),
            comparisons: comparisons.clone(),
        });
        let draw = |view: &mut gpui::VisualTestContext| {
            seen.borrow_mut().clear();
            view.update(|window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            });
        };
        draw(view);
        assert_eq!(comparisons.get(), 0);
        let header = view.debug_bounds("table-sort-number").unwrap().center();
        view.simulate_click(header, gpui::Modifiers::default());
        draw(view);
        press(view, "enter");
        draw(view);
        for _ in 0..64 {
            view.run_until_parked();
            view.executor().advance_clock(Duration::from_millis(5));
            draw(view);
            if seen.borrow().contains(&(0, count - 1)) {
                break;
            }
        }
        assert!(seen.borrow().contains(&(0, count - 1)));
        assert!(seen.borrow().len() < 100);
        let calls = comparisons.get();
        view.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(20.), px(90.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-4000.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        draw(view);
        assert!(seen.borrow().iter().any(|(index, _)| *index >= 90));
        assert!(
            seen.borrow()
                .iter()
                .all(|(index, value)| count - 1 - index == *value)
        );
        assert_eq!(comparisons.get(), calls);
    }

    #[gpui::test]
    fn the_copy_control_copies_markdown_and_hides_its_label(cx: &mut gpui::TestAppContext) {
        use std::cell::Cell as StdCell;
        struct Harness(Rc<StdCell<bool>>, Rc<StdCell<usize>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let row_clicked = self.0.clone();
                self.1.set(self.1.get() + 1);
                div().id("copy-harness").w(px(400.)).child(
                    Table::new([("2016-05-03", "Tom"), ("2016-05-02", "Linda")])
                        .id("copy-table")
                        .copyable(true)
                        .onrowclick(move |_, _, _, _, _| row_clicked.set(true))
                        .column(
                            Column::new("Date")
                                .width(120.)
                                .text(|row: &(&str, &str), _| row.0.into()),
                        )
                        .column(
                            Column::new("Name")
                                .width(100.)
                                .text(|row: &(&str, &str), _| row.1.into()),
                        ),
                )
            }
        }
        let row_clicked = Rc::new(StdCell::new(false));
        let renders = Rc::new(StdCell::new(0));
        let (_, view) = cx.add_window_view({
            let row_clicked = row_clicked.clone();
            let renders = renders.clone();
            move |_, _| Harness(row_clicked, renders)
        });
        let draw = |view: &mut gpui::VisualTestContext| {
            view.update(|window, cx| window.draw(cx).clear(cx));
        };
        let wait = |view: &mut gpui::VisualTestContext, millis| {
            view.run_until_parked();
            view.executor().advance_clock(Duration::from_millis(millis));
            view.run_until_parked();
            draw(view);
        };
        let clipboard = |view: &mut gpui::VisualTestContext| {
            view.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
        };
        draw(view);
        // Entering the table shows the control in the top-right corner; a
        // click there copies Markdown and never reaches a row.
        view.simulate_mouse_move(
            gpui::point(px(200.), px(60.)),
            None,
            gpui::Modifiers::default(),
        );
        draw(view);
        view.simulate_click(gpui::point(px(376.), px(22.)), gpui::Modifiers::default());
        assert_eq!(
            clipboard(view),
            Some(
                "| Date | Name |\n| --- | --- |\n\
                 | 2016-05-03 | Tom |\n\
                 | 2016-05-02 | Linda |\n"
                    .to_owned()
            ),
            "the control copies the table as Markdown"
        );
        assert!(!row_clicked.get(), "the copy click does not activate a row");
        // The confirmation stays for three seconds; the timer's clear is the
        // only pending change, so the re-render it schedules is observable.
        let labeled = renders.get();
        wait(view, 2999);
        assert_eq!(renders.get(), labeled, "the label is still up at 2.999 s");
        wait(view, 2);
        assert_eq!(
            renders.get(),
            labeled + 1,
            "the label hides once the three-second timer fires"
        );
        // Leaving the table puts the control away: clicking its corner again
        // does not overwrite the clipboard.
        let markdown = clipboard(view);
        view.simulate_mouse_move(
            gpui::point(px(20.), px(400.)),
            None,
            gpui::Modifiers::default(),
        );
        draw(view);
        view.simulate_click(gpui::point(px(376.), px(22.)), gpui::Modifiers::default());
        assert_eq!(
            clipboard(view),
            markdown,
            "the control is gone once the pointer leaves the table"
        );
        assert!(!row_clicked.get(), "no row was activated along the way");
    }

    #[gpui::test]
    fn narrow_copyable_table_scrolls_and_copies_from_keyboard(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(400.)).child(
                    Table::new(["A", "B"])
                        .id("narrow-copy")
                        .copyable(true)
                        .column(
                            Column::new("First")
                                .min_width(180.)
                                .text(|row: &&str, _| (*row).into()),
                        )
                        .column(
                            Column::new("Second")
                                .min_width(170.)
                                .text(|row: &&str, _| (*row).into()),
                        )
                        .column(
                            Column::new("Third")
                                .min_width(200.)
                                .text(|row: &&str, _| (*row).into()),
                        ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        let draw = |view: &mut gpui::VisualTestContext| {
            view.update(|window, cx| window.draw(cx).clear(cx));
        };
        draw(view);
        let copy = view
            .debug_bounds("table-copy-narrow-copy")
            .expect("copy action");
        let third = view.debug_bounds("table-header-2").expect("third header");
        assert!(
            copy.left() >= px(180.),
            "the action sits after the visible first column"
        );
        view.simulate_mouse_move(
            gpui::point(px(100.), px(60.)),
            None,
            gpui::Modifiers::default(),
        );
        draw(view);
        assert_eq!(
            view.debug_bounds("table-copy-narrow-copy"),
            Some(copy),
            "hovering does not move the action"
        );
        view.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(100.), px(60.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(-120.), px(0.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        draw(view);
        let moved = view
            .debug_bounds("table-header-2")
            .expect("scrolled header");
        assert!(
            moved.left() < third.left(),
            "the shared header scrolls inside the narrow table"
        );
        assert_eq!(
            view.debug_bounds("table-copy-narrow-copy"),
            Some(copy),
            "the action stays outside the horizontal scroll area"
        );

        let mut copied = None;
        for _ in 0..6 {
            view.update(|window, cx| window.focus_next(cx));
            draw(view);
            press(view, "enter");
            draw(view);
            if let Some(text) =
                view.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
                && text.starts_with("| First | Second | Third |")
            {
                copied = Some(text);
                break;
            }
        }
        let copied = copied.expect("Tab and Enter copy the narrow table");
        assert!(
            copied.contains("| A | A | A |"),
            "row data is copied: {copied}"
        );
    }

    #[gpui::test]
    fn renders_header_and_rows_with_stripe_and_border(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Table::new([("2016-05-03", "Tom"), ("2016-05-02", "Tom")])
                    .border(true)
                    .stripe(true)
                    .column(
                        Column::new("Date")
                            .width(120.)
                            .text(|row: &(&str, &str), _| row.0.into()),
                    )
                    .column(
                        Column::new("Name")
                            .min_width(80.)
                            .text(|row: &(&str, &str), _| row.1.into()),
                    )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
    }

    #[gpui::test]
    fn column_grips_resize_and_reorder_without_changing_identity(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    div().w(px(500.)).child(
                        Table::new(["row"])
                            .id("column-test")
                            .columns_resizable(true)
                            .columns_reorderable(true)
                            .column(
                                Column::new("First")
                                    .width(120.)
                                    .text(|row: &&str, _| (*row).into()),
                            )
                            .column(Column::new("Second").width(120.)),
                    ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let start = view.debug_bounds("table-column-true-0").unwrap().center();
        let end = gpui::point(start.x + px(28.), start.y);
        view.simulate_mouse_down(start, MouseButton::Left, Default::default());
        view.simulate_mouse_move(end, Some(MouseButton::Left), Default::default());
        view.simulate_mouse_up(end, MouseButton::Left, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            view.debug_bounds("table-header-0").unwrap().size.width,
            px(148.)
        );
        let start = view.debug_bounds("table-column-false-0").unwrap().center();
        let end = view.debug_bounds("table-header-1").unwrap().center();
        view.simulate_mouse_down(start, MouseButton::Left, Default::default());
        view.simulate_mouse_move(end, Some(MouseButton::Left), Default::default());
        view.simulate_mouse_up(end, MouseButton::Left, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let first = view.debug_bounds("table-header-0").unwrap();
        let second = view.debug_bounds("table-header-1").unwrap();
        assert!(first.left() > second.left());
        assert_eq!(first.size.width, px(148.));
    }

    #[gpui::test]
    fn fixed_right_grips_reserve_header_text_space_and_do_not_resize(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(360.)).child(
                    Table::new([0usize])
                        .id("fixed-right-grips")
                        .columns_resizable(true)
                        .columns_reorderable(true)
                        .height(120.)
                        .column(
                            Column::new("Left")
                                .width(80.)
                                .fixed_left()
                                .text(|row: &usize, _| format!("L{row}").into()),
                        )
                        .column(
                            Column::new("Name")
                                .width(140.)
                                .text(|row: &usize, _| format!("N{row}").into()),
                        )
                        .column(
                            Column::new("Date")
                                .width(140.)
                                .fixed_right()
                                .text(|row: &usize, _| format!("D{row}").into()),
                        ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        let header = view.debug_bounds("table-header-2").unwrap();
        let resize = view.debug_bounds("table-column-true-2").unwrap();
        let reorder = view.debug_bounds("table-column-false-2").unwrap();
        let label = view.debug_bounds("table-header-label-2").unwrap();
        assert_eq!(header.size.width, px(140.));
        // The fixed-right pane owns its grips on the leading edge, stacked
        // without sharing a hit column.
        assert_eq!(resize.left(), header.left());
        assert_eq!(resize.size.width, px(8.));
        assert_eq!(reorder.left(), header.left() + px(8.));
        assert_eq!(reorder.size.width, px(16.));
        // The label starts after the grips and ends before the cell border.
        assert!(
            label.left() >= reorder.right(),
            "label {label:?} must not sit under the reorder grip {reorder:?}"
        );
        assert_eq!(label.right(), header.right() - px(12.));
        assert!(label.size.width > px(0.));

        // Dragging the reorder grip to another pane must not resize the column.
        let start = reorder.center();
        let end = gpui::point(start.x - px(40.), start.y);
        view.simulate_mouse_down(start, MouseButton::Left, Default::default());
        view.simulate_mouse_move(end, Some(MouseButton::Left), Default::default());
        view.simulate_mouse_up(end, MouseButton::Left, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            view.debug_bounds("table-header-2").unwrap().size.width,
            px(140.),
            "the reorder grip must not begin a resize"
        );

        // The resize grip still adjusts the pinned width independently.
        let start = view.debug_bounds("table-column-true-2").unwrap().center();
        let end = gpui::point(start.x - px(20.), start.y);
        view.simulate_mouse_down(start, MouseButton::Left, Default::default());
        view.simulate_mouse_move(end, Some(MouseButton::Left), Default::default());
        view.simulate_mouse_up(end, MouseButton::Left, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            view.debug_bounds("table-header-2").unwrap().size.width,
            px(160.),
            "the resize grip keeps its direction-aware width adjustment"
        );
    }

    fn dashed_preview(window: &Window) -> Option<(f32, f32, f32, f32)> {
        let scale = window.scale_factor();
        window
            .painted_quads()
            .into_iter()
            .find(|quad| quad.border_style == gpui::BorderStyle::Dashed)
            .map(|quad| {
                (
                    quad.bounds.left().as_f32() / scale,
                    quad.bounds.top().as_f32() / scale,
                    quad.bounds.size.width.as_f32() / scale,
                    quad.bounds.size.height.as_f32() / scale,
                )
            })
    }

    #[gpui::test]
    fn reorder_preview_follows_pointer_and_only_valid_drops_commit(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(400.)).child(
                    Table::new([0usize])
                        .id("reorder-preview")
                        .columns_reorderable(true)
                        .height(200.)
                        .column(
                            Column::new("First")
                                .width(120.)
                                .text(|row: &usize, _| format!("A{row}").into()),
                        )
                        .column(
                            Column::new("Second")
                                .width(120.)
                                .text(|row: &usize, _| format!("B{row}").into()),
                        )
                        .column(
                            Column::new("Third")
                                .width(120.)
                                .text(|row: &usize, _| format!("C{row}").into()),
                        ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        let table = view.debug_bounds("table").unwrap();
        let first = view.debug_bounds("table-header-0").unwrap();
        let second = view.debug_bounds("table-header-1").unwrap();
        assert!(first.left() < second.left());
        let grip = view.debug_bounds("table-column-false-0").unwrap().center();

        // The preview appears only after the 4 px threshold and tracks the
        // pointer while spanning the header and the visible body.
        view.simulate_mouse_move(grip, None, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_mouse_down(grip, MouseButton::Left, Default::default());
        view.simulate_mouse_move(
            gpui::point(grip.x + px(3.), grip.y),
            Some(MouseButton::Left),
            Default::default(),
        );
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            view.update(|window, _| dashed_preview(window)).is_none(),
            "a 3 px nudge stays below the drag threshold"
        );
        let moved = gpui::point(grip.x + px(60.), grip.y);
        view.simulate_mouse_move(moved, Some(MouseButton::Left), Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let (left, top, width, height) = view
            .update(|window, _| dashed_preview(window))
            .expect("the reorder drag paints a dashed column outline");
        assert!(
            (width - 120.).abs() < 1.,
            "preview matches the column width"
        );
        assert!(
            (left - (f32::from(first.left()) + 60.)).abs() < 2.,
            "preview follows the pointer from the grabbed column: {left}"
        );
        assert!((top - f32::from(first.top())).abs() < 1.);
        assert!(
            (top + height - f32::from(table.bottom())).abs() < 1.,
            "preview spans the visible body"
        );

        view.simulate_mouse_move(
            gpui::point(grip.x + px(90.), grip.y),
            Some(MouseButton::Left),
            Default::default(),
        );
        view.update(|window, cx| window.draw(cx).clear(cx));
        let (followed, _, _, _) = view.update(|window, _| dashed_preview(window)).unwrap();
        assert!(
            (followed - (f32::from(first.left()) + 90.)).abs() < 2.,
            "preview keeps tracking horizontal movement"
        );

        // Escape cancels without reordering or leaving a preview behind.
        view.simulate_keystrokes("escape");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.update(|window, _| dashed_preview(window)).is_none());
        assert!(view.debug_bounds("table-header-0").unwrap().left() < second.left());

        // A release outside the header is not a valid drop target.
        view.simulate_mouse_move(grip, None, Default::default());
        view.simulate_mouse_down(grip, MouseButton::Left, Default::default());
        view.simulate_mouse_move(
            gpui::point(grip.x + px(60.), table.top() + px(120.)),
            Some(MouseButton::Left),
            Default::default(),
        );
        view.simulate_mouse_up(
            gpui::point(grip.x + px(60.), table.top() + px(120.)),
            MouseButton::Left,
            Default::default(),
        );
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.update(|window, _| dashed_preview(window)).is_none());
        assert!(
            view.debug_bounds("table-header-0").unwrap().left() < second.left(),
            "an invalid drop leaves the order unchanged"
        );

        // Dropping on another header of the same pane commits the move.
        let first_grip = view.debug_bounds("table-column-false-0").unwrap().center();
        let target = view.debug_bounds("table-header-1").unwrap().center();
        view.simulate_mouse_move(first_grip, None, Default::default());
        view.simulate_mouse_down(first_grip, MouseButton::Left, Default::default());
        view.simulate_mouse_move(target, Some(MouseButton::Left), Default::default());
        view.simulate_mouse_up(target, MouseButton::Left, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.update(|window, _| dashed_preview(window)).is_none());
        let first_after = view.debug_bounds("table-header-0").unwrap();
        let second_after = view.debug_bounds("table-header-1").unwrap();
        assert!(
            first_after.left() > second_after.left(),
            "a valid drop moves the dragged column"
        );
    }

    #[gpui::test]
    fn row_clicks_report_their_index(cx: &mut gpui::TestAppContext) {
        use std::cell::Cell;
        struct Harness(Rc<Cell<usize>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let clicks = self.0.clone();
                Table::new(["first", "second"])
                    .onrowclick(move |_, index, _, _, _| clicks.set(index))
                    .column(Column::new("Name").text(|row: &&str, _| (*row).into()))
            }
        }
        let clicks = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view({
            let clicks = clicks.clone();
            move |_, _| Harness(clicks)
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        // Header and rows are 40 px tall: click the second row.
        view.simulate_click(gpui::point(px(10.), px(100.)), gpui::Modifiers::default());
        assert_eq!(clicks.get(), 1, "the second row reports index 1");
    }

    #[gpui::test]
    fn row_context_and_double_click_are_independent_of_selection(cx: &mut gpui::TestAppContext) {
        type Events = Rc<RefCell<Vec<(&'static str, usize)>>>;
        struct Harness(Events);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let clicks = self.0.clone();
                let doubles = self.0.clone();
                let menus = self.0.clone();
                Table::new(["disabled", "enabled"])
                    .row_disabled(|row| *row == "disabled")
                    .column(Column::new("Name").text(|row: &&str, _| (*row).into()))
                    .onrowclick(move |_, i, _, _, _| clicks.borrow_mut().push(("click", i)))
                    .onrowdblclick(move |_, i, _, _, _| doubles.borrow_mut().push(("double", i)))
                    .onrowcontextmenu(move |_, i, e, _, _| {
                        menus.borrow_mut().push((
                            if e.mouse_position().is_some() {
                                "pointer"
                            } else {
                                "keyboard"
                            },
                            i,
                        ))
                    })
            }
        }
        let events: Events = Rc::default();
        let (_, view) = cx.add_window_view(|_, _| Harness(events.clone()));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let mut click = |button, y, click_count| {
            let position = gpui::point(px(100.), px(y));
            view.simulate_mouse_move(position, None, gpui::Modifiers::default());
            view.simulate_event(gpui::MouseDownEvent {
                button,
                position,
                click_count,
                ..Default::default()
            });
            view.simulate_event(gpui::MouseUpEvent {
                button,
                position,
                click_count,
                ..Default::default()
            });
        };
        click(MouseButton::Right, 60., 1);
        click(MouseButton::Middle, 100., 1);
        click(MouseButton::Left, 100., 1);
        click(MouseButton::Left, 100., 2);
        click(MouseButton::Right, 100., 1);
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_keystrokes("shift-f10");
        assert_eq!(
            &*events.borrow(),
            &[
                ("click", 1),
                ("click", 1),
                ("double", 1),
                ("pointer", 1),
                ("keyboard", 1)
            ]
        );
    }

    #[gpui::test]
    fn dragging_text_suppresses_the_row_click(cx: &mut gpui::TestAppContext) {
        use std::cell::Cell as StdCell;
        struct Harness(Rc<StdCell<usize>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let clicks = self.0.clone();
                Table::new(["alpha", "beta"])
                    .id("drag-table")
                    .onrowclick(move |_, _, _, _, _| clicks.set(clicks.get() + 1))
                    .column(
                        Column::new("Name")
                            .width(120.)
                            .text(|row: &&str, _| (*row).into()),
                    )
                    .column(Column::new("Note").width(120.).text(|_, _| "text".into()))
            }
        }
        let clicks = Rc::new(StdCell::new(0));
        let (_, view) = cx.add_window_view({
            let clicks = clicks.clone();
            move |_, _| Harness(clicks)
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        // Drag from the first cell into the second: a selection is made and the
        // row must not activate.
        view.simulate_mouse_down(
            gpui::point(px(20.), px(60.)),
            MouseButton::Left,
            gpui::Modifiers::default(),
        );
        view.simulate_mouse_move(
            gpui::point(px(200.), px(60.)),
            Some(MouseButton::Left),
            gpui::Modifiers::default(),
        );
        view.simulate_mouse_up(
            gpui::point(px(200.), px(60.)),
            MouseButton::Left,
            gpui::Modifiers::default(),
        );
        assert_eq!(clicks.get(), 0, "selecting text does not click the row");
        // A plain click still reports the row.
        view.simulate_click(gpui::point(px(20.), px(60.)), gpui::Modifiers::default());
        assert_eq!(clicks.get(), 1);
    }

    #[gpui::test]
    fn table_scroll_does_not_reach_an_outer_container(cx: &mut gpui::TestAppContext) {
        use std::cell::Cell as StdCell;
        struct Harness(Rc<StdCell<usize>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let outer = self.0.clone();
                div()
                    .id("outer-scroll")
                    .w(px(400.))
                    .h(px(400.))
                    .overflow_scroll()
                    .on_scroll(move |_, _, _| outer.set(outer.get() + 1))
                    .child(
                        div().w(px(300.)).child(
                            Table::new(["a", "b", "c", "d", "e", "f"])
                                .id("wheel-table")
                                .height(120.)
                                .column(Column::new("Name").text(|row: &&str, _| (*row).into())),
                        ),
                    )
            }
        }
        let outer = Rc::new(StdCell::new(0));
        let (_, view) = cx.add_window_view({
            let outer = outer.clone();
            move |_, _| Harness(outer)
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(20.), px(60.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-20.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        assert_eq!(outer.get(), 0, "the table body owns the wheel gesture");
        view.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(20.), px(380.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-20.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        assert_eq!(
            outer.get(),
            1,
            "outside the table the outer container scrolls"
        );
    }

    #[gpui::test]
    fn hover_requests_a_repaint_on_pointer_entry(cx: &mut gpui::TestAppContext) {
        use std::cell::Cell as StdCell;
        struct Harness(Rc<StdCell<usize>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                self.0.set(self.0.get() + 1);
                Table::new(["alpha", "beta"])
                    .id("hover-table")
                    .onrowclick(|_, _, _, _, _| {})
                    .column(Column::new("Name").text(|row: &&str, _| (*row).into()))
            }
        }
        let renders = Rc::new(StdCell::new(0));
        let (_, view) = cx.add_window_view({
            let renders = renders.clone();
            move |_, _| Harness(renders)
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let idle = renders.get();
        // GPUI styles `hover` from the hitbox at paint time, and a transition
        // asks the owning view for one repaint; the row highlight therefore
        // lands on the next frame rather than inside the move event.
        view.simulate_mouse_move(
            gpui::point(px(20.), px(60.)),
            None,
            gpui::Modifiers::default(),
        );
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            renders.get() > idle,
            "entering a row must schedule a repaint"
        );
    }

    /// Release-only probe for the backlog's large-table budget. It measures
    /// the CPU-side draw of a fixed virtualized viewport; it is not a desktop
    /// frame-percentile or memory measurement. Run with:
    /// `cargo test --release --offline --lib large_table_draw_probe -- --ignored --nocapture`
    #[gpui::test]
    #[ignore = "release performance probe"]
    fn large_table_draw_probe(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let rows: Rc<Vec<usize>> = Rc::new((0..100_000).collect());
                let mut table = Table::from_shared_rows(rows)
                    .id("probe-table")
                    .virtualized(true)
                    .height(600.);
                for column in 0..10 {
                    table = table.column(
                        Column::new(format!("Column {column}"))
                            .text(move |row: &usize, _| format!("{row}").into()),
                    );
                }
                table
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.simulate_resize(gpui::size(px(1440.), px(900.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let mut samples = Vec::with_capacity(30);
        for _ in 0..30 {
            let start = std::time::Instant::now();
            view.update(|window, cx| window.draw(cx).clear(cx));
            samples.push(start.elapsed().as_secs_f64() * 1000.);
        }
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let at = |percent: f64| samples[(samples.len() as f64 * percent) as usize];
        println!(
            "table 100k x 10 draw: p50={:.3}ms p95={:.3}ms p99={:.3}ms",
            at(0.50),
            at(0.95),
            at(0.99)
        );
    }

    #[gpui::test]
    fn row_selection_skips_disabled_and_select_all_uses_enabled_rows(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Harness {
            selected: Rc<RefCell<Vec<String>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let selected = self.selected.clone();
                div().w(px(320.)).child(
                    Table::new(["a", "b", "c"])
                        .id("selection-table")
                        .row_key(|row: &&str| ElementId::Name(format!("row-{row}").into()))
                        .row_selection(TableRowSelection::Multiple)
                        .row_disabled(|row: &&str| *row == "b")
                        .column(Column::new("Name").text(|row: &&str, _| (*row).into()))
                        .onselectionchange(move |keys, _, _| {
                            *selected.borrow_mut() =
                                keys.iter().map(|key| format!("{key:?}")).collect();
                        }),
                )
            }
        }
        let selected = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let selected = selected.clone();
            move |_, _| Harness { selected }
        });
        view.simulate_resize(gpui::size(px(400.), px(400.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let click_row = |view: &mut gpui::VisualTestContext, selector: &'static str| {
            let bounds = view.debug_bounds(selector).unwrap();
            view.simulate_click(bounds.center(), gpui::Modifiers::default());
            view.update(|window, cx| window.draw(cx).clear(cx));
        };
        click_row(view, "table-row-0");
        assert_eq!(selected.borrow().len(), 1);
        // Disabled rows ignore pointer selection.
        click_row(view, "table-row-1");
        assert_eq!(selected.borrow().len(), 1);
        click_row(view, "table-row-2");
        assert_eq!(selected.borrow().len(), 2);
        // All enabled rows are selected, so the header clears them.
        let all = view.debug_bounds("table-select-all").unwrap();
        view.simulate_click(all.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(selected.borrow().is_empty());
        // And a second click selects exactly the two enabled rows.
        view.simulate_click(all.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(selected.borrow().len(), 2);
        assert!(selected.borrow().iter().all(|key| !key.contains("row-b")));
    }

    #[gpui::test]
    fn keyboard_navigation_skips_disabled_rows_and_toggles(cx: &mut gpui::TestAppContext) {
        struct Harness {
            selected: Rc<RefCell<Vec<String>>>,
            current: Rc<RefCell<Option<String>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let selected = self.selected.clone();
                let current = self.current.clone();
                div().w(px(320.)).child(
                    Table::new(["a", "b", "c"])
                        .id("keyboard-table")
                        .row_key(|row: &&str| ElementId::Name(format!("row-{row}").into()))
                        .row_selection(TableRowSelection::Multiple)
                        .row_disabled(|row: &&str| *row == "b")
                        .column(Column::new("Name").text(|row: &&str, _| (*row).into()))
                        .onselectionchange(move |keys, _, _| {
                            *selected.borrow_mut() =
                                keys.iter().map(|key| format!("{key:?}")).collect();
                        })
                        .oncurrentchange(move |key, _, _| {
                            *current.borrow_mut() = key.map(|key| format!("{key:?}"));
                        }),
                )
            }
        }
        let selected = Rc::new(RefCell::new(Vec::new()));
        let current = Rc::new(RefCell::new(None));
        let (_, view) = cx.add_window_view({
            let selected = selected.clone();
            let current = current.clone();
            move |_, _| Harness { selected, current }
        });
        view.simulate_resize(gpui::size(px(400.), px(400.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let first = view.debug_bounds("table-row-0").unwrap();
        view.simulate_click(first.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            current
                .borrow()
                .as_deref()
                .is_some_and(|key| key.contains("row-a"))
        );
        view.simulate_keystrokes("down");
        assert!(
            current
                .borrow()
                .as_deref()
                .is_some_and(|key| key.contains("row-c"))
        );
        view.simulate_keystrokes("space");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(selected.borrow().len(), 2);
        assert!(selected.borrow().iter().any(|key| key.contains("row-c")));
        // Ctrl+A selects every enabled row.
        view.simulate_keystrokes("ctrl-a");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(selected.borrow().len(), 2);
    }

    fn fixed_table(id: &'static str, virtualized: bool) -> Table<usize> {
        let rows = if virtualized { 0..10_000 } else { 0..20 };
        Table::new(rows)
            .id(id)
            .row_key(|row| *row)
            .height(200.)
            .virtualized(virtualized)
            .column(
                Column::new("Left")
                    .width(80.)
                    .fixed_left()
                    .text(|row: &usize, _| format!("L{row}").into()),
            )
            .column(
                Column::new("A")
                    .width(180.)
                    .text(|row: &usize, _| format!("A{row}").into()),
            )
            .column(
                Column::new("B")
                    .width(180.)
                    .text(|row: &usize, _| format!("B{row}").into()),
            )
            .column(
                Column::new("Right")
                    .width(80.)
                    .fixed_right()
                    .text(|row: &usize, _| format!("R{row}").into()),
            )
    }

    #[gpui::test]
    fn fixed_columns_stay_pinned_while_center_scrolls(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .w(px(320.))
                    .child(fixed_table("fixed-horizontal", false))
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        let left = view.debug_bounds("table-header-0").unwrap();
        let center = view.debug_bounds("table-header-1").unwrap();
        let right = view.debug_bounds("table-header-3").unwrap();
        assert_eq!(left.left(), px(0.));
        assert_eq!(center.left(), px(80.));
        assert_eq!(right.left(), px(240.));
        view.simulate_mouse_move(
            gpui::point(px(200.), px(80.)),
            None,
            gpui::Modifiers::default(),
        );
        view.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(200.), px(80.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(-120.), px(0.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(view.debug_bounds("table-header-0"), Some(left));
        assert_eq!(view.debug_bounds("table-header-3"), Some(right));
        let moved = view.debug_bounds("table-header-1").unwrap();
        assert!(
            moved.left() < center.left(),
            "the center header scrolls under the pinned left column"
        );
        let left_cell = view.debug_bounds("table-cell-0-0").unwrap();
        let center_cell = view.debug_bounds("table-cell-0-1").unwrap();
        let right_cell = view.debug_bounds("table-cell-0-3").unwrap();
        assert_eq!(left_cell.left(), px(0.));
        assert_eq!(right_cell.left(), px(240.));
        assert_eq!(left_cell.top(), center_cell.top());
        assert_eq!(right_cell.top(), center_cell.top());
    }

    #[gpui::test]
    fn horizontal_scrollbar_hover_target_covers_its_painted_track(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .w(px(320.))
                    .child(fixed_table("horizontal-hover", false))
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        let position = gpui::point(px(200.), px(80.));
        view.simulate_mouse_move(position, None, gpui::Modifiers::default());
        view.simulate_event(gpui::ScrollEvent {
            position,
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(-120.), px(0.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        let region = view
            .debug_bounds("scrollbar-region-h")
            .expect("horizontal scrollbar region");
        let track = view
            .debug_bounds("scrollbar-track-h")
            .expect("horizontal scrollbar track");
        let thumb = view
            .debug_bounds("scrollbar-thumb-h")
            .expect("horizontal scrollbar thumb");
        assert_eq!(track.origin, region.origin);
        assert_eq!(track.size, region.size);
        assert!(
            thumb.center().y >= region.top() && thumb.center().y <= region.bottom(),
            "the painted thumb must sit inside the hover target: {thumb:?} vs {region:?}"
        );
        view.simulate_mouse_move(thumb.center(), None, gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            view.debug_bounds("scrollbar-track-h").is_some(),
            "hovering the painted thumb must keep the track visible"
        );
    }

    #[gpui::test]
    fn fixed_panes_sync_vertical_scrolling(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .w(px(320.))
                    .child(fixed_table("fixed-vertical", false))
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        let initial_left = view.debug_bounds("table-fixed-left-row-3").unwrap();
        let initial_center = view.debug_bounds("table-fixed-center-row-3").unwrap();
        assert_eq!(initial_left.top(), initial_center.top());
        view.simulate_mouse_move(
            gpui::point(px(20.), px(120.)),
            None,
            gpui::Modifiers::default(),
        );
        view.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(20.), px(120.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-80.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let left = view.debug_bounds("table-fixed-left-row-3").unwrap();
        let center = view.debug_bounds("table-fixed-center-row-3").unwrap();
        let right = view.debug_bounds("table-fixed-right-row-3").unwrap();
        assert!(left.top() < initial_left.top(), "the left pane scrolled");
        assert_eq!(left.top(), center.top());
        assert_eq!(right.top(), center.top());
    }

    #[gpui::test]
    fn virtual_fixed_panes_keep_rows_aligned(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(320.)).child(fixed_table("fixed-virtual", true))
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            view.debug_bounds("table-fixed-left-row-0").unwrap().top(),
            view.debug_bounds("table-fixed-center-row-0").unwrap().top()
        );
        view.simulate_mouse_move(
            gpui::point(px(20.), px(120.)),
            None,
            gpui::Modifiers::default(),
        );
        view.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(20.), px(120.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-4_000.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let aligned = (90..130).find_map(|row| {
            let left_id: &'static str =
                Box::leak(format!("table-fixed-left-row-{row}").into_boxed_str());
            let center_id: &'static str =
                Box::leak(format!("table-fixed-center-row-{row}").into_boxed_str());
            let right_id: &'static str =
                Box::leak(format!("table-fixed-right-row-{row}").into_boxed_str());
            Some((
                view.debug_bounds(left_id)?,
                view.debug_bounds(center_id)?,
                view.debug_bounds(right_id)?,
            ))
        });
        let (left, center, right) = aligned.expect("scrolled virtual rows");
        assert_eq!(left.top(), center.top());
        assert_eq!(right.top(), center.top());
        let header = view.debug_bounds("table-header-1").unwrap();
        view.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(200.), px(120.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(-120.), px(0.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(view.debug_bounds("table-header-0").unwrap().left(), px(0.));
        assert_eq!(
            view.debug_bounds("table-header-3").unwrap().left(),
            px(240.)
        );
        assert!(view.debug_bounds("table-header-1").unwrap().left() < header.left());
    }

    #[gpui::test]
    fn fixed_left_pane_keeps_row_selection_interactive(cx: &mut gpui::TestAppContext) {
        struct Harness(Rc<RefCell<Vec<String>>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let selected = self.0.clone();
                div().w(px(320.)).child(
                    Table::new(["a", "b", "c"])
                        .id("fixed-selection")
                        .row_key(|row: &&str| ElementId::Name(format!("row-{row}").into()))
                        .row_selection(TableRowSelection::Multiple)
                        .onselectionchange(move |keys, _, _| {
                            *selected.borrow_mut() =
                                keys.iter().map(|key| format!("{key:?}")).collect();
                        })
                        .column(
                            Column::new("Left")
                                .width(80.)
                                .fixed_left()
                                .text(|row: &&str, _| (*row).into()),
                        )
                        .column(
                            Column::new("Name")
                                .width(180.)
                                .text(|row: &&str, _| (*row).into()),
                        ),
                )
            }
        }
        let selected = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let selected = selected.clone();
            move |_, _| Harness(selected)
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("table-fixed-left-select-all").is_some());
        let check = view.debug_bounds("table-fixed-left-row-check-1").unwrap();
        view.simulate_click(check.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(selected.borrow().len(), 1);
        assert!(selected.borrow()[0].contains("row-b"));
    }

    #[derive(Clone)]
    struct TreeNode {
        id: usize,
        parent: Option<usize>,
        label: &'static str,
    }

    fn tree_rows() -> Vec<TreeNode> {
        vec![
            TreeNode {
                id: 1,
                parent: None,
                label: "root",
            },
            TreeNode {
                id: 2,
                parent: Some(1),
                label: "child",
            },
            TreeNode {
                id: 3,
                parent: Some(1),
                label: "sibling",
            },
            TreeNode {
                id: 4,
                parent: Some(2),
                label: "leaf",
            },
        ]
    }

    #[gpui::test]
    fn fixed_left_column_keeps_fixed_height_detail_rows_aligned(cx: &mut gpui::TestAppContext) {
        struct Harness {
            events: Rc<std::cell::RefCell<Vec<bool>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let events = self.events.clone();
                div().w(px(300.)).child(
                    el_table(vec![("Alpha", 10), ("Beta", 20)])
                        .id("fixed-detail")
                        .row_key(|row: &(&'static str, usize)| row.1)
                        .columns_resizable(true)
                        .detail_height(80.)
                        .on_row_expand(move |_, expanded, _, _| {
                            events.borrow_mut().push(expanded);
                        })
                        .expand_row(|row: &(&'static str, usize), index| {
                            div()
                                .debug_selector(move || format!("fixed-detail-content-{index}"))
                                .child(format!("details for {}", row.0))
                                .into_any_element()
                        })
                        .column(
                            Column::<(&'static str, usize)>::new("Name")
                                .width(100.)
                                .fixed_left()
                                .text(|row, _| row.0.into()),
                        )
                        .column(
                            Column::<(&'static str, usize)>::new("Value")
                                .min_width(280.)
                                .text(|row, _| row.1.to_string().into()),
                        ),
                )
            }
        }
        let events = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let events = events.clone();
            move |_, _| Harness { events }
        });
        view.simulate_resize(gpui::size(px(400.), px(400.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let fixed = view.debug_bounds("table-fixed-left").expect("fixed pane");
        assert!((fixed.size.width - px(140.)).abs() < px(0.5));
        let toggle = view
            .debug_bounds("table-row-expand-0")
            .expect("detail toggle");
        view.simulate_click(toggle.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let detail = view
            .debug_bounds("table-row-detail-0")
            .expect("expanded detail row");
        assert!(
            detail.size.width >= px(299.),
            "detail must span every column: {}",
            detail.size.width
        );
        assert!(view.debug_bounds("fixed-detail-content-0").is_some());
        assert_eq!(&*events.borrow(), &[true]);
        assert!(view.debug_bounds("table-fixed-center").is_some());

        let left_cell = view.debug_bounds("table-cell-0-0").expect("fixed cell");
        let center_cell = view.debug_bounds("table-cell-0-1").expect("center cell");
        view.simulate_mouse_move(
            gpui::point(px(180.), px(50.)),
            None,
            gpui::Modifiers::default(),
        );
        view.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(180.), px(50.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(-80.), px(0.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(view.debug_bounds("table-cell-0-0"), Some(left_cell));
        assert!(
            view.debug_bounds("table-cell-0-1")
                .is_some_and(|cell| cell.left() < center_cell.left()),
            "center cells share the horizontal offset while the fixed cell stays put"
        );
        assert_eq!(
            view.debug_bounds("table-row-detail-0")
                .expect("detail row")
                .size
                .width,
            detail.size.width
        );
    }

    #[gpui::test]
    fn tree_rows_expand_collapse_and_report_requests(cx: &mut gpui::TestAppContext) {
        struct Harness {
            events: Rc<RefCell<Vec<(ElementId, bool)>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let events = self.events.clone();
                div().w(px(420.)).child(
                    el_table(tree_rows())
                        .id("tree-test")
                        .row_key(|row: &TreeNode| ElementId::Name(format!("id-{}", row.id).into()))
                        .tree_parent(|row| {
                            row.parent
                                .map(|id| ElementId::Name(format!("id-{id}").into()))
                        })
                        .on_tree_expand(move |key, expanded, _, _| {
                            events.borrow_mut().push((key.clone(), expanded));
                        })
                        .column(
                            Column::<TreeNode>::new("Name")
                                .text(|row: &TreeNode, _| row.label.into()),
                        ),
                )
            }
        }
        let events = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let events = events.clone();
            move |_, _| Harness { events }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("table-row-0").is_some());
        assert!(view.debug_bounds("table-row-1").is_none());
        let toggle = view.debug_bounds("table-tree-toggle-0").unwrap();
        view.simulate_click(toggle.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(events.borrow().len(), 1);
        assert_eq!(events.borrow()[0].0, ElementId::Name("id-1".into()));
        assert!(view.debug_bounds("table-row-1").is_some());
        assert!(view.debug_bounds("table-row-2").is_some());
        assert!(view.debug_bounds("table-row-3").is_none());
        let child_toggle = view.debug_bounds("table-tree-toggle-1").unwrap();
        view.simulate_click(child_toggle.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("table-row-3").is_some());
        let toggle = view.debug_bounds("table-tree-toggle-0").unwrap();
        view.simulate_click(toggle.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("table-row-1").is_none());
        let events = events.borrow();
        assert_eq!(events.len(), 3);
        assert!(events[0].1);
        assert!(events[1].1);
        assert!(!events[2].1);
    }

    #[gpui::test]
    fn table_disclosure_toggles_activate_from_the_keyboard(cx: &mut gpui::TestAppContext) {
        struct Harness {
            events: Rc<RefCell<Vec<(ElementId, bool)>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let events = self.events.clone();
                div().w(px(420.)).child(
                    el_table(tree_rows())
                        .id("tree-keyboard-test")
                        .row_key(|row: &TreeNode| ElementId::Name(format!("id-{}", row.id).into()))
                        .tree_parent(|row| {
                            row.parent
                                .map(|id| ElementId::Name(format!("id-{id}").into()))
                        })
                        .on_tree_expand(move |key, expanded, _, _| {
                            events.borrow_mut().push((key.clone(), expanded));
                        })
                        .column(
                            Column::<TreeNode>::new("Name")
                                .text(|row: &TreeNode, _| row.label.into()),
                        ),
                )
            }
        }
        let events = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let events = events.clone();
            move |_, _| Harness { events }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let toggle = view.debug_bounds("table-tree-toggle-0").unwrap();
        view.simulate_click(toggle.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(events.borrow().len(), 1);
        // The toggle keeps focus and Enter collapses the same row.
        view.simulate_keystrokes("enter");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(events.borrow().len(), 2);
        assert!(!events.borrow()[1].1);
        assert!(view.debug_bounds("table-row-1").is_none());
        // Space expands it again; the pointer path never fired a second event.
        view.simulate_keystrokes("space");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(events.borrow().len(), 3);
        assert!(events.borrow()[2].1);
        assert!(view.debug_bounds("table-row-1").is_some());
    }

    #[gpui::test]
    fn default_expand_all_shows_the_whole_tree(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(420.)).child(
                    el_table(tree_rows())
                        .id("default-expanded-tree")
                        .row_key(|row: &TreeNode| ElementId::Name(format!("id-{}", row.id).into()))
                        .tree_parent(|row| {
                            row.parent
                                .map(|id| ElementId::Name(format!("id-{id}").into()))
                        })
                        .default_expand_all(true)
                        .column(
                            Column::<TreeNode>::new("Name")
                                .text(|row: &TreeNode, _| row.label.into()),
                        ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("table-row-0").is_some());
        assert!(view.debug_bounds("table-row-3").is_some());
    }

    #[gpui::test]
    fn lazy_tree_rows_keep_a_chevron_until_children_arrive(cx: &mut gpui::TestAppContext) {
        struct Harness {
            events: Rc<RefCell<Vec<(ElementId, bool)>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let events = self.events.clone();
                div().w(px(360.)).child(
                    el_table(tree_rows().into_iter().take(1))
                        .id("lazy-tree-test")
                        .row_key(|row: &TreeNode| ElementId::Name(format!("id-{}", row.id).into()))
                        .tree_parent(|_| None)
                        .tree_has_children(|_| true)
                        .on_tree_expand(move |key, expanded, _, _| {
                            events.borrow_mut().push((key.clone(), expanded));
                        })
                        .column(
                            Column::<TreeNode>::new("Name")
                                .text(|row: &TreeNode, _| row.label.into()),
                        ),
                )
            }
        }
        let events = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let events = events.clone();
            move |_, _| Harness { events }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let toggle = view
            .debug_bounds("table-tree-toggle-0")
            .expect("lazy chevron without loaded children");
        view.simulate_click(toggle.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(events.borrow().len(), 1);
        assert!(events.borrow()[0].1);
    }

    #[gpui::test]
    fn detail_rows_toggle_below_their_parent(cx: &mut gpui::TestAppContext) {
        struct Harness {
            events: Rc<RefCell<Vec<(ElementId, bool)>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let events = self.events.clone();
                div().w(px(360.)).child(
                    el_table([1usize, 2])
                        .id("detail-test")
                        .row_key(|row: &usize| *row)
                        .on_row_expand(move |key, expanded, _, _| {
                            events.borrow_mut().push((key.clone(), expanded));
                        })
                        .expand_row(|row: &usize, index| {
                            div()
                                .id(ElementId::Name(format!("detail-{index}").into()))
                                .debug_selector(move || format!("table-detail-{index}"))
                                .child(format!("details for {row}"))
                                .into_any_element()
                        })
                        .column(
                            Column::<usize>::new("Value")
                                .text(|row: &usize, _| row.to_string().into()),
                        ),
                )
            }
        }
        let events = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let events = events.clone();
            move |_, _| Harness { events }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("table-detail-0").is_none());
        let toggle = view.debug_bounds("table-row-expand-0").unwrap();
        view.simulate_click(toggle.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("table-detail-0").is_some());
        let toggle = view.debug_bounds("table-row-expand-0").unwrap();
        view.simulate_click(toggle.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("table-detail-0").is_none());
        assert_eq!(events.borrow().len(), 2);
    }

    #[gpui::test]
    fn summary_renders_below_the_body_without_a_data_row(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(360.)).child(
                    el_table([10usize, 20, 30])
                        .id("summary-test")
                        .summary(|column, rows| {
                            let total: usize = rows.iter().sum();
                            div()
                                .id("summary-value")
                                .debug_selector(|| "table-summary-value".into())
                                .child(if column == 0 {
                                    format!("Total {total}")
                                } else {
                                    String::new()
                                })
                                .into_any_element()
                        })
                        .column(
                            Column::<usize>::new("Value")
                                .text(|row: &usize, _| row.to_string().into()),
                        ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("table-summary-value").is_some());
        assert!(view.debug_bounds("table-row-0").is_some());
        assert!(view.debug_bounds("table-row-2").is_some());
    }

    #[test]
    fn merge_layout_marks_origins_and_covered_cells() {
        let rows = Rows::new(Rc::new(vec![0usize, 1, 2]));
        let span: SpanMethod<usize> =
            Rc::new(|_, row, column| (row == 0 && column == 0).then(|| CellSpan::new(2, 2)));
        let layout = merge_layout(&rows, 3, Some(&span));
        assert_eq!(layout[0][0].row_span, 2);
        assert_eq!(layout[0][0].col_span, 2);
        assert!(!layout[0][0].hidden);
        assert!(layout[0][1].hidden);
        assert!(layout[1][0].hidden);
        assert!(layout[1][1].hidden);
        assert!(!layout[1][2].hidden);
        assert_eq!(
            CellSpan::new(0, 0),
            CellSpan {
                row_span: 1,
                col_span: 1
            }
        );
    }

    #[gpui::test]
    fn merged_cells_and_variable_row_heights_render(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(360.)).child(
                    el_table([0usize, 1, 2])
                        .id("table-merge")
                        .row_height(|row, _| if *row == 1 { 60. } else { 40. })
                        .span_method(|_, row, column| {
                            (row == 0 && column == 0).then(|| CellSpan::new(2, 2))
                        })
                        .column(
                            Column::<usize>::new("A")
                                .width(80.)
                                .text(|row: &usize, _| row.to_string().into()),
                        )
                        .column(
                            Column::<usize>::new("B")
                                .width(80.)
                                .text(|row: &usize, _| row.to_string().into()),
                        )
                        .column(
                            Column::<usize>::new("C")
                                .width(80.)
                                .text(|row: &usize, _| row.to_string().into()),
                        ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        let merged = view.debug_bounds("table-cell-0-0").expect("merged cell");
        assert!(merged.size.width >= px(160.));
        assert!(merged.size.height >= px(100.));
        assert!(view.debug_bounds("table-cell-0-1").is_none());
        assert!(view.debug_bounds("table-cell-1-0").is_none());
        assert!(view.debug_bounds("table-cell-1-1").is_none());
        assert!(view.debug_bounds("table-cell-1-2").is_some());
        let row = view.debug_bounds("table-row-1").expect("variable row");
        assert_eq!(row.size.height, px(60.));
    }
}

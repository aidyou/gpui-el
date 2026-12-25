//! Element Plus Select.
//!
//! Follows `select.md`, `select.vue`, `option.vue`, `useSelect.ts`, and Theme
//! Chalk `select.scss`/`option.scss`: a 100%-width field, 32/40/24 px sizes,
//! filterable text, single and multiple selection, clearable values, disabled
//! options, a configurable popup height capped by the window, and keyboard
//! navigation. The field reuses
//! [`Input`] so filtering keeps native caret, clipboard, and IME behavior.
//!
//! Native differences: multiple selections render as removable tag chips in
//! the field (first three, then a `+N` count with a tooltip and accessible
//! label for the hidden values); while filtering, the query replaces the
//! chips. `Backspace` removes the last enabled selection and `onremove`
//! reports every removal. Remote search is caller-driven through
//! `filter_method`; `debounce` delays those calls and cancels stale ones, and
//! `option_render` supplies custom option content. Imperative focus/blur
//! exposes are not mapped.
//!
//! Multiple `multiple_limit` mirrors upstream `limitReached`: once the value
//! holds the maximum, unselected rows (including the create row) keep the
//! disabled look and are skipped by hover, arrow keys, and Enter, while
//! selected rows stay choosable so a tag or row can be removed to make room.
//! GPUI 0.1.19 exposes no accesskit disabled state, so this limit state has
//! no dedicated screen-reader attribute, the same gap as disabled options.

use std::{
    collections::BTreeMap,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Bounds, ElementId, Hsla, IntoElement, Pixels, RenderOnce, SharedString,
    Window, anchored, deferred, div, point, prelude::*, px, rgb,
};

use crate::{InputRadius, InputSize, Locale, Theme, el_component_icon, el_input, layers};

/// One Select option.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectOption {
    value: SharedString,
    label: SharedString,
    disabled: bool,
}

impl SelectOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The option value, available to `option_render` closures.
    pub fn value(&self) -> &SharedString {
        &self.value
    }

    /// The option label, available to `option_render` closures.
    pub fn label(&self) -> &SharedString {
        &self.label
    }
}

/// A labeled group of select options.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectOptionGroup {
    pub label: SharedString,
    pub options: Vec<SelectOption>,
}

impl SelectOptionGroup {
    pub fn new(
        label: impl Into<SharedString>,
        options: impl IntoIterator<Item = SelectOption>,
    ) -> Self {
        Self {
            label: label.into(),
            options: options.into_iter().collect(),
        }
    }
}

/// The controlled value reported by Select.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SelectValue {
    Single(Option<SharedString>),
    Multiple(Vec<SharedString>),
}

impl Default for SelectValue {
    fn default() -> Self {
        Self::Single(None)
    }
}

impl SelectValue {
    fn has_value(&self) -> bool {
        match self {
            Self::Single(value) => value.is_some(),
            Self::Multiple(values) => !values.is_empty(),
        }
    }
}

type ChangeHandler = Rc<dyn Fn(SelectValue, &mut Window, &mut App)>;
type VisibleHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type ValueHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type FocusHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type FilterMethod = Arc<dyn Fn(&str, &mut Window, &mut App)>;
type OptionRender = Rc<dyn Fn(&SelectOption) -> AnyElement>;

#[derive(Clone)]
struct SelectProps {
    value: SelectValue,
    options: Rc<Vec<SelectOption>>,
    multiple: bool,
    multiple_limit: usize,
    disabled: bool,
    clearable: bool,
    filterable: bool,
    remote: bool,
    reserve_keyword: bool,
    value_on_clear: Option<SharedString>,
    filter_method: Option<FilterMethod>,
    debounce: std::time::Duration,
    allow_create: bool,
    default_first_option: bool,
}

impl Default for SelectProps {
    fn default() -> Self {
        Self {
            value: SelectValue::default(),
            options: Rc::default(),
            multiple: false,
            multiple_limit: 0,
            disabled: false,
            clearable: false,
            filterable: false,
            remote: false,
            reserve_keyword: false,
            value_on_clear: None,
            filter_method: None,
            debounce: std::time::Duration::ZERO,
            allow_create: false,
            default_first_option: false,
        }
    }
}

impl SelectProps {
    /// Whether a limited multiple select already holds its maximum number of
    /// values. The limit only blocks *adding*; removing existing values stays
    /// available, as upstream's `limitReached` only covers unselected options.
    fn at_multiple_limit(&self) -> bool {
        self.multiple
            && self.multiple_limit > 0
            && matches!(&self.value, SelectValue::Multiple(values) if values.len() >= self.multiple_limit)
    }

    fn is_selected(&self, value: &SharedString) -> bool {
        match &self.value {
            SelectValue::Single(selected) => selected.as_ref() == Some(value),
            SelectValue::Multiple(values) => values.contains(value),
        }
    }

    /// Options blocked by the multiple limit behave like upstream's
    /// `limitReached` folded into `isDisabled`: they keep the disabled look,
    /// reject hover/click, and are skipped by keyboard navigation, while
    /// selected values stay selectable so they can be toggled off.
    fn can_select(&self, option: &SelectOption) -> bool {
        !option.disabled && (self.is_selected(&option.value) || !self.at_multiple_limit())
    }
}

#[derive(Clone, Default)]
struct SelectHandlers {
    onchange: Option<ChangeHandler>,
    onvisiblechange: Option<VisibleHandler>,
    onremove: Option<ValueHandler>,
    onclear: Option<FocusHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
}

#[derive(Clone, Copy)]
enum Reveal {
    Center(usize),
    Nearest(usize),
}

impl Reveal {
    fn index(self) -> usize {
        match self {
            Self::Center(index) | Self::Nearest(index) => index,
        }
    }
}

#[derive(Default)]
struct SelectState {
    open: bool,
    query: String,
    active: Option<usize>,
    focused: bool,
    hovered: bool,
    composing: bool,
    bounds: Option<Bounds<Pixels>>,
    #[cfg(test)]
    option_bounds: BTreeMap<SharedString, Bounds<Pixels>>,
    props: SelectProps,
    handlers: SelectHandlers,
    last_value: SelectValue,
    scroll: gpui::ScrollHandle,
    reveal: Option<Reveal>,
    filter_task: Option<gpui::Task<()>>,
    typeahead: String,
    /// When the last typeahead character arrived, so a pause longer than
    /// [`TYPEAHEAD_TIMEOUT`] restarts the buffer instead of extending a stale
    /// prefix.
    typeahead_at: Option<Instant>,
    layer: std::cell::Cell<Option<layers::PopupTicket>>,
}

/// Keyboard typeahead restarts once typing pauses for this long, matching
/// desktop menu and list conventions.
const TYPEAHEAD_TIMEOUT: Duration = Duration::from_millis(500);

impl SelectState {
    fn sync_value(&mut self, value: SelectValue) {
        if self.last_value != value && !self.focused {
            self.query.clear();
        }
        self.last_value = value;
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.open == open {
            return;
        }
        self.open = open;
        self.reveal = None;
        if open {
            let filtered = filtered_indices(&self.props, &self.query);
            let selected = filtered.iter().position(|index| {
                self.props
                    .options
                    .get(*index)
                    .is_some_and(|option| match &self.props.value {
                        SelectValue::Single(value) => value.as_ref() == Some(&option.value),
                        SelectValue::Multiple(values) => {
                            !option.disabled && values.contains(&option.value)
                        }
                    })
            });
            self.active = selected
                .filter(|position| {
                    filtered
                        .get(*position)
                        .and_then(|index| self.props.options.get(*index))
                        .is_some_and(|option| !option.disabled)
                })
                .or_else(|| first_selectable_or_create(&self.props, &filtered, &self.query));
            self.reveal = selected
                .map(Reveal::Center)
                .or_else(|| self.active.map(Reveal::Nearest));
        }
        if let Some(handler) = self.handlers.onvisiblechange.clone() {
            handler(open, window, cx);
        }
    }

    fn set_focused(&mut self, focused: bool, window: &mut Window, cx: &mut App) {
        self.focused = focused;
        let handler = if focused {
            self.handlers.onfocus.clone()
        } else {
            self.handlers.onblur.clone()
        };
        if let Some(handler) = handler {
            handler(window, cx);
        }
    }

    fn accept_query(&mut self, query: String, window: &mut Window, cx: &mut App) {
        if self.props.disabled {
            return;
        }
        self.query = query;
        self.set_open(true, window, cx);
        let filtered = filtered_indices(&self.props, &self.query);
        self.active = if self.props.default_first_option {
            first_selectable_or_create(&self.props, &filtered, &self.query)
        } else {
            None
        };
        self.reveal = self.active.map(Reveal::Nearest);
        self.scroll.set_offset(point(px(0.), px(0.)));
        if let Some(handler) = self.props.filter_method.clone() {
            if self.props.debounce.is_zero() {
                handler(&self.query, window, cx);
            } else {
                // A newer query replaces the pending task and cancels the
                // stale call.
                let query = self.query.clone();
                let delay = self.props.debounce;
                let task = window.spawn(cx, async move |cx| {
                    cx.background_executor().timer(delay).await;
                    let _ = cx.update(|window, cx| handler(&query, window, cx));
                });
                self.filter_task = Some(task);
            }
        }
    }

    fn navigate(&mut self, direction: i32) {
        let filtered = filtered_indices(&self.props, &self.query);
        let create = selectable_create_index(&self.props, filtered.len(), &self.query);
        let count = filtered.len() + usize::from(create.is_some());
        if count == 0 {
            self.active = None;
            return;
        }
        let mut current = self.active.unwrap_or(0).min(count - 1);
        for _ in 0..count {
            current = (current as i32 + direction).rem_euclid(count as i32) as usize;
            if current == filtered.len() {
                self.active = Some(current);
                return;
            }
            let Some(option_index) = filtered.get(current) else {
                self.active = None;
                return;
            };
            let selectable = self
                .props
                .options
                .get(*option_index)
                .is_none_or(|option| self.props.can_select(option));
            if selectable {
                self.active = Some(current);
                return;
            }
        }
        self.active = None;
    }

    fn focus_edge(&mut self, end: bool) {
        let filtered = filtered_indices(&self.props, &self.query);
        self.active = if end {
            filtered
                .iter()
                .rposition(|index| {
                    self.props
                        .options
                        .get(*index)
                        .is_none_or(|option| self.props.can_select(option))
                })
                .or_else(|| selectable_create_index(&self.props, filtered.len(), &self.query))
        } else {
            first_selectable_or_create(&self.props, &filtered, &self.query)
        };
    }

    fn select_active(&mut self, window: &mut Window, cx: &mut App) {
        let Some(active) = self.active else {
            return;
        };
        let filtered = filtered_indices(&self.props, &self.query);
        let option = if active == filtered.len() {
            created_option(&self.props, &self.query)
        } else {
            filtered
                .get(active)
                .and_then(|index| self.props.options.get(*index))
                .cloned()
        };
        if let Some(option) = option {
            self.select_option(option, window, cx);
        }
    }

    fn select_option(&mut self, option: SelectOption, window: &mut Window, cx: &mut App) {
        if self.props.disabled || !self.props.can_select(&option) {
            return;
        }
        let old = self.props.value.clone();
        let mut removed = None;
        let new = if self.props.multiple {
            let mut values = match &old {
                SelectValue::Multiple(values) => values.clone(),
                _ => Vec::new(),
            };
            if let Some(index) = values.iter().position(|value| value == &option.value) {
                removed = Some(values.remove(index));
            } else if self.props.multiple_limit == 0 || values.len() < self.props.multiple_limit {
                values.push(option.value.clone());
            }
            SelectValue::Multiple(values)
        } else {
            self.set_open(false, window, cx);
            SelectValue::Single(Some(option.value.clone()))
        };
        if new != old {
            self.props.value = new.clone();
            self.last_value = new.clone();
            if let Some(handler) = self.handlers.onchange.clone() {
                handler(new, window, cx);
            }
        }
        if let Some(value) = removed
            && let Some(handler) = self.handlers.onremove.clone()
        {
            handler(value, window, cx);
        }
        if !self.props.multiple || !self.props.reserve_keyword {
            self.query.clear();
        }
    }

    fn remove_value(&mut self, value: SharedString, window: &mut Window, cx: &mut App) {
        if self.props.disabled {
            return;
        }
        let SelectValue::Multiple(values) = &self.props.value else {
            return;
        };
        if self
            .props
            .options
            .iter()
            .find(|option| option.value == value)
            .is_some_and(|option| option.disabled)
        {
            return;
        }
        let Some(index) = values.iter().position(|selected| selected == &value) else {
            return;
        };
        let mut values = values.clone();
        values.remove(index);
        let new = SelectValue::Multiple(values);
        self.props.value = new.clone();
        self.last_value = new.clone();
        if let Some(handler) = self.handlers.onchange.clone() {
            handler(new, window, cx);
        }
        if let Some(handler) = self.handlers.onremove.clone() {
            handler(value, window, cx);
        }
    }

    fn remove_last(&mut self, window: &mut Window, cx: &mut App) {
        let SelectValue::Multiple(values) = &self.props.value else {
            return;
        };
        let value = values.iter().rev().find(|value| {
            self.props
                .options
                .iter()
                .find(|option| option.value == **value)
                .is_none_or(|option| !option.disabled)
        });
        if let Some(value) = value.cloned() {
            self.remove_value(value, window, cx);
        }
    }

    fn clear(&mut self, window: &mut Window, cx: &mut App) {
        if self.props.disabled {
            return;
        }
        let old = self.props.value.clone();
        let new = if self.props.multiple {
            let values = match &old {
                SelectValue::Multiple(values) => values
                    .iter()
                    .filter(|value| {
                        self.props
                            .options
                            .iter()
                            .find(|option| option.value == **value)
                            .is_some_and(|option| option.disabled)
                    })
                    .cloned()
                    .collect(),
                _ => Vec::new(),
            };
            SelectValue::Multiple(values)
        } else {
            SelectValue::Single(self.props.value_on_clear.clone())
        };
        if new != old {
            self.props.value = new.clone();
            self.last_value = new.clone();
            if let Some(handler) = self.handlers.onchange.clone() {
                handler(new, window, cx);
            }
        }
        self.query.clear();
        self.set_open(false, window, cx);
        if let Some(handler) = self.handlers.onclear.clone() {
            handler(window, cx);
        }
    }

    fn key(&mut self, key: &str, ch: Option<&str>, window: &mut Window, cx: &mut App) -> bool {
        if self.props.disabled || self.composing {
            return false;
        }
        match key {
            "down" | "up" => {
                if !self.open {
                    self.set_open(true, window, cx);
                } else {
                    self.navigate(if key == "down" { 1 } else { -1 });
                    self.reveal = self.active.map(Reveal::Nearest);
                }
                true
            }
            "enter" => {
                if self.open {
                    self.select_active(window, cx);
                } else {
                    self.set_open(true, window, cx);
                }
                true
            }
            "escape" => {
                if self.query.is_empty() {
                    self.set_open(false, window, cx);
                } else {
                    self.query.clear();
                    self.active =
                        first_selectable(&self.props, &filtered_indices(&self.props, &self.query));
                    self.reveal = self.active.map(Reveal::Nearest);
                }
                true
            }
            "home" if self.open => {
                self.focus_edge(false);
                self.reveal = self.active.map(Reveal::Nearest);
                true
            }
            "end" if self.open => {
                self.focus_edge(true);
                self.reveal = self.active.map(Reveal::Nearest);
                true
            }
            // A multiple field removes one tag per Backspace; clearing the
            // whole group stays with the explicit clear affordance.
            "backspace"
                if self.props.multiple && self.query.is_empty() && self.props.filterable =>
            {
                self.remove_last(window, cx);
                true
            }
            "backspace" if !self.open && self.props.clearable && self.props.value.has_value() => {
                self.clear(window, cx);
                true
            }
            _ => {
                let Some(ch) = ch.filter(|ch| {
                    ch.chars().count() == 1 && !ch.chars().next().is_some_and(char::is_control)
                }) else {
                    self.typeahead.clear();
                    self.typeahead_at = None;
                    return false;
                };
                if self.open || self.props.filterable {
                    return false;
                }
                // A pause longer than the timeout restarts the buffer, so a
                // stale prefix can't absorb a fresh search.
                let now = Instant::now();
                if self
                    .typeahead_at
                    .is_some_and(|at| now.duration_since(at) > TYPEAHEAD_TIMEOUT)
                {
                    self.typeahead.clear();
                }
                self.typeahead_at = Some(now);
                self.typeahead.push_str(ch);
                let needle = self.typeahead.to_lowercase();
                let Some(option) = self
                    .props
                    .options
                    .iter()
                    .find(|option| {
                        self.props.can_select(option)
                            && option.label.to_lowercase().starts_with(&needle)
                    })
                    .cloned()
                else {
                    // No match: drop the buffer so the next keystroke opens a
                    // fresh single-character search.
                    self.typeahead.clear();
                    self.typeahead_at = None;
                    return false;
                };
                self.select_option(option, window, cx);
                true
            }
        }
    }
}

fn field_display(
    show_tags: bool,
    editing: bool,
    open: bool,
    query: &str,
    summary: &str,
) -> SharedString {
    if show_tags {
        SharedString::default()
    } else if editing && (open || !query.is_empty()) {
        query.into()
    } else {
        summary.into()
    }
}

fn filtered_indices(props: &SelectProps, query: &str) -> Vec<usize> {
    if !props.filterable || query.trim().is_empty() || props.remote || props.filter_method.is_some()
    {
        return (0..props.options.len()).collect();
    }
    let query = query.to_lowercase();
    props
        .options
        .iter()
        .enumerate()
        .filter(|(_, option)| {
            option.label.to_lowercase().contains(&query)
                || option.value.to_lowercase().contains(&query)
        })
        .map(|(index, _)| index)
        .collect()
}

fn first_selectable(props: &SelectProps, indices: &[usize]) -> Option<usize> {
    indices.iter().position(|index| {
        props
            .options
            .get(*index)
            .is_none_or(|option| props.can_select(option))
    })
}

fn created_option(props: &SelectProps, query: &str) -> Option<SelectOption> {
    if !props.allow_create || !props.filterable {
        return None;
    }
    let query = query.trim();
    if query.is_empty() || props.options.iter().any(|option| option.value == query) {
        return None;
    }
    Some(SelectOption::new(query, query))
}

/// The create row's flat-row index when creating is currently allowed. A full
/// multiple select still shows the row but disables it, so it must not be
/// reachable by keyboard.
fn selectable_create_index(props: &SelectProps, index: usize, query: &str) -> Option<usize> {
    created_option(props, query)
        .filter(|_| !props.at_multiple_limit())
        .map(|_| index)
}

fn first_selectable_or_create(
    props: &SelectProps,
    indices: &[usize],
    query: &str,
) -> Option<usize> {
    first_selectable(props, indices)
        .or_else(|| selectable_create_index(props, indices.len(), query))
}

/// An Element Plus select field.
#[derive(IntoElement)]
#[must_use]
pub struct Select {
    scrollbar_always: bool,
    id: ElementId,
    state: Option<gpui::Entity<SelectState>>,
    value: Option<SharedString>,
    values: Vec<SharedString>,
    options: Vec<SelectOption>,
    option_groups: Vec<SelectOptionGroup>,
    multiple: bool,
    show_checkmark: Option<bool>,
    multiple_limit: usize,
    size: InputSize,
    radius: Option<InputRadius>,
    popup_radius: Option<f32>,
    max_height: Option<f32>,
    disabled: bool,
    clearable: bool,
    filterable: bool,
    loading: bool,
    allow_create: bool,
    default_first_option: bool,
    remote: bool,
    reserve_keyword: bool,
    value_on_clear: Option<SharedString>,
    placeholder: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    active_color: Option<Hsla>,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    loading_text: Option<SharedString>,
    no_data_text: Option<SharedString>,
    no_match_text: Option<SharedString>,
    filter_method: Option<FilterMethod>,
    debounce: std::time::Duration,
    option_render: Option<OptionRender>,
    onchange: Option<ChangeHandler>,
    onvisiblechange: Option<VisibleHandler>,
    onremove: Option<ValueHandler>,
    onclear: Option<FocusHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
}

/// Creates a select field.
#[track_caller]
pub fn el_select() -> Select {
    Select::new()
}

impl Default for Select {
    fn default() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            state: None,
            value: None,
            values: Vec::new(),
            options: Vec::new(),
            option_groups: Vec::new(),
            multiple: false,
            show_checkmark: None,
            multiple_limit: 0,
            size: InputSize::Default,
            radius: None,
            popup_radius: None,
            max_height: None,
            disabled: false,
            clearable: false,
            filterable: false,
            loading: false,
            allow_create: false,
            default_first_option: false,
            remote: false,
            reserve_keyword: false,
            value_on_clear: None,
            placeholder: None,
            accessibility_label: None,
            active_color: None,
            prefix: None,
            suffix: None,
            header: None,
            footer: None,
            loading_text: None,
            no_data_text: None,
            no_match_text: None,
            filter_method: None,
            debounce: std::time::Duration::ZERO,
            option_render: None,
            onchange: None,
            onvisiblechange: None,
            onremove: None,
            onclear: None,
            onfocus: None,
            onblur: None,
        }
    }
}

impl Select {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    #[cfg(test)]
    fn state(mut self, state: gpui::Entity<SelectState>) -> Self {
        self.state = Some(state);
        self
    }

    pub fn value(mut self, value: Option<SharedString>) -> Self {
        self.value = value;
        self
    }

    pub fn selected(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn values(mut self, values: impl IntoIterator<Item = SharedString>) -> Self {
        self.values = values.into_iter().collect();
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    /// Adds labeled option groups. Their options participate in filtering,
    /// keyboard navigation, and selection like flat options.
    pub fn option_groups(mut self, groups: impl IntoIterator<Item = SelectOptionGroup>) -> Self {
        self.option_groups = groups.into_iter().collect();
        self
    }

    /// Allows a filtered query to become a new option.
    pub fn allow_create(mut self, allow: bool) -> Self {
        self.allow_create = allow;
        self
    }

    /// Highlights the first matching option as soon as the query changes.
    pub fn default_first_option(mut self, default_first: bool) -> Self {
        self.default_first_option = default_first;
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Sets whether selected options show a checkmark on the right.
    /// The default shows checkmarks in multiple mode only.
    pub fn show_checkmark(mut self, show: bool) -> Self {
        self.show_checkmark = Some(show);
        self
    }

    /// Caps a multiple selection at `limit` values; `0` means unlimited. At
    /// the cap, unselected rows and the create row stay visible but ignore
    /// hover, pointer, and keyboard activation, while selected rows remain
    /// available so a value can be removed to make room.
    pub fn multiple_limit(mut self, limit: usize) -> Self {
        self.multiple_limit = limit;
        self
    }

    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    /// Sets an explicit corner profile. Without one, the trigger uses the
    /// theme's control radius or the library's 4px fallback.
    pub fn radius(mut self, radius: InputRadius) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Sets the dropdown panel corner radius in logical pixels. Without an
    /// explicit value it uses the active theme's multiline radius.
    /// Negative and non-finite values become zero.
    pub fn popup_radius(mut self, radius: f32) -> Self {
        self.popup_radius = Some(if radius.is_finite() {
            radius.max(0.)
        } else {
            0.
        });
        self
    }

    /// Caps the popup height in logical pixels; overflowing options scroll
    /// inside the popup. Unset uses the available window height; values are
    /// always clamped to the window viewport. Non-finite values become zero.
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(if height.is_finite() {
            height.max(0.)
        } else {
            0.
        });
        self
    }

    pub fn large(self) -> Self {
        self.size(InputSize::Large)
    }

    pub fn small(self) -> Self {
        self.size(InputSize::Small)
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn remote(mut self, remote: bool) -> Self {
        self.remote = remote;
        self
    }

    /// Keeps the filter query after multiple picks instead of clearing it.
    /// Defaults to false, so selecting shows the selected tags immediately.
    pub fn reserve_keyword(mut self, reserve: bool) -> Self {
        self.reserve_keyword = reserve;
        self
    }

    pub fn value_on_clear(mut self, value: Option<SharedString>) -> Self {
        self.value_on_clear = value;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Overrides the selected/active option color; primary by default.
    pub fn active_color(mut self, color: impl Into<Hsla>) -> Self {
        self.active_color = Some(color.into());
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix = Some(prefix.into_any_element());
        self
    }

    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    pub fn loading_text(mut self, text: impl Into<SharedString>) -> Self {
        self.loading_text = Some(text.into());
        self
    }

    pub fn no_data_text(mut self, text: impl Into<SharedString>) -> Self {
        self.no_data_text = Some(text.into());
        self
    }

    pub fn no_match_text(mut self, text: impl Into<SharedString>) -> Self {
        self.no_match_text = Some(text.into());
        self
    }

    pub fn filter_method(mut self, method: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.filter_method = Some(Arc::new(method));
        self
    }

    /// Delays `filter_method` calls, so remote searches only fire after the
    /// user pauses. Zero (the default) calls it on every edit.
    pub fn debounce(mut self, debounce: std::time::Duration) -> Self {
        self.debounce = debounce;
        self
    }

    /// Replaces each option's label with custom content.
    pub fn option_render(mut self, render: impl Fn(&SelectOption) -> AnyElement + 'static) -> Self {
        self.option_render = Some(Rc::new(render));
        self
    }

    #[track_caller]
    pub fn onchange(
        mut self,
        handler: impl Fn(SelectValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onchange = Some(Rc::new(handler));
        self
    }

    #[track_caller]
    pub fn onvisiblechange(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onvisiblechange = Some(Rc::new(handler));
        self
    }

    #[track_caller]
    pub fn onremove(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onremove = Some(Rc::new(handler));
        self
    }

    #[track_caller]
    pub fn onclear(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onclear = Some(Rc::new(handler));
        self
    }

    pub fn onfocus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onfocus = Some(Rc::new(handler));
        self
    }

    pub fn onblur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onblur = Some(Rc::new(handler));
        self
    }
}

/// macOS fields use the symmetric up/down chevron instead of a rotating
/// disclosure caret; other platforms rotate the down chevron when open.
fn select_caret(open: bool, macos: bool) -> (&'static str, f32) {
    if macos {
        ("caret-up-down", 0.)
    } else {
        ("arrow-down", if open { std::f32::consts::PI } else { 0. })
    }
}

fn selected_labels(value: &SelectValue, options: &[SelectOption]) -> Vec<SharedString> {
    match value {
        SelectValue::Single(value) => value
            .iter()
            .map(|value| label_for(value, options))
            .collect(),
        SelectValue::Multiple(values) => values
            .iter()
            .map(|value| label_for(value, options))
            .collect(),
    }
}

fn label_for(value: &SharedString, options: &[SelectOption]) -> SharedString {
    options
        .iter()
        .find(|option| option.value == *value)
        .map(|option| option.label.clone())
        .unwrap_or_else(|| value.clone())
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Select {
            scrollbar_always,
            id,
            state: provided_state,
            value,
            values,
            options,
            option_groups,
            multiple,
            show_checkmark,
            multiple_limit,
            size,
            radius,
            popup_radius,
            max_height,
            disabled,
            clearable,
            filterable,
            loading,
            allow_create,
            default_first_option,
            remote,
            reserve_keyword,
            value_on_clear,
            placeholder,
            accessibility_label,
            active_color,
            prefix,
            suffix,
            header,
            footer,
            loading_text,
            no_data_text,
            no_match_text,
            filter_method,
            debounce,
            option_render,
            onchange,
            onvisiblechange,
            onremove,
            onclear,
            onfocus,
            onblur,
        } = self;
        let mut options = options;
        let mut group_labels = BTreeMap::new();
        for group in option_groups {
            for option in group.options {
                group_labels.insert(option.value.clone(), group.label.clone());
                options.push(option);
            }
        }
        let value = if multiple {
            SelectValue::Multiple(values)
        } else {
            SelectValue::Single(value)
        };
        // The field, popup, and event handlers share one immutable option snapshot.
        let options = Rc::new(options);
        let props = SelectProps {
            value: value.clone(),
            options: options.clone(),
            multiple,
            multiple_limit,
            disabled,
            clearable,
            filterable,
            remote,
            reserve_keyword,
            value_on_clear,
            filter_method,
            debounce,
            allow_create,
            default_first_option,
        };
        let handlers = SelectHandlers {
            onchange,
            onvisiblechange,
            onremove,
            onclear,
            onfocus,
            onblur,
        };
        let state = provided_state.unwrap_or_else(|| {
            window.use_keyed_state(id.clone(), cx, |_, _| SelectState::default())
        });
        state.update(cx, |state, _| {
            state.props = props.clone();
            state.handlers = handlers;
        });
        state.update(cx, |state, _| state.sync_value(value.clone()));
        let query = state.read(cx).query.clone();
        let filtered = filtered_indices(&props, &query);
        let create = created_option(&props, &query);
        state.update(cx, |state, _| {
            if state.active.is_none_or(|active| {
                if active == filtered.len() {
                    return create.is_none() || props.at_multiple_limit();
                }
                filtered
                    .get(active)
                    .and_then(|index| props.options.get(*index))
                    .is_none_or(|option| !props.can_select(option))
            }) {
                state.active = first_selectable(&props, &filtered);
            }
            #[cfg(test)]
            state.option_bounds.clear();
        });
        let open = state.read(cx).open && !disabled;
        let popup_layer = layers::sync(window, cx, open, &state, |state| &state.layer);
        let focused = state.read(cx).focused;
        let hovered = state.read(cx).hovered;
        let labels = selected_labels(&value, &options);
        let summary = labels
            .iter()
            .map(SharedString::as_ref)
            .collect::<Vec<_>>()
            .join(", ");
        let theme = Theme::current(cx);
        let popup_metrics = crate::menu::popup_list_metrics(&theme);
        // Dropdown rows use the configured primary fill and white ink; the
        // selected accent would otherwise disappear against the fill.
        let option_hover_bg = theme.colors().brand;
        let option_hover_text: Hsla = theme.colors().on_brand;
        let radii = theme.radii();
        let editing = filterable && (focused || open);
        let selected_values: Vec<SharedString> = match &value {
            SelectValue::Multiple(values) => values.clone(),
            SelectValue::Single(value) => value.iter().cloned().collect(),
        };
        let show_tags = multiple && query.is_empty() && !selected_values.is_empty();
        let display = field_display(show_tags, editing, open, &query, &summary);
        let locale = Locale::current(cx);
        let placeholder = placeholder.unwrap_or_else(|| locale.select_placeholder().into());
        let placeholder = if show_tags {
            SharedString::default()
        } else if editing && query.is_empty() && !summary.is_empty() {
            SharedString::from(summary)
        } else {
            placeholder
        };
        let tag_prefix = show_tags.then(|| {
            let mut row = div()
                .flex()
                .items_center()
                .gap(px(2.))
                .min_w_0()
                .overflow_hidden();
            const MAX_TAGS: usize = 3;
            let hidden = labels
                .iter()
                .skip(MAX_TAGS)
                .map(SharedString::as_ref)
                .collect::<Vec<_>>()
                .join(", ");
            for (index, (selected, label)) in selected_values
                .iter()
                .zip(labels.iter())
                .enumerate()
                .take(MAX_TAGS)
            {
                let state = state.clone();
                let value = selected.clone();
                row = row.child(
                    div()
                        .id(ElementId::NamedChild(
                            Arc::new(id.clone()),
                            format!("tag-{index}").into(),
                        ))
                        .debug_selector(move || format!("select-tag-{index}"))
                        .flex()
                        .items_center()
                        .gap(px(2.))
                        .h(px(20.))
                        .px(px(5.))
                        .rounded(px(theme.radii().small_control))
                        .bg(rgb(theme.fill(crate::theme::Fill::Light)))
                        .text_size(px(11.))
                        .text_color(rgb(theme.regular_text()))
                        .child(label.clone())
                        .child(
                            div()
                                .id(ElementId::NamedChild(
                                    Arc::new(id.clone()),
                                    format!("tag-remove-{index}").into(),
                                ))
                                .debug_selector(move || format!("select-tag-remove-{index}"))
                                .flex_none()
                                .focusable()
                                .tab_stop(true)
                                .aria_label(locale.select_remove())
                                .role(gpui::Role::Button)
                                .child(el_component_icon("close").size(10.))
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    state.update(cx, |state, cx| {
                                        state.remove_value(value.clone(), window, cx)
                                    });
                                    window.refresh();
                                }),
                        ),
                );
            }
            if selected_values.len() > MAX_TAGS {
                let hint = hidden.clone();
                let a11y = format!("+{}: {hidden}", selected_values.len() - MAX_TAGS);
                row = row.child(
                    div()
                        .id(ElementId::NamedChild(
                            Arc::new(id.clone()),
                            "tag-overflow".into(),
                        ))
                        .debug_selector(|| "select-tag-overflow".into())
                        .flex_none()
                        .px(px(4.))
                        .text_size(px(11.))
                        .text_color(rgb(theme.secondary_text()))
                        .aria_label(a11y)
                        .tooltip(move |_, cx| cx.new(|_| SelectHint(hint.clone().into())).into())
                        .child(format!("+{}", selected_values.len() - MAX_TAGS)),
                );
            }
            row
        });
        let show_clear = clearable && value.has_value() && !disabled && (focused || hovered);
        let mac_inactive = cfg!(target_os = "macos") && !window.is_window_active();
        let selected_text: Hsla = if mac_inactive {
            theme.colors().inactive_on_accent
        } else {
            active_color.unwrap_or(theme.colors().brand)
        };
        let icon_color = rgb(theme.disabled_text());
        let mut suffix_items = Vec::new();
        if let Some(suffix) = suffix {
            suffix_items.push(suffix);
        }
        if show_clear {
            suffix_items.push(
                div()
                    .id(ElementId::NamedChild(Arc::new(id.clone()), "clear".into()))
                    .flex()
                    .items_center()
                    .role(gpui::Role::Button)
                    .aria_label(locale.select_clear())
                    .child(el_component_icon("circle-close").size(size.font_size()))
                    .text_color(icon_color)
                    .hover(|style| style.text_color(rgb(theme.secondary_text())))
                    .on_click({
                        let state = state.clone();
                        move |_, window, cx| {
                            cx.stop_propagation();
                            state.update(cx, |state, cx| state.clear(window, cx));
                            window.refresh();
                        }
                    })
                    .into_any_element(),
            );
        }
        if loading {
            suffix_items.push(
                el_component_icon("loading")
                    .size(size.font_size())
                    .spin(crate::LoadingMotion::Uniform)
                    .into_any_element(),
            );
        }
        let (caret, caret_rotation) = select_caret(open, cfg!(target_os = "macos"));
        suffix_items.push(
            div()
                .id(ElementId::NamedChild(Arc::new(id.clone()), "arrow".into()))
                .flex()
                .items_center()
                .child(
                    el_component_icon(caret)
                        .size(size.font_size())
                        .rotate(caret_rotation),
                )
                .text_color(icon_color)
                .into_any_element(),
        );
        let mut input = el_input()
            .id(ElementId::NamedChild(Arc::new(id.clone()), "input".into()))
            .value(display)
            .placeholder(placeholder)
            .when_some(tag_prefix, |input, tags| input.prefix(tags))
            .size(size)
            .radius(
                radius.unwrap_or_else(|| InputRadius::themed_or(&theme, size, InputRadius::Small)),
            )
            .disabled(disabled)
            .readonly(!filterable)
            .suffix(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .children(suffix_items),
            )
            .oninput({
                let state = state.clone();
                move |reported, window, cx| {
                    state.update(cx, |state, cx| {
                        state.accept_query(reported.to_string(), window, cx)
                    });
                    window.refresh();
                }
            })
            .onmousedown({
                let state = state.clone();
                move |_, window, cx| {
                    if disabled {
                        return false;
                    }
                    let open = !state.read(cx).open;
                    state.update(cx, |state, cx| state.set_open(open, window, cx));
                    window.refresh();
                    false
                }
            })
            .onfocus({
                let state = state.clone();
                move |window, cx| {
                    state.update(cx, |state, cx| state.set_focused(true, window, cx));
                    window.refresh();
                }
            })
            .onblur({
                let state = state.clone();
                move |window, cx| {
                    state.update(cx, |state, cx| state.set_focused(false, window, cx));
                    window.refresh();
                }
            })
            .on_key_down_filter({
                let state = state.clone();
                move |event, window, cx| {
                    let handled = state.update(cx, |state, cx| {
                        state.key(
                            &event.keystroke.key,
                            event.keystroke.key_char.as_deref(),
                            window,
                            cx,
                        )
                    });
                    if handled {
                        window.refresh();
                    }
                    handled
                }
            })
            .oncompositionstart({
                let state = state.clone();
                move |_window, cx| state.update(cx, |state, _| state.composing = true)
            })
            .oncompositionend({
                let state = state.clone();
                move |_, _window, cx| state.update(cx, |state, _| state.composing = false)
            });
        if let Some(label) = accessibility_label {
            input = input.aria_label(label);
        }
        if let Some(prefix) = prefix {
            input = input.prefix(prefix);
        }

        let measure = state.clone();
        let control_height = size.height();
        let mut root = div()
            .id(id.clone())
            .relative()
            .w_full()
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .role(gpui::Role::ComboBox)
            .child(
                gpui::canvas(
                    move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
                        let bounds = gpui::Bounds::new(
                            bounds.origin,
                            gpui::size(bounds.size.width, px(control_height)),
                        );
                        if measure.read(cx).bounds != Some(bounds) {
                            measure.update(cx, |state, _| state.bounds = Some(bounds));
                            window.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .w_full()
                .h(px(0.)),
            )
            .child(input)
            .when(clearable && !disabled && value.has_value(), |el| {
                el.on_hover({
                    let state = state.clone();
                    move |hovered, window, cx| {
                        state.update(cx, |state, _| state.hovered = *hovered);
                        if !state.read(cx).focused {
                            window.refresh();
                        }
                    }
                })
            })
            .on_mouse_down_out({
                let state = state.clone();
                move |event, window, cx| {
                    let select = state.read(cx);
                    if !select.open {
                        return;
                    }
                    // The viewport stays fixed even when popup content scrolls.
                    let inside = select.scroll.bounds().contains(&event.position)
                        || select
                            .bounds
                            .is_some_and(|bounds| bounds.contains(&event.position));
                    if !inside {
                        state.update(cx, |state, cx| state.set_open(false, window, cx));
                        window.refresh();
                    }
                }
            });

        if open && let Some(target) = state.read(cx).bounds {
            let viewport = window.viewport_size();
            let viewport_limit = (viewport.height - px(8.)).max(px(0.));
            let max_h = max_height
                .map(|height| px(height).min(viewport_limit))
                .unwrap_or(viewport_limit);
            // The panel starts at the field width and may grow for longer
            // option labels, but never spills past the window edge.
            let popup_min_width = target.size.width;
            let popup_max_width = (viewport.width - px(8.)).max(popup_min_width);
            let popup_padding = popup_metrics.popup_padding;
            let popup_border = 1.;
            let row_height = 34.;
            let scroll = state.read(cx).scroll.clone();
            let reveal = if loading {
                None
            } else {
                state.update(cx, |state, _| state.reveal.take())
            };
            let mut child_index = usize::from(header.is_some());
            let popup_id = ElementId::NamedChild(Arc::new(id.clone()), "popup".into());
            let mut content = div().flex().flex_col().w_full().py(px(popup_padding));
            // Small and structurally variable lists use GPUI's ordinary scroll layout.
            let virtualize = header.is_none()
                && footer.is_none()
                && !loading
                && group_labels.is_empty()
                && create.is_none()
                && filtered.len() > 64;
            if let Some(header) = header {
                content = content.child(div().px(px(8.)).py(px(8.)).child(header));
            }
            if loading {
                content = content.child(
                    div()
                        .h(px(34.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(6.))
                        .text_size(px(14.))
                        .text_color(rgb(theme.secondary_text()))
                        .child(
                            el_component_icon("loading")
                                .size(14.)
                                .spin(crate::LoadingMotion::Uniform),
                        )
                        .child(loading_text.unwrap_or_else(|| locale.select_loading().into())),
                );
            } else if filtered.is_empty() && create.is_none() {
                let text = if query.is_empty() {
                    no_data_text.unwrap_or_else(|| locale.select_no_data().into())
                } else {
                    no_match_text.unwrap_or_else(|| locale.select_no_match().into())
                };
                content = content.child(
                    div()
                        .h(px(34.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(14.))
                        .text_color(rgb(theme.secondary_text()))
                        .child(text),
                );
            } else {
                let flat_rows = child_index == 0
                    && footer.is_none()
                    && group_labels.is_empty()
                    && create.is_none();
                let center = reveal.and_then(|reveal| match reveal {
                    Reveal::Center(index) if index < filtered.len() => Some(index),
                    _ => None,
                });
                let offset_positioned = virtualize || (flat_rows && center.is_some());
                let (first, last) = if offset_positioned {
                    // Compute the window from a legal offset before GPUI prepaints
                    // and clamps the raw wheel delta. Keep both spacers bounded by
                    // the real row count, even when the wheel overshoots an edge.
                    let height = f32::from(max_h);
                    let content = filtered.len() as f32 * row_height;
                    let max_offset = (content + 2. * popup_padding - height).max(0.);
                    let mut top = (-f32::from(scroll.offset().y)).clamp(0., max_offset);
                    if let Some(reveal) = reveal.filter(|reveal| reveal.index() < filtered.len()) {
                        let start =
                            reveal.index() as f32 * row_height + popup_padding + popup_border;
                        match reveal {
                            Reveal::Center(_) => top = start + (row_height - height) / 2.,
                            Reveal::Nearest(_) if start < top => top = start,
                            Reveal::Nearest(_) if start + row_height > top + height => {
                                top = start + row_height - height;
                            }
                            Reveal::Nearest(_) => {}
                        }
                        top = top.clamp(0., max_offset);
                    }
                    let offset = point(px(0.), px(-top));
                    if offset != scroll.offset() {
                        scroll.set_offset(offset);
                    }
                    if virtualize {
                        let first = (top / row_height).floor() as usize;
                        let first = first.saturating_sub(2);
                        let last =
                            (((top + height) / row_height).ceil() as usize + 2).min(filtered.len());
                        (first, last)
                    } else {
                        (0, filtered.len())
                    }
                } else {
                    (0, filtered.len())
                };
                // For lists with extra children, let GPUI scroll to a laid-out
                // child. Starting a few children earlier keeps context below the
                // selection without guessing header or group-label positions.
                let leading_rows =
                    ((f32::from(max_h) - row_height) / (2. * row_height)).round() as usize;
                if virtualize && first > 0 {
                    content = content.child(div().flex_none().h(px(first as f32 * row_height)));
                }
                let hover_rows = crate::dropdown::HoverRows::default();
                let first_option_child = child_index;
                let mut last_group = None;
                for (active_index, option_index) in filtered
                    .iter()
                    .copied()
                    .enumerate()
                    .skip(first)
                    .take(last.saturating_sub(first))
                {
                    let Some(option) = options.get(option_index) else {
                        continue;
                    };
                    let group = group_labels.get(&option.value).cloned();
                    if group.is_some() && group != last_group {
                        content = content.child(
                            div()
                                .mx(px(popup_metrics.item_inset))
                                .px(px(popup_metrics.item_padding_x))
                                .py(px(6.))
                                .text_size(px(12.))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(rgb(theme.secondary_text()))
                                .child(group.clone().unwrap_or_default()),
                        );
                        child_index += 1;
                    }
                    last_group = group;
                    if !offset_positioned && reveal.map(Reveal::index) == Some(active_index) {
                        if center.is_some() {
                            let anchor = child_index
                                .saturating_sub(leading_rows)
                                .max(first_option_child);
                            scroll.scroll_to_top_of_item(anchor);
                        } else {
                            scroll.scroll_to_item(child_index);
                        }
                    }
                    child_index += 1;
                    let selected = match &value {
                        SelectValue::Single(selected) => selected.as_ref() == Some(&option.value),
                        SelectValue::Multiple(selected) => selected.contains(&option.value),
                    };
                    // A full multiple select disables unselected rows, the
                    // same way upstream folds `limitReached` into `isDisabled`.
                    let option_unavailable = !props.can_select(option);
                    let ink = if option_unavailable {
                        rgb(theme.disabled_text()).into()
                    } else if selected {
                        selected_text
                    } else {
                        rgb(theme.regular_text()).into()
                    };
                    let option = option.clone();
                    let option_render = option_render.clone();
                    let state = state.clone();
                    let updates = hover_rows.clone();
                    let option_id = ElementId::NamedChild(
                        Arc::new(id.clone()),
                        format!("option-{}", option_index).into(),
                    );
                    let row =
                        hover_rows.row(active_index, option_id.clone(), window, cx, move |cx| {
                            let active = state.read(cx).active == Some(active_index);
                            let mut row = div()
                                .id(option_id.clone())
                                .debug_selector(move || format!("select-option-{option_index}"))
                                .relative()
                                .role(gpui::Role::ListBoxOption)
                                .flex_none()
                                .h(px(row_height))
                                .mx(px(popup_metrics.item_inset))
                                .flex()
                                .items_center()
                                .pl(px(popup_metrics.item_padding_x))
                                .pr(px(popup_metrics.item_padding_x + 24.))
                                .text_size(px(14.))
                                .whitespace_nowrap()
                                .truncate()
                                .text_color(ink)
                                .when(selected, |el| el.font_weight(gpui::FontWeight::MEDIUM))
                                .when(active && !option_unavailable, |el| {
                                    el.rounded(px(popup_metrics.item_radius))
                                        .bg(option_hover_bg)
                                        .text_color(option_hover_text)
                                })
                                .aria_selected(selected)
                                .aria_label(option.label.clone())
                                .child(match option_render.as_ref() {
                                    Some(render) => render(&option),
                                    None => option.label.clone().into_any_element(),
                                });
                            if show_checkmark.unwrap_or(multiple) && selected {
                                row = row.child(
                                    div()
                                        .absolute()
                                        .right(px(popup_metrics.item_padding_x + 12.))
                                        .debug_selector(move || {
                                            format!("select-checkmark-{option_index}")
                                        })
                                        .child(el_component_icon("check").size(12.)),
                                );
                            }
                            if !option_unavailable {
                                row = row
                                    .on_mouse_move({
                                        let state = state.clone();
                                        let updates = updates.clone();
                                        move |_, _, cx| {
                                            if state.read(cx).active != Some(active_index) {
                                                let previous = state.update(cx, |state, _| {
                                                    state.active.replace(active_index)
                                                });
                                                updates.moved(previous, active_index, cx);
                                            }
                                        }
                                    })
                                    .on_click({
                                        let state = state.clone();
                                        let option = option.clone();
                                        move |_, window, cx| {
                                            cx.stop_propagation();
                                            state.update(cx, |state, cx| {
                                                state.select_option(option.clone(), window, cx)
                                            });
                                            window.refresh();
                                        }
                                    });
                            }
                            #[cfg(test)]
                            {
                                let measure = state.clone();
                                let value_key = option.value.clone();
                                row = row.child(
                                    gpui::canvas(
                                        move |bounds: Bounds<Pixels>, _, cx: &mut App| {
                                            measure.update(cx, |state, _| {
                                                state
                                                    .option_bounds
                                                    .insert(value_key.clone(), bounds);
                                            });
                                        },
                                        |_, _, _, _| {},
                                    )
                                    .absolute()
                                    .inset_0(),
                                );
                            }
                            row.into_any_element()
                        });
                    content = content.child(row);
                }
                if let Some(option) = create {
                    let active_index = filtered.len();
                    if reveal.map(Reveal::index) == Some(active_index) {
                        scroll.scroll_to_item(child_index);
                    }
                    // Upstream keeps the create row visible at the limit but
                    // marks it disabled; it cannot be created until capacity
                    // frees up.
                    let unavailable = props.at_multiple_limit();
                    let label = locale.select_create(option.label.as_ref());
                    let row_text: Hsla = if unavailable {
                        rgb(theme.disabled_text()).into()
                    } else {
                        rgb(theme.regular_text()).into()
                    };
                    let id = id.clone();
                    let state = state.clone();
                    let updates = hover_rows.clone();
                    let key = ElementId::NamedChild(Arc::new(id.clone()), "create-option".into());
                    let row = hover_rows.row(active_index, key, window, cx, move |cx| {
                        let active = state.read(cx).active == Some(active_index);
                        let mut row = div()
                            .id(ElementId::NamedChild(
                                Arc::new(id.clone()),
                                "create-option".into(),
                            ))
                            .debug_selector(|| "select-create-option".into())
                            .h(px(34.))
                            .mx(px(popup_metrics.item_inset))
                            .flex()
                            .items_center()
                            .px(px(popup_metrics.item_padding_x))
                            .text_size(px(14.))
                            .text_color(row_text)
                            .when(active && !unavailable, |el| {
                                el.rounded(px(popup_metrics.item_radius))
                                    .bg(option_hover_bg)
                                    .text_color(option_hover_text)
                            })
                            .child(label.clone());
                        if !unavailable {
                            row = row
                                .on_mouse_move({
                                    let state = state.clone();
                                    let updates = updates.clone();
                                    move |_, _, cx| {
                                        if state.read(cx).active != Some(active_index) {
                                            let previous = state.update(cx, |state, _| {
                                                state.active.replace(active_index)
                                            });
                                            updates.moved(previous, active_index, cx);
                                        }
                                    }
                                })
                                .on_click({
                                    let state = state.clone();
                                    let option = option.clone();
                                    move |_, window, cx| {
                                        cx.stop_propagation();
                                        state.update(cx, |state, cx| {
                                            state.select_option(option.clone(), window, cx)
                                        });
                                        window.refresh();
                                    }
                                });
                        }
                        row.into_any_element()
                    });
                    content = content.child(row);
                }
                if virtualize && last < filtered.len() {
                    content = content.child(
                        div()
                            .flex_none()
                            .h(px((filtered.len() - last) as f32 * row_height)),
                    );
                }
            }
            if let Some(footer) = footer {
                content = content.child(div().px(px(8.)).py(px(8.)).child(footer));
            }
            let popup = div()
                .id(popup_id)
                .debug_selector(|| "select-popup".into())
                .role(gpui::Role::ListBox)
                .min_w(popup_min_width)
                .max_w(popup_max_width)
                .max_h(max_h)
                .rounded(px(popup_radius.unwrap_or(radii.multiline)))
                .border_1()
                .border_color(rgb(theme.border_lighter()))
                .bg(rgb(theme.overlay_background()))
                .shadow(theme.overlay_shadow())
                .occlude()
                .child(
                    crate::el_scrollbar()
                        .id(ElementId::NamedChild(
                            Arc::new(id.clone()),
                            "popup-scroll".into(),
                        ))
                        .always(scrollbar_always)
                        .max_height(f32::from(max_h))
                        .keyboard(false)
                        .handle(scroll)
                        .child(content),
                );
            root = root.child(
                deferred(
                    anchored()
                        .attach(target, gpui::Anchor::BottomLeft)
                        .offset(point(px(0.), px(4.)))
                        .snap_to_window_with_margin(px(4.))
                        .child(popup),
                )
                .with_priority(popup_layer),
            );
        } else {
            state.update(cx, |state, _| {
                state.scroll.set_offset(point(px(0.), px(0.)));
            });
        }
        root.into_any_element()
    }
}

struct SelectHint(SharedString);

impl gpui::Render for SelectHint {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.colors();
        div()
            .px(px(8.))
            .py(px(4.))
            .rounded(px(theme.radii().small_control))
            .text_size(px(12.))
            .bg(if theme.dark {
                colors.surface_muted
            } else {
                colors.text_primary
            })
            .text_color(if theme.dark {
                colors.text_primary
            } else {
                colors.surface
            })
            .child(self.0.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_height_defaults_to_the_panel_cap_and_is_configurable() {
        assert_eq!(el_select().max_height, None);
        assert_eq!(el_select().max_height(160.).max_height, Some(160.));
        assert_eq!(el_select().max_height(-1.).max_height, Some(0.));
    }

    #[gpui::test]
    fn max_height_caps_the_select_popup(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<SelectState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(20.)).w(px(240.)).child(
                    el_select()
                        .id("max-height-select")
                        .state(self.state.clone())
                        .max_height(120.)
                        .options((0..10).map(|index| {
                            SelectOption::new(format!("v{index}"), format!("Option {index}"))
                        })),
                )
            }
        }
        let (harness, view) = cx.add_window_view(|_, cx| Harness {
            state: cx.new(|_| SelectState::default()),
        });
        let state = view.update(|_, cx| harness.read(cx).state.clone());
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let target = view
            .update(|_, cx| cx.read_entity(&state, |state, _| state.bounds))
            .expect("select bounds");
        view.simulate_click(target.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("select-popup").expect("select popup");
        assert!(
            popup.size.height <= px(120.),
            "popup {} should respect the configured 120px cap",
            popup.size.height
        );
        assert!(
            popup.size.height >= px(100.),
            "popup {} should remain usable near the cap",
            popup.size.height
        );
    }

    #[gpui::test]
    fn unset_select_max_height_stays_within_the_window(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<SelectState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(20.)).w(px(240.)).child(
                    el_select()
                        .id("window-cap-select")
                        .state(self.state.clone())
                        .options((0..20).map(|index| {
                            SelectOption::new(format!("v{index}"), format!("Option {index}"))
                        })),
                )
            }
        }
        let (harness, view) = cx.add_window_view(|_, cx| Harness {
            state: cx.new(|_| SelectState::default()),
        });
        let state = view.update(|_, cx| harness.read(cx).state.clone());
        view.simulate_resize(gpui::size(px(800.), px(220.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let target = view
            .update(|_, cx| cx.read_entity(&state, |state, _| state.bounds))
            .expect("select bounds");
        view.simulate_click(target.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("select-popup").expect("select popup");
        assert!(
            popup.size.height <= px(212.),
            "unset max_height should clamp to the 220px window minus the 8px margin, got {}",
            popup.size.height
        );
        assert!(
            popup.size.height >= px(160.),
            "the viewport cap should still allow a usable list, got {}",
            popup.size.height
        );
    }

    #[test]
    fn active_color_role_is_optional() {
        let accent = rgb(0x67c23a);
        let widget = el_select().active_color(accent);
        assert_eq!(widget.active_color, Some(accent.into()));
    }

    fn options() -> Vec<SelectOption> {
        vec![
            SelectOption::new("daily", "Daily"),
            SelectOption::new("interval", "Interval"),
            SelectOption::new("once", "Once").disabled(true),
        ]
    }

    #[test]
    fn debounce_and_custom_option_content_are_configurable() {
        let select = el_select()
            .debounce(std::time::Duration::from_millis(250))
            .option_render(|option| option.label.clone().into_any_element());
        assert_eq!(select.debounce, std::time::Duration::from_millis(250));
        assert!(select.option_render.is_some());
    }

    #[test]
    fn filters_labels_case_insensitively_and_skips_no_options() {
        let mut props = SelectProps {
            options: options().into(),
            filterable: true,
            ..Default::default()
        };
        assert_eq!(filtered_indices(&props, ""), [0, 1, 2]);
        Rc::make_mut(&mut props.options)[0].label = "Daily report".into();
        assert_eq!(filtered_indices(&props, "report"), [0]);
        assert_eq!(filtered_indices(&props, "REPORT"), [0]);
        assert_eq!(filtered_indices(&props, "missing"), Vec::<usize>::new());
    }

    #[test]
    fn filterable_single_display_returns_to_the_selected_label_when_closed() {
        assert_eq!(
            field_display(false, true, false, "", "Interval").as_ref(),
            "Interval"
        );
        assert_eq!(
            field_display(false, true, true, "", "Interval").as_ref(),
            ""
        );
        assert_eq!(
            field_display(false, true, true, "int", "Interval").as_ref(),
            "int"
        );
        assert_eq!(
            field_display(true, false, false, "", "Interval").as_ref(),
            ""
        );
    }

    #[gpui::test]
    fn filtering_then_selecting_clears_the_query_immediately(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<SelectState>,
        }
        impl gpui::Render for Harness {
            fn render(
                &mut self,
                _: &mut Window,
                _cx: &mut gpui::Context<Self>,
            ) -> impl IntoElement {
                div()
            }
        }
        let (harness, view) = cx.add_window_view(|_, cx| {
            let state = cx.new(|_| SelectState::default());
            state.update(cx, |state, _| {
                state.props.options = options().into();
                state.props.filterable = true;
                state.focused = true;
            });
            Harness { state }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| {
                state.accept_query("int".into(), window, cx);
                assert_eq!(state.query, "int");
                assert!(state.open);
                state.select_option(options()[1].clone(), window, cx);
                assert_eq!(state.query, "");
                assert!(!state.open);
                assert_eq!(
                    state.props.value,
                    SelectValue::Single(Some("interval".into()))
                );
                assert_eq!(
                    field_display(false, true, state.open, &state.query, "Interval").as_ref(),
                    "Interval"
                );
            });
        });
    }

    #[test]
    fn allow_create_offers_only_new_nonempty_queries() {
        let mut props = SelectProps {
            options: options().into(),
            filterable: true,
            allow_create: true,
            ..Default::default()
        };
        assert_eq!(
            created_option(&props, "  new value  "),
            Some(SelectOption::new("new value", "new value"))
        );
        assert!(created_option(&props, "daily").is_none());
        assert!(created_option(&props, "   ").is_none());
        assert_eq!(first_selectable_or_create(&props, &[], "new"), Some(0));
        props.allow_create = false;
        assert!(created_option(&props, "new").is_none());
    }

    #[test]
    fn selected_labels_fall_back_to_values() {
        let value = SelectValue::Multiple(vec!["daily".into(), "missing".into()]);
        assert_eq!(
            selected_labels(&value, &options()),
            vec![SharedString::from("Daily"), SharedString::from("missing")]
        );
    }

    #[gpui::test]
    fn single_selection_reports_change_and_visibility(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<SelectState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let visible = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            let visible = visible.clone();
            move |_, cx| {
                let state = cx.new(|_| SelectState::default());
                state.update(cx, |state, _| {
                    state.props.options = options().into();
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                    state.handlers.onvisiblechange = Some(Rc::new({
                        let visible = visible.clone();
                        move |open, _, _| visible.borrow_mut().push(open)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.set_open(true, window, cx));
            state.update(cx, |state, cx| {
                state.select_option(options()[0].clone(), window, cx)
            });
            assert!(!state.read(cx).open);
        });
        assert_eq!(*visible.borrow(), [true, false]);
        assert_eq!(
            *changes.borrow(),
            [SelectValue::Single(Some("daily".into()))]
        );
    }

    #[gpui::test]
    fn multiple_selection_toggles_and_clear_keeps_disabled_values(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<SelectState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let removed = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            let removed = removed.clone();
            move |_, cx| {
                let state = cx.new(|_| SelectState::default());
                state.update(cx, |state, _| {
                    state.props.multiple = true;
                    state.props.multiple_limit = 2;
                    state.props.options = options().into();
                    state.props.value = SelectValue::Multiple(vec!["daily".into()]);
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                    state.handlers.onremove = Some(Rc::new({
                        let removed = removed.clone();
                        move |value, _, _| removed.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| {
                state.select_option(options()[1].clone(), window, cx)
            });
            state.update(cx, |state, cx| {
                state.select_option(options()[2].clone(), window, cx)
            });
            state.update(cx, |state, cx| {
                state.select_option(options()[0].clone(), window, cx)
            });
            assert_eq!(
                state.read(cx).props.value,
                SelectValue::Multiple(vec!["interval".into()])
            );
            state.update(cx, |state, _| {
                state.props.value = SelectValue::Multiple(vec!["interval".into(), "once".into()]);
            });
            state.update(cx, |state, cx| state.clear(window, cx));
            assert_eq!(
                state.read(cx).props.value,
                SelectValue::Multiple(vec!["once".into()])
            );
        });
        assert_eq!(*removed.borrow(), [SharedString::from("daily")]);
        assert_eq!(changes.borrow().len(), 3);
    }

    #[test]
    fn multiple_limit_disables_unselected_options_only() {
        let mut props = SelectProps {
            options: vec![
                SelectOption::new("daily", "Daily"),
                SelectOption::new("interval", "Interval"),
                SelectOption::new("weekly", "Weekly"),
                SelectOption::new("once", "Once").disabled(true),
            ]
            .into(),
            multiple: true,
            multiple_limit: 2,
            value: SelectValue::Multiple(vec!["daily".into(), "interval".into()]),
            ..Default::default()
        };
        assert!(props.at_multiple_limit());
        assert!(
            props.can_select(&props.options[0]),
            "a selected row stays available for removal at the limit"
        );
        assert!(props.can_select(&props.options[1]));
        assert!(
            !props.can_select(&props.options[2]),
            "an unselected row is blocked at the limit"
        );
        assert!(
            !props.can_select(&props.options[3]),
            "an explicitly disabled row stays blocked"
        );

        // Removing one value restores the remaining rows.
        props.value = SelectValue::Multiple(vec!["daily".into()]);
        assert!(!props.at_multiple_limit());
        assert!(props.can_select(&props.options[2]));

        // Single selection ignores the multiple limit, and zero is unlimited.
        let mut single = SelectProps {
            options: vec![SelectOption::new("daily", "Daily")].into(),
            multiple: false,
            multiple_limit: 1,
            ..Default::default()
        };
        assert!(single.can_select(&single.options[0]));
        single.multiple = true;
        single.multiple_limit = 0;
        single.value = SelectValue::Multiple(vec!["daily".into()]);
        assert!(!single.at_multiple_limit());
        assert!(single.can_select(&single.options[0]));
    }

    #[test]
    fn multiple_limit_navigation_skips_blocked_and_create_rows() {
        let mut state = SelectState::default();
        state.props.options = vec![
            SelectOption::new("a", "Alpha"),
            SelectOption::new("b", "Beta"),
            SelectOption::new("c", "Charlie"),
        ]
        .into();
        state.props.multiple = true;
        state.props.multiple_limit = 1;
        state.props.value = SelectValue::Multiple(vec!["a".into()]);
        state.active = Some(0);
        state.navigate(1);
        assert_eq!(
            state.active,
            Some(0),
            "arrow keys must skip rows blocked by the limit"
        );
        state.focus_edge(true);
        assert_eq!(state.active, Some(0));
        state.focus_edge(false);
        assert_eq!(state.active, Some(0));

        // A full select keeps the create row visible but out of keyboard reach.
        state.props.filterable = true;
        state.props.allow_create = true;
        state.query = "delta".into();
        assert_eq!(selectable_create_index(&state.props, 0, "delta"), None);
        state.active = Some(0);
        state.navigate(1);
        assert_eq!(state.active, None);
        state.focus_edge(false);
        assert_eq!(state.active, None);

        // Freeing capacity makes the create row selectable again.
        state.props.value = SelectValue::Multiple(vec![]);
        assert_eq!(selectable_create_index(&state.props, 0, "delta"), Some(0));
        state.active = None;
        state.navigate(1);
        assert_eq!(state.active, Some(0));
    }

    #[gpui::test]
    fn multiple_limit_blocks_pointer_and_keyboard_until_a_tag_is_removed(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::cell::RefCell;
        struct Harness {
            state: gpui::Entity<SelectState>,
            values: Rc<RefCell<Vec<SharedString>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let mirror = self.values.clone();
                let current = mirror.borrow().clone();
                let view = cx.entity();
                div().p(px(20.)).w(px(320.)).child(
                    el_select()
                        .id("limit-select")
                        .state(self.state.clone())
                        .multiple(true)
                        .multiple_limit(2)
                        .values(current)
                        .options(vec![
                            SelectOption::new("daily", "Daily"),
                            SelectOption::new("interval", "Interval"),
                            SelectOption::new("weekly", "Weekly"),
                        ])
                        .onchange(move |value, _, cx| {
                            if let SelectValue::Multiple(values) = value {
                                *mirror.borrow_mut() = values;
                            }
                            view.update(cx, |_, cx| cx.notify());
                        }),
                )
            }
        }
        let values = Rc::new(RefCell::new(vec![
            SharedString::from("daily"),
            SharedString::from("interval"),
        ]));
        let (harness, view) = cx.add_window_view({
            let values = values.clone();
            move |_, cx| Harness {
                state: cx.new(|_| SelectState::default()),
                values,
            }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_click(gpui::point(px(100.), px(36.)), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let state = view.update(|_, cx| harness.read(cx).state.clone());
        let weekly = view
            .update(|_, cx| {
                cx.read_entity(&state, |state, _| {
                    state
                        .option_bounds
                        .get(&SharedString::from("weekly"))
                        .copied()
                })
            })
            .expect("weekly option bounds");
        view.simulate_click(weekly.center(), gpui::Modifiers::default());
        assert_eq!(
            *values.borrow(),
            vec![SharedString::from("daily"), SharedString::from("interval")],
            "a row blocked by the limit must ignore clicks"
        );

        // `End` lands on the last available row, which is selected; Enter
        // toggles it off and frees capacity.
        press_key(view, "end");
        press_key(view, "enter");
        assert_eq!(*values.borrow(), vec![SharedString::from("daily")]);
        assert_eq!(
            view.update(|_, cx| cx.read_entity(&state, |state, _| state.active)),
            Some(1)
        );

        view.update(|window, cx| window.draw(cx).clear(cx));
        let weekly = view
            .update(|_, cx| {
                cx.read_entity(&state, |state, _| {
                    state
                        .option_bounds
                        .get(&SharedString::from("weekly"))
                        .copied()
                })
            })
            .expect("weekly option bounds after freeing capacity");
        view.simulate_click(weekly.center(), gpui::Modifiers::default());
        assert_eq!(
            *values.borrow(),
            vec![SharedString::from("daily"), SharedString::from("weekly")],
            "the row becomes selectable again once capacity frees up"
        );
    }

    #[gpui::test]
    fn rendered_select_supports_keyboard_and_pointer_selection(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;
        struct Harness {
            selected: Rc<RefCell<Option<SharedString>>>,
            visible: Rc<RefCell<Vec<bool>>>,
            state: gpui::Entity<SelectState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let selected = self.selected.clone();
                let visible = self.visible.clone();
                let current = selected.borrow().clone();
                div().p(px(20.)).w(px(240.)).child(
                    el_select()
                        .id("rendered-select")
                        .state(self.state.clone())
                        .value(current)
                        .options(options())
                        .onchange(move |value, _, _| {
                            if let SelectValue::Single(value) = value {
                                *selected.borrow_mut() = value;
                            }
                        })
                        .onvisiblechange(move |open, _, _| visible.borrow_mut().push(open)),
                )
            }
        }
        let selected = Rc::new(RefCell::new(None));
        let visible = Rc::new(RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let selected = selected.clone();
            let visible = visible.clone();
            move |_, cx| Harness {
                selected,
                visible,
                state: cx.new(|_| SelectState::default()),
            }
        });
        let harness_state = view.update(|_, cx| harness.read(cx).state.clone());
        assert!(
            view.update(|_, cx| cx.read_entity(&harness_state, |state, _| state.bounds.is_some())),
            "select bounds were not measured"
        );
        view.simulate_click(gpui::point(px(100.), px(36.)), gpui::Modifiers::default());
        press_key(view, "down");
        press_key(view, "enter");
        assert_eq!(selected.borrow().as_deref(), Some("interval"));
        // Reopening with the keyboard starts on the selected value, not row zero.
        press_key(view, "down");
        press_key(view, "enter");
        assert_eq!(selected.borrow().as_deref(), Some("interval"));
        press_key(view, "down");
        assert!(
            visible.borrow().last() == Some(&true),
            "visibility events: {:?}",
            visible.borrow()
        );
        view.update(|window, cx| window.draw(cx).clear(cx));
        let option = view.update(|_, cx| {
            cx.read_entity(&harness_state, |state, _| {
                state
                    .option_bounds
                    .get(&SharedString::from("daily"))
                    .copied()
                    .map(|bounds| bounds.center())
            })
        });
        let Some(option) = option else {
            panic!(
                "daily option bounds were not measured: root={:?}, popup={:?}, options={:?}",
                view.update(|_, cx| cx.read_entity(&harness_state, |state, _| state.bounds)),
                view.debug_bounds("select-popup"),
                view.update(
                    |_, cx| cx.read_entity(&harness_state, |state, _| state.option_bounds.len())
                ),
            );
        };
        view.simulate_click(option, gpui::Modifiers::default());
        assert_eq!(selected.borrow().as_deref(), Some("daily"));
    }

    fn press_key(view: &mut gpui::VisualTestContext, key: &str) {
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
    fn multiple_selection_shows_removable_tags(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;
        struct Harness {
            state: gpui::Entity<SelectState>,
            values: Rc<RefCell<Vec<SharedString>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mirror = self.values.clone();
                let current = mirror.borrow().clone();
                div().p(px(20.)).w(px(320.)).child(
                    el_select()
                        .id("tag-select")
                        .state(self.state.clone())
                        .multiple(true)
                        .values(current)
                        .options(vec![
                            SelectOption::new("daily", "Daily"),
                            SelectOption::new("interval", "Interval"),
                            SelectOption::new("once", "Once"),
                            SelectOption::new("extra", "Extra"),
                        ])
                        .onchange(move |value, _, _| {
                            if let SelectValue::Multiple(values) = value {
                                *mirror.borrow_mut() = values;
                            }
                        }),
                )
            }
        }
        let values = Rc::new(RefCell::new(vec![
            SharedString::from("daily"),
            SharedString::from("interval"),
            SharedString::from("once"),
            SharedString::from("extra"),
        ]));
        let (_, view) = cx.add_window_view({
            let values = values.clone();
            move |_, cx| Harness {
                state: cx.new(|_| SelectState::default()),
                values,
            }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("select-tag-0").is_some());
        assert!(view.debug_bounds("select-tag-2").is_some());
        assert!(view.debug_bounds("select-tag-3").is_none());
        let remove = view
            .debug_bounds("select-tag-remove-0")
            .expect("remove tag");
        view.simulate_click(remove.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            *values.borrow(),
            ["interval", "once", "extra"]
                .into_iter()
                .map(SharedString::from)
                .collect::<Vec<_>>()
        );
    }

    #[gpui::test]
    fn selecting_a_filtered_single_option_moves_the_caret_to_the_end(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::cell::RefCell;
        struct Harness {
            state: gpui::Entity<SelectState>,
            values: Rc<RefCell<Option<SharedString>>>,
            root_id: ElementId,
        }
        impl gpui::Render for Harness {
            fn render(
                &mut self,
                _window: &mut Window,
                cx: &mut gpui::Context<Self>,
            ) -> impl IntoElement {
                let current = self.values.borrow().clone();
                let mirror = self.values.clone();
                let view = cx.entity();
                div().p(px(20.)).w(px(320.)).child(
                    el_select()
                        .id(self.root_id.clone())
                        .state(self.state.clone())
                        .filterable(true)
                        .value(current)
                        .options(options())
                        .onchange(move |value, _, cx| {
                            if let SelectValue::Single(value) = value {
                                *mirror.borrow_mut() = value;
                            }
                            view.update(cx, |_, cx| cx.notify());
                        }),
                )
            }
        }
        let values = Rc::new(RefCell::new(None));
        let root_id: ElementId = "caret-select".into();
        let input_id = ElementId::NamedChild(Arc::new(root_id.clone()), "input".into());
        let (harness, view) = cx.add_window_view({
            let values = values.clone();
            let root_id = root_id.clone();
            move |_, cx| Harness {
                state: cx.new(|_| SelectState::default()),
                values,
                root_id,
            }
        });
        let state = view.update(|_, cx| harness.read(cx).state.clone());
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_click(gpui::point(px(100.), px(36.)), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_input("i");
        view.update(|window, cx| window.draw(cx).clear(cx));
        let input = crate::input::rendered_input_state(&input_id).expect("input state");
        assert_eq!(
            input.read_with(view, |input, _| input.value().to_string()),
            "i"
        );
        let option = view
            .update(|_, cx| {
                cx.read_entity(&state, |state, _| {
                    state
                        .option_bounds
                        .get(&SharedString::from("interval"))
                        .copied()
                })
            })
            .expect("interval option after filtering");
        view.simulate_click(option.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(*values.borrow(), Some(SharedString::from("interval")));
        let input = crate::input::rendered_input_state(&input_id).expect("input state");
        let (value, caret) =
            input.read_with(view, |input, _| (input.value().to_string(), input.cursor()));
        assert_eq!(value, "Interval");
        assert_eq!(caret, "Interval".len());
    }

    #[gpui::test]
    fn filtered_multiple_selection_clears_query_shows_tags_and_toggles(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::cell::RefCell;
        struct Harness {
            state: gpui::Entity<SelectState>,
            values: Rc<RefCell<Vec<SharedString>>>,
            root_id: ElementId,
        }
        impl gpui::Render for Harness {
            fn render(
                &mut self,
                _window: &mut Window,
                cx: &mut gpui::Context<Self>,
            ) -> impl IntoElement {
                let current = self.values.borrow().clone();
                let mirror = self.values.clone();
                let view = cx.entity();
                div().p(px(20.)).w(px(320.)).child(
                    el_select()
                        .id(self.root_id.clone())
                        .state(self.state.clone())
                        .multiple(true)
                        .filterable(true)
                        .values(current)
                        .options(vec![
                            SelectOption::new("daily", "Daily"),
                            SelectOption::new("interval", "Interval"),
                            SelectOption::new("once", "Once"),
                        ])
                        .onchange(move |value, _, cx| {
                            if let SelectValue::Multiple(selected) = value {
                                *mirror.borrow_mut() = selected;
                            }
                            view.update(cx, |_, cx| cx.notify());
                        }),
                )
            }
        }
        let values = Rc::new(RefCell::new(vec![
            SharedString::from("daily"),
            SharedString::from("interval"),
        ]));
        let root_id: ElementId = "multi-filter-select".into();
        let input_id = ElementId::NamedChild(Arc::new(root_id.clone()), "input".into());
        let (harness, view) = cx.add_window_view({
            let values = values.clone();
            let root_id = root_id.clone();
            move |_, cx| Harness {
                state: cx.new(|_| SelectState::default()),
                values,
                root_id,
            }
        });
        let state = view.update(|_, cx| harness.read(cx).state.clone());
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_click(gpui::point(px(100.), px(36.)), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_input("o");
        view.update(|window, cx| window.draw(cx).clear(cx));
        let option = view
            .update(|_, cx| {
                cx.read_entity(&state, |state, _| {
                    state
                        .option_bounds
                        .get(&SharedString::from("once"))
                        .copied()
                })
            })
            .expect("once option after filtering");
        view.simulate_click(option.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            *values.borrow(),
            vec![
                SharedString::from("daily"),
                SharedString::from("interval"),
                SharedString::from("once"),
            ]
        );
        assert!(view.debug_bounds("select-tag-0").is_some());
        assert!(view.debug_bounds("select-tag-2").is_some());
        let input = crate::input::rendered_input_state(&input_id).expect("input state");
        let (value, caret) =
            input.read_with(view, |input, _| (input.value().to_string(), input.cursor()));
        assert_eq!(value, "");
        assert_eq!(caret, 0);

        let option = view
            .update(|_, cx| {
                cx.read_entity(&state, |state, _| {
                    state
                        .option_bounds
                        .get(&SharedString::from("once"))
                        .copied()
                })
            })
            .expect("once option remains visible before toggling off");
        view.simulate_click(option.center(), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            *values.borrow(),
            vec![SharedString::from("daily"), SharedString::from("interval")]
        );
        assert!(view.debug_bounds("select-tag-2").is_none());
    }

    #[gpui::test]
    fn filterable_multiple_tags_stay_visible_with_an_empty_query(cx: &mut gpui::TestAppContext) {
        struct Harness {
            values: Rc<std::cell::RefCell<Vec<SharedString>>>,
        }
        impl gpui::Render for Harness {
            fn render(
                &mut self,
                _: &mut Window,
                _cx: &mut gpui::Context<Self>,
            ) -> impl IntoElement {
                let current = self.values.borrow().clone();
                div().p(px(20.)).w(px(320.)).child(
                    el_select()
                        .id("filterable-tag-select")
                        .multiple(true)
                        .filterable(true)
                        .values(current)
                        .options(options()),
                )
            }
        }
        let values = Rc::new(std::cell::RefCell::new(vec![
            SharedString::from("daily"),
            SharedString::from("interval"),
        ]));
        let (_, view) = cx.add_window_view({
            let values = values.clone();
            move |_, _| Harness { values }
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_click(gpui::point(px(100.), px(36.)), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("select-tag-0").is_some());
        assert!(view.debug_bounds("select-tag-1").is_some());

        view.simulate_input("int");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("select-tag-0").is_none());
    }

    #[gpui::test]
    fn short_popup_flips_above_when_the_window_bottom_is_near(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<SelectState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .pt(px(150.))
                    .pl(px(20.))
                    .w(px(240.))
                    .child(
                        el_select()
                            .id("edge-select")
                            .state(self.state.clone())
                            .options(options()),
                    )
            }
        }
        let (harness, view) = cx.add_window_view(|_, cx| Harness {
            state: cx.new(|_| SelectState::default()),
        });
        let state = view.update(|_, cx| harness.read(cx).state.clone());
        view.simulate_resize(gpui::size(px(800.), px(200.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let target = view
            .update(|_, cx| cx.read_entity(&state, |state, _| state.bounds))
            .expect("select bounds");
        view.simulate_click(target.center(), gpui::Modifiers::default());
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("select-popup").expect("popup bounds");
        assert!(
            popup.size.width >= target.size.width,
            "popup {popup:?} should not be narrower than field {target:?}"
        );
        assert!(
            popup.bottom() <= target.top() + px(1.),
            "popup {popup:?} should flip above target {target:?}"
        );
    }

    #[gpui::test]
    fn popup_grows_past_the_field_for_long_labels(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<SelectState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(20.)).w(px(240.)).child(
                    el_select()
                        .id("long-label-select")
                        .state(self.state.clone())
                        .options([
                            SelectOption::new("short", "Daily"),
                            SelectOption::new(
                                "long",
                                "A deliberately long option label that cannot fit in the field",
                            ),
                        ]),
                )
            }
        }
        let (harness, view) = cx.add_window_view(|_, cx| Harness {
            state: cx.new(|_| SelectState::default()),
        });
        let state = view.update(|_, cx| harness.read(cx).state.clone());
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let target = view
            .update(|_, cx| cx.read_entity(&state, |state, _| state.bounds))
            .expect("select bounds");
        view.simulate_click(target.center(), gpui::Modifiers::default());
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("select-popup").expect("popup bounds");
        assert!(
            popup.size.width > target.size.width,
            "popup {popup:?} should grow past field {target:?}"
        );
    }

    #[gpui::test]
    fn hovering_options_moves_one_active_row(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<SelectState>,
            renders: usize,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                self.renders += 1;
                div().p(px(20.)).w(px(240.)).child(
                    el_select()
                        .id("hover-select")
                        .state(self.state.clone())
                        .options(options()),
                )
            }
        }
        let (harness, view) = cx.add_window_view(|_, cx| Harness {
            state: cx.new(|_| SelectState::default()),
            renders: 0,
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_click(gpui::point(px(100.), px(36.)), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let state = view.update(|_, cx| harness.read(cx).state.clone());
        let mut bounds = |value: &str| {
            view.update(|_, cx| {
                cx.read_entity(&state, |state, _| {
                    state.option_bounds.get(&SharedString::from(value)).copied()
                })
            })
        };
        let first = bounds("daily").expect("first option");
        let second = bounds("interval").expect("second option");
        view.simulate_mouse_move(first.center(), None, gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            view.update(|_, cx| cx.read_entity(&state, |state, _| state.active)),
            Some(0)
        );
        // Measure traversal through an already open popup, not its initial
        // layout, focus transfer, or scrollbar geometry synchronization.
        view.executor().advance_clock(Duration::from_millis(350));
        view.run_until_parked();
        for _ in 0..3 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        let before = view.update(|_, cx| harness.read(cx).renders);
        view.simulate_mouse_move(
            first.center() + point(px(1.), px(0.)),
            None,
            Default::default(),
        );
        view.update(|window, cx| window.draw(cx).clear(cx));
        let baseline = view.update(|_, cx| harness.read(cx).renders);
        view.simulate_mouse_move(second.center(), None, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let after = view.update(|_, cx| harness.read(cx).renders);
        assert_eq!(baseline, before, "moving within an option rebuilt the host");
        // Changing the hit target can still draw the host in the deferred popup.
        // Do not pay for a second pass solely to move the active highlight.
        assert!(
            after - baseline <= 1,
            "crossing a row scheduled extra host renders"
        );
        assert_eq!(
            view.update(|_, cx| cx.read_entity(&state, |state, _| state.active)),
            Some(1)
        );
    }

    #[gpui::test]
    fn large_option_sets_build_only_the_visible_window(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<SelectState>,
            selected: Rc<std::cell::RefCell<Option<SelectValue>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let options: Vec<SelectOption> = (0..10_000)
                    .map(|index| {
                        SelectOption::new(
                            SharedString::from(format!("v{index}")),
                            SharedString::from(format!("Value {index}")),
                        )
                    })
                    .collect();
                let current = match self.selected.borrow().as_ref() {
                    Some(SelectValue::Single(value)) => value.clone(),
                    _ => None,
                };
                div().p(px(20.)).w(px(240.)).child(
                    el_select()
                        .id("virtual-select")
                        .state(self.state.clone())
                        .value(current)
                        .options(options)
                        .onchange({
                            let selected = self.selected.clone();
                            move |value, _, _| *selected.borrow_mut() = Some(value)
                        }),
                )
            }
        }
        let selected = Rc::new(std::cell::RefCell::new(None));
        let (harness, view) = cx.add_window_view(|_, cx| Harness {
            state: cx.new(|_| SelectState::default()),
            selected: selected.clone(),
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_click(gpui::point(px(100.), px(36.)), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        let state = view.update(|_, cx| harness.read(cx).state.clone());
        let rendered =
            view.update(|_, cx| cx.read_entity(&state, |state, _| state.option_bounds.len()));
        assert!(rendered > 0, "the popup must build visible options");
        assert!(
            rendered < 100,
            "only a window of 10,000 options should be built, got {rendered}"
        );

        // Inspect the first frame after the wheel overshoots the far edge.
        let popup = view.debug_bounds("select-popup").expect("open popup");
        view.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::Scroll(gpui::ScrollEvent {
                    position: popup.center(),
                    delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-1_000_000.))),
                    modifiers: Default::default(),
                    touch_phase: gpui::TouchPhase::Moved,
                    source: gpui::ScrollSource::Pointer,
                }),
                cx,
            );
            window.draw(cx).clear(cx);
        });
        let rendered = view.update(|_, cx| {
            cx.read_entity(&state, |state, _| {
                assert!(!state.option_bounds.contains_key("v0"));
                state.option_bounds.len()
            })
        });
        assert!((1..100).contains(&rendered));

        let popup = view
            .debug_bounds("select-popup")
            .expect("popup after scrolling");
        let last = view
            .update(|_, cx| {
                cx.read_entity(&state, |state, _| state.option_bounds.get("v9999").copied())
            })
            .expect("last option");
        assert!(
            popup.contains(&last.center()),
            "last option must be visible"
        );
        view.simulate_mouse_move(last.center(), None, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_click(last.center(), Default::default());
        assert_eq!(
            *selected.borrow(),
            Some(SelectValue::Single(Some("v9999".into()))),
            "clicking a scrolled option must select it"
        );

        *selected.borrow_mut() = Some(SelectValue::Single(Some("v5000".into())));
        view.update(|window, cx| {
            cx.notify(harness.entity_id());
            window.draw(cx).clear(cx);
        });
        view.simulate_click(gpui::point(px(100.), px(36.)), Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        let popup = view.debug_bounds("select-popup").unwrap();
        let selected_row = view.debug_bounds("select-option-5000").unwrap();
        let next_row = view.debug_bounds("select-option-5002").unwrap();
        assert!((selected_row.center().y - popup.center().y).abs() <= px(1.));
        assert!(popup.contains(&next_row.center()));
        assert!(view.debug_bounds("select-checkmark-5000").is_none());
    }

    #[gpui::test]
    fn multiple_backspace_removes_one_tag_not_the_group(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<SelectState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| SelectState::default());
                state.update(cx, |state, _| {
                    state.props.options = options().into();
                    state.props.multiple = true;
                    state.props.filterable = true;
                    state.props.clearable = true;
                    state.props.value =
                        SelectValue::Multiple(vec!["daily".into(), "interval".into()]);
                    state.last_value = state.props.value.clone();
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            // Backspace with the panel closed still removes a single tag;
            // clearing the whole group stays with the explicit clear button.
            state.update(cx, |state, cx| {
                assert!(state.key("backspace", None, window, cx))
            });
            assert_eq!(
                state.read(cx).props.value,
                SelectValue::Multiple(vec!["daily".into()])
            );
            state.update(cx, |state, cx| {
                assert!(state.key("backspace", None, window, cx))
            });
            assert_eq!(state.read(cx).props.value, SelectValue::Multiple(vec![]));
        });
        assert_eq!(
            *changes.borrow(),
            [
                SelectValue::Multiple(vec!["daily".into()]),
                SelectValue::Multiple(vec![])
            ]
        );
    }

    #[gpui::test]
    fn multiple_backspace_skips_a_disabled_tag(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<SelectState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let (harness, view) = cx.add_window_view(|_, cx| {
            let state = cx.new(|_| SelectState::default());
            state.update(cx, |state, _| {
                state.props.options = options().into();
                state.props.multiple = true;
                state.props.filterable = true;
                // "once" is a disabled option and must not be removable.
                state.props.value = SelectValue::Multiple(vec!["once".into(), "daily".into()]);
                state.last_value = state.props.value.clone();
            });
            Harness { state }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |state, cx| state.key("backspace", None, window, cx));
            assert_eq!(
                state.read(cx).props.value,
                SelectValue::Multiple(vec!["once".into()])
            );
        });
    }

    #[gpui::test]
    fn typeahead_restarts_after_no_match_and_after_a_pause(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<SelectState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                let state = cx.new(|_| SelectState::default());
                state.update(cx, |state, _| {
                    state.props.options = options().into();
                    state.handlers.onchange = Some(Rc::new({
                        let changes = changes.clone();
                        move |value, _, _| changes.borrow_mut().push(value)
                    }));
                });
                Harness { state }
            }
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            // "da" matches Daily, then "x" misses and drops the buffer, so
            // the next "d" starts a fresh single-character search.
            state.update(cx, |state, cx| state.key("d", Some("d"), window, cx));
            state.update(cx, |state, cx| state.key("a", Some("a"), window, cx));
            assert_eq!(
                state.read(cx).props.value,
                SelectValue::Single(Some("daily".into()))
            );
            state.update(cx, |state, cx| {
                assert!(!state.key("x", Some("x"), window, cx))
            });
            state.update(cx, |state, cx| state.key("i", Some("i"), window, cx));
            assert_eq!(
                state.read(cx).props.value,
                SelectValue::Single(Some("interval".into()))
            );
            // A stale buffer older than the timeout restarts the search.
            state.update(cx, |state, _| {
                state.typeahead = "dai".into();
                state.typeahead_at =
                    Some(Instant::now() - TYPEAHEAD_TIMEOUT - Duration::from_millis(1));
            });
            state.update(cx, |state, cx| state.key("i", Some("i"), window, cx));
            assert_eq!(
                state.read(cx).props.value,
                SelectValue::Single(Some("interval".into()))
            );
        });
        assert_eq!(
            *changes.borrow(),
            [
                SelectValue::Single(Some("daily".into())),
                SelectValue::Single(Some("interval".into()))
            ]
        );
    }

    #[test]
    fn select_caret_uses_up_down_on_macos() {
        assert_eq!(select_caret(false, false), ("arrow-down", 0.));
        assert_eq!(
            select_caret(true, false),
            ("arrow-down", std::f32::consts::PI)
        );
        assert_eq!(select_caret(false, true), ("caret-up-down", 0.));
        assert_eq!(select_caret(true, true), ("caret-up-down", 0.));
    }
}

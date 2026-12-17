//! Element Plus Form and FormItem.
//!
//! Follows `form.md`, `form.vue`, `form.ts`, `form-item.vue`, and Theme Chalk
//! `form.scss`/`form-item.scss`: shared model/rules, label layout, required
//! marks, validation messages, reset, validate, and submit.
//!
//! Native differences: this implementation uses a shared `FormState` handle
//! and synchronous string rules; nested property paths, automatic field
//! registration/trigger validation and imperative focus/blur exposes are not
//! mapped. To reveal the first error inside a scrollable ancestor, pass its
//! handle via [`Form::scroll_to_error`]. Async validation is composed by the host: call
//! `begin_async_validation`, await the check, then `finish_async_validation`
//! with the generation (stale results are discarded). `submit` focuses the
//! first errored field.

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    rc::Rc,
    sync::Arc,
};

use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, IntoElement, Pixels, RenderOnce, ScrollHandle,
    SharedString, Window, canvas, div, prelude::*, px, rgb,
};

use crate::{Locale, Theme, el_button, el_component_icon};

/// String-valued form model.
pub type FormModel = BTreeMap<SharedString, SharedString>;

/// Canonical form-model text for an optional numeric control value.
pub fn number_text(value: Option<f64>) -> SharedString {
    value
        .filter(|value| value.is_finite())
        .map(|value| value.to_string())
        .unwrap_or_default()
        .into()
}

/// One field validation error.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormError {
    pub prop: SharedString,
    pub message: SharedString,
}

type Validator = Rc<dyn Fn(&str) -> Result<(), String>>;

/// Form validation trigger.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FormValidateTrigger {
    #[default]
    Change,
    Blur,
}

/// One synchronous validation rule.
#[derive(Clone)]
pub struct FormRule {
    prop: SharedString,
    required: bool,
    min: Option<usize>,
    max: Option<usize>,
    /// Whether `min`/`max` compare the field as a number instead of by text
    /// length: an age field with `min(18)` must accept 25 (two characters)
    /// and reject 17.
    numeric: bool,
    message: Option<SharedString>,
    validator: Option<Validator>,
    trigger: FormValidateTrigger,
}

impl FormRule {
    pub fn new(prop: impl Into<SharedString>) -> Self {
        Self {
            prop: prop.into(),
            required: false,
            min: None,
            max: None,
            numeric: false,
            message: None,
            validator: None,
            trigger: FormValidateTrigger::Change,
        }
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn min(mut self, min: usize) -> Self {
        self.min = Some(min);
        self
    }

    pub fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    /// Compares `min`/`max` against the field's numeric value instead of its
    /// text length. Empty or non-numeric text skips the range check; pair
    /// with `required` or a `validator` to report those.
    pub fn numeric(mut self, numeric: bool) -> Self {
        self.numeric = numeric;
        self
    }

    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }

    pub fn validator(mut self, validator: impl Fn(&str) -> Result<(), String> + 'static) -> Self {
        self.validator = Some(Rc::new(validator));
        self
    }

    pub fn trigger(mut self, trigger: FormValidateTrigger) -> Self {
        self.trigger = trigger;
        self
    }

    pub fn prop(&self) -> &SharedString {
        &self.prop
    }

    pub fn is_required(&self) -> bool {
        self.required
    }
}

/// Form label layout.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FormLayout {
    #[default]
    Horizontal,
    Vertical,
    Inline,
}

/// Form label position.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FormLabelPosition {
    Left,
    #[default]
    Right,
    Top,
}

#[derive(Clone)]
struct FormConfig {
    layout: FormLayout,
    label_position: FormLabelPosition,
    label_width: f32,
    label_suffix: SharedString,
    hide_required_asterisk: bool,
    required_mark_left: bool,
    show_message: bool,
    inline_message: bool,
    status_icon: bool,
}

impl Default for FormConfig {
    fn default() -> Self {
        Self {
            layout: FormLayout::Horizontal,
            label_position: FormLabelPosition::Right,
            label_width: 96.,
            label_suffix: String::new().into(),
            hide_required_asterisk: false,
            required_mark_left: true,
            show_message: true,
            inline_message: false,
            status_icon: false,
        }
    }
}

type ValidateHandler = Rc<dyn Fn(&FormModel, bool, &[FormError], &mut Window, &mut App)>;
type SubmitHandler = Rc<dyn Fn(&FormModel, &mut Window, &mut App)>;
type ResetHandler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone, Default)]
struct FormHandlers {
    onvalidate: Option<ValidateHandler>,
    onsubmit: Option<SubmitHandler>,
    onreset: Option<ResetHandler>,
}

/// Shared handle for a Form and its FormItems.
pub type FormHandle = Rc<RefCell<FormState>>;

#[derive(Clone)]
struct FieldTarget {
    focus: FocusHandle,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    scroll: Option<ScrollHandle>,
}

/// Shared state for a Form and its FormItems.
#[derive(Default)]
pub struct FormState {
    model: FormModel,
    initial_model: FormModel,
    rules: Vec<FormRule>,
    errors: BTreeMap<SharedString, SharedString>,
    config: FormConfig,
    handlers: FormHandlers,
    /// Field focus handles registered by FormItem, for first-error focus.
    focus: BTreeMap<SharedString, FieldTarget>,
    scroll_to_error: Option<ScrollHandle>,
    /// Incremented by begin_async_validation; stale results are discarded.
    validation_generation: u64,
}

impl FormState {
    pub fn new() -> FormHandle {
        Rc::new(RefCell::new(Self::default()))
    }

    pub fn set_model(&mut self, model: FormModel) {
        self.model = model.clone();
        self.initial_model = model;
        self.clear_validate(None);
    }

    pub fn set_initial_model(&mut self, model: FormModel) {
        self.initial_model = model;
    }

    pub fn set_field(&mut self, prop: impl Into<SharedString>, value: impl Into<SharedString>) {
        let prop = prop.into();
        let value = value.into();
        if self.model.get(&prop) != Some(&value) {
            self.validation_generation = self.validation_generation.wrapping_add(1);
            self.model.insert(prop, value);
        }
    }

    pub fn set_field_and_validate(
        &mut self,
        prop: impl Into<SharedString>,
        value: impl Into<SharedString>,
        trigger: FormValidateTrigger,
        cx: &mut App,
    ) -> Vec<FormError> {
        let prop = prop.into();
        self.set_field(prop.clone(), value);
        self.validate_triggered(Some(&prop), trigger, cx)
    }

    /// Stores a numeric field as canonical text and validates the selected trigger.
    pub fn set_number_field(
        &mut self,
        prop: impl Into<SharedString>,
        value: Option<f64>,
        trigger: FormValidateTrigger,
        cx: &mut App,
    ) -> Vec<FormError> {
        self.set_field_and_validate(prop, number_text(value), trigger, cx)
    }

    pub fn field(&self, prop: &SharedString) -> Option<&SharedString> {
        self.model.get(prop)
    }

    pub fn model(&self) -> &FormModel {
        &self.model
    }

    pub fn set_rules(&mut self, rules: impl IntoIterator<Item = FormRule>) {
        self.rules = rules.into_iter().collect();
        self.validation_generation = self.validation_generation.wrapping_add(1);
    }

    pub fn error(&self, prop: &SharedString) -> Option<&SharedString> {
        self.errors.get(prop)
    }

    pub fn clear_validate(&mut self, prop: Option<&SharedString>) {
        self.validation_generation = self.validation_generation.wrapping_add(1);
        if let Some(prop) = prop {
            self.errors.remove(prop);
        } else {
            self.errors.clear();
        }
    }

    pub fn validate(&mut self, prop: Option<&SharedString>, cx: &mut App) -> Vec<FormError> {
        self.validate_with_locale(prop, Locale::current(cx), None)
    }

    pub fn validate_triggered(
        &mut self,
        prop: Option<&SharedString>,
        trigger: FormValidateTrigger,
        cx: &mut App,
    ) -> Vec<FormError> {
        self.validate_with_locale(prop, Locale::current(cx), Some(trigger))
    }

    fn validate_with_locale(
        &mut self,
        prop: Option<&SharedString>,
        locale: Locale,
        trigger: Option<FormValidateTrigger>,
    ) -> Vec<FormError> {
        if let Some(prop) = prop {
            self.errors.remove(prop);
        } else {
            self.errors.clear();
        }
        let mut errors = Vec::new();
        for rule in self
            .rules
            .iter()
            .filter(|rule| prop.is_none_or(|prop| rule.prop == *prop))
            .filter(|rule| trigger.is_none_or(|trigger| rule.trigger == trigger))
        {
            let value = self.model.get(&rule.prop).map_or("", SharedString::as_ref);
            let label = rule.prop.as_ref();
            let message = if rule.required && value.trim().is_empty() {
                rule.message
                    .clone()
                    .unwrap_or_else(|| locale.form_required().replace("{label}", label).into())
            } else if rule.numeric {
                // Numeric range rules compare the parsed value, not the text
                // length; empty or non-numeric text leaves the range to
                // `required` and `validator`.
                match value.trim().parse::<f64>() {
                    Ok(number) if number.is_finite() => {
                        if let Some(min) = rule.min
                            && number < min as f64
                        {
                            rule.message.clone().unwrap_or_else(|| {
                                locale
                                    .form_min()
                                    .replace("{label}", label)
                                    .replace("{min}", &min.to_string())
                                    .into()
                            })
                        } else if let Some(max) = rule.max
                            && number > max as f64
                        {
                            rule.message.clone().unwrap_or_else(|| {
                                locale
                                    .form_max()
                                    .replace("{label}", label)
                                    .replace("{max}", &max.to_string())
                                    .into()
                            })
                        } else {
                            continue;
                        }
                    }
                    _ => continue,
                }
            } else if let Some(min) = rule.min
                && value.chars().count() < min
            {
                rule.message.clone().unwrap_or_else(|| {
                    locale
                        .form_min()
                        .replace("{label}", label)
                        .replace("{min}", &min.to_string())
                        .into()
                })
            } else if let Some(max) = rule.max
                && value.chars().count() > max
            {
                rule.message.clone().unwrap_or_else(|| {
                    locale
                        .form_max()
                        .replace("{label}", label)
                        .replace("{max}", &max.to_string())
                        .into()
                })
            } else if let Some(validator) = &rule.validator {
                match validator(value) {
                    Ok(()) => continue,
                    Err(message) => rule.message.clone().unwrap_or_else(|| message.into()),
                }
            } else {
                continue;
            };
            // The displayed message is stable: the first failing rule for a
            // field wins, while the returned list keeps every error.
            self.errors
                .entry(rule.prop.clone())
                .or_insert(message.clone());
            errors.push(FormError {
                prop: rule.prop.clone(),
                message,
            });
        }
        errors
    }

    pub fn reset(&mut self) {
        self.model = self.initial_model.clone();
        self.clear_validate(None);
    }

    /// Starts an async validation cycle and returns its generation. A newer
    /// cycle invalidates any result still in flight.
    pub fn begin_async_validation(&mut self) -> u64 {
        self.validation_generation = self.validation_generation.wrapping_add(1);
        self.validation_generation
    }

    /// Applies async results only when their generation is still current.
    pub fn finish_async_validation(&mut self, generation: u64, errors: Vec<FormError>) -> bool {
        if generation != self.validation_generation {
            return false;
        }
        self.errors.clear();
        for error in errors {
            self.errors.insert(error.prop, error.message);
        }
        true
    }

    /// Focuses the first rendered field group with an error, in rule order.
    /// With a scroll handle, first reveals that group in the supplied viewport.
    pub fn focus_first_error(&self, window: &mut Window, cx: &mut App) -> bool {
        let target = self
            .rules
            .iter()
            .map(|rule| &rule.prop)
            .chain(self.errors.keys())
            .filter(|prop| self.errors.contains_key(*prop))
            .filter_map(|prop| self.focus.get(prop))
            .find(|target| target.focus.is_rendered(window));
        let Some(target) = target else {
            return false;
        };
        if let (Some(scroll), Some(bounds)) = (&target.scroll, target.bounds.get()) {
            let viewport = scroll.bounds();
            let delta =
                if bounds.top() < viewport.top() || bounds.size.height > viewport.size.height {
                    viewport.top() - bounds.top()
                } else if bounds.bottom() > viewport.bottom() {
                    viewport.bottom() - bounds.bottom()
                } else {
                    px(0.)
                };
            if delta != px(0.) {
                let mut offset = scroll.offset();
                offset.y = (offset.y + delta).clamp(-scroll.max_offset().y, px(0.));
                scroll.set_offset(offset);
                window.refresh();
            }
        }
        target.focus.focus(window, cx);
        true
    }

    pub fn submit(&mut self, window: &mut Window, cx: &mut App) -> bool {
        let errors = self.validate(None, cx);
        let valid = errors.is_empty();
        if let Some(handler) = self.handlers.onvalidate.clone() {
            handler(&self.model, valid, &errors, window, cx);
        }
        if valid {
            if let Some(handler) = self.handlers.onsubmit.clone() {
                handler(&self.model, window, cx);
            }
        } else {
            self.focus_first_error(window, cx);
        }
        valid
    }

    pub fn reset_and_notify(&mut self, window: &mut Window, cx: &mut App) {
        self.reset();
        if let Some(handler) = self.handlers.onreset.clone() {
            handler(window, cx);
        }
    }
}

/// An Element Plus form container.
#[derive(IntoElement)]
#[must_use]
pub struct Form {
    id: ElementId,
    state: FormHandle,
    children: Vec<AnyElement>,
    layout: FormLayout,
    label_position: FormLabelPosition,
    label_width: f32,
    label_suffix: SharedString,
    hide_required_asterisk: bool,
    required_mark_left: bool,
    show_message: bool,
    inline_message: bool,
    status_icon: bool,
    disabled: bool,
    show_actions: bool,
    scroll_to_error: Option<ScrollHandle>,
    onvalidate: Option<ValidateHandler>,
    onsubmit: Option<SubmitHandler>,
    onreset: Option<ResetHandler>,
}

/// Creates a form around a shared state handle.
#[track_caller]
pub fn el_form(state: FormHandle) -> Form {
    Form::new(state)
}

impl Form {
    pub fn new(state: FormHandle) -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            state,
            children: Vec::new(),
            layout: FormLayout::Horizontal,
            label_position: FormLabelPosition::Right,
            label_width: 96.,
            label_suffix: String::new().into(),
            hide_required_asterisk: false,
            required_mark_left: true,
            show_message: true,
            inline_message: false,
            status_icon: false,
            disabled: false,
            show_actions: false,
            scroll_to_error: None,
            onvalidate: None,
            onsubmit: None,
            onreset: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// Reveals the first error in the vertically scrollable ancestor tracking
    /// `handle`. Omitting the handle keeps focus-only behavior.
    pub fn scroll_to_error(mut self, handle: ScrollHandle) -> Self {
        self.scroll_to_error = Some(handle);
        self
    }

    pub fn layout(mut self, layout: FormLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn inline(self) -> Self {
        self.layout(FormLayout::Inline)
    }

    pub fn vertical(self) -> Self {
        self.layout(FormLayout::Vertical)
    }

    pub fn label_position(mut self, position: FormLabelPosition) -> Self {
        self.label_position = position;
        self
    }

    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = width;
        self
    }

    pub fn label_suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.label_suffix = suffix.into();
        self
    }

    pub fn hide_required_asterisk(mut self, hide: bool) -> Self {
        self.hide_required_asterisk = hide;
        self
    }

    pub fn required_mark_left(mut self, left: bool) -> Self {
        self.required_mark_left = left;
        self
    }

    pub fn show_message(mut self, show: bool) -> Self {
        self.show_message = show;
        self
    }

    pub fn inline_message(mut self, inline: bool) -> Self {
        self.inline_message = inline;
        self
    }

    pub fn status_icon(mut self, show: bool) -> Self {
        self.status_icon = show;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn show_actions(mut self, show: bool) -> Self {
        self.show_actions = show;
        self
    }

    pub fn onvalidate(
        mut self,
        handler: impl Fn(&FormModel, bool, &[FormError], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onvalidate = Some(Rc::new(handler));
        self
    }

    pub fn onsubmit(
        mut self,
        handler: impl Fn(&FormModel, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onsubmit = Some(Rc::new(handler));
        self
    }

    pub fn onreset(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onreset = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Form {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Form {
            id,
            state,
            children,
            layout,
            label_position,
            label_width,
            label_suffix,
            hide_required_asterisk,
            required_mark_left,
            show_message,
            inline_message,
            status_icon,
            disabled,
            show_actions,
            scroll_to_error,
            onvalidate,
            onsubmit,
            onreset,
        } = self;
        state.borrow_mut().config = FormConfig {
            layout,
            label_position,
            label_width,
            label_suffix,
            hide_required_asterisk,
            required_mark_left,
            show_message,
            inline_message,
            status_icon,
        };
        state.borrow_mut().scroll_to_error = scroll_to_error;
        state.borrow_mut().handlers = FormHandlers {
            onvalidate,
            onsubmit,
            onreset,
        };
        let locale = Locale::current(cx);
        let font = Theme::current(cx).resolved_font(cx);
        let mut root = div()
            .id(id.clone())
            .flex()
            .when_some(font, |el, family| el.font_family(family))
            .when(layout == FormLayout::Inline, |el| {
                el.flex_wrap().items_center().gap(px(24.))
            })
            .when(layout != FormLayout::Inline, |el| {
                el.flex_col().gap(px(16.))
            })
            .children(children);
        if show_actions {
            root = root.child(
                div().flex().items_center().gap(px(12.)).children([
                    el_button()
                        .id(ElementId::NamedChild(Arc::new(id.clone()), "submit".into()))
                        .primary()
                        .label(locale.form_submit())
                        .disabled(disabled)
                        .onclick({
                            let state = state.clone();
                            move |_, window, cx| {
                                state.borrow_mut().submit(window, cx);
                                window.refresh();
                            }
                        }),
                    el_button()
                        .id(ElementId::NamedChild(Arc::new(id.clone()), "reset".into()))
                        .label(locale.form_reset())
                        .disabled(disabled)
                        .onclick({
                            let state = state.clone();
                            move |_, window, cx| {
                                state.borrow_mut().reset_and_notify(window, cx);
                                window.refresh();
                            }
                        }),
                ]),
            );
        }
        root.into_any_element()
    }
}

/// An Element Plus form field row.
#[derive(IntoElement)]
#[must_use]
pub struct FormItem {
    id: ElementId,
    state: FormHandle,
    prop: SharedString,
    label: Option<SharedString>,
    content: AnyElement,
    required: Option<bool>,
    error: Option<SharedString>,
    label_width: Option<f32>,
    label_position: Option<FormLabelPosition>,
    show_message: Option<bool>,
    inline_message: Option<bool>,
    status_icon: Option<bool>,
}

/// Creates a form item bound to a shared state and model key.
#[track_caller]
pub fn el_form_item(state: FormHandle, prop: impl Into<SharedString>) -> FormItem {
    FormItem::new(state, prop)
}

impl FormItem {
    pub fn new(state: FormHandle, prop: impl Into<SharedString>) -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            state,
            prop: prop.into(),
            label: None,
            content: div().into_any_element(),
            required: None,
            error: None,
            label_width: None,
            label_position: None,
            show_message: None,
            inline_message: None,
            status_icon: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.content = child.into_any_element();
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }

    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = Some(width);
        self
    }

    pub fn label_position(mut self, position: FormLabelPosition) -> Self {
        self.label_position = Some(position);
        self
    }

    pub fn show_message(mut self, show: bool) -> Self {
        self.show_message = Some(show);
        self
    }

    pub fn inline_message(mut self, inline: bool) -> Self {
        self.inline_message = Some(inline);
        self
    }

    pub fn status_icon(mut self, show: bool) -> Self {
        self.status_icon = Some(show);
        self
    }
}

impl RenderOnce for FormItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let FormItem {
            id,
            state,
            prop,
            label,
            content,
            required,
            error,
            label_width,
            label_position,
            show_message,
            inline_message,
            status_icon,
        } = self;
        let focus = window
            .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let bounds = Rc::new(Cell::new(None));
        let scroll = state.borrow().scroll_to_error.clone();
        state.borrow_mut().focus.insert(
            prop.clone(),
            FieldTarget {
                focus: focus.clone(),
                bounds: bounds.clone(),
                scroll: scroll.clone(),
            },
        );
        let config = state.borrow().config.clone();
        let error = error.or_else(|| state.borrow().error(&prop).cloned());
        let required = required.unwrap_or_else(|| {
            state
                .borrow()
                .rules
                .iter()
                .any(|rule| rule.prop == prop && rule.required)
        });
        let label_position = label_position.unwrap_or(config.label_position);
        let horizontal =
            config.layout != FormLayout::Vertical && label_position != FormLabelPosition::Top;
        let label_width = label_width.unwrap_or(config.label_width);
        let show_message = show_message.unwrap_or(config.show_message);
        let inline_message = inline_message.unwrap_or(config.inline_message);
        let inline_error = error.clone().filter(|_| show_message && inline_message);
        let status_icon = status_icon.unwrap_or(config.status_icon);
        let label_text = label.clone();
        let error_text = error.clone();
        let theme = Theme::current(cx);
        let colors = theme.colors();
        let danger = colors.danger.to_rgb();
        let success = colors.success.to_rgb();
        let mut label_row = div().flex().items_center().gap(px(4.));
        if required && !config.hide_required_asterisk && config.required_mark_left {
            label_row = label_row.child(div().text_color(danger).child("*"));
        }
        if let Some(label) = &label {
            label_row = label_row.child(label.clone());
        }
        if !config.label_suffix.is_empty() {
            label_row = label_row.child(config.label_suffix.clone());
        }
        if required && !config.hide_required_asterisk && !config.required_mark_left {
            label_row = label_row.child(div().text_color(danger).child("*"));
        }
        let label_element = div()
            .when(horizontal, |el| el.w(px(label_width)).flex_shrink_0())
            .when(label_position == FormLabelPosition::Right, |el| {
                el.justify_end()
            })
            .text_size(px(14.))
            .text_color(rgb(theme.regular_text()))
            .child(label_row);
        let mut content_column = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .min_w_0()
            .flex_1()
            .child(content);
        if let Some(error) = error.filter(|_| show_message && !inline_message) {
            content_column = content_column.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .text_size(px(12.))
                    .text_color(danger)
                    .when(status_icon, |el| {
                        el.child(el_component_icon("circle-close").size(12.))
                    })
                    .child(error),
            );
        } else if status_icon {
            content_column = content_column.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .text_size(px(12.))
                    .text_color(success)
                    .child(el_component_icon("circle-check").size(12.)),
            );
        }
        let mut item = div()
            .id(id)
            .track_focus(&focus)
            .relative()
            .when(scroll.is_some(), |item| {
                item.child(
                    canvas(move |area, _, _| bounds.set(Some(area)), |_, _, _, _| {})
                        .absolute()
                        .inset_0(),
                )
            })
            .w_full()
            // The field group carries the label and the current validation
            // message, so assistive technology can associate both with the
            // control it contains.
            .role(gpui::Role::Group)
            .when_some(label_text, |el, label| el.aria_label(label))
            .when_some(error_text, |el, error| el.aria_description(error));
        if let Some(error) = inline_error {
            item = item
                .flex()
                .items_center()
                .gap(px(12.))
                .child(label_element)
                .child(content_column)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .text_size(px(12.))
                        .text_color(danger)
                        .when(status_icon, |el| {
                            el.child(el_component_icon("circle-close").size(12.))
                        })
                        .child(error),
                );
        } else if horizontal {
            item = item
                .flex()
                .items_start()
                .gap(px(12.))
                .child(label_element)
                .child(content_column);
        } else {
            item = item
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(label_element)
                .child(content_column);
        }
        item.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn submit_reveals_and_focuses_first_rendered_error(cx: &mut gpui::TestAppContext) {
        struct Harness(FormHandle, ScrollHandle);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .id("form-viewport")
                    .h(px(100.))
                    .overflow_y_scroll()
                    .track_scroll(&self.1)
                    .child(
                        el_form(self.0.clone())
                            .scroll_to_error(self.1.clone())
                            .vertical()
                            .child(div().h(px(220.)).flex_none())
                            .child(
                                el_form_item(self.0.clone(), "name")
                                    .label("Name")
                                    .child(div().h(px(30.))),
                            )
                            .child(div().h(px(220.)).flex_none()),
                    )
            }
        }
        let form = FormState::new();
        form.borrow_mut()
            .set_rules([FormRule::new("name").required(true)]);
        let scroll = ScrollHandle::new();
        let (_, view) = cx.add_window_view(|_, _| Harness(form.clone(), scroll.clone()));
        view.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert_eq!(scroll.offset().y, px(0.));
            assert!(!form.borrow_mut().submit(window, cx));
            assert!(scroll.offset().y < px(0.));
            let form = form.borrow();
            assert!(
                form.focus
                    .get(&SharedString::from("name"))
                    .unwrap()
                    .focus
                    .is_focused(window)
            );
        });
    }

    #[test]
    fn model_mutation_and_reset_invalidate_in_flight_errors() {
        let mut form = FormState::default();
        form.set_field("email", "old");
        let generation = form.begin_async_validation();
        form.set_field("email", "new");
        assert!(!form.finish_async_validation(generation, vec![]));
        let generation = form.begin_async_validation();
        form.reset();
        assert!(!form.finish_async_validation(generation, vec![]));
    }

    #[test]
    fn stale_async_results_are_discarded() {
        let form = FormState::new();
        let first = form.borrow_mut().begin_async_validation();
        let second = form.borrow_mut().begin_async_validation();
        let error = FormError {
            prop: "email".into(),
            message: "invalid".into(),
        };
        assert!(
            !form
                .borrow_mut()
                .finish_async_validation(first, vec![error.clone()])
        );
        assert!(form.borrow().error(&"email".into()).is_none());
        assert!(
            form.borrow_mut()
                .finish_async_validation(second, vec![error])
        );
        assert_eq!(
            form.borrow()
                .error(&"email".into())
                .map(|error| error.as_ref()),
            Some("invalid")
        );
    }

    #[test]
    fn validation_reports_required_length_and_custom_errors() {
        let state = FormState::new();
        state.borrow_mut().set_model(BTreeMap::from([
            ("name".into(), "ab".into()),
            ("email".into(), "bad".into()),
        ]));
        state.borrow_mut().set_rules([
            FormRule::new("name").required(true).min(3),
            FormRule::new("email")
                .required(true)
                .validator(|value| {
                    if value.contains('@') {
                        Ok(())
                    } else {
                        Err("Invalid email".into())
                    }
                })
                .message("Email is invalid"),
        ]);
        let errors = state
            .borrow_mut()
            .validate_with_locale(None, Locale::default(), None);
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[0].prop, "name");
        assert_eq!(errors[1].message, "Email is invalid");
        state.borrow_mut().set_field("name", "abcd");
        state.borrow_mut().set_field("email", "a@b");
        assert!(
            state
                .borrow_mut()
                .validate_with_locale(None, Locale::default(), None)
                .is_empty()
        );
    }

    #[test]
    fn numeric_values_use_canonical_text() {
        assert_eq!(number_text(Some(3.5)), "3.5");
        assert_eq!(number_text(Some(0.)), "0");
        assert_eq!(number_text(None), "");
        assert_eq!(number_text(Some(f64::NAN)), "");
    }

    #[test]
    fn triggered_validation_updates_only_the_matching_field() {
        let state = FormState::new();
        state.borrow_mut().set_model(BTreeMap::from([
            ("name".into(), "".into()),
            ("email".into(), "".into()),
        ]));
        state.borrow_mut().set_rules([
            FormRule::new("name")
                .required(true)
                .trigger(FormValidateTrigger::Change),
            FormRule::new("email")
                .required(true)
                .trigger(FormValidateTrigger::Blur),
        ]);
        state.borrow_mut().validate_with_locale(
            Some(&"name".into()),
            Locale::default(),
            Some(FormValidateTrigger::Change),
        );
        assert!(state.borrow().error(&"name".into()).is_some());
        state.borrow_mut().validate_with_locale(
            Some(&"email".into()),
            Locale::default(),
            Some(FormValidateTrigger::Blur),
        );
        assert!(state.borrow().error(&"name".into()).is_some());
        assert!(state.borrow().error(&"email".into()).is_some());
        state.borrow_mut().set_field("name", "valid");
        state.borrow_mut().validate_with_locale(
            Some(&"name".into()),
            Locale::default(),
            Some(FormValidateTrigger::Change),
        );
        assert!(state.borrow().error(&"name".into()).is_none());
        assert!(state.borrow().error(&"email".into()).is_some());
    }

    #[test]
    fn reset_restores_initial_model_and_clears_errors() {
        let state = FormState::new();
        state
            .borrow_mut()
            .set_model(BTreeMap::from([("name".into(), "initial".into())]));
        state
            .borrow_mut()
            .set_rules([FormRule::new("name").required(true)]);
        state.borrow_mut().set_field("name", "");
        assert_eq!(
            state
                .borrow_mut()
                .validate_with_locale(None, Locale::default(), None)
                .len(),
            1
        );
        state.borrow_mut().reset();
        assert_eq!(
            state.borrow().field(&"name".into()),
            Some(&"initial".into())
        );
        assert!(state.borrow().errors.is_empty());
    }

    #[test]
    fn numeric_range_rules_compare_values_not_lengths() {
        let mut form = FormState::default();
        form.set_rules([FormRule::new("age").min(18).max(120).numeric(true)]);
        let validate = |form: &mut FormState, value: &str| {
            form.set_field("age", value);
            form.validate_with_locale(None, Locale::default(), None)
        };
        // 25 is two characters but a valid age; 17 and 200 are out of range.
        assert!(validate(&mut form, "25").is_empty());
        assert_eq!(validate(&mut form, "17").len(), 1);
        assert_eq!(validate(&mut form, "200").len(), 1);
        // Fractional values compare numerically too.
        assert_eq!(validate(&mut form, "17.5").len(), 1);
        assert!(validate(&mut form, "18.5").is_empty());
        // Empty and non-numeric text leave the range to required/validator.
        assert!(validate(&mut form, "").is_empty());
        assert!(validate(&mut form, "abc").is_empty());
        form.set_rules([FormRule::new("age").required(true).min(18).numeric(true)]);
        assert_eq!(validate(&mut form, "").len(), 1);
    }

    #[test]
    fn length_rules_keep_their_semantics() {
        let mut form = FormState::default();
        form.set_rules([FormRule::new("name").min(2).max(4)]);
        let validate = |form: &mut FormState, value: &str| {
            form.set_field("name", value);
            form.validate_with_locale(None, Locale::default(), None)
        };
        assert!(validate(&mut form, "abc").is_empty());
        assert_eq!(validate(&mut form, "a").len(), 1);
        assert_eq!(validate(&mut form, "abcde").len(), 1);
    }

    #[test]
    fn the_first_failing_rule_keeps_the_displayed_message() {
        let mut form = FormState::default();
        form.set_rules([
            FormRule::new("name").min(2).message("too short"),
            FormRule::new("name")
                .validator(|_| Err("rejected".into()))
                .message("rejected"),
        ]);
        form.set_field("name", "a");
        let errors = form.validate_with_locale(None, Locale::default(), None);
        // Both rules fail; the returned list keeps both, but the field shows
        // the first one.
        assert_eq!(errors.len(), 2);
        assert_eq!(
            form.error(&"name".into()).map(SharedString::as_ref),
            Some("too short")
        );
    }
}

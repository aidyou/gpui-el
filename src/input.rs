//! Element Plus Input and Textarea.
//!
//! Follows `input.md`, `components/input/src/input.vue`, and Theme Chalk
//! `input.scss`: three outer heights (40/32/24 px) with horizontal padding
//! 16/12/8 px, a placeholder, prefix and suffix slots, a clear button, a
//! password mask with a reveal toggle, and a character count against
//! `maxlength`. The single-line field and the multi-line textarea share native
//! caret movement, selection, word operations, clipboard shortcuts, and IME
//! composition: the field draws its own caret and selection highlight, maps
//! clicks to text positions, and implements GPUI's `InputHandler` so platform
//! IMEs can compose into it.
//!
//! Native differences: `password` replaces `type="password"`, and `textarea`
//! replaces `type="textarea"`; there are no `formatter`/`parser` props, and no
//! `change` on Enter — upstream emits `change` on blur and on clear, and so
//! does this. Editing keys follow the platform: Command on macOS and Control
//! elsewhere for select all, cut, copy, paste, and undo/redo, with Option
//! (macOS) or Control word motion; consecutive typing or deleting forms one
//! undo group. Textareas grow and shrink with their content through
//! `autosize`/`autosize_rows`, so no CSS resize handle is needed. The caret
//! blinks while a focused field is editable. Drag selection tracks the pointer,
//! and dragging past a textarea edge scrolls it while keeping the selection
//! growing. The clear button reveals on field focus or by hovering the button
//! itself rather than anywhere in the field. The radius defaults to the
//! requested native 8 px profile rather than upstream's 4 px;
//! [`InputRadius`] exposes 0/4/8/12 px and a capsule shape.
//!
//! Accessibility: the field exposes `TextInput`, `MultilineTextInput`, or
//! `PasswordInput`, its name, value (not for password fields), and
//! placeholder. This GPUI version has no accesskit read-only or disabled
//! state; disabled fields leave the focus/tab order, and read-only fields stay
//! focusable and selectable.

use std::{
    cell::{Cell, RefCell},
    ops::Range,
    rc::Rc,
    sync::Arc,
};

use unicode_segmentation::UnicodeSegmentation;

use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Element, ElementId, FocusHandle, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent,
    MouseMoveEvent, Pixels, RenderOnce, ScrollHandle, SharedString, StyleRefinement, Styled,
    Subscription, TextLayout, UnderlineStyle, Window, div, point, prelude::*, px, rgb,
};

use crate::{Theme, el_component_icon, motion, tokens};

/// Outer height, font size, and padding, from `$input-height`,
/// `$input-font-size`, and `$input-padding-horizontal`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InputSize {
    Large,
    #[default]
    Default,
    Small,
}

impl InputSize {
    pub(crate) fn height(self) -> f32 {
        match self {
            InputSize::Large => 40.,
            InputSize::Default => 32.,
            InputSize::Small => 24.,
        }
    }

    pub(crate) fn font_size(self) -> f32 {
        match self {
            InputSize::Small => 12.,
            InputSize::Large | InputSize::Default => 14.,
        }
    }

    pub(crate) fn padding(self) -> f32 {
        match self {
            InputSize::Large => 16.,
            InputSize::Default => 12.,
            InputSize::Small => 8.,
        }
    }
}

/// The field's corner profile. This is a native extension requested for the
/// gallery: upstream Input uses a fixed 4 px radius, while `Default` resolves
/// from the active theme's control (or small-control) radius.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InputRadius {
    Off,
    Small,
    #[default]
    Default,
    Large,
    Round,
}

impl InputRadius {
    /// Lets composite controls inherit the host radius while preserving their
    /// existing fallback when the host has not configured that size.
    pub(crate) fn themed_or(_theme: &Theme, _size: InputSize, _fallback: Self) -> Self {
        Self::Default
    }

    fn themed_pixels(self, theme: &Theme, size: InputSize, height: f32) -> f32 {
        if self == Self::Default {
            let radii = theme.radii();
            return if size == InputSize::Small {
                radii.small_control
            } else {
                radii.control
            };
        }
        self.pixels_for(size, height)
    }

    fn pixels(self, height: f32) -> f32 {
        match self {
            InputRadius::Off => 0.,
            InputRadius::Small => 4.,
            InputRadius::Default => 8.,
            InputRadius::Large => 12.,
            InputRadius::Round => tokens::radius::capsule(height, height),
        }
    }

    fn pixels_for(self, size: InputSize, height: f32) -> f32 {
        if self == InputRadius::Default && size == InputSize::Small {
            InputRadius::Small.pixels(height)
        } else {
            self.pixels(height)
        }
    }
}

/// Per-render props and handlers, kept where the focus and blur subscriptions
/// can reach them; those subscriptions outlive any single render.
#[derive(Clone)]
struct InputProps {
    value: SharedString,
    maxlength: Option<usize>,
    readonly: bool,
    disabled: bool,
}

struct InputHandlers {
    oninput: Option<InputHandler>,
    onchange: Option<InputHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
    onclear: Option<InputHandler>,
    onkeydown: Option<InputKeyHandler>,
    onmousedown: Option<InputMouseDownHandler>,
    onpaste: Option<PasteHandler>,
    oncompositionstart: Option<FocusHandler>,
    oncompositionupdate: Option<InputHandler>,
    oncompositionend: Option<InputHandler>,
}

/// Caret, selection, composition, and measured text, keyed per field. The
/// caret and anchor are UTF-8 byte offsets into the value; the anchor is where
/// a selection started, so the two together describe both a bare caret and a
/// drag selection.
pub struct InputState {
    focus: FocusHandle,
    caret: usize,
    anchor: usize,
    /// Placeholder used when the element does not supply one. Hosts that keep
    /// the state themselves can update it when the interface language changes.
    placeholder: SharedString,
    /// The IME composing range, UTF-8 bytes.
    marked: Option<Range<usize>>,
    /// Shared with the text child, which fills it in at paint; the caret and
    /// hit testing read it afterwards. A `RefCell` because the render swaps it
    /// without notifying — the swap is not a state change the view needs to
    /// hear about.
    layout: RefCell<TextLayout>,
    /// Last caret rectangle reported to the platform for IME positioning.
    ime_bounds: RefCell<Option<gpui::Bounds<Pixels>>>,
    password_visible: bool,
    autofocused: bool,
    /// Textarea scrolling, kept with the field so caret visibility can be
    /// maintained without making callers own another handle.
    scroll: ScrollHandle,
    /// The text area's bounds, for drag-selection auto-scroll.
    text_bounds: RefCell<Option<Bounds<Pixels>>>,
    /// Last caret/selection/value snapshot that requested a reveal. Wheel and
    /// scrollbar scrolling leave it unchanged, so they are not undone by the
    /// next paint.
    last_reveal: Cell<Option<(usize, usize, usize)>>,
    textarea_visual_rows: Cell<usize>,
    caret_blink_key: Cell<Option<(usize, usize, u64)>>,
    caret_blink_visible: Cell<bool>,
    caret_blink_task: RefCell<Option<gpui::Task<()>>>,
    history: RefCell<InputHistory>,
    /// True while an IME composition already recorded its own undo snapshot.
    composition_history: bool,
    suggestion_policy: Cell<SuggestionPolicy>,
    suggestion_revision: Cell<u64>,
    props: Rc<RefCell<InputProps>>,
    handlers: Rc<RefCell<Option<Rc<InputHandlers>>>>,
    _subscriptions: Vec<Subscription>,
}

impl InputState {
    pub fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let state = cx.entity();
        let props = Rc::new(RefCell::new(InputProps {
            value: "".into(),
            maxlength: None,
            readonly: false,
            disabled: false,
        }));
        let handlers: Rc<RefCell<Option<Rc<InputHandlers>>>> = Rc::new(RefCell::new(None));
        let mut subscriptions = Vec::new();
        // Focus and blur drive the border color, the caret, and upstream's
        // `change`-on-blur. Element listeners cannot see these transitions, so
        // the field subscribes at the window level and keeps the subscriptions
        // in its state.
        let focus_in = {
            let state = state.clone();
            let handlers = handlers.clone();
            window.on_focus_in(&focus, cx, move |window, cx| {
                if let Some(onfocus) = handlers
                    .borrow()
                    .as_ref()
                    .and_then(|handlers| handlers.onfocus.as_ref())
                {
                    onfocus(window, cx);
                }
                state.update(cx, |_, cx| cx.notify());
            })
        };
        let focus_out = {
            let state = state.clone();
            let handlers = handlers.clone();
            let props = props.clone();
            window.on_focus_out(&focus, cx, move |_event, window, cx| {
                let handlers = handlers.borrow().as_ref().cloned();
                if let Some(handlers) = handlers {
                    if let Some(onblur) = &handlers.onblur {
                        onblur(window, cx);
                    }
                    // Upstream emits `change` when the field blurs.
                    if let Some(onchange) = &handlers.onchange {
                        onchange(props.borrow().value.clone(), window, cx);
                    }
                }
                state.update(cx, |state, cx| {
                    state.clear_ime_bounds();
                    state.caret_blink_key.set(None);
                    state.caret_blink_visible.set(true);
                    state.caret_blink_task.borrow_mut().take();
                    cx.notify();
                });
            })
        };
        subscriptions.push(focus_in);
        subscriptions.push(focus_out);
        Self {
            focus,
            caret: 0,
            anchor: 0,
            placeholder: SharedString::default(),
            marked: None,
            layout: RefCell::new(TextLayout::default()),
            ime_bounds: RefCell::new(None),
            password_visible: false,
            autofocused: false,
            scroll: ScrollHandle::new(),
            text_bounds: RefCell::new(None),
            last_reveal: Cell::new(None),
            textarea_visual_rows: Cell::new(1),
            caret_blink_key: Cell::new(None),
            caret_blink_visible: Cell::new(true),
            caret_blink_task: RefCell::new(None),
            history: RefCell::new(InputHistory::default()),
            composition_history: false,
            suggestion_policy: Cell::default(),
            suggestion_revision: Cell::default(),
            props,
            handlers,
            _subscriptions: subscriptions,
        }
    }

    /// The current text, for hosts that drive the field through this state.
    pub fn value(&self) -> SharedString {
        self.props.borrow().value.clone()
    }

    /// Seeds the fallback placeholder at construction time.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The ordered byte selection.
    pub fn selected_range(&self) -> Range<usize> {
        self.selection()
    }

    /// The caret's byte offset.
    pub fn cursor(&self) -> usize {
        self.caret
    }

    /// Focuses the field, matching the host-facing API of the previous input.
    pub fn focus(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        self.focus.focus(window, cx);
    }

    /// Replaces a UTF-16 range, or the current selection when `range` is
    /// `None`, used by completion and path-picker inserts. The value changes
    /// immediately; `oninput` runs after the enclosing entity update ends.
    pub fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let value = self.props.borrow().value.clone();
        let range = range_utf16
            .map(|range| utf16_to_utf8(&value, range.start)..utf16_to_utf8(&value, range.end))
            .unwrap_or_else(|| self.selection());
        self.replace_from_host(range, text, window, cx);
    }

    /// Replaces the text and places the caret after it.
    pub fn set_value(
        &mut self,
        value: impl Into<SharedString>,
        _window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let value = value.into();
        self.props.borrow_mut().value = value.clone();
        self.caret = value.len();
        self.anchor = self.caret;
        self.marked = None;
        self.invalidate_suggestions();
        cx.notify();
    }

    /// The focus handle a host can target when switching drafts or sessions.
    pub fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }

    /// Updates the fallback placeholder used by [`Input::state`].
    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        _window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.placeholder = placeholder.into();
        cx.notify();
    }

    /// Inserts text at the selection, used by hosts for shortcuts such as Tab
    /// indentation. Like [`Self::replace_text_in_range`], it defers `oninput`.
    pub fn insert_text(&mut self, text: &str, window: &mut Window, cx: &mut gpui::Context<Self>) {
        self.replace_from_host(self.selection(), text, window, cx);
    }

    fn replace_from_host(
        &mut self,
        range: Range<usize>,
        text: &str,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        if let Some(edit) = edit_range(self, range, text, edit_kind(text), true, cx) {
            // A host callback or native text service may read the input entity.
            window.defer(cx, move |window, cx| edit.report(window, cx));
        }
    }

    /// Whether an IME composition currently owns the field.
    pub fn is_composing(&self) -> bool {
        self.marked.is_some()
    }

    fn invalidate_suggestions(&self) {
        self.suggestion_revision
            .set(self.suggestion_revision.get().wrapping_add(1));
    }

    /// The selected range, ordered low to high.
    fn selection(&self) -> Range<usize> {
        self.caret.min(self.anchor)..self.caret.max(self.anchor)
    }

    /// Records the caret rectangle and reports whether the platform needs a
    /// fresh IME anchor. Repeated paints of an unchanged caret stay silent.
    fn update_ime_bounds(&self, bounds: gpui::Bounds<Pixels>) -> bool {
        self.ime_bounds.replace(Some(bounds)) != Some(bounds)
    }

    fn clear_ime_bounds(&self) {
        self.ime_bounds.borrow_mut().take();
    }
}

/// An Element Plus input field.
type InputHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type InputKeyHandler = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App) -> bool>;
type PasteHandler = Rc<dyn Fn(&ClipboardItem, &mut Window, &mut App) -> bool>;
type InputMouseDownHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App) -> bool>;
type FocusHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type TextSuggestions = Rc<dyn Fn(&str, crate::Locale) -> Vec<SharedString>>;

#[derive(Clone, Copy, Default, PartialEq)]
struct SuggestionPolicy {
    enabled: bool,
    multiline: bool,
}

/// An Element Plus input field.
#[derive(IntoElement)]
#[must_use]
pub struct Input {
    scrollbar_always: bool,
    id: Option<ElementId>,
    /// Host-owned editing state. Without it the field keeps its state keyed by
    /// the element id.
    state: Option<gpui::Entity<InputState>>,
    style: StyleRefinement,
    value: SharedString,
    placeholder: SharedString,
    size: InputSize,
    radius: InputRadius,
    active_border_color: Option<gpui::Rgba>,
    outline: bool,
    borderless: bool,
    text_color: Option<gpui::Rgba>,
    textarea: bool,
    rows: usize,
    /// `(min, max)` textarea rows; `max == 0` means no upper bound.
    autosize: Option<(usize, usize)>,
    disabled: bool,
    readonly: bool,
    clearable: bool,
    password: bool,
    show_password: bool,
    maxlength: Option<usize>,
    show_word_limit: bool,
    /// Optional textarea overlay scrollbar thumb color.
    scrollbar_color: Option<Hsla>,
    /// Optional textarea scrollbar track color. Its hover state adds 0.05
    /// alpha, matching the default 0.05 → 0.1 track.
    scrollbar_track_color: Option<Hsla>,
    autofocus: bool,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
    padding_x: Option<(f32, f32)>,
    text_alignment: Option<gpui::TextAlign>,
    accessibility_label: Option<SharedString>,
    combo_expanded: Option<bool>,
    text_suggestions: Option<TextSuggestions>,
    oninput: Option<InputHandler>,
    onchange: Option<InputHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
    onclear: Option<InputHandler>,
    onkeydown: Option<InputKeyHandler>,
    onmousedown: Option<InputMouseDownHandler>,
    onpaste: Option<PasteHandler>,
    oncompositionstart: Option<FocusHandler>,
    oncompositionupdate: Option<InputHandler>,
    oncompositionend: Option<InputHandler>,
}

/// Creates an input field, mirroring the other `el_*` constructors.
#[track_caller]
pub fn el_input() -> Input {
    Input::new()
}

/// Lets a host refine the field frame without replacing its Element Plus
/// colors, border, focus ring, or editing behavior.
impl Styled for Input {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Default for Input {
    fn default() -> Self {
        Self {
            scrollbar_always: false,
            id: None,
            state: None,
            style: StyleRefinement::default(),
            value: "".into(),
            placeholder: "".into(),
            size: InputSize::Default,
            radius: InputRadius::Default,
            active_border_color: None,
            outline: false,
            borderless: false,
            text_color: None,
            textarea: false,
            rows: 2,
            autosize: None,
            disabled: false,
            readonly: false,
            clearable: false,
            password: false,
            show_password: false,
            maxlength: None,
            show_word_limit: false,
            scrollbar_color: None,
            scrollbar_track_color: None,
            autofocus: false,
            prefix: None,
            suffix: None,
            padding_x: None,
            text_alignment: None,
            accessibility_label: None,
            combo_expanded: None,
            text_suggestions: None,
            oninput: None,
            onchange: None,
            onfocus: None,
            onblur: None,
            onclear: None,
            onkeydown: None,
            onmousedown: None,
            onpaste: None,
            oncompositionstart: None,
            oncompositionupdate: None,
            oncompositionend: None,
        }
    }
}

impl Input {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    /// Creates an empty field.
    #[track_caller]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets a stable element key; required when several fields share a call
    /// site, since caret, selection, and focus state are keyed by it.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Uses host-owned editing state, like `v-model` plus a component ref.
    /// The field reads and writes [`InputState`] instead of keeping its own
    /// keyed state, so callers can read, replace, and focus the value.
    pub fn state(mut self, state: &gpui::Entity<InputState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// Supplies spelling or replacement suggestions for the selected text or
    /// word at the caret when the edit menu opens. The callback runs on the UI
    /// thread and must return promptly (use cached results for slow lookups).
    /// It receives only the applicable text and locale, never password or IME
    /// composition text. Choosing a suggestion is a normal undoable edit.
    pub fn text_suggestions(
        mut self,
        provider: impl Fn(&str, crate::Locale) -> Vec<SharedString> + 'static,
    ) -> Self {
        self.text_suggestions = Some(Rc::new(provider));
        self
    }

    /// Sets the controlled value.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Sets the placeholder shown while the value is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }
    pub fn large(self) -> Self {
        self.size(InputSize::Large)
    }
    pub fn small(self) -> Self {
        self.size(InputSize::Small)
    }

    /// Sets the corner profile. The default is the native 8 px `Default`
    /// profile; `Round` uses half the field height for capsule ends.
    pub fn radius(mut self, radius: InputRadius) -> Self {
        self.radius = radius;
        self
    }
    pub fn radius_off(self) -> Self {
        self.radius(InputRadius::Off)
    }
    pub fn radius_small(self) -> Self {
        self.radius(InputRadius::Small)
    }
    pub fn radius_large(self) -> Self {
        self.radius(InputRadius::Large)
    }
    pub fn round(self) -> Self {
        self.radius(InputRadius::Round)
    }

    /// Sets the focused border color; primary by default.
    pub fn active_color(mut self, color: impl Into<gpui::Hsla>) -> Self {
        self.active_border_color = Some(color.into().to_rgb());
        self
    }

    /// Shows a 2 px focus ring outside the field; off by default, matching
    /// upstream's `outline: none`.
    pub fn outline(mut self, outline: bool) -> Self {
        self.outline = outline;
        self
    }

    /// Drops the field's own border, background, and hover ring so several
    /// inputs can share one surrounding container, like the start and end
    /// fields of a range picker.
    pub fn borderless(mut self, borderless: bool) -> Self {
        self.borderless = borderless;
        self
    }

    /// Sets the normal text and caret color; the theme's regular text color by
    /// default. Disabled fields keep the disabled text token.
    pub fn text_color(mut self, color: gpui::Rgba) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Switches to a multi-line textarea, like `type="textarea"`.
    pub fn textarea(mut self, textarea: bool) -> Self {
        self.textarea = textarea;
        self
    }

    /// Sets the textarea's visible row count, 2 by default. Single-line fields
    /// ignore it.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    /// Grows and shrinks a textarea with its content, starting at one row.
    pub fn autosize(mut self) -> Self {
        self.autosize = Some((1, 0));
        self
    }

    /// Grows and shrinks a textarea between `min` and `max` rows. `max == 0`
    /// removes the upper bound.
    pub fn autosize_rows(mut self, min: usize, max: usize) -> Self {
        self.autosize = Some((min.max(1), max));
        self
    }

    /// Makes the field read-only, like upstream's `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Lets the caret and selection move without editing, like upstream's
    /// `readonly`.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Adds a clear button that empties the field, like `clearable`.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Masks the value, like `type="password"`.
    pub fn password(mut self, password: bool) -> Self {
        self.password = password;
        self
    }

    /// Adds a reveal toggle to a masked field, like `show-password`.
    pub fn show_password(mut self, show_password: bool) -> Self {
        self.show_password = show_password;
        self
    }

    /// Sets the character limit; typing stops there, like `maxlength`.
    pub fn maxlength(mut self, maxlength: usize) -> Self {
        self.maxlength = Some(maxlength);
        self
    }

    /// Shows a `length / maxlength` count, like `show-word-limit`.
    pub fn show_word_limit(mut self, show_word_limit: bool) -> Self {
        self.show_word_limit = show_word_limit;
        self
    }

    /// Overrides the textarea overlay scrollbar thumb color.
    ///
    /// Defaults to `#666666` in light themes and `#999999` in dark themes.
    pub fn scrollbar_color(mut self, color: impl Into<Hsla>) -> Self {
        self.scrollbar_color = Some(color.into());
        self
    }

    /// Overrides the textarea scrollbar track color.
    ///
    /// Defaults to the thumb color at 0.05 alpha, rising to 0.1 while the
    /// scrollbar strip is hovered. A custom color gets the same +0.05 alpha
    /// hover step.
    pub fn scrollbar_track_color(mut self, color: impl Into<Hsla>) -> Self {
        self.scrollbar_track_color = Some(color.into());
        self
    }

    /// Focuses the field on its first render, like upstream `autofocus`.
    pub fn autofocus(mut self, autofocus: bool) -> Self {
        self.autofocus = autofocus;
        self
    }

    /// Sets the leading slot, like `prefix`.
    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix = Some(prefix.into_any_element());
        self
    }

    /// Sets the trailing slot, like `suffix`.
    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }

    pub(crate) fn horizontal_padding(mut self, left: f32, right: f32) -> Self {
        self.padding_x = Some((left.max(0.), right.max(0.)));
        self
    }

    pub(crate) fn text_alignment(mut self, alignment: gpui::TextAlign) -> Self {
        self.text_alignment = Some(alignment);
        self
    }

    pub(crate) fn combo_expanded(mut self, expanded: bool) -> Self {
        self.combo_expanded = Some(expanded);
        self
    }

    /// Sets the accessible name when the field's label is drawn by its host.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub(crate) fn aria_label(self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label(label)
    }

    pub(crate) fn on_key_down_filter(
        mut self,
        handler: impl Fn(&KeyDownEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.onkeydown = Some(Rc::new(handler));
        self
    }

    /// Intercepts editing keys before the field's built-in handling. Return
    /// `true` when the key was consumed, for example to submit on Enter.
    pub fn onkeydown(
        mut self,
        handler: impl Fn(&KeyDownEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.onkeydown = Some(Rc::new(handler));
        self
    }

    /// Intercepts a paste before the field inserts text. Return `true` when
    /// the host handled the clipboard itself, such as an image attachment.
    pub fn on_paste(
        mut self,
        handler: impl Fn(&ClipboardItem, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.onpaste = Some(Rc::new(handler));
        self
    }

    /// Intercepts a press before the field takes focus. Return `true` to
    /// consume the press, for example to arm an external capture mode.
    pub fn onmousedown(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.onmousedown = Some(Rc::new(handler));
        self
    }

    /// Reports the value on every keystroke and composition step, like
    /// upstream's `input` event.
    #[track_caller]
    pub fn oninput(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.oninput = Some(Rc::new(handler));
        self.ensure_id();
        self
    }

    /// Reports the committed value when the field blurs or is cleared, like
    /// upstream's `change` event.
    #[track_caller]
    pub fn onchange(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onchange = Some(Rc::new(handler));
        self.ensure_id();
        self
    }

    /// Reports that the field gained focus, like upstream's `focus` event.
    #[track_caller]
    pub fn onfocus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onfocus = Some(Rc::new(handler));
        self.ensure_id();
        self
    }

    /// Reports that the field lost focus, like upstream's `blur` event.
    #[track_caller]
    pub fn onblur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onblur = Some(Rc::new(handler));
        self.ensure_id();
        self
    }

    /// Reports the cleared value when the clear button is pressed, like
    /// upstream's `clear` event.
    #[track_caller]
    pub fn onclear(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onclear = Some(Rc::new(handler));
        self.ensure_id();
        self
    }

    /// Reports the start of an IME composition, like upstream's
    /// `compositionstart` event.
    #[track_caller]
    pub fn oncompositionstart(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.oncompositionstart = Some(Rc::new(handler));
        self.ensure_id();
        self
    }

    /// Reports each IME preedit update with the composing text, like
    /// upstream's `compositionupdate` event. `oninput` stays silent until the
    /// composition commits.
    #[track_caller]
    pub fn oncompositionupdate(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.oncompositionupdate = Some(Rc::new(handler));
        self.ensure_id();
        self
    }

    /// Reports the end of an IME composition with its final composing text,
    /// like upstream's `compositionend` event. The committed value follows
    /// through `oninput`.
    #[track_caller]
    pub fn oncompositionend(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.oncompositionend = Some(Rc::new(handler));
        self.ensure_id();
        self
    }

    #[track_caller]
    fn ensure_id(&mut self) {
        if self.id.is_none() {
            self.id = Some(ElementId::CodeLocation(*std::panic::Location::caller()));
        }
    }
}

/// Converts a UTF-16 offset (the IME contract's unit) to a UTF-8 byte offset.
fn utf16_to_utf8(text: &str, offset_utf16: usize) -> usize {
    let mut utf16 = 0usize;
    for (byte, char) in text.char_indices() {
        if utf16 >= offset_utf16 {
            return byte;
        }
        utf16 += char.len_utf16();
    }
    text.len()
}

/// Converts a UTF-8 byte offset to a UTF-16 offset.
fn utf8_to_utf16(text: &str, offset_utf8: usize) -> usize {
    let mut utf16 = 0usize;
    for (byte, char) in text.char_indices() {
        if byte >= offset_utf8 {
            break;
        }
        utf16 += char.len_utf16();
    }
    utf16
}

/// The character boundary one step from the index in the given direction.
/// `floor` and `ceil` alone would return the index itself when it already sits
/// on a boundary, so the step goes past it first.
fn char_boundary(text: &str, index: usize, forward: bool) -> usize {
    if forward {
        text.ceil_char_boundary((index + 1).min(text.len()))
    } else {
        text.floor_char_boundary(index.saturating_sub(1))
    }
}

/// The next word boundary in the given direction, like a native field's
/// Ctrl+Arrow movement. Forward skips the run of the character class under the
/// caret and any whitespace behind it; backward skips the whitespace and then
/// the class run behind that, so both land on a word edge. Punctuation is its
/// own class, as native editors treat it.
fn word_boundary(text: &str, index: usize, forward: bool) -> usize {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut position = chars
        .iter()
        .position(|(byte, _)| *byte >= index)
        .unwrap_or(chars.len());
    let class_of = |char: char| {
        if char.is_alphanumeric() {
            WordClass::Word
        } else if char.is_whitespace() {
            WordClass::Space
        } else {
            WordClass::Punct
        }
    };
    let predicate = |class: WordClass| match class {
        WordClass::Word => |char: char| char.is_alphanumeric(),
        WordClass::Space => |char: char| char.is_whitespace(),
        WordClass::Punct => |char: char| !char.is_alphanumeric() && !char.is_whitespace(),
    };
    if forward {
        let class = chars
            .get(position)
            .map(|(_, char)| class_of(*char))
            .unwrap_or(WordClass::Space);
        let matches = predicate(class);
        while chars.get(position).is_some_and(|(_, char)| matches(*char)) {
            position += 1;
        }
        while chars
            .get(position)
            .is_some_and(|(_, char)| char.is_whitespace())
        {
            position += 1;
        }
    } else {
        // `wrapping_sub` makes position 0 read as "no character behind".
        let behind = |position: usize| chars.get(position.wrapping_sub(1));
        while behind(position).is_some_and(|(_, char)| char.is_whitespace()) {
            position -= 1;
        }
        if let Some((_, char)) = behind(position) {
            let matches = predicate(class_of(*char));
            while behind(position).is_some_and(|(_, previous)| matches(*previous)) {
                position -= 1;
            }
        }
    }
    chars
        .get(position)
        .map(|(byte, _)| *byte)
        .unwrap_or(text.len())
}

#[derive(Clone, Copy, PartialEq)]
enum WordClass {
    Word,
    Space,
    Punct,
}

/// The text drawn in the field: the value, or its bullet mask.
fn display_text(value: &SharedString, password: bool, visible: bool) -> SharedString {
    if password && !visible {
        SharedString::from("•".repeat(value.chars().count()))
    } else {
        value.clone()
    }
}

/// Read-only fields keep focus and selection, but never paint an editing
/// caret. Disabled fields cannot receive it either.
fn caret_visible(focused: bool, disabled: bool, readonly: bool) -> bool {
    focused && !disabled && !readonly
}

/// Maps a byte offset in the displayed text back to one in the value; the mask
/// keeps the value's character count but not its byte count, so the conversion
/// goes through characters.
fn display_byte_to_value(value: &str, display: &str, byte: usize) -> usize {
    if display.len() == value.len() {
        return byte.min(value.len());
    }
    let characters = display[..byte.min(display.len())].chars().count();
    value
        .char_indices()
        .nth(characters)
        .map(|(byte, _)| byte)
        .unwrap_or(value.len())
}

/// Maps a value byte offset to the same place in the displayed text.
fn value_byte_to_display(value: &str, display: &str, byte: usize) -> usize {
    if display.len() == value.len() {
        return byte.min(display.len());
    }
    let characters = value[..byte.min(value.len())].chars().count();
    display
        .char_indices()
        .nth(characters)
        .map(|(byte, _)| byte)
        .unwrap_or(display.len())
}

/// Reports the new value for an edit, blocked when the field is disabled or
/// read-only. `maxlength` prevents growth by character: an edit that
/// overruns the limit keeps the characters that fit (a paste never loses the
/// whole field), while an already overlong controlled value can still be
/// shortened or replaced at the same length.
fn clamped_edit(props: &InputProps, new_value: &str) -> Option<SharedString> {
    if props.disabled || props.readonly {
        return None;
    }
    let Some(maxlength) = props.maxlength else {
        return Some(SharedString::from(new_value));
    };
    let current_length = props.value.chars().count();
    let new_length = new_value.chars().count();
    if new_length <= maxlength || new_length <= current_length {
        return Some(SharedString::from(new_value));
    }
    // A paste or IME commit overrunning the limit keeps the characters that
    // fit instead of losing the whole edit, matching the web attribute.
    // Character boundaries are respected, so a surrogate pair is never split.
    let truncated = new_value.chars().take(maxlength).collect::<String>();
    Some(SharedString::from(truncated))
}

/// One restore point for undo. The marked range is kept so a cancelled
/// composition can be restored with its preedit selection intact.
#[derive(Clone)]
struct InputSnapshot {
    value: SharedString,
    caret: usize,
    anchor: usize,
    marked: Option<Range<usize>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EditKind {
    /// Printable input, coalesced while the caret keeps advancing.
    Typing,
    /// Backspace/delete, coalesced the same way.
    Deleting,
    /// Paste, cut, clear, IME commit: its own group.
    Other,
}

const HISTORY_LIMIT: usize = 200;
/// Consecutive typing or deleting within this many seconds forms one group.
const HISTORY_GROUP_SECONDS: f64 = 0.7;

#[derive(Default)]
struct InputHistory {
    undo: Vec<InputSnapshot>,
    redo: Vec<InputSnapshot>,
    /// Kind, time, and caret after the last edit in the current group.
    last: Option<(EditKind, f64, usize)>,
}

fn snapshot(state: &InputState) -> InputSnapshot {
    InputSnapshot {
        value: state.props.borrow().value.clone(),
        caret: state.caret,
        anchor: state.anchor,
        marked: state.marked.clone(),
    }
}

/// Records the value before an edit unless it continues the current typing or
/// deleting group. Any new edit clears the redo stack.
fn record_edit(state: &gpui::Entity<InputState>, kind: EditKind, cx: &mut App) {
    state.update(cx, |state, _| record_edit_on_state(state, kind));
}

fn record_edit_on_state(state: &InputState, kind: EditKind) {
    let now = motion::elapsed();
    let before = snapshot(state);
    let mut history = state.history.borrow_mut();
    history.redo.clear();
    let grouped = matches!(kind, EditKind::Typing | EditKind::Deleting)
        && before.caret == before.anchor
        && history.last.is_some_and(|(last_kind, at, after)| {
            last_kind == kind && now - at < HISTORY_GROUP_SECONDS && after == before.caret
        });
    let caret_before = before.caret;
    if !grouped {
        history.undo.push(before);
        if history.undo.len() > HISTORY_LIMIT {
            history.undo.remove(0);
        }
    }
    history.last = Some((kind, now, caret_before));
}

/// Records where the edit left the caret, so the next edit can decide whether
/// it continues the same group.
fn note_edit(state: &InputState, kind: EditKind, caret: usize) {
    let mut history = state.history.borrow_mut();
    if history.last.is_some() {
        history.last = Some((kind, motion::elapsed(), caret));
    }
}

/// Undoes or redoes one group, reporting the restored value through `oninput`.
fn apply_history(
    state: &gpui::Entity<InputState>,
    undo: bool,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let props = state.read(cx).props.borrow().clone();
    if props.disabled || props.readonly {
        return false;
    }
    let target = state.update(cx, |state, _| {
        let current = snapshot(state);
        let mut history = state.history.borrow_mut();
        let target = if undo {
            history.undo.pop()
        } else {
            history.redo.pop()
        }?;
        if undo {
            history.redo.push(current);
        } else {
            history.undo.push(current);
        }
        history.last = None;
        Some(target)
    });
    let Some(target) = target else {
        return false;
    };
    let value = target.value.clone();
    let caret = target.caret.min(value.len());
    let anchor = target.anchor.min(value.len());
    let focus = state.read(cx).focus.clone();
    state.update(cx, |state, cx| {
        state.caret = caret;
        state.anchor = anchor;
        state.marked = target.marked;
        state.invalidate_suggestions();
        cx.notify();
    });
    *state.read(cx).props.borrow_mut() = InputProps {
        value: value.clone(),
        ..props
    };
    let handlers = state.read(cx).handlers.borrow().clone();
    if let Some(handlers) = handlers
        && let Some(oninput) = &handlers.oninput
    {
        oninput(value, window, cx);
    }
    window.notify_text_input_changed(&focus);
    window.notify_text_selection_changed(&focus);
    true
}

/// The platform's primary command modifier: Command on macOS, Control
/// elsewhere.
fn primary_modifier(modifiers: &gpui::Modifiers) -> bool {
    #[cfg(target_os = "macos")]
    {
        modifiers.platform
    }
    #[cfg(not(target_os = "macos"))]
    {
        modifiers.control
    }
}

/// The word-motion modifier: Option on macOS, Control elsewhere.
fn word_modifier(modifiers: &gpui::Modifiers) -> bool {
    #[cfg(target_os = "macos")]
    {
        modifiers.alt
    }
    #[cfg(not(target_os = "macos"))]
    {
        modifiers.control
    }
}

/// The conventional redo chord is Shift+Z with the platform primary modifier;
/// Windows and Linux also accept Ctrl+Y.
fn redo_chord(key: &str, modifiers: &gpui::Modifiers) -> bool {
    if cfg!(target_os = "macos") {
        key == "z" && primary_modifier(modifiers) && modifiers.shift
    } else {
        primary_modifier(modifiers) && (modifiers.shift && key == "z" || key == "y")
    }
}

/// Applies an edit: swaps the given range for the text, collapses the caret
/// behind it, tells native text services, and reports the value.
fn replace_range(
    state: &gpui::Entity<InputState>,
    range: Range<usize>,
    text: &str,
    window: &mut Window,
    cx: &mut App,
) {
    replace_range_in_group(state, range, text, edit_kind(text), true, window, cx);
}

fn edit_kind(text: &str) -> EditKind {
    if text.is_empty() {
        EditKind::Deleting
    } else if text.chars().count() == 1 && !text.chars().any(char::is_control) {
        EditKind::Typing
    } else {
        EditKind::Other
    }
}

/// Edits the value. `record` is false when the caller already recorded the
/// pre-edit state, such as an IME composition that started earlier.
fn replace_range_in_group(
    state: &gpui::Entity<InputState>,
    range: Range<usize>,
    text: &str,
    kind: EditKind,
    record: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let edit = state.update(cx, |state, cx| {
        edit_range(state, range, text, kind, record, cx)
    });
    if let Some(edit) = edit {
        edit.report(window, cx);
    }
}

struct RangeEdit {
    value: SharedString,
    focus: FocusHandle,
    oninput: Option<InputHandler>,
}

impl RangeEdit {
    fn report(self, window: &mut Window, cx: &mut App) {
        if let Some(oninput) = self.oninput {
            oninput(self.value, window, cx);
        }
        window.notify_text_input_changed(&self.focus);
    }
}

fn edit_range(
    state: &mut InputState,
    range: Range<usize>,
    text: &str,
    kind: EditKind,
    record: bool,
    cx: &mut gpui::Context<InputState>,
) -> Option<RangeEdit> {
    let props = state.props.borrow().clone();
    if props.disabled || props.readonly || range.start > range.end {
        return None;
    }
    let value = props.value.as_ref();
    let mut new_value = String::with_capacity(value.len() + text.len());
    new_value.push_str(value.get(..range.start.min(value.len()))?);
    new_value.push_str(text);
    new_value.push_str(value.get(range.end.min(value.len())..)?);
    let new_value = clamped_edit(&props, &new_value)?;
    if record {
        record_edit_on_state(state, kind);
    }
    let caret = (range.start.min(value.len()) + text.len()).min(new_value.len());
    state.caret = caret;
    state.anchor = caret;
    state.marked = None;
    state.invalidate_suggestions();
    note_edit(state, kind, caret);
    state.props.borrow_mut().value = new_value.clone();
    cx.notify();
    Some(RangeEdit {
        value: new_value,
        focus: state.focus.clone(),
        oninput: state
            .handlers
            .borrow()
            .as_ref()
            .and_then(|handlers| handlers.oninput.clone()),
    })
}

/// Moves the caret, optionally extending the selection, and tells native text
/// services.
fn move_caret(
    state: &gpui::Entity<InputState>,
    caret: usize,
    extend: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let focus = state.read(cx).focus.clone();
    state.update(cx, |state, cx| {
        state.caret = caret;
        if !extend {
            state.anchor = caret;
        }
        cx.notify();
    });
    window.notify_text_selection_changed(&focus);
}

/// The byte offset in the value nearest a window position, using the measured
/// text.
fn position_index(
    state: &gpui::Entity<InputState>,
    position: gpui::Point<Pixels>,
    display: &SharedString,
    cx: &App,
) -> usize {
    let state = state.read(cx);
    let value = state.props.borrow().value.clone();
    let byte = state
        .layout
        .borrow()
        .index_for_position(position)
        .unwrap_or_else(|err| err);
    display_byte_to_value(&value, display, byte)
}

/// Sets a selection from a click or drag: the nearest text position to the
/// pointer, extending the selection when asked.
fn click_position(
    state: &gpui::Entity<InputState>,
    position: gpui::Point<Pixels>,
    extend: bool,
    display: &SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    move_caret(
        state,
        position_index(state, position, display, cx),
        extend,
        window,
        cx,
    );
}

/// Returns the first and last byte offsets painted on the visual line at `y`.
fn visual_line_extrema(layout: &TextLayout, text: &str, y: Pixels) -> Option<(usize, usize)> {
    let mut first = None;
    let mut last = None;
    for byte in text
        .char_indices()
        .map(|(byte, _)| byte)
        .chain(std::iter::once(text.len()))
    {
        if let Some(position) = layout.position_for_index(byte)
            && (position.y - y).abs() <= px(0.5)
        {
            first.get_or_insert(byte);
            last = Some(byte);
        }
    }
    first.zip(last)
}

/// Returns the byte offset on the visual line at `y` whose x position is
/// closest to `x`.
fn closest_index_on_line(layout: &TextLayout, text: &str, y: Pixels, x: Pixels) -> Option<usize> {
    let mut best = None;
    let mut best_distance = f32::INFINITY;
    for byte in text
        .char_indices()
        .map(|(byte, _)| byte)
        .chain(std::iter::once(text.len()))
    {
        if let Some(position) = layout.position_for_index(byte)
            && (position.y - y).abs() <= px(0.5)
        {
            let distance = (position.x - x).abs().as_f32();
            if distance < best_distance {
                best_distance = distance;
                best = Some(byte);
            }
        }
    }
    best
}

/// Moves the caret one visual line up or down in a textarea, preserving its
/// horizontal position where the target line has a matching glyph.
fn move_vertical(
    state: &gpui::Entity<InputState>,
    caret: usize,
    down: bool,
    extend: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let layout = state.read(cx).layout.borrow().clone();
    let value = state.read(cx).props.borrow().value.clone();
    let Some(origin) = layout.position_for_index(caret) else {
        return;
    };
    let target_y = if down {
        origin.y + layout.line_height()
    } else {
        origin.y - layout.line_height()
    };
    let target = closest_index_on_line(&layout, &value, target_y, origin.x).unwrap_or(if down {
        value.len()
    } else {
        0
    });
    move_caret(state, target, extend, window, cx);
}

/// Moves the caret to the start or end of the current visual line in a
/// textarea, including wrapped lines.
fn move_line_edge(
    state: &gpui::Entity<InputState>,
    caret: usize,
    end: bool,
    extend: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let layout = state.read(cx).layout.borrow().clone();
    let value = state.read(cx).props.borrow().value.clone();
    let Some(origin) = layout.position_for_index(caret) else {
        return;
    };
    let target = visual_line_extrema(&layout, &value, origin.y)
        .map(|(start, last)| if end { last } else { start })
        .unwrap_or(if end { value.len() } else { 0 });
    move_caret(state, target, extend, window, cx);
}

/// The range an IME call should replace. Linux and Wayland pass `None` for
/// both preedit updates and the final commit, so an existing marked range
/// takes precedence over the caret selection.
fn ime_replacement_range(
    state: &gpui::Entity<InputState>,
    range_utf16: Option<Range<usize>>,
    cx: &App,
) -> Range<usize> {
    if let Some(range_utf16) = range_utf16 {
        let value = state.read(cx).props.borrow().value.clone();
        return utf16_to_utf8(&value, range_utf16.start)..utf16_to_utf8(&value, range_utf16.end);
    }
    let state = state.read(cx);
    state.marked.clone().unwrap_or_else(|| state.selection())
}

/// Ends an IME composition and emits `compositionend` once. `final_text` is
/// supplied by commit calls; unmark-only paths report the marked text.
fn finish_composition(
    state: &gpui::Entity<InputState>,
    final_text: Option<&str>,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let (value, marked) = {
        let state = state.read(cx);
        (state.props.borrow().value.clone(), state.marked.clone())
    };
    let Some(marked) = marked else {
        return false;
    };
    let text = final_text
        .map(SharedString::from)
        .or_else(|| value.get(marked).map(SharedString::from));
    state.update(cx, |state, cx| {
        state.marked = None;
        cx.notify();
    });
    if let Some(text) = text {
        let handlers = state.read(cx).handlers.borrow().clone();
        if let Some(handlers) = handlers
            && let Some(oncompositionend) = &handlers.oncompositionend
        {
            oncompositionend(text, window, cx);
        }
    }
    true
}

/// The GPUI `InputHandler` for a field, so platform IMEs can compose into it.
/// Ranges are UTF-16, per the native text protocol.
struct InputHandlerImpl {
    state: gpui::Entity<InputState>,
}

impl gpui::InputHandler for InputHandlerImpl {
    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        cx: &mut App,
    ) -> Option<gpui::UTF16Selection> {
        let state = self.state.read(cx);
        let value = state.props.borrow().value.clone();
        let range = state.selection();
        Some(gpui::UTF16Selection {
            range: utf8_to_utf16(&value, range.start)..utf8_to_utf16(&value, range.end),
            reversed: state.anchor > state.caret,
        })
    }

    fn marked_text_range(&mut self, _window: &mut Window, cx: &mut App) -> Option<Range<usize>> {
        let state = self.state.read(cx);
        let value = state.props.borrow().value.clone();
        state
            .marked
            .as_ref()
            .map(|range| utf8_to_utf16(&value, range.start)..utf8_to_utf16(&value, range.end))
    }

    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        _adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut App,
    ) -> Option<String> {
        let value = self.state.read(cx).props.borrow().value.clone();
        let start = utf16_to_utf8(&value, range_utf16.start);
        let end = utf16_to_utf8(&value, range_utf16.end);
        value.get(start..end).map(|text| text.to_string())
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Linux and Wayland commit with `None`; replace the marked preedit
        // range rather than inserting after it.
        let range = ime_replacement_range(&self.state, range_utf16, cx);
        let replacement_range = self
            .state
            .read(cx)
            .marked
            .clone()
            .unwrap_or_else(|| range.clone());
        let value = self.state.read(cx).props.borrow().value.clone();
        let before = value.get(..replacement_range.start).unwrap_or_default();
        let after = value.get(replacement_range.end..).unwrap_or_default();
        let inserted_end = replacement_range.start.saturating_add(text.len());
        let committed_len = before.len() + text.len() + after.len();
        let caret = inserted_end.min(committed_len);
        let had_composition_snapshot = self.state.read(cx).composition_history;
        finish_composition(&self.state, Some(text), window, cx);
        replace_range_in_group(
            &self.state,
            replacement_range,
            text,
            EditKind::Other,
            !had_composition_snapshot,
            window,
            cx,
        );
        self.state
            .update(cx, |state, _| state.composition_history = false);
        let focus = self.state.read(cx).focus.clone();
        self.state.update(cx, |state, cx| {
            state.caret = caret;
            state.anchor = caret;
            state.marked = None;
            cx.notify();
        });
        window.notify_text_input_changed(&focus);
        window.notify_text_selection_changed(&focus);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let value = self.state.read(cx).props.borrow().value.clone();
        let had_marked = self.state.read(cx).marked.is_some();
        let range = ime_replacement_range(&self.state, range_utf16, cx);
        let range = self.state.read(cx).marked.clone().unwrap_or(range);
        let props = self.state.read(cx).props.borrow().clone();
        let preedit_start = range.start.min(value.len());
        let preedit_end = range.end.min(value.len());
        let mut new_value = String::with_capacity(value.len() + new_text.len());
        new_value.push_str(&value[..preedit_start]);
        new_value.push_str(new_text);
        new_value.push_str(&value[preedit_end..]);
        let Some(new_value) = clamped_edit(&props, &new_value) else {
            return;
        };
        if !had_marked {
            // One undo group for the whole composition, restored to the value
            // and selection from before the preedit appeared.
            record_edit(&self.state, EditKind::Other, cx);
            self.state
                .update(cx, |state, _| state.composition_history = true);
        }
        let marked_end = (preedit_start + new_text.len()).min(new_value.len());
        let selected = new_selected_range.map(|selected| {
            let start = utf16_to_utf8(
                new_text,
                selected.start.min(new_text.encode_utf16().count()),
            );
            let end = utf16_to_utf8(new_text, selected.end.min(new_text.encode_utf16().count()));
            preedit_start + start..preedit_start + end
        });
        let focus = self.state.read(cx).focus.clone();
        self.state.update(cx, |state, cx| {
            state.marked = (marked_end > preedit_start).then_some(preedit_start..marked_end);
            state.invalidate_suggestions();
            if let Some(selected) = selected {
                state.caret = selected.end.min(marked_end).max(preedit_start);
                state.anchor = selected.start.min(marked_end).max(preedit_start);
            } else {
                state.caret = marked_end;
                state.anchor = marked_end;
            }
            cx.notify();
        });
        *self.state.read(cx).props.borrow_mut() = InputProps {
            value: new_value,
            ..props
        };
        // Upstream suppresses `input` while an IME composition is in progress;
        // the committed value is reported by `unmark_text` or the final
        // `replace_text_in_range` call.
        let handlers = self.state.read(cx).handlers.borrow().clone();
        if let Some(handlers) = handlers {
            if !had_marked && let Some(oncompositionstart) = &handlers.oncompositionstart {
                oncompositionstart(window, cx);
            }
            if let Some(oncompositionupdate) = &handlers.oncompositionupdate {
                oncompositionupdate(SharedString::from(new_text), window, cx);
            }
        }
        window.notify_text_input_changed(&focus);
        window.notify_text_selection_changed(&focus);
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut App) {
        let focus = self.state.read(cx).focus.clone();
        if finish_composition(&self.state, None, window, cx) {
            self.state
                .update(cx, |state, _| state.composition_history = false);
            let value = self.state.read(cx).props.borrow().value.clone();
            let handlers = self.state.read(cx).handlers.borrow().clone();
            if let Some(handlers) = handlers
                && let Some(oninput) = &handlers.oninput
            {
                oninput(value, window, cx);
            }
            window.notify_text_input_changed(&focus);
        }
        window.notify_text_selection_changed(&focus);
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let value = self.state.read(cx).props.borrow().value.clone();
        let start = utf16_to_utf8(&value, range_utf16.start);
        let end = utf16_to_utf8(&value, range_utf16.end);
        let focus = self.state.read(cx).focus.clone();
        self.state.update(cx, |state, cx| {
            state.anchor = start;
            state.caret = end;
            state.invalidate_suggestions();
            cx.notify();
        });
        window.notify_text_selection_changed(&focus);
    }

    fn prefers_ime_for_printable_keys(&mut self, _window: &mut Window, cx: &mut App) -> bool {
        let state = self.state.read(cx);
        let props = state.props.borrow();
        !props.disabled && !props.readonly
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        _window: &mut Window,
        cx: &mut App,
    ) -> Option<gpui::Bounds<Pixels>> {
        let state = self.state.read(cx);
        let value = state.props.borrow().value.clone();
        let start = utf16_to_utf8(&value, range_utf16.start);
        let end = utf16_to_utf8(&value, range_utf16.end);
        let layout = state.layout.borrow().clone();
        let start_point = layout.position_for_index(start)?;
        let end_point = layout.position_for_index(end)?;
        Some(gpui::Bounds::new(
            start_point,
            gpui::size(
                (end_point.x - start_point.x).max(px(1.)),
                layout.line_height(),
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _window: &mut Window,
        cx: &mut App,
    ) -> Option<usize> {
        let state = self.state.read(cx);
        let value = state.props.borrow().value.clone();
        let byte = state
            .layout
            .borrow()
            .index_for_position(point)
            .unwrap_or_else(|err| err);
        Some(utf8_to_utf16(&value, byte))
    }
}

/// Single-line text that scrolls inside its field in the same prepaint pass.
///
/// The plain `StyledText` element fixes its layout bounds before the caret can
/// be measured, so a render-time translation always trails the edit by a
/// frame. This wrapper measures the text, computes the horizontal offset, and
/// re-prepaints at the shifted bounds, matching the native input path.
struct ScrolledText {
    text: gpui::StyledText,
    scroll: ScrollHandle,
    caret: usize,
    viewport: Option<Bounds<Pixels>>,
}

impl Element for ScrolledText {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.text.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.text
            .prepaint(id, inspector_id, bounds, layout, window, cx);
        let Some(viewport) = self.viewport else {
            return;
        };
        let text_layout = self.text.layout().clone();
        let Some(base) = text_layout.position_for_index(0).map(|position| position.x) else {
            return;
        };
        let Some(origin) = text_layout.position_for_index(self.caret) else {
            return;
        };
        let caret_local = origin.x - base;
        let caret_width = px(2.);
        let padding = px(2.);
        let mut left = base;
        if base + caret_local < viewport.left() + padding {
            left = viewport.left() + padding - caret_local;
        } else if base + caret_local + caret_width > viewport.right() - padding {
            left = viewport.right() - padding - caret_width - caret_local;
        }
        // The caret edge owns the right limit; never pull the start past the
        // field's left edge.
        left = left.min(base);
        let scroll_x = left - base;
        if self.scroll.offset().x != scroll_x {
            self.scroll.set_offset(point(scroll_x, px(0.)));
        }
        if scroll_x != px(0.) {
            self.text.prepaint(
                id,
                inspector_id,
                bounds + point(scroll_x, px(0.)),
                layout,
                window,
                cx,
            );
        }
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.text
            .paint(id, inspector_id, bounds, layout, prepaint, window, cx);
    }
}

// 500 ms on, 500 ms off: the conventional one-blink-per-second caret.
const CARET_BLINK_INTERVAL: std::time::Duration = std::time::Duration::from_millis(500);

fn caret_blink(
    entity: &gpui::Entity<InputState>,
    enabled: bool,
    owner: gpui::EntityId,
    cx: &mut App,
) -> bool {
    let state = entity.read(cx);
    let key = enabled.then(|| (state.caret, state.anchor, state.suggestion_revision.get()));
    if state.caret_blink_key.replace(key) != key {
        state.caret_blink_visible.set(true);
        let weak = entity.downgrade();
        let task = key.map(|key| {
            let executor = cx.background_executor().clone();
            cx.spawn(async move |cx| {
                loop {
                    executor.timer(CARET_BLINK_INTERVAL).await;
                    let running = cx.update(|cx| {
                        let Some(entity) = weak.upgrade() else {
                            return false;
                        };
                        let state = entity.read(cx);
                        if state.caret_blink_key.get() != Some(key) {
                            return false;
                        }
                        state
                            .caret_blink_visible
                            .set(!state.caret_blink_visible.get());
                        cx.notify(owner);
                        true
                    });
                    if !running {
                        break;
                    }
                }
            })
        });
        *entity.read(cx).caret_blink_task.borrow_mut() = task;
    }
    entity.read(cx).caret_blink_visible.get()
}

#[cfg(test)]
std::thread_local! {
    static RENDERED_INPUTS: RefCell<Vec<(ElementId, gpui::Entity<InputState>)>> =
        const { RefCell::new(Vec::new()) };
}

#[cfg(test)]
fn record_rendered_input(id: ElementId, state: gpui::Entity<InputState>) {
    RENDERED_INPUTS.with(|states| {
        let mut states = states.borrow_mut();
        if let Some((_, existing)) = states.iter_mut().find(|(key, _)| *key == id) {
            *existing = state;
        } else {
            states.push((id, state));
        }
    });
}

#[cfg(test)]
pub(crate) fn rendered_input_state(id: &ElementId) -> Option<gpui::Entity<InputState>> {
    RENDERED_INPUTS.with(|states| {
        states
            .borrow()
            .iter()
            .find(|(key, _)| key == id)
            .map(|(_, state)| state.clone())
    })
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = crate::Locale::current(cx);
        let Input {
            scrollbar_always,
            id,
            state: supplied_state,
            style,
            value: prop_value,
            placeholder,
            size,
            radius,
            active_border_color,
            outline,
            borderless,
            text_color: configured_text_color,
            textarea,
            rows,
            autosize,
            disabled,
            readonly,
            clearable,
            password,
            show_password,
            maxlength,
            show_word_limit,
            scrollbar_color,
            scrollbar_track_color,
            autofocus,
            prefix,
            suffix,
            padding_x,
            text_alignment,
            accessibility_label,
            combo_expanded,
            text_suggestions,
            oninput,
            onchange,
            onfocus,
            onblur,
            onclear,
            onkeydown,
            onmousedown,
            onpaste,
            oncompositionstart,
            oncompositionupdate,
            oncompositionend,
        } = self;
        let theme = Theme::current(cx);
        let id = id.or_else(|| {
            supplied_state
                .as_ref()
                .map(|state| ElementId::View(state.entity_id()))
        });
        let Some(id) = id else {
            return div().into_any_element();
        };
        let external_state = supplied_state.is_some();
        let state = supplied_state
            .unwrap_or_else(|| window.use_keyed_state(id.clone(), cx, InputState::new));
        #[cfg(test)]
        record_rendered_input(id.clone(), state.clone());
        let previous_value = state.read(cx).props.borrow().value.clone();
        let edit_menu_id = ElementId::NamedChild(Arc::new(id.clone()), "edit-menu".into());
        if autofocus && !disabled && !state.read(cx).autofocused {
            state.update(cx, |state, _| state.autofocused = true);
            let focus = state.read(cx).focus.clone();
            focus.focus(window, cx);
        }

        // Refresh the props and handlers the focus subscriptions read, without
        // notifying: this runs on every render. While an IME composition is
        // active, keep the optimistic composing text instead of replacing it
        // with the last committed prop value.
        {
            let state = state.read(cx);
            let value = if external_state || state.marked.is_some() {
                state.props.borrow().value.clone()
            } else {
                prop_value.clone()
            };
            let policy = SuggestionPolicy {
                enabled: text_suggestions.is_some()
                    && !password
                    && !readonly
                    && !disabled
                    && combo_expanded.is_none(),
                multiline: textarea,
            };
            if state.suggestion_policy.replace(policy) != policy
                || state.props.borrow().value != value
            {
                state.invalidate_suggestions();
            }
            *state.props.borrow_mut() = InputProps {
                value: value.clone(),
                maxlength,
                readonly,
                disabled,
            };
            *state.handlers.borrow_mut() = Some(Rc::new(InputHandlers {
                oninput,
                onchange,
                onfocus,
                onblur,
                onclear,
                onkeydown,
                onmousedown,
                onpaste,
                oncompositionstart,
                oncompositionupdate,
                oncompositionend,
            }));
        }
        let value = if external_state || state.read(cx).marked.is_some() {
            state.read(cx).props.borrow().value.clone()
        } else {
            prop_value.clone()
        };
        if !external_state && state.read(cx).marked.is_none() && value != previous_value {
            let end = value.len();
            state.update(cx, |state, _| {
                state.caret = end;
                state.anchor = end;
            });
        }
        let placeholder = if placeholder.is_empty() {
            state.read(cx).placeholder.clone()
        } else {
            placeholder
        };

        let focused = state.read(cx).focus.is_focused(window);
        let password_visible = state.read(cx).password_visible;
        let marked = state.read(cx).marked.clone();
        let len = value.len();
        let caret = state.read(cx).caret.min(len);
        let anchor = state.read(cx).anchor.min(len);
        let selection = caret.min(anchor)..caret.max(anchor);

        let display = if textarea {
            value.clone()
        } else {
            display_text(&value, password, password_visible)
        };
        let showing_placeholder = value.is_empty() && !placeholder.is_empty();
        // Only left-aligned single-line text can scroll without breaking the
        // alignment box; centered/right-aligned fields keep their layout.
        let scrollable = !textarea
            && !showing_placeholder
            && matches!(text_alignment, None | Some(gpui::TextAlign::Left));

        let active_border = active_border_color.unwrap_or_else(|| theme.colors().focus.to_rgb());
        let border = if disabled {
            rgb(theme.border(true))
        } else if focused {
            active_border
        } else {
            rgb(theme.border(false))
        };
        let hover_border = rgb(if theme.dark {
            crate::theme::mix(theme.background(), 0xf5f8ff, 40)
        } else {
            0xc0c4cc
        });
        let exceed = show_word_limit
            && maxlength.is_some()
            && value.chars().count() > maxlength.unwrap_or(usize::MAX);
        let border = if exceed {
            theme.colors().danger.to_rgb()
        } else {
            border
        };
        let bg = if disabled {
            rgb(theme.fill(crate::theme::Fill::Lighter))
        } else {
            rgb(theme.control_background())
        };
        let text_color = if disabled {
            rgb(theme.disabled_text())
        } else {
            configured_text_color.unwrap_or(rgb(theme.regular_text()))
        };
        let caret_color = text_color;
        let placeholder_color = rgb(theme.disabled_text());
        let icon_color = rgb(theme.disabled_text());
        let line_height = size.font_size() * 1.5;
        let rows = autosize.map_or(rows, |(min, max)| {
            let lines = if showing_placeholder {
                1
            } else {
                value
                    .split('\n')
                    .count()
                    .max(state.read(cx).textarea_visual_rows.get())
            };
            let max = if max == 0 { lines } else { max.max(min) };
            lines.clamp(min, max)
        });
        let root_height = if textarea {
            rows.max(1) as f32 * line_height + 10. + tokens::BORDER_WIDTH * 2.
        } else {
            size.height()
        };
        let corner_radius = if textarea && radius == InputRadius::Default {
            theme.radii().multiline
        } else {
            radius.themed_pixels(&theme, size, root_height)
        };

        // The text itself: laid out by the child, measured for the caret and
        // hit testing through the shared layout.
        let mut highlights = Vec::new();
        if !selection.is_empty() && !showing_placeholder {
            let display_selection = value_byte_to_display(&value, &display, selection.start)
                ..value_byte_to_display(&value, &display, selection.end);
            highlights.push((
                display_selection,
                gpui::HighlightStyle {
                    // Match the host selection color: the primary accent as a
                    // translucent fill, like the previous input component.
                    background_color: Some(theme.colors().brand.opacity(0.28)),
                    ..Default::default()
                },
            ));
        }
        if let Some(ref marked) = marked
            && !showing_placeholder
        {
            let display_marked = value_byte_to_display(&value, &display, marked.start)
                ..value_byte_to_display(&value, &display, marked.end);
            highlights.push((
                display_marked,
                gpui::HighlightStyle {
                    underline: Some(UnderlineStyle {
                        color: Some(gpui::Hsla::from(text_color)),
                        thickness: px(1.),
                        wavy: false,
                    }),
                    ..Default::default()
                },
            ));
        }
        let text = gpui::StyledText::new(if showing_placeholder {
            placeholder.clone()
        } else {
            display.clone()
        })
        .with_highlights(highlights);
        *state.read(cx).layout.borrow_mut() = text.layout().clone();

        let text_color = if showing_placeholder {
            placeholder_color
        } else {
            text_color
        };

        let mut suffix_items: Vec<AnyElement> = Vec::new();
        if show_word_limit {
            let count = if disabled {
                rgb(theme.disabled_text())
            } else if exceed {
                theme.colors().danger.to_rgb()
            } else {
                rgb(theme.secondary_text())
            };
            suffix_items.push(
                div()
                    .text_size(px(12.))
                    .text_color(count)
                    .child(SharedString::from(format!(
                        "{} / {}",
                        value.chars().count(),
                        maxlength.map(|max| max.to_string()).unwrap_or_default()
                    )))
                    .into_any_element(),
            );
        }
        // A readonly field can still be cleared by the host, matching the web
        // `clearable` control on a readonly input.
        if clearable && !disabled {
            suffix_items.push(
                div()
                    .id(ElementId::NamedChild(Arc::new(id.clone()), "clear".into()))
                    .w(px(20.))
                    .h(px(20.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .role(gpui::Role::Button)
                    .aria_label(locale.input_clear())
                    .child(el_component_icon("circle-close").size(size.font_size()))
                    .text_color(icon_color)
                    .hover(|style| style.text_color(rgb(theme.secondary_text())))
                    .when(focused, |el| el.text_color(rgb(theme.secondary_text())))
                    .when(value.is_empty(), |el| el.opacity(0.))
                    .on_mouse_down(MouseButton::Left, {
                        let state = state.clone();
                        move |_event, window, cx| {
                            cx.stop_propagation();
                            let props = state.read(cx).props.borrow().clone();
                            if props.disabled || props.value.is_empty() {
                                return;
                            }
                            let focus = state.read(cx).focus.clone();
                            record_edit(&state, EditKind::Other, cx);
                            state.update(cx, |state, cx| {
                                state.caret = 0;
                                state.anchor = 0;
                                state.invalidate_suggestions();
                                cx.notify();
                            });
                            state.update(cx, |state, _| note_edit(state, EditKind::Other, 0));
                            *state.read(cx).props.borrow_mut() = InputProps {
                                value: "".into(),
                                ..props
                            };
                            let handlers = state.read(cx).handlers.borrow().clone();
                            if let Some(handlers) = handlers {
                                if let Some(oninput) = &handlers.oninput {
                                    oninput("".into(), window, cx);
                                }
                                if let Some(onchange) = &handlers.onchange {
                                    onchange("".into(), window, cx);
                                }
                                if let Some(onclear) = &handlers.onclear {
                                    onclear("".into(), window, cx);
                                }
                            }
                            window.notify_text_input_changed(&focus);
                        }
                    })
                    .into_any_element(),
            );
        }
        if show_password && password && !disabled {
            let visible = password_visible;
            suffix_items.push(
                div()
                    .id(ElementId::NamedChild(
                        Arc::new(id.clone()),
                        "password".into(),
                    ))
                    .w(px(20.))
                    .h(px(20.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .role(gpui::Role::Button)
                    .aria_label(if visible {
                        locale.input_hide_password()
                    } else {
                        locale.input_show_password()
                    })
                    .child(
                        el_component_icon(if visible { "view" } else { "hide" })
                            .size(size.font_size()),
                    )
                    .text_color(icon_color)
                    .hover(|style| style.text_color(rgb(theme.secondary_text())))
                    .when(value.is_empty() && !focused, |el| el.opacity(0.))
                    .on_mouse_down(MouseButton::Left, {
                        let state = state.clone();
                        move |_event, _window, cx| {
                            cx.stop_propagation();
                            state.update(cx, |state, cx| {
                                state.password_visible = !state.password_visible;
                                cx.notify();
                            });
                        }
                    })
                    .into_any_element(),
            );
        }
        if let Some(suffix) = suffix {
            suffix_items.push(suffix);
        }
        let has_suffix = !suffix_items.is_empty();

        let handler_state = state.clone();
        // gpui-fast applies a div's `tab_stop` only to focus handles it
        // creates itself; a tracked handle keeps its own flag. Keep the
        // state handle in sync so the field stays reachable by keyboard Tab
        // navigation and is skipped while disabled.
        let tab_stop = !disabled;
        state.update(cx, |state, _| {
            crate::sync_tab_stop(&mut state.focus, tab_stop);
        });
        let scrollbar_owner = window.current_view();
        let mut root = div()
            .id(id.clone())
            .track_focus(&state.read(cx).focus)
            .tab_stop(tab_stop)
            .relative()
            .flex()
            .items_center()
            .when(textarea, |el| el.items_stretch())
            .h(px(root_height))
            .w_full()
            .when_some(padding_x, |el, (left, right)| {
                el.pl(px(left - tokens::BORDER_WIDTH))
                    .pr(px(right - tokens::BORDER_WIDTH))
            })
            .when(padding_x.is_none(), |el| {
                el.px(px(size.padding() - tokens::BORDER_WIDTH))
            })
            .when_some(accessibility_label, |el, label| el.aria_label(label))
            .role(if password {
                gpui::Role::PasswordInput
            } else if textarea {
                gpui::Role::MultilineTextInput
            } else if combo_expanded.is_some() {
                if readonly {
                    gpui::Role::ComboBox
                } else {
                    gpui::Role::EditableComboBox
                }
            } else {
                gpui::Role::TextInput
            })
            .when_some(combo_expanded, |el, expanded| el.aria_expanded(expanded))
            .when(!password, |el| el.aria_value(value.clone()))
            .when(!placeholder.is_empty(), |el| {
                el.aria_placeholder(placeholder.clone())
            })
            .when(textarea, |el| el.py(px(5.)))
            .rounded(px(corner_radius))
            .when(!borderless, |el| el.border_1().border_color(border).bg(bg))
            .when(borderless, |el| el.bg(gpui::transparent_black()))
            .overflow_hidden()
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .text_size(px(size.font_size()))
            .when(focused && outline && !disabled, |el| {
                el.shadow(vec![gpui::BoxShadow {
                    color: gpui::Hsla::from(border),
                    offset: gpui::point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(2.),
                    inset: false,
                }])
            })
            .when(!borderless && !disabled && !readonly, |el| {
                el.cursor_text().when(!focused, |el| {
                    el.hover(|style| style.border_color(hover_border))
                })
            })
            .on_mouse_down(MouseButton::Left, {
                let state = state.clone();
                let display = display.clone();
                let edit_menu_id = edit_menu_id.clone();
                move |event: &MouseDownEvent, window, cx| {
                    if disabled {
                        return;
                    }
                    // A press in the field dismisses the edit menu, like a
                    // native context menu.
                    crate::dismiss_popover(edit_menu_id.clone(), window, cx);
                    let mouse_down_handler = state
                        .read(cx)
                        .handlers
                        .borrow()
                        .as_ref()
                        .and_then(|handlers| handlers.onmousedown.clone());
                    if let Some(handler) = mouse_down_handler
                        && handler(event, window, cx)
                    {
                        cx.stop_propagation();
                        return;
                    }
                    let focus = state.read(cx).focus.clone();
                    focus.focus(window, cx);
                    let extend = event.modifiers.shift;
                    match event.click_count {
                        // Double-click selects the word at the click, like a
                        // native field; triple-click selects everything.
                        2 => {
                            let value = state.read(cx).props.borrow().value.clone();
                            let position = position_index(&state, event.position, &display, cx);
                            let start = word_boundary(&value, position, false);
                            let end = word_boundary(&value, position, true);
                            let focus = state.read(cx).focus.clone();
                            state.update(cx, |state, cx| {
                                state.caret = end;
                                state.anchor = start;
                                cx.notify();
                            });
                            window.notify_text_selection_changed(&focus);
                        }
                        3 => {
                            let len = state.read(cx).props.borrow().value.len();
                            let focus = state.read(cx).focus.clone();
                            state.update(cx, |state, cx| {
                                state.caret = len;
                                state.anchor = 0;
                                cx.notify();
                            });
                            window.notify_text_selection_changed(&focus);
                        }
                        _ => click_position(&state, event.position, extend, &display, window, cx),
                    }
                    cx.stop_propagation();
                }
            })
            .on_mouse_move({
                let state = state.clone();
                let display = display.clone();
                move |event: &MouseMoveEvent, window, cx| {
                    if disabled || event.pressed_button != Some(MouseButton::Left) {
                        return;
                    }
                    // Dragging past a textarea's edge scrolls it and keeps
                    // extending the selection toward the nearest line.
                    let text_bounds = *state.read(cx).text_bounds.borrow();
                    if textarea
                        && let Some(bounds) = text_bounds
                        && (event.position.y < bounds.top() || event.position.y > bounds.bottom())
                    {
                        let step = px(18.);
                        let scroll = state.read(cx).scroll.clone();
                        let offset = scroll.offset();
                        let max = scroll.max_offset().y;
                        let y = if event.position.y < bounds.top() {
                            offset.y + step
                        } else {
                            offset.y - step
                        };
                        scroll.set_offset(point(offset.x, y.clamp(-max, px(0.))));
                        let position = gpui::point(
                            event.position.x,
                            event
                                .position
                                .y
                                .clamp(bounds.top(), (bounds.bottom() - px(1.)).max(bounds.top())),
                        );
                        click_position(&state, position, true, &display, window, cx);
                        window.refresh();
                        cx.stop_propagation();
                        return;
                    }
                    // A drag extends the selection from the press anchor.
                    click_position(&state, event.position, true, &display, window, cx);
                }
            })
            .on_key_down({
                let state = state.clone();
                move |event: &KeyDownEvent, window, cx| {
                    if disabled {
                        return;
                    }
                    let key = event.keystroke.key.as_str();
                    let modifiers = event.keystroke.modifiers;
                    // While an IME composition is active, Enter/Esc/Tab,
                    // navigation and command chords belong to the composition
                    // window. They must not reach ancestors such as Select, a
                    // form submit handler, or a dialog.
                    if state.read(cx).marked.is_some()
                        && (matches!(
                            key,
                            "enter"
                                | "escape"
                                | "tab"
                                | "space"
                                | "up"
                                | "down"
                                | "left"
                                | "right"
                                | "home"
                                | "end"
                                | "backspace"
                                | "delete"
                        ) || primary_modifier(&modifiers))
                    {
                        cx.stop_propagation();
                        return;
                    }
                    let key_handler = state
                        .read(cx)
                        .handlers
                        .borrow()
                        .as_ref()
                        .and_then(|handlers| handlers.onkeydown.clone());
                    if let Some(handler) = key_handler
                        && handler(event, window, cx)
                    {
                        cx.stop_propagation();
                        return;
                    }
                    let editable = !readonly && state.read(cx).marked.is_none();
                    let value = state.read(cx).props.borrow().value.clone();
                    let selection = state.read(cx).selection();
                    let caret = state.read(cx).caret.min(value.len());
                    let primary = primary_modifier(&modifiers);
                    let word = word_modifier(&modifiers);
                    let handled = match key {
                        "backspace" if editable => {
                            if primary && (cfg!(target_os = "macos") || !textarea) {
                                let start = if textarea {
                                    let layout = state.read(cx).layout.borrow().clone();
                                    layout
                                        .position_for_index(caret)
                                        .and_then(|origin| {
                                            visual_line_extrema(&layout, &value, origin.y)
                                        })
                                        .map_or(0, |(start, _)| start)
                                } else {
                                    0
                                };
                                let range = if selection.is_empty() {
                                    start..caret
                                } else {
                                    selection
                                };
                                replace_range(&state, range, "", window, cx);
                            } else {
                                delete(&state, caret, selection, false, word, window, cx);
                            }
                            true
                        }
                        "delete" if editable => {
                            delete(
                                &state,
                                caret,
                                selection,
                                true,
                                word || primary && !textarea,
                                window,
                                cx,
                            );
                            true
                        }
                        "left" => {
                            let target = if primary {
                                if textarea {
                                    move_line_edge(
                                        &state,
                                        caret,
                                        false,
                                        modifiers.shift,
                                        window,
                                        cx,
                                    );
                                    caret
                                } else {
                                    0
                                }
                            } else if word {
                                word_boundary(&value, caret, false)
                            } else {
                                char_boundary(&value, caret, false)
                            };
                            if !primary || !textarea {
                                move_caret(&state, target, modifiers.shift, window, cx);
                            }
                            true
                        }
                        "right" => {
                            let target = if primary {
                                if textarea {
                                    move_line_edge(
                                        &state,
                                        caret,
                                        true,
                                        modifiers.shift,
                                        window,
                                        cx,
                                    );
                                    caret
                                } else {
                                    value.len()
                                }
                            } else if word {
                                word_boundary(&value, caret, true)
                            } else {
                                char_boundary(&value, caret, true)
                            };
                            if !primary || !textarea {
                                move_caret(&state, target, modifiers.shift, window, cx);
                            }
                            true
                        }
                        "up" => {
                            if primary {
                                move_caret(&state, 0, modifiers.shift, window, cx);
                                true
                            } else if textarea {
                                move_vertical(&state, caret, false, modifiers.shift, window, cx);
                                true
                            } else {
                                false
                            }
                        }
                        "down" => {
                            if primary {
                                move_caret(&state, value.len(), modifiers.shift, window, cx);
                                true
                            } else if textarea {
                                move_vertical(&state, caret, true, modifiers.shift, window, cx);
                                true
                            } else {
                                false
                            }
                        }
                        "home" => {
                            if textarea {
                                move_line_edge(&state, caret, false, modifiers.shift, window, cx);
                            } else {
                                move_caret(&state, 0, modifiers.shift, window, cx);
                            }
                            true
                        }
                        "end" => {
                            if textarea {
                                move_line_edge(&state, caret, true, modifiers.shift, window, cx);
                            } else {
                                move_caret(&state, value.len(), modifiers.shift, window, cx);
                            }
                            true
                        }
                        "enter" if textarea && editable => {
                            replace_range(&state, selection, "\n", window, cx);
                            true
                        }
                        "a" if primary => {
                            let focus = state.read(cx).focus.clone();
                            state.update(cx, |state, cx| {
                                state.caret = state.props.borrow().value.len();
                                state.anchor = 0;
                                cx.notify();
                            });
                            window.notify_text_selection_changed(&focus);
                            true
                        }
                        "c" if primary => {
                            if !selection.is_empty() {
                                cx.write_to_clipboard(ClipboardItem::new_string(
                                    value[selection].to_string(),
                                ));
                            }
                            true
                        }
                        "x" if primary && editable => {
                            if !selection.is_empty() {
                                cx.write_to_clipboard(ClipboardItem::new_string(
                                    value[selection.clone()].to_string(),
                                ));
                                replace_range(&state, selection, "", window, cx);
                            }
                            true
                        }
                        "v" if primary && editable => {
                            if let Some(item) = cx.read_from_clipboard() {
                                let custom = state
                                    .read(cx)
                                    .handlers
                                    .borrow()
                                    .as_ref()
                                    .and_then(|handlers| handlers.onpaste.clone());
                                if !custom.is_some_and(|paste| paste(&item, window, cx))
                                    && let Some(text) = item.text()
                                {
                                    // `<input>` drops line breaks on paste; a
                                    // textarea keeps them.
                                    let text = if textarea {
                                        text
                                    } else {
                                        text.replace(['\r', '\n'], "")
                                    };
                                    replace_range(&state, selection, &text, window, cx);
                                }
                            }
                            true
                        }
                        "z" if primary => {
                            if modifiers.shift {
                                apply_history(&state, false, window, cx)
                            } else {
                                apply_history(&state, true, window, cx)
                            }
                        }
                        "y" if redo_chord(key, &modifiers) => {
                            apply_history(&state, false, window, cx)
                        }
                        _ => {
                            // Printable characters arrive as `key_char`; the IME
                            // path handles keys while composing.
                            if !editable
                                || primary
                                || modifiers.control
                                || modifiers.alt
                                || modifiers.platform
                                || state.read(cx).marked.is_some()
                            {
                                false
                            } else {
                                match event.keystroke.key_char.as_ref() {
                                    Some(typed) => {
                                        let mut characters = typed.chars();
                                        match characters.next() {
                                            Some(character)
                                                if characters.next().is_none()
                                                    && !character.is_control() =>
                                            {
                                                replace_range(
                                                    &state,
                                                    selection,
                                                    &character.to_string(),
                                                    window,
                                                    cx,
                                                );
                                                true
                                            }
                                            _ => false,
                                        }
                                    }
                                    None => false,
                                }
                            }
                        }
                    };
                    if handled {
                        cx.stop_propagation();
                    }
                }
            })
            .when_some(prefix, |el, prefix| {
                el.child(
                    div()
                        .flex()
                        .items_center()
                        .mr(px(8.))
                        .text_color(icon_color)
                        .child(prefix),
                )
            })
            .child(
                div()
                    .id(ElementId::NamedChild(Arc::new(id.clone()), "text".into()))
                    .flex_1()
                    .min_w_0()
                    .when(textarea, |el| {
                        el.flex()
                            .flex_col()
                            .justify_start()
                            .whitespace_normal()
                            .line_height(px(line_height))
                            .overflow_scroll()
                            // The visible thumb is drawn by the input itself;
                            // keep the native gutter out of the way.
                            .scrollbar_width(px(0.1))
                            .track_scroll(&state.read(cx).scroll)
                            .on_scroll(|_, _, cx| cx.stop_propagation())
                            .when(has_suffix, |el| el.pr(px(24.)))
                    })
                    .when(!textarea, |el| {
                        el.flex()
                            .items_center()
                            .whitespace_nowrap()
                            // Scrolled text is absolutely positioned and cannot
                            // give its clipping viewport an intrinsic height.
                            .when(scrollable, |el| el.h_full())
                            .overflow_hidden()
                    })
                    .text_color(text_color)
                    .when_some(text_alignment, |el, alignment| el.text_align(alignment))
                    .child(if textarea {
                        text.into_any_element()
                    } else if scrollable {
                        let reveal = marked
                            .as_ref()
                            .map_or(caret, |marked| marked.end.min(value.len()));
                        let reveal = value_byte_to_display(&value, &display, reveal);
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .child(div().flex_none().w(px(100_000.)).child(ScrolledText {
                                text,
                                scroll: state.read(cx).scroll.clone(),
                                caret: reveal,
                                viewport: *state.read(cx).text_bounds.borrow(),
                            }))
                            .into_any_element()
                    } else {
                        text.into_any_element()
                    })
                    .child({
                        // Remembers the text area for drag auto-scroll.
                        let state = state.clone();
                        gpui::canvas(
                            move |bounds: Bounds<Pixels>, _, cx: &mut App| {
                                if state.read(cx).text_bounds.borrow().as_ref() != Some(&bounds) {
                                    state.update(cx, |state, _| {
                                        *state.text_bounds.borrow_mut() = Some(bounds)
                                    });
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0()
                    }),
            )
            .children({
                let suffix = div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .children(suffix_items)
                    .when(textarea, |el| {
                        el.absolute()
                            .right(px(11.))
                            .top(px(5.))
                            .flex_col()
                            .items_end()
                    })
                    .when(!textarea, |el| el.ml(px(8.)));
                if has_suffix { Some(suffix) } else { None }
            })
            .child(
                // Keeps the textarea caret visible, paints the caret, and
                // registers the IME handler after the text child has measured
                // itself.
                gpui::canvas(
                    {
                        let state = state.clone();
                        move |_, window, cx| {
                            if !textarea {
                                return;
                            }
                            let state = state.read(cx);
                            if !state.focus.is_focused(window) {
                                return;
                            }
                            let props = state.props.borrow().clone();
                            if props.disabled {
                                return;
                            }
                            let layout = state.layout.borrow().clone();
                            let reveal_key = (state.caret, state.anchor, props.value.len());
                            let reveal = state.last_reveal.get() != Some(reveal_key);
                            let scroll = state.scroll.clone();
                            let mut offset = scroll.offset();
                            // Horizontal offsets belong to the single-line
                            // scroller; a multiline field must not inherit one.
                            if offset.x != px(0.) {
                                offset.x = px(0.);
                                scroll.set_offset(offset);
                            }
                            if !reveal {
                                return;
                            }
                            let caret = state.caret.min(props.value.len());
                            let Some(origin) = layout.position_for_index(caret) else {
                                return;
                            };
                            state.last_reveal.set(Some(reveal_key));
                            let viewport = scroll.bounds();
                            let max_offset = scroll.max_offset();
                            let mut offset = scroll.offset();
                            let line_height = layout.line_height();
                            if origin.y < viewport.top() {
                                offset.y += viewport.top() - origin.y;
                            } else if origin.y + line_height > viewport.bottom() {
                                offset.y += viewport.bottom() - origin.y - line_height;
                            }
                            offset.y = offset.y.clamp(-max_offset.y, px(0.));
                            if offset != scroll.offset() {
                                scroll.set_offset(offset);
                                // The text child captured its scroll offset
                                // during its own prepaint. Ask for the follow-up
                                // frame that paints the caret at the new offset
                                // instead of waiting for the next input event.
                                window.request_animation_frame();
                                window.refresh();
                            }
                        }
                    },
                    {
                        let caret_state = state.clone();
                        move |_, _, window, cx| {
                            let state = caret_state.read(cx);
                            let focused = state.focus.is_focused(window);
                            let props = state.props.borrow().clone();
                            let show_caret = caret_visible(focused, props.disabled, props.readonly);
                            // A caret is essential input feedback, so it keeps
                            // blinking even when decorative motion is reduced.
                            let blink = show_caret;
                            let paint_caret = caret_blink(&caret_state, blink, scrollbar_owner, cx);
                            let state = caret_state.read(cx);
                            let display = if textarea {
                                props.value.clone()
                            } else {
                                display_text(&props.value, password, state.password_visible)
                            };
                            let mut caret_bounds = None;
                            if show_caret {
                                let layout = state.layout.borrow().clone();
                                let caret = value_byte_to_display(
                                    &props.value,
                                    &display,
                                    state.caret.min(props.value.len()),
                                );
                                if let Some(origin) = layout.position_for_index(caret) {
                                    let bounds = gpui::Bounds::new(
                                        origin,
                                        gpui::size(px(1.5), layout.line_height()),
                                    );
                                    if paint_caret {
                                        window.paint_quad(gpui::fill(bounds, caret_color));
                                    }
                                    caret_bounds = Some(bounds);
                                }
                            }
                            if focused && !props.disabled && !props.readonly {
                                window.handle_input(
                                    &state.focus,
                                    InputHandlerImpl {
                                        state: handler_state.clone(),
                                    },
                                    cx,
                                );
                                // gpui-fast's TextLayout already returns window
                                // coordinates. Notify the platform only when the
                                // caret anchor moves, like gpui-base's input.
                                if let Some(bounds) = caret_bounds {
                                    if state.update_ime_bounds(bounds) {
                                        window.invalidate_character_coordinates();
                                    }
                                } else {
                                    state.clear_ime_bounds();
                                }
                            } else {
                                // Focus must report a fresh anchor next time.
                                state.clear_ime_bounds();
                            }
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .when(textarea, |el| {
                let state = state.clone();
                el.child(
                    gpui::canvas(
                        |_, _, _| {},
                        move |_, _, window, cx| {
                            let input = state.read(cx);
                            if let Some((min, max)) = autosize {
                                let clamp_rows = |rows: usize| {
                                    if max == 0 {
                                        rows.max(min)
                                    } else {
                                        rows.clamp(min, max.max(min))
                                    }
                                };
                                let rows = if showing_placeholder {
                                    1
                                } else {
                                    input
                                        .layout
                                        .borrow()
                                        .line_layouts()
                                        .iter()
                                        .map(|line| 1 + line.wrap_boundaries().len())
                                        .sum::<usize>()
                                        .max(1)
                                };
                                let previous = input.textarea_visual_rows.replace(rows);
                                if clamp_rows(previous) != clamp_rows(rows) {
                                    cx.notify(scrollbar_owner);
                                    window.refresh();
                                }
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
            })
            .when(textarea, |el| {
                el.child(
                    crate::el_scrollbar()
                        .id((id.clone(), "textarea-scrollbar"))
                        .axis(gpui::Axis::Vertical)
                        .always(scrollbar_always)
                        .with_colors(scrollbar_color, scrollbar_track_color)
                        .overlay(state.read(cx).scroll.clone()),
                )
            });
        root.style().refine(&style);

        if disabled || state.read(cx).marked.is_some() || combo_expanded.is_some() {
            return root.into_any_element();
        }
        let (label, [cut, copy, paste, select_all]) = locale.input_edit_menu();
        let selected = !selection.is_empty() && !password;
        let suggestions =
            text_suggestions.filter(|_| state.read(cx).suggestion_policy.get().enabled);
        let suggestions_state = state.downgrade();
        crate::el_dropdown()
            .when_some(suggestions, |menu, provider| {
                menu.open_items(move |cx| {
                    let Some(state) = suggestions_state.upgrade() else {
                        return Vec::new();
                    };
                    suggestion_items(&state, &provider, locale, cx)
                })
            })
            .id(edit_menu_id)
            .trigger(crate::DropdownTrigger::ContextMenu)
            .placement(crate::PopupPlacement::BottomStart)
            .show_arrow(false)
            .accessibility_label(label)
            .item(crate::DropdownItem::new("cut", cut).disabled(readonly || !selected))
            .item(crate::DropdownItem::new("copy", copy).disabled(!selected))
            .item(crate::DropdownItem::new("paste", paste).disabled(readonly))
            .item(crate::DropdownItem::new("select-all", select_all).disabled(value.is_empty()))
            .oncommand(move |command, window, cx| {
                let input = state.read(cx);
                let props = input.props.borrow().clone();
                let selection = input.selection();
                let focus = input.focus.clone();
                if props.disabled || input.marked.is_some() {
                    return;
                }
                match command.as_ref() {
                    "cut" | "copy" if !password && (command != "cut" || !props.readonly) => {
                        if let Some(text) = props
                            .value
                            .get(selection.clone())
                            .filter(|text| !text.is_empty())
                        {
                            cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                            if command == "cut" {
                                replace_range(&state, selection, "", window, cx);
                            }
                        }
                    }
                    "paste" if !props.readonly => {
                        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                            let text = if textarea {
                                text
                            } else {
                                text.replace(['\r', '\n'], "")
                            };
                            replace_range(&state, selection, &text, window, cx);
                        }
                    }
                    "select-all" => {
                        state.update(cx, |state, cx| {
                            state.caret = props.value.len();
                            state.anchor = 0;
                            cx.notify();
                        });
                        window.notify_text_selection_changed(&focus);
                    }
                    _ => return,
                }
                focus.focus(window, cx);
                cx.stop_propagation();
            })
            .child(root)
            .into_any_element()
    }
}

fn suggestion_target(text: &str, selection: Range<usize>) -> Option<Range<usize>> {
    if !selection.is_empty() {
        let selected = text.get(selection.clone())?;
        return selected
            .chars()
            .any(char::is_alphanumeric)
            .then_some(selection);
    }
    let caret = selection.start;
    if !text.is_char_boundary(caret) {
        return None;
    }
    text.unicode_word_indices()
        .find(|(start, word)| *start <= caret && caret <= *start + word.len())
        .map(|(start, word)| start..start + word.len())
}

fn suggestion_items(
    state: &gpui::Entity<InputState>,
    provider: &TextSuggestions,
    locale: crate::Locale,
    cx: &App,
) -> Vec<crate::DropdownItem> {
    let input = state.read(cx);
    let policy = input.suggestion_policy.get();
    if !policy.enabled || input.marked.is_some() {
        return Vec::new();
    }
    let value = input.props.borrow().value.clone();
    let selection = input.selection();
    let Some(range) = suggestion_target(&value, selection.clone()) else {
        return Vec::new();
    };
    let Some(text) = value.get(range.clone()).filter(|text| text.len() <= 256) else {
        return Vec::new();
    };
    let revision = input.suggestion_revision.get();
    let mut seen = std::collections::HashSet::new();
    provider(text, locale)
        .into_iter()
        .filter(|replacement| {
            !replacement.trim().is_empty()
                && replacement.len() <= 256
                && replacement.as_ref() != text
                && !replacement
                    .chars()
                    .any(|ch| ch.is_control() && !(policy.multiline && ch == '\n'))
                && seen.insert(replacement.clone())
        })
        .take(6)
        .enumerate()
        .map(|(index, replacement)| {
            let state = state.downgrade();
            let range = range.clone();
            let selection = selection.clone();
            crate::DropdownItem::new(format!("suggestion-{index}"), replacement.clone())
                .divided(index == 0)
                .action(move |window, cx| {
                    let Some(state) = state.upgrade() else {
                        return;
                    };
                    let input = state.read(cx);
                    if input.suggestion_revision.get() != revision
                        || !input.suggestion_policy.get().enabled
                        || input.marked.is_some()
                        || input.selection() != selection
                        || !input.focus.is_rendered(window)
                    {
                        return;
                    }
                    let focus = input.focus.clone();
                    replace_range_in_group(
                        &state,
                        range.clone(),
                        &replacement,
                        EditKind::Other,
                        true,
                        window,
                        cx,
                    );
                    focus.focus(window, cx);
                })
        })
        .collect()
}

/// Deletes the selection, or one character or word beside the caret.
fn delete(
    state: &gpui::Entity<InputState>,
    caret: usize,
    selection: Range<usize>,
    forward: bool,
    word: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let value = state.read(cx).props.borrow().value.clone();
    let range = if !selection.is_empty() {
        selection
    } else {
        let target = if word {
            word_boundary(&value, caret, forward)
        } else {
            char_boundary(&value, caret, forward)
        };
        if forward {
            caret..target
        } else {
            target..caret
        }
    };
    replace_range(state, range, "", window, cx);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Modifiers;

    #[test]
    fn sizes_map_to_upstream_tokens() {
        assert_eq!(InputSize::Large.height(), 40.);
        assert_eq!(InputSize::Default.height(), 32.);
        assert_eq!(InputSize::Small.height(), 24.);
        assert_eq!(InputSize::Large.padding(), 16.);
        assert_eq!(InputSize::Default.padding(), 12.);
        assert_eq!(InputSize::Small.padding(), 8.);
        assert_eq!(InputSize::Small.font_size(), 12.);
        assert_eq!(InputSize::Default.font_size(), 14.);
    }

    #[test]
    fn utf16_round_trips_through_ascii_and_bmp_pairs() {
        // "a𝄞b": the surrogate pair takes two UTF-16 units.
        let text = "a𝄞b";
        assert_eq!(utf8_to_utf16(text, 0), 0);
        assert_eq!(utf8_to_utf16(text, 1), 1);
        assert_eq!(utf8_to_utf16(text, 5), 3);
        assert_eq!(utf16_to_utf8(text, 0), 0);
        assert_eq!(utf16_to_utf8(text, 1), 1);
        assert_eq!(utf16_to_utf8(text, 3), 5);
        assert_eq!(utf16_to_utf8(text, 10), 6);
    }

    #[test]
    fn char_boundaries_never_split_a_unicode_scalar() {
        let text = "a𝄞b";
        assert_eq!(char_boundary(text, 0, true), 1);
        assert_eq!(char_boundary(text, 1, true), 5);
        assert_eq!(char_boundary(text, 5, false), 1);
        assert_eq!(char_boundary(text, 4, false), 1);
    }

    #[test]
    fn word_boundaries_land_on_word_edges() {
        let text = "foo bar, baz";
        // Forward: from "foo" past the space to "bar", from "bar" to the
        // comma, from the comma to "baz".
        assert_eq!(word_boundary(text, 0, true), 4);
        assert_eq!(word_boundary(text, 4, true), 7);
        assert_eq!(word_boundary(text, 7, true), 9);
        // Backward: from the end to "baz", from "baz" to the comma, from
        // "bar" to "foo".
        assert_eq!(word_boundary(text, 12, false), 9);
        assert_eq!(word_boundary(text, 9, false), 7);
        assert_eq!(word_boundary(text, 4, false), 0);
    }

    #[test]
    fn masked_display_keeps_character_offsets() {
        let value: SharedString = "abc".into();
        let display = display_text(&value, true, false);
        assert_eq!(display.as_ref(), "•••");
        // Three bullets are nine bytes; the conversion still maps characters.
        assert_eq!(display_byte_to_value("abc", &display, 3), 1);
        assert_eq!(value_byte_to_display("abc", &display, 1), 3);
    }

    #[test]
    fn clamped_edit_enforces_maxlength_by_character() {
        let props = InputProps {
            value: "".into(),
            maxlength: Some(3),
            readonly: false,
            disabled: false,
        };
        assert_eq!(
            clamped_edit(&props, "ab").map(|value| value.to_string()),
            Some("ab".into())
        );
        // An overrunning paste keeps the characters that fit instead of
        // losing the whole edit, like the web attribute.
        assert_eq!(
            clamped_edit(&props, "abcd").map(|value| value.to_string()),
            Some("abc".into())
        );
        // A surrogate pair counts as one character, like the web attribute,
        // and truncation never splits a pair.
        let props = InputProps {
            value: "".into(),
            maxlength: Some(2),
            readonly: false,
            disabled: false,
        };
        assert!(clamped_edit(&props, "𝄞𝄞").is_some());
        assert_eq!(
            clamped_edit(&props, "𝄞𝄞𝄞").map(|value| value.to_string()),
            Some("𝄞𝄞".into())
        );
        let overlong = InputProps {
            value: "abcd".into(),
            maxlength: Some(3),
            readonly: false,
            disabled: false,
        };
        assert!(clamped_edit(&overlong, "abc").is_some());
        assert!(clamped_edit(&overlong, "wxyz").is_some());
        assert!(clamped_edit(&overlong, "abcde").is_some());
        let readonly = InputProps {
            value: "".into(),
            maxlength: None,
            readonly: true,
            disabled: false,
        };
        assert!(clamped_edit(&readonly, "a").is_none());
    }

    #[test]
    fn readonly_and_disabled_fields_do_not_paint_a_caret() {
        assert!(caret_visible(true, false, false));
        assert!(!caret_visible(false, false, false));
        assert!(!caret_visible(true, true, false));
        assert!(!caret_visible(true, false, true));
    }

    #[gpui::test]
    fn single_line_input_scrolls_to_keep_the_caret_visible(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<InputState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(120.)).child(el_input().state(&self.state))
            }
        }
        let (harness, view) = cx.add_window_view(|window, cx| Harness {
            state: cx.new(|cx| {
                let mut input = InputState::new(window, cx);
                input.set_value(
                    "a long value that cannot fit inside the narrow input field",
                    window,
                    cx,
                );
                input
            }),
        });
        view.simulate_resize(gpui::size(px(320.), px(200.)));
        let state = harness.read_with(view, |harness, _| harness.state.clone());
        let focus = state.read_with(view, |state, _| state.focus.clone());
        view.update(|window, cx| focus.focus(window, cx));
        // A single frame must reveal the caret: the input cannot wait for a
        // follow-up render after a paste or IME commit.
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            state.read_with(view, |state, _| state.scroll.offset().x) < px(0.),
            "the single-line input should shift its text left to reveal the caret"
        );
        let (caret_x, bounds) = state.read_with(view, |state, _| {
            let layout = state.layout.borrow().clone();
            let caret = layout
                .position_for_index(state.caret)
                .expect("caret has a layout position");
            let bounds = state
                .text_bounds
                .borrow()
                .expect("the text child has measured itself");
            (caret.x, bounds)
        });
        assert!(
            caret_x >= bounds.left() && caret_x + px(2.) <= bounds.right(),
            "caret {caret_x:?} should stay inside {bounds:?}"
        );
    }

    #[gpui::test]
    fn readonly_single_line_value_has_a_visible_text_area(cx: &mut gpui::TestAppContext) {
        struct Harness(gpui::Entity<InputState>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .w(px(120.))
                    .child(el_input().state(&self.0).readonly(true).value("Model A"))
            }
        }
        let (harness, view) =
            cx.add_window_view(|window, cx| Harness(cx.new(|cx| InputState::new(window, cx))));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let bounds =
            harness.read_with(view, |harness, cx| *harness.0.read(cx).text_bounds.borrow());
        assert!(
            bounds.is_some_and(|bounds| bounds.size.height > px(0.)),
            "{bounds:?}"
        );
    }

    #[gpui::test]
    fn caret_blink_cycles_once_per_second_even_with_reduced_motion(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Harness(gpui::Entity<InputState>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let (harness, view) =
            cx.add_window_view(|window, cx| Harness(cx.new(|cx| InputState::new(window, cx))));
        let input = harness.read_with(view, |harness, _| harness.0.clone());
        view.update(|_, cx| assert!(caret_blink(&input, true, harness.entity_id(), cx)));
        view.run_until_parked();
        for expected in [false, true] {
            view.executor()
                .advance_clock(std::time::Duration::from_millis(500));
            view.run_until_parked();
            assert_eq!(
                input.read_with(view, |state, _| state.caret_blink_visible.get()),
                expected
            );
        }
        view.update(|_, cx| assert!(caret_blink(&input, false, harness.entity_id(), cx)));
        view.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        view.run_until_parked();
        assert!(
            input.read_with(view, |state, _| state.caret_blink_visible.get()
                && state.caret_blink_task.borrow().is_none())
        );
    }

    #[gpui::test]
    fn textarea_autosize_counts_wrapped_rows_and_respects_the_footer(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Harness {
            input: gpui::Entity<InputState>,
            expanded: bool,
            slot_height: Rc<Cell<Pixels>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let slot_height = self.slot_height.clone();
                let owner = cx.entity_id();
                div()
                    .w(px(160.))
                    .flex()
                    .flex_col()
                    .when(self.expanded, |el| el.h(px(200.)))
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .flex_auto()
                            .min_h_0()
                            .when(self.expanded, |el| {
                                el.flex_1().h(px(0.)).child(
                                    gpui::canvas(
                                        |_, _, _| {},
                                        move |bounds, _, _, cx| {
                                            if slot_height.replace(bounds.size.height)
                                                != bounds.size.height
                                            {
                                                cx.notify(owner);
                                            }
                                        },
                                    )
                                    .absolute()
                                    .size_full(),
                                )
                            })
                            .child(
                                el_input()
                                    .state(&self.input)
                                    .textarea(true)
                                    .borderless(true)
                                    .autosize_rows(1, 4)
                                    .flex_auto()
                                    .min_h_0()
                                    .when(self.expanded, |input| {
                                        input
                                            .absolute()
                                            .top_0()
                                            .left_0()
                                            .w_full()
                                            .h(self.slot_height.get())
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .debug_selector(|| "test-footer".into())
                            .flex_none()
                            .h(px(32.)),
                    )
            }
        }
        let (harness, view) = cx.add_window_view(|window, cx| Harness {
            input: cx.new(|cx| InputState::new(window, cx)),
            expanded: false,
            slot_height: Default::default(),
        });
        let state = harness.read_with(view, |harness, _| harness.input.clone());
        let scroll = state.read_with(view, |input, _| input.scroll.clone());
        let draw = |view: &mut gpui::VisualTestContext| {
            for _ in 0..3 {
                view.update(|window, cx| window.draw(cx).clear(cx));
            }
        };
        let set = |view: &mut gpui::VisualTestContext, value: String| {
            view.update(|window, cx| {
                state.update(cx, |input, cx| input.set_value(value, window, cx))
            });
            draw(view);
        };
        set(view, "short".into());
        let one_row = scroll.bounds().size.height;
        set(view, "word ".repeat(10));
        let wrapped = scroll.bounds().size.height;
        assert!(wrapped > one_row);
        assert_eq!(scroll.max_offset().y, px(0.));
        set(view, "word ".repeat(100));
        let capped = scroll.bounds();
        assert!(capped.size.height >= wrapped);
        assert!(scroll.max_offset().y > px(0.));
        assert!(capped.bottom() <= view.debug_bounds("test-footer").unwrap().top());
        view.update(|_, cx| {
            harness.update(cx, |harness, cx| {
                harness.expanded = true;
                cx.notify();
            })
        });
        draw(view);
        assert!(
            scroll.bounds().size.height > capped.size.height,
            "expanded {:?}, collapsed {:?}, footer {:?}",
            scroll.bounds(),
            capped,
            view.debug_bounds("test-footer")
        );
        assert!(scroll.bounds().bottom() <= view.debug_bounds("test-footer").unwrap().top());
        view.update(|_, cx| {
            harness.update(cx, |harness, cx| {
                harness.expanded = false;
                cx.notify();
            })
        });
        set(view, "short\n".into());
        assert!(scroll.bounds().size.height > one_row);
        assert!(scroll.bounds().size.height < capped.size.height);
        set(view, "short".into());
        assert_eq!(scroll.bounds().size.height, one_row);
    }

    #[gpui::test]
    fn overflowing_small_single_row_textarea_can_still_scroll(cx: &mut gpui::TestAppContext) {
        struct Harness(gpui::Entity<InputState>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(180.)).child(
                    el_input()
                        .state(&self.0)
                        .textarea(true)
                        .rows(1)
                        .size(InputSize::Small),
                )
            }
        }
        let (harness, view) = cx.add_window_view(|window, cx| {
            Harness(cx.new(|cx| {
                let mut input = InputState::new(window, cx);
                input.set_value("first\nsecond\nthird", window, cx);
                input
            }))
        });
        let state = harness.read_with(view, |harness, _| harness.0.clone());
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        let scroll = state.read_with(view, |state, _| state.scroll.clone());
        assert!(scroll.bounds().size.height < px(20.));
        assert!(scroll.max_offset().y > px(0.));
        view.simulate_event(gpui::ScrollEvent {
            position: scroll.bounds().center(),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-10.))),
            modifiers: Default::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        for _ in 0..2 {
            view.update(|window, cx| window.draw(cx).clear(cx));
        }
        assert!(scroll.offset().y < px(0.));
        let track = view.debug_bounds("scrollbar-track-v").unwrap();
        view.simulate_mouse_down(track.center(), MouseButton::Left, Default::default());
        let before = scroll.offset();
        view.simulate_mouse_move(track.center(), Some(MouseButton::Left), Default::default());
        view.simulate_mouse_up(track.center(), MouseButton::Left, Default::default());
        assert_eq!(scroll.offset(), before);
    }

    #[gpui::test]
    fn textarea_paste_reveals_the_caret_in_one_frame(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<InputState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .w(px(240.))
                    .child(el_input().state(&self.state).textarea(true).rows(3))
            }
        }
        let (harness, view) = cx.add_window_view(|window, cx| {
            cx.set_reduce_motion(true);
            Harness {
                state: cx.new(|cx| {
                    let mut input = InputState::new(window, cx);
                    input.set_value("hello", window, cx);
                    input
                }),
            }
        });
        view.simulate_resize(gpui::size(px(320.), px(240.)));
        let state = harness.read_with(view, |harness, _| harness.state.clone());
        let focus = state.read_with(view, |state, _| state.focus.clone());
        view.update(|window, cx| focus.focus(window, cx));
        view.update(|window, cx| window.draw(cx).clear(cx));
        // Replace the value the way a paste does, then paint once.
        let pasted = (0..20)
            .map(|index| format!("line {index}"))
            .collect::<Vec<_>>()
            .join("\n");
        view.update(|window, cx| {
            state.update(cx, |input, cx| {
                input.set_value(pasted, window, cx);
            });
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let (caret_y, viewport, offset) = state.read_with(view, |state, _| {
            let layout = state.layout.borrow().clone();
            let caret = layout
                .position_for_index(state.caret)
                .expect("caret has a layout position");
            (caret.y, state.scroll.bounds(), state.scroll.offset())
        });
        assert!(
            offset.y < px(0.),
            "the textarea should scroll to the pasted caret"
        );
        assert!(
            caret_y >= viewport.top() && caret_y <= viewport.bottom(),
            "caret {caret_y:?} should be inside {viewport:?}"
        );

        // Scrolling away from the caret must stay put; only a caret edit or
        // navigation requests a reveal.
        view.update(|_, cx| {
            state.update(cx, |state, _| {
                state.scroll.set_offset(gpui::point(px(0.), px(0.)));
            });
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            state.read_with(view, |state, _| state.scroll.offset().y),
            px(0.),
            "manual scrolling must not snap back to the caret"
        );

        // The thumb is transient: visible after a scroll, then faded out once
        // the idle window passes. The hover strip remains mounted so a pointer
        // approaching the edge can reveal it again.
        let previous = state.read_with(view, |state, _| state.scroll.offset().y);
        view.simulate_event(gpui::ScrollEvent {
            position: viewport.center(),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-30.))),
            modifiers: Default::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(state.read_with(view, |state, _| state.scroll.offset().y) < previous);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            view.debug_bounds("scrollbar-track-v").is_some(),
            "scrolling an overflowing textarea reveals its scrollbar"
        );
        let track = view
            .debug_bounds("scrollbar-track-v")
            .expect("the visible scrollbar has a track");
        view.update(|_, cx| {
            state.update(cx, |state, _| {
                state.scroll.set_offset(gpui::point(px(0.), px(0.)));
            });
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let click = gpui::point(
            track.origin.x + track.size.width / 2.,
            track.origin.y + track.size.height * 0.75,
        );
        view.simulate_mouse_down(click, MouseButton::Left, Default::default());
        view.simulate_mouse_up(click, MouseButton::Left, Default::default());
        view.simulate_mouse_move(gpui::point(px(300.), px(230.)), None, Default::default());
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            state.read_with(view, |state, _| state.scroll.offset().y) < px(0.),
            "clicking the track jumps the textarea toward that position"
        );
        let thumb = view.debug_bounds("scrollbar-thumb-v").unwrap();
        let outside = point(px(300.), px(230.));
        view.simulate_mouse_down(thumb.center(), MouseButton::Left, Default::default());
        view.simulate_mouse_move(outside, Some(MouseButton::Left), Default::default());
        let scroll = state.read_with(view, |state, _| state.scroll.clone());
        assert_eq!(scroll.offset().y, -scroll.max_offset().y);
        view.simulate_mouse_up(outside, MouseButton::Left, Default::default());
        view.simulate_mouse_move(viewport.center(), None, Default::default());
        assert_eq!(scroll.offset().y, -scroll.max_offset().y);
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.executor()
            .advance_clock(std::time::Duration::from_millis(1600));
        view.run_until_parked();
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            view.debug_bounds("scrollbar-track-v").is_none(),
            "the transient scrollbar fades out after the idle window"
        );

        let region = view
            .debug_bounds("scrollbar-region-v")
            .expect("the hover strip stays mounted while the field overflows");
        view.simulate_mouse_move(region.center(), None, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            view.debug_bounds("scrollbar-track-v").is_some(),
            "hovering the scrollbar strip reveals the track and thumb"
        );
    }

    #[gpui::test]
    fn ime_anchor_updates_only_when_the_caret_moves(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<InputState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let (harness, view) = cx.add_window_view(|window, cx| Harness {
            state: cx.new(|cx| InputState::new(window, cx)),
        });
        let first = gpui::Bounds::new(gpui::point(px(100.), px(50.)), gpui::size(px(1.5), px(21.)));
        let moved = gpui::Bounds::new(gpui::point(px(110.), px(50.)), gpui::size(px(1.5), px(21.)));
        view.update(|_, cx| {
            let state = &harness.read(cx).state;
            assert!(state.read(cx).update_ime_bounds(first));
            assert!(!state.read(cx).update_ime_bounds(first));
            assert!(state.read(cx).update_ime_bounds(moved));
            state.read(cx).clear_ime_bounds();
            assert!(state.read(cx).update_ime_bounds(moved));
        });
    }

    #[test]
    fn autosize_limits_are_explicit() {
        assert_eq!(el_input().autosize().autosize, Some((1, 0)));
        assert_eq!(
            el_input().textarea(true).autosize_rows(2, 5).autosize,
            Some((2, 5))
        );
        // A zero minimum still means one visible row.
        assert_eq!(el_input().autosize_rows(0, 0).autosize, Some((1, 0)));
    }

    #[test]
    fn radius_profiles_match_the_requested_native_scale() {
        assert_eq!(InputRadius::Off.pixels(32.), 0.);
        assert_eq!(InputRadius::Small.pixels(32.), 4.);
        assert_eq!(InputRadius::Default.pixels(32.), 8.);
        assert_eq!(InputRadius::Large.pixels(32.), 12.);
        assert_eq!(InputRadius::Round.pixels(32.), 16.);
        assert_eq!(InputRadius::Round.pixels(54.), 27.);
        assert_eq!(InputRadius::Default.pixels_for(InputSize::Small, 24.), 4.);
        assert_eq!(InputRadius::Default.pixels_for(InputSize::Default, 32.), 8.);
        assert_eq!(InputRadius::Large.pixels_for(InputSize::Small, 24.), 12.);
    }

    #[test]
    fn themed_input_radii_follow_size_but_preserve_explicit_shapes() {
        let theme = Theme::light().corner_radii(crate::CornerRadii {
            small_control: Some(3.),
            control: Some(7.),
            ..Default::default()
        });
        for (size, expected) in [
            (InputSize::Small, 3.),
            (InputSize::Default, 7.),
            (InputSize::Large, 7.),
        ] {
            let radius = InputRadius::themed_or(&theme, size, InputRadius::Small);
            assert_eq!(radius.themed_pixels(&theme, size, size.height()), expected);
        }
        assert_eq!(
            InputRadius::Off.themed_pixels(&theme, InputSize::Default, 32.),
            0.
        );
        assert_eq!(
            InputRadius::Small.themed_pixels(&theme, InputSize::Default, 32.),
            4.
        );
        assert_eq!(
            InputRadius::Round.themed_pixels(&theme, InputSize::Default, 32.),
            16.
        );
        assert_eq!(
            InputRadius::themed_or(&Theme::light(), InputSize::Large, InputRadius::Small),
            InputRadius::Default
        );
    }

    #[test]
    fn style_and_mode_setters_are_independent() {
        let active = rgb(0x67c23a);
        let text = rgb(0x303133);
        let thumb: Hsla = rgb(0x666666).into();
        let track = Hsla { a: 0.05, ..thumb };
        let input = el_input()
            .small()
            .radius_off()
            .active_color(gpui::Hsla::from(active))
            .outline(true)
            .text_color(text)
            .readonly(true)
            .textarea(true)
            .rows(4)
            .scrollbar_color(thumb)
            .scrollbar_track_color(track);
        assert_eq!(input.size, InputSize::Small);
        assert_eq!(input.radius, InputRadius::Off);
        assert!(input.active_border_color.is_some());
        assert!(input.outline);
        assert_eq!(input.text_color, Some(text));
        assert!(input.readonly);
        assert!(input.textarea);
        assert_eq!(input.rows, 4);
        assert_eq!(input.scrollbar_color, Some(thumb));
        assert_eq!(input.scrollbar_track_color, Some(track));
    }

    #[gpui::test]
    fn ime_bounds_use_window_coordinates_and_points_round_trip(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<InputState>,
            text: Option<gpui::StyledText>,
            layout: TextLayout,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(100.)).child(self.text.take().unwrap())
            }
        }
        let (harness, view) = cx.add_window_view(|window, cx| {
            let text = gpui::StyledText::new("abc");
            let layout = text.layout().clone();
            Harness {
                state: cx.new(|cx| InputState::new(window, cx)),
                text: Some(text),
                layout,
            }
        });
        view.update(|window, cx| {
            window.draw(cx).clear(cx);
            let state = harness.read(cx).state.clone();
            let layout = harness.read(cx).layout.clone();
            state.update(cx, |state, _| {
                *state.props.borrow_mut() = InputProps {
                    value: "abc".into(),
                    maxlength: None,
                    readonly: false,
                    disabled: false,
                };
                *state.layout.borrow_mut() = layout.clone();
            });
            let start = layout.position_for_index(1).unwrap();
            let end = layout.position_for_index(2).unwrap();

            use gpui::InputHandler as _;
            let mut handler = InputHandlerImpl {
                state: state.clone(),
            };
            let range = handler.bounds_for_range(1..2, window, cx).unwrap();
            assert_eq!(range.origin, start);
            assert!(start.x >= px(100.));
            assert_eq!(
                handler.character_index_for_point(end + gpui::point(px(1.), px(0.)), window, cx),
                Some(2)
            );
        });
    }

    #[gpui::test]
    fn prefixed_input_maps_window_clicks_to_text_offsets(cx: &mut gpui::TestAppContext) {
        struct Harness(Rc<RefCell<String>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let value = self.0.clone();
                let current = value.borrow().clone();
                div().p(px(40.)).w(px(400.)).child(
                    el_input()
                        .id("prefixed-input")
                        .value(current)
                        .prefix(div().w(px(24.)).child("P"))
                        .oninput(move |reported, _, _| *value.borrow_mut() = reported.to_string()),
                )
            }
        }
        let value = Rc::new(RefCell::new("abc".into()));
        let (_, view) = cx.add_window_view({
            let value = value.clone();
            move |_, _| Harness(value)
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        // The text starts after the 40 px page offset, 12 px field padding,
        // and the 24 px prefix plus its 8 px margin. Click inside "b".
        view.simulate_mouse_down(
            gpui::point(px(100.), px(56.)),
            MouseButton::Left,
            Modifiers::default(),
        );
        type_text(view, "X");
        assert_eq!(value.borrow().as_str(), "aXbc");
    }

    #[gpui::test]
    fn input_handler_prefers_ime_only_when_editable(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<InputState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let (harness, view) = cx.add_window_view(|window, cx| Harness {
            state: cx.new(|cx| InputState::new(window, cx)),
        });
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            let mut handler = InputHandlerImpl {
                state: state.clone(),
            };
            use gpui::InputHandler as _;
            assert!(handler.prefers_ime_for_printable_keys(window, cx));
            state.update(cx, |state, _| {
                state.props.borrow_mut().readonly = true;
            });
            assert!(!handler.prefers_ime_for_printable_keys(window, cx));
            state.update(cx, |state, _| {
                state.props.borrow_mut().readonly = false;
                state.props.borrow_mut().disabled = true;
            });
            assert!(!handler.prefers_ime_for_printable_keys(window, cx));
        });
    }

    #[gpui::test]
    fn input_handler_applies_platform_selection_changes(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<InputState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let (harness, view) = cx.add_window_view(|window, cx| {
            let state = cx.new(|cx| InputState::new(window, cx));
            state.update(cx, |state, _| {
                *state.props.borrow_mut() = InputProps {
                    value: "a你b".into(),
                    maxlength: None,
                    readonly: false,
                    disabled: false,
                };
                state.caret = 1;
                state.anchor = 1;
            });
            Harness { state }
        });
        use gpui::InputHandler as _;
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            let mut handler = InputHandlerImpl {
                state: state.clone(),
            };
            handler.set_selected_text_range(1..2, window, cx);
            assert_eq!(state.read(cx).selection(), 1..4);
            assert_eq!(state.read(cx).caret, 4);
            assert_eq!(state.read(cx).anchor, 1);
        });
    }

    #[gpui::test]
    fn ime_selection_is_relative_to_preedit_and_caret_stays_after_existing_text(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Harness(gpui::Entity<InputState>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let (harness, view) = cx.add_window_view(|window, cx| {
            let state = cx.new(|cx| InputState::new(window, cx));
            state.update(cx, |state, _| {
                *state.props.borrow_mut() = InputProps {
                    value: "你好结尾x".into(),
                    maxlength: None,
                    readonly: false,
                    disabled: false,
                };
                state.caret = "你好".len();
                state.anchor = state.caret;
            });
            Harness(state)
        });
        use gpui::InputHandler as _;
        view.update(|window, cx| {
            let state = harness.read(cx).0.clone();
            let mut handler = InputHandlerImpl {
                state: state.clone(),
            };
            let insertion = "你好".len();
            handler.replace_and_mark_text_in_range(
                Some(utf8_to_utf16("你好结尾x", insertion)..utf8_to_utf16("你好结尾x", insertion)),
                "你好",
                Some(2..2),
                window,
                cx,
            );
            assert_eq!(
                state.read(cx).props.borrow().value.as_ref(),
                "你好你好结尾x"
            );
            assert_eq!(
                state.read(cx).marked,
                Some(insertion..insertion + "你好".len())
            );
            assert_eq!(
                state.read(cx).selection(),
                insertion + "你好".len()..insertion + "你好".len()
            );
            assert_eq!(state.read(cx).caret, insertion + "你好".len());

            handler.replace_and_mark_text_in_range(None, "你好世界", Some(4..4), window, cx);
            assert_eq!(
                state.read(cx).props.borrow().value.as_ref(),
                "你好你好世界结尾x"
            );
            assert_eq!(
                state.read(cx).marked,
                Some(insertion..insertion + "你好世界".len())
            );
            assert_eq!(
                state.read(cx).selection(),
                insertion + "你好世界".len()..insertion + "你好世界".len()
            );
            let caret = insertion + "你好世界".len();
            assert_eq!(state.read(cx).caret, caret);
            assert_eq!(state.read(cx).marked, Some(insertion..caret));

            handler.replace_text_in_range(None, "你好世界", window, cx);
            assert_eq!(
                state.read(cx).props.borrow().value.as_ref(),
                "你好你好世界结尾x"
            );
            assert_eq!(state.read(cx).marked, None);
            assert_eq!(state.read(cx).caret, caret);
        });
    }

    #[gpui::test]
    fn ime_composition_is_optimistic_and_commits_once(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<InputState>,
            reported: Rc<RefCell<Vec<String>>>,
            events: Rc<RefCell<Vec<String>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let reported = Rc::new(RefCell::new(Vec::new()));
        let events = Rc::new(RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let reported = reported.clone();
            let events = events.clone();
            move |window, cx| {
                let reported_for_handler = reported.clone();
                let events_for_handler = events.clone();
                let state = cx.new(|cx| InputState::new(window, cx));
                state.update(cx, |state, _| {
                    *state.props.borrow_mut() = InputProps {
                        value: "".into(),
                        maxlength: None,
                        readonly: false,
                        disabled: false,
                    };
                    *state.handlers.borrow_mut() = Some(Rc::new(InputHandlers {
                        oninput: Some(Rc::new(move |value, _, _| {
                            reported_for_handler.borrow_mut().push(value.to_string());
                        })),
                        onchange: None,
                        onfocus: None,
                        onblur: None,
                        onclear: None,
                        onkeydown: None,
                        onmousedown: None,
                        onpaste: None,
                        oncompositionstart: Some(Rc::new({
                            let events = events_for_handler.clone();
                            move |_, _| {
                                events.borrow_mut().push("start".into());
                            }
                        })),
                        oncompositionupdate: Some(Rc::new({
                            let events = events_for_handler.clone();
                            move |value, _, _| {
                                events.borrow_mut().push(format!("update:{value}"));
                            }
                        })),
                        oncompositionend: Some(Rc::new({
                            let events = events_for_handler.clone();
                            move |value, _, _| {
                                events.borrow_mut().push(format!("end:{value}"));
                            }
                        })),
                    }));
                });
                Harness {
                    state,
                    reported,
                    events,
                }
            }
        });
        use gpui::InputHandler as _;
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            let reported = harness.read(cx).reported.clone();
            let events = harness.read(cx).events.clone();
            let mut handler = InputHandlerImpl {
                state: state.clone(),
            };
            state.read(cx).suggestion_policy.set(SuggestionPolicy {
                enabled: true,
                multiline: false,
            });
            handler.replace_and_mark_text_in_range(Some(0..0), "你", None, window, cx);
            let provider: TextSuggestions =
                Rc::new(|_, _| panic!("must not call a provider during composition"));
            assert!(suggestion_items(&state, &provider, crate::Locale::default(), cx).is_empty());
            assert!(reported.borrow().is_empty());
            assert_eq!(state.read(cx).props.borrow().value.as_ref(), "你");
            assert_eq!(state.read(cx).marked, Some(0..3));

            // Linux and Wayland pass None again: replace the marked preedit,
            // not insert a second copy after it.
            handler.replace_and_mark_text_in_range(None, "你好", None, window, cx);
            assert!(reported.borrow().is_empty());
            assert_eq!(state.read(cx).props.borrow().value.as_ref(), "你好");
            assert_eq!(state.read(cx).marked, Some(0..6));
            assert_eq!(
                events.borrow().as_slice(),
                ["start", "update:你", "update:你好"]
            );

            handler.unmark_text(window, cx);
            assert_eq!(reported.borrow().as_slice(), ["你好"]);
            assert_eq!(events.borrow().last().map(String::as_str), Some("end:你好"));
            // A later unmark cannot report the same composition twice.
            handler.unmark_text(window, cx);
            assert_eq!(reported.borrow().len(), 1);

            // The platform's normal commit path is replace_text_in_range with
            // None, followed by unmark. It must replace the preedit and emit
            // end -> input exactly once.
            handler.replace_and_mark_text_in_range(None, "世", None, window, cx);
            handler.replace_text_in_range(None, "世界", window, cx);
            assert_eq!(state.read(cx).props.borrow().value.as_ref(), "你好世界");
            assert_eq!(state.read(cx).marked, None);
            assert_eq!(reported.borrow().as_slice(), ["你好", "你好世界"]);
            assert_eq!(events.borrow().last().map(String::as_str), Some("end:世界"));
            handler.unmark_text(window, cx);
            assert_eq!(reported.borrow().len(), 2);
        });
    }

    #[gpui::test]
    fn textarea_handles_newlines_and_visual_line_navigation(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell as StdCell;
        struct Harness(Rc<StdCell<String>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let value = self.0.clone();
                let current = value.borrow().clone();
                div().w(px(300.)).child(
                    el_input()
                        .id("textarea")
                        .value(current)
                        .textarea(true)
                        .rows(3)
                        .oninput(move |reported, _, _| {
                            *value.borrow_mut() = reported.to_string();
                        }),
                )
            }
        }
        let value = Rc::new(StdCell::new("ab\ncd".into()));
        let (_, view) = cx.add_window_view({
            let value = value.clone();
            move |_, _| Harness(value)
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_mouse_down(
            gpui::point(px(20.), px(10.)),
            MouseButton::Left,
            Modifiers::default(),
        );
        press_primary_key(view, "a");
        press_key(view, "end");
        press_key(view, "up");
        type_text(view, "X");
        assert_eq!(value.borrow().as_str(), "abX\ncd");

        press_key(view, "down");
        type_text(view, "Y");
        assert_eq!(value.borrow().as_str(), "abX\ncdY");

        press_key(view, "home");
        type_text(view, "Z");
        assert_eq!(value.borrow().as_str(), "abX\nZcdY");

        press_key(view, "enter");
        assert_eq!(value.borrow().as_str(), "abX\nZ\ncdY");
    }

    #[gpui::test]
    fn overlong_values_can_shrink_but_cannot_grow(cx: &mut gpui::TestAppContext) {
        struct Harness(Rc<RefCell<String>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let value = self.0.clone();
                let current = value.borrow().clone();
                div().w(px(400.)).child(
                    el_input()
                        .id("overlong")
                        .value(current)
                        .maxlength(10)
                        .oninput(move |reported, _, _| *value.borrow_mut() = reported.to_string()),
                )
            }
        }
        let value = Rc::new(RefCell::new("abcdefghijk".into()));
        let (_, view) = cx.add_window_view({
            let value = value.clone();
            move |_, _| Harness(value)
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_mouse_down(
            gpui::point(px(380.), px(16.)),
            MouseButton::Left,
            Modifiers::default(),
        );
        press_key(view, "end");
        press_key(view, "backspace");
        assert_eq!(value.borrow().as_str(), "abcdefghij");

        // Once the value reaches the limit, normal insertion is blocked.
        type_text(view, "X");
        assert_eq!(value.borrow().as_str(), "abcdefghij");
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

    fn press_primary_key(view: &mut gpui::VisualTestContext, key: &str) {
        let key = if cfg!(target_os = "macos") {
            format!("cmd-{key}")
        } else {
            format!("ctrl-{key}")
        };
        press_key(view, &key);
    }

    #[gpui::test]
    fn primary_backspace_deletes_to_the_start_of_the_field(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell as StdCell;
        struct Harness(Rc<StdCell<String>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let value = self.0.clone();
                let current = value.borrow().clone();
                div().w(px(300.)).child(
                    el_input()
                        .id("primary-backspace")
                        .value(current)
                        .oninput(move |reported, _, _| *value.borrow_mut() = reported.to_string()),
                )
            }
        }
        let value = Rc::new(StdCell::new(String::from("hello world")));
        let (_, view) = cx.add_window_view({
            let value = value.clone();
            move |_, _| Harness(value)
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_mouse_down(
            gpui::point(px(180.), px(16.)),
            MouseButton::Left,
            Modifiers::default(),
        );
        press_primary_key(view, "backspace");
        assert!(value.borrow().is_empty());
    }

    #[gpui::test]
    fn edit_menu_cuts_selected_text_and_restores_focus(cx: &mut gpui::TestAppContext) {
        struct Harness(Rc<RefCell<String>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let value = self.0.clone();
                let current = value.borrow().clone();
                div().w(px(300.)).child(
                    el_input()
                        .id("edit-menu-test")
                        .value(current)
                        .oninput(move |reported, _, _| *value.borrow_mut() = reported.to_string()),
                )
            }
        }
        let text = Rc::new(RefCell::new(String::from("selected")));
        let (_, view) = cx.add_window_view({
            let text = text.clone();
            move |_, _| Harness(text)
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_click(point(px(20.), px(16.)), Default::default());
        press_key(
            view,
            if cfg!(target_os = "macos") {
                "cmd-a"
            } else {
                "ctrl-a"
            },
        );
        view.update(|window, cx| window.draw(cx).clear(cx));
        press_key(view, "shift-f10");
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        assert!(view.debug_bounds("dropdown-menu").is_some());
        press_key(view, "enter");
        assert!(text.borrow().is_empty());
        view.update(|_, cx| {
            assert_eq!(
                cx.read_from_clipboard()
                    .and_then(|item| item.text())
                    .as_deref(),
                Some("selected")
            )
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        type_text(view, "X");
        assert_eq!(text.borrow().as_str(), "X");
    }

    #[gpui::test]
    fn edit_menu_closes_on_left_press_inside_input(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .w(px(300.))
                    .child(el_input().id("edit-menu-dismiss-test"))
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        let position = point(px(20.), px(16.));
        view.simulate_mouse_move(position, None, Default::default());
        view.simulate_mouse_down(position, MouseButton::Right, Default::default());
        view.simulate_mouse_up(position, MouseButton::Right, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        assert!(view.debug_bounds("dropdown-menu").is_some());
        let left_position = point(px(280.), px(16.));
        view.simulate_mouse_move(left_position, None, Default::default());
        view.simulate_mouse_down(left_position, MouseButton::Left, Default::default());
        view.simulate_mouse_up(left_position, MouseButton::Left, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("dropdown-menu").is_none());
    }

    #[gpui::test]
    fn host_text_suggestions_replace_only_the_target_and_are_undoable(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Harness {
            text: Rc<RefCell<String>>,
            requests: Rc<RefCell<Vec<String>>>,
            mode: Rc<Cell<u8>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let text = self.text.clone();
                let value = text.borrow().clone();
                let requests = self.requests.clone();
                let input = el_input()
                    .id("suggestions-test")
                    .value(value)
                    .password(self.mode.get() == 1)
                    .readonly(self.mode.get() == 2)
                    .text_suggestions(move |text, _| {
                        requests.borrow_mut().push(text.to_string());
                        vec!["the".into(), "the".into(), "invalid\nline".into()]
                    })
                    .oninput(move |value, _, _| *text.borrow_mut() = value.to_string());
                div().w(px(300.)).child(input)
            }
        }
        let text = Rc::new(RefCell::new(String::from("🎵 teh")));
        let requests = Rc::new(RefCell::new(Vec::new()));
        let mode = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view(|_, _| Harness {
            text: text.clone(),
            requests: requests.clone(),
            mode: mode.clone(),
        });
        let draw = |view: &mut gpui::VisualTestContext| {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        };
        draw(view);
        view.simulate_click(point(px(20.), px(16.)), Default::default());
        press_key(view, "end");
        draw(view);
        assert!(requests.borrow().is_empty());
        press_key(view, "shift-f10");
        draw(view);
        assert_eq!(requests.borrow().as_slice(), ["teh"]);
        assert!(view.debug_bounds("dropdown-item-4").is_some());
        assert!(view.debug_bounds("dropdown-item-5").is_none());
        press_key(view, "end");
        press_key(view, "enter");
        draw(view);
        assert_eq!(text.borrow().as_str(), "🎵 the");
        press_key(
            view,
            if cfg!(target_os = "macos") {
                "cmd-z"
            } else {
                "ctrl-z"
            },
        );
        draw(view);
        assert_eq!(text.borrow().as_str(), "🎵 teh");
        press_key(view, "shift-f10");
        draw(view);
        assert_eq!(requests.borrow().len(), 2);
        // A controlled edit while the menu is open invalidates its old suggestion.
        *text.borrow_mut() = "🎵 new".into();
        draw(view);
        press_key(view, "end");
        press_key(view, "enter");
        draw(view);
        assert_eq!(text.borrow().as_str(), "🎵 new");

        for restricted in [1, 2] {
            mode.set(restricted);
            draw(view);
            view.simulate_click(point(px(20.), px(16.)), Default::default());
            press_key(view, "end");
            press_key(view, "shift-f10");
            draw(view);
            assert!(view.debug_bounds("dropdown-item-4").is_none());
            press_key(view, "escape");
            draw(view);
        }
        assert_eq!(requests.borrow().len(), 2);
    }

    #[gpui::test]
    fn host_edits_inside_entity_update_are_undoable(cx: &mut gpui::TestAppContext) {
        struct Harness {
            input: gpui::Entity<InputState>,
            reported: Rc<RefCell<Vec<SharedString>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let input = self.input.clone();
                let reported = self.reported.clone();
                el_input().state(&self.input).oninput(move |value, _, cx| {
                    // GPUI panics if the input entity is still being updated.
                    assert!(!input.read(cx).value().is_empty());
                    reported.borrow_mut().push(value);
                })
            }
        }
        let reported = Rc::new(RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view(|window, cx| {
            let input = cx.new(|cx| {
                let mut input = InputState::new(window, cx);
                input.set_value("/技 🎵", window, cx);
                input
            });
            Harness {
                input,
                reported: reported.clone(),
            }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.update(|window, cx| {
            let input = harness.read(cx).input.clone();
            input.update(cx, |state, cx| {
                state.replace_text_in_range(Some(0..2), "/技能", window, cx);
                assert_eq!(state.value().as_ref(), "/技能 🎵");
                assert_eq!(state.cursor(), "/技能".len());
                state.insert_text("!", window, cx);
                assert_eq!(state.value().as_ref(), "/技能! 🎵");
                assert!(reported.borrow().is_empty());
            });
        });
        view.run_until_parked();
        assert_eq!(
            reported
                .borrow()
                .iter()
                .map(|value| value.as_ref())
                .collect::<Vec<_>>(),
            ["/技能 🎵", "/技能! 🎵"]
        );
        view.update(|window, cx| {
            let input = harness.read(cx).input.clone();
            assert!(apply_history(&input, true, window, cx));
            assert_eq!(input.read(cx).value().as_ref(), "/技能 🎵");
            assert!(apply_history(&input, true, window, cx));
            assert_eq!(input.read(cx).value().as_ref(), "/技 🎵");
        });
    }

    #[test]
    fn suggestion_target_rejects_offsets_inside_utf8_scalars() {
        let text = "🎵 café";
        assert_eq!(suggestion_target(text, 8..8), Some(5..10));
        assert_eq!(suggestion_target(text, 9..9), None);
        assert_eq!(suggestion_target(text, 9..10), None);
        assert_eq!(suggestion_target(text, 10..10), Some(5..10));
    }

    #[gpui::test]
    fn undo_and_redo_group_typing_and_restore_selection(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell as StdCell;
        struct Harness(Rc<StdCell<String>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let value = self.0.clone();
                let current = value.borrow().clone();
                div().w(px(400.)).child(
                    el_input()
                        .id("undo")
                        .value(current)
                        .oninput(move |reported, _, _| *value.borrow_mut() = reported.to_string()),
                )
            }
        }
        let value = Rc::new(StdCell::new(String::new()));
        let (_, view) = cx.add_window_view({
            let value = value.clone();
            move |_, _| Harness(value)
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_mouse_down(
            gpui::point(px(20.), px(16.)),
            MouseButton::Left,
            Modifiers::default(),
        );
        type_text(view, "ab");
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(value.borrow().as_str(), "ab");

        // One undo removes the whole typing run, one redo brings it back.
        press_primary_key(view, "z");
        assert_eq!(value.borrow().as_str(), "");
        press_key(
            view,
            if cfg!(target_os = "macos") {
                "cmd-shift-z"
            } else {
                "ctrl-shift-z"
            },
        );
        assert_eq!(value.borrow().as_str(), "ab");

        // Replacing a selection and undoing restores the selection as well as
        // the text.
        press_primary_key(view, "a");
        type_text(view, "x");
        assert_eq!(value.borrow().as_str(), "x");
        press_primary_key(view, "z");
        assert_eq!(value.borrow().as_str(), "ab");
        press_primary_key(view, "z");
        assert_eq!(value.borrow().as_str(), "");
        press_key(
            view,
            if cfg!(target_os = "macos") {
                "cmd-shift-z"
            } else {
                "ctrl-y"
            },
        );
        assert_eq!(value.borrow().as_str(), "ab");
    }

    #[gpui::test]
    fn single_line_paste_drops_line_breaks(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell as StdCell;
        struct Harness(Rc<StdCell<String>>);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let value = self.0.clone();
                let current = value.borrow().clone();
                div().w(px(400.)).child(
                    el_input()
                        .id("paste")
                        .value(current)
                        .oninput(move |reported, _, _| *value.borrow_mut() = reported.to_string()),
                )
            }
        }
        let value = Rc::new(StdCell::new(String::new()));
        let (_, view) = cx.add_window_view({
            let value = value.clone();
            move |_, _| Harness(value)
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_mouse_down(
            gpui::point(px(20.), px(16.)),
            MouseButton::Left,
            Modifiers::default(),
        );
        view.update(|_, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string("a\r\nb\nc".into()));
        });
        press_primary_key(view, "v");
        assert_eq!(
            value.borrow().as_str(),
            "abc",
            "a single-line input drops pasted line breaks"
        );
        assert_eq!(
            view.update(|_, cx| cx.read_from_clipboard())
                .and_then(|item| item.text()),
            Some("a\r\nb\nc".into()),
            "clipboard content itself must not be rewritten"
        );
    }

    #[gpui::test]
    fn a_composition_is_one_undo_group(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<InputState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let (harness, view) = cx.add_window_view(|window, cx| Harness {
            state: cx.new(|cx| InputState::new(window, cx)),
        });
        use gpui::InputHandler as _;
        view.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            let mut handler = InputHandlerImpl {
                state: state.clone(),
            };
            handler.replace_and_mark_text_in_range(Some(0..0), "你", None, window, cx);
            handler.replace_text_in_range(None, "你好", window, cx);
            assert_eq!(state.read(cx).props.borrow().value.as_ref(), "你好");
            assert!(
                apply_history(&state, true, window, cx),
                "a composition records one undo step"
            );
            assert_eq!(state.read(cx).props.borrow().value.as_ref(), "");
            assert!(apply_history(&state, false, window, cx));
            assert_eq!(state.read(cx).props.borrow().value.as_ref(), "你好");
        });
    }

    #[gpui::test]
    fn typing_selecting_and_clearing_report_through_the_handlers(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell as StdCell;
        struct Harness {
            value: Rc<StdCell<String>>,
            committed: Rc<StdCell<String>>,
            cleared: Rc<StdCell<bool>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let value = self.value.clone();
                let committed = self.committed.clone();
                let cleared = self.cleared.clone();
                let current = value.borrow().clone();
                div().id("input-harness").w(px(400.)).child(
                    el_input()
                        .id("typed")
                        .value(current)
                        .placeholder("Type here")
                        .clearable(true)
                        .oninput(move |reported, _, _| *value.borrow_mut() = reported.to_string())
                        .onchange(move |reported, _, _| {
                            *committed.borrow_mut() = reported.to_string()
                        })
                        .onclear(move |_, _, _| *cleared.borrow_mut() = true),
                )
            }
        }
        let value = Rc::new(StdCell::new(String::new()));
        let committed = Rc::new(StdCell::new(String::new()));
        let cleared = Rc::new(StdCell::new(false));
        let (_, view) = cx.add_window_view({
            let value = value.clone();
            let committed = committed.clone();
            let cleared = cleared.clone();
            move |_, _| Harness {
                value,
                committed,
                cleared,
            }
        });
        let draw = |view: &mut gpui::VisualTestContext| {
            view.update(|window, cx| window.draw(cx).clear(cx));
        };
        draw(view);

        // Click the field to focus it, then type.
        view.simulate_mouse_down(
            gpui::point(px(20.), px(16.)),
            MouseButton::Left,
            Modifiers::default(),
        );
        type_text(view, "hi");
        assert_eq!(value.borrow().as_str(), "hi");

        // Select all with Ctrl+A, then typing replaces the selection.
        let primary_a = view.update(|_, cx| {
            let key = if cfg!(target_os = "macos") {
                "cmd-a"
            } else {
                "ctrl-a"
            };
            gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap()
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: primary_a,
            is_held: false,
            prefer_character_input: false,
        });
        type_text(view, "yo");
        assert_eq!(value.borrow().as_str(), "yo");

        // Backspace deletes, and the left arrow then moves the caret without
        // editing.
        let backspace = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os("backspace", cx.platform_info().os).unwrap()
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: backspace,
            is_held: false,
            prefer_character_input: false,
        });
        assert_eq!(value.borrow().as_str(), "y");

        // The clear button sits at the field's right edge.
        view.simulate_mouse_down(
            gpui::point(px(382.), px(16.)),
            MouseButton::Left,
            Modifiers::default(),
        );
        assert_eq!(value.borrow().as_str(), "");
        assert!(*cleared.borrow());

        // Blur reports the committed value.
        view.simulate_mouse_down(
            gpui::point(px(20.), px(80.)),
            MouseButton::Left,
            Modifiers::default(),
        );
        assert_eq!(committed.borrow().as_str(), "");
    }

    #[gpui::test]
    fn fields_are_keyboard_tab_stops(cx: &mut gpui::TestAppContext) {
        struct Harness;
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .p(px(20.))
                    .child(el_input().id("first"))
                    .child(div().h(px(20.)))
                    .child(el_input().id("second"))
            }
        }
        let (_harness, view) = cx.add_window_view(|_window, _cx| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_click(gpui::point(px(40.), px(36.)), Modifiers::default());
        let first = view.update(|window, cx| window.focused(cx));
        view.update(|window, cx| window.focus_next(cx));
        assert_ne!(
            view.update(|window, cx| window.focused(cx)),
            first,
            "Tab must move focus between fields"
        );
        view.update(|window, cx| window.focus_prev(cx));
        assert_eq!(
            view.update(|window, cx| window.focused(cx)),
            first,
            "Shift+Tab returns to the first field"
        );
    }

    fn type_text(view: &mut gpui::VisualTestContext, text: &str) {
        for char in text.chars() {
            view.simulate_event(gpui::KeyDownEvent {
                keystroke: gpui::Keystroke {
                    modifiers: Modifiers::default(),
                    key: char.to_string(),
                    key_char: Some(char.to_string()),
                },
                is_held: false,
                prefer_character_input: false,
            });
        }
    }
}

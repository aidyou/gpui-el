//! Element Plus ColorPicker.
//!
//! Follows `color-picker.vue`, `color-picker.ts`, `color-picker.scss`, and
//! `color-picker-panel.scss`: a square swatch, saturation/value panel, hue and
//! alpha sliders, predefined colors, and clear/confirm actions. Presets are
//! host-supplied; use distinct hue families so each swatch opens a visibly
//! different saturation/value panel (achromatic colors share hue 0). The panel uses
//! HSV directly, which is appropriate for a simple screen color picker.
//!
//! Native differences: custom popper configuration and imperative exposes are
//! not mapped; dragging is tracked while the pointer remains over the control.

use std::{pin::Pin, rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, Pixels, RenderOnce, SharedString, Subscription, Window, anchored, deferred,
    div, point, prelude::*, px, rgb,
};

use crate::{InputSize, Locale, Theme, el_button, el_component_icon, el_input, layers};

/// Output format for committed ColorPicker values.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ColorFormat {
    #[default]
    Hex,
    Rgb,
    Rgba,
}

/// The platform service requested by an optional ColorPicker host adapter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ColorPickerSource {
    /// An accepted color commits and closes the picker.
    SystemPanel,
    /// A sampled color updates the draft; the user still confirms in the picker.
    Eyedropper,
}

type HostColorFuture = Pin<Box<dyn Future<Output = Option<gpui::Rgba>>>>;
type HostColorProvider = Rc<dyn Fn(gpui::Rgba, &mut Window, &mut App) -> HostColorFuture>;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Color {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

impl Color {
    const PRIMARY: Self = Self {
        r: 64. / 255.,
        g: 158. / 255.,
        b: 1.,
        a: 1.,
    };

    fn to_hsv(self) -> (f32, f32, f32) {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        let delta = max - min;
        let mut hue = if delta == 0. {
            0.
        } else if max == self.r {
            60. * (((self.g - self.b) / delta).rem_euclid(6.))
        } else if max == self.g {
            60. * (((self.b - self.r) / delta) + 2.)
        } else {
            60. * (((self.r - self.g) / delta) + 4.)
        };
        if hue < 0. {
            hue += 360.;
        }
        let saturation = if max == 0. { 0. } else { delta / max };
        (hue / 360., saturation, max)
    }

    fn from_hsv(hue: f32, saturation: f32, value: f32, alpha: f32) -> Self {
        let hue = hue.rem_euclid(1.) * 6.;
        let sector = hue.floor() as i32;
        let fraction = hue - sector as f32;
        let p = value * (1. - saturation);
        let q = value * (1. - fraction * saturation);
        let t = value * (1. - (1. - fraction) * saturation);
        let (r, g, b) = match sector.rem_euclid(6) {
            0 => (value, t, p),
            1 => (q, value, p),
            2 => (p, value, t),
            3 => (p, q, value),
            4 => (t, p, value),
            _ => (value, p, q),
        };
        Self { r, g, b, a: alpha }
    }

    fn parse(value: &str) -> Option<Self> {
        let value = value.trim();
        if let Some(hex) = value.strip_prefix('#') {
            let digits = hex.len();
            if !hex.chars().all(|ch| ch.is_ascii_hexdigit()) {
                return None;
            }
            let channel = |start: usize, end: usize| {
                u8::from_str_radix(hex.get(start..end)?, 16)
                    .ok()
                    .map(|v| v as f32 / 255.)
            };
            let nibble = |index: usize| {
                u8::from_str_radix(hex.get(index..index + 1)?, 16)
                    .ok()
                    .map(|value| value * 17)
            };
            return match digits {
                3 => Some(Self {
                    r: nibble(0)? as f32 / 255.,
                    g: nibble(1)? as f32 / 255.,
                    b: nibble(2)? as f32 / 255.,
                    a: 1.,
                }),
                4 => Some(Self {
                    r: nibble(0)? as f32 / 255.,
                    g: nibble(1)? as f32 / 255.,
                    b: nibble(2)? as f32 / 255.,
                    a: nibble(3)? as f32 / 255.,
                }),
                6 => Some(Self {
                    r: channel(0, 2)?,
                    g: channel(2, 4)?,
                    b: channel(4, 6)?,
                    a: 1.,
                }),
                8 => Some(Self {
                    r: channel(0, 2)?,
                    g: channel(2, 4)?,
                    b: channel(4, 6)?,
                    a: channel(6, 8)?,
                }),
                _ => None,
            };
        }
        let inner = value
            .strip_prefix("rgb(")
            .or_else(|| value.strip_prefix("rgba("))
            .and_then(|value| value.strip_suffix(')'))?;
        let mut parts = inner.split(',').map(str::trim);
        let channel = |part: Option<&str>| -> Option<f32> {
            let part = part?;
            let number = part.split('/').next()?.trim_end_matches('%');
            let value = number.parse::<f32>().ok()?;
            Some(
                if part.ends_with('%') {
                    value / 100.
                } else {
                    value / 255.
                }
                .clamp(0., 1.),
            )
        };
        Some(Self {
            r: channel(parts.next())?,
            g: channel(parts.next())?,
            b: channel(parts.next())?,
            a: parts
                .next()
                .and_then(|part| {
                    let part = part.split('/').nth(1).unwrap_or(part);
                    part.trim_end_matches('%').parse::<f32>().ok().map(|value| {
                        if part.ends_with('%') {
                            value / 100.
                        } else {
                            value
                        }
                    })
                })
                .unwrap_or(1.)
                .clamp(0., 1.),
        })
    }

    fn format(self, format: ColorFormat, show_alpha: bool) -> SharedString {
        let r = (self.r.clamp(0., 1.) * 255.).round() as u8;
        let g = (self.g.clamp(0., 1.) * 255.).round() as u8;
        let b = (self.b.clamp(0., 1.) * 255.).round() as u8;
        // A hidden alpha channel never reaches the output: with alpha disabled
        // the picker stays opaque instead of emitting Hex8 or a fractional
        // rgba that the host did not ask for.
        let alpha = if show_alpha { self.a.clamp(0., 1.) } else { 1. };
        let a = (alpha * 255.).round() as u8;
        match format {
            ColorFormat::Hex if show_alpha => format!("#{r:02x}{g:02x}{b:02x}{a:02x}").into(),
            ColorFormat::Hex => format!("#{r:02x}{g:02x}{b:02x}").into(),
            ColorFormat::Rgb => format!("rgb({r}, {g}, {b})").into(),
            ColorFormat::Rgba => format!("rgba({r}, {g}, {b}, {alpha:.3})").into(),
        }
    }

    fn hsla(self) -> gpui::Hsla {
        let r = (self.r.clamp(0., 1.) * 255.).round() as u32;
        let g = (self.g.clamp(0., 1.) * 255.).round() as u32;
        let b = (self.b.clamp(0., 1.) * 255.).round() as u32;
        gpui::Hsla::from(rgb((r << 16) | (g << 8) | b)).opacity(self.a.clamp(0., 1.))
    }
}

/// One keyboard step for a single color track. Steps are 1% by default and
/// 10% for Page Up/Down or a held Shift; Home/End jump to the channel ends.
fn channel_key(color: Color, channel: DragTarget, key: &str, big_step: bool) -> Option<Color> {
    let step = if big_step { 0.1 } else { 0.01 };
    let (mut hue, mut saturation, mut value) = color.to_hsv();
    let mut alpha = color.a;
    match (channel, key) {
        (DragTarget::SaturationValue, "left") => saturation -= step,
        (DragTarget::SaturationValue, "right") => saturation += step,
        (DragTarget::SaturationValue, "up") => value += step,
        (DragTarget::SaturationValue, "down") => value -= step,
        (DragTarget::SaturationValue, "pageup") => value += 0.1,
        (DragTarget::SaturationValue, "pagedown") => value -= 0.1,
        (DragTarget::SaturationValue, "home") => {
            saturation = 0.;
            value = 1.;
        }
        (DragTarget::SaturationValue, "end") => {
            saturation = 1.;
            value = 0.;
        }
        (DragTarget::Hue, "left") => hue -= step,
        (DragTarget::Hue, "right") => hue += step,
        (DragTarget::Hue, "pageup") => hue += 0.1,
        (DragTarget::Hue, "pagedown") => hue -= 0.1,
        (DragTarget::Hue, "home") => hue = 0.,
        (DragTarget::Hue, "end") => hue = 0.999,
        (DragTarget::Alpha, "left") => alpha -= step,
        (DragTarget::Alpha, "right") => alpha += step,
        (DragTarget::Alpha, "pageup") => alpha += 0.1,
        (DragTarget::Alpha, "pagedown") => alpha -= 0.1,
        (DragTarget::Alpha, "home") => alpha = 0.,
        (DragTarget::Alpha, "end") => alpha = 1.,
        _ => return None,
    }
    Some(Color::from_hsv(
        hue.rem_euclid(1.),
        saturation.clamp(0., 1.),
        value.clamp(0., 1.),
        alpha.clamp(0., 1.),
    ))
}

type ChangeHandler = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>;
type FocusHandler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
struct ColorPickerProps {
    value: Option<SharedString>,
    format: ColorFormat,
    show_alpha: bool,
    disabled: bool,
}

#[derive(Clone, Default)]
struct ColorPickerHandlers {
    onchange: Option<ChangeHandler>,
    onactivechange: Option<ChangeHandler>,
    onclear: Option<FocusHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum DragTarget {
    SaturationValue,
    Hue,
    Alpha,
}

struct ColorPickerState {
    color: Color,
    open: bool,
    focused: bool,
    drag: Option<DragTarget>,
    focus: FocusHandle,
    bounds: Option<Bounds<Pixels>>,
    popup_bounds: Option<Bounds<Pixels>>,
    sv_bounds: Option<Bounds<Pixels>>,
    hue_bounds: Option<Bounds<Pixels>>,
    alpha_bounds: Option<Bounds<Pixels>>,
    props: ColorPickerProps,
    handlers: ColorPickerHandlers,
    last_value: Option<SharedString>,
    text_draft: Option<String>,
    /// The current draft or host value could not be parsed, so the panel shows
    /// feedback and refuses to confirm the stale color.
    invalid_value: bool,
    recent: Vec<Color>,
    host_revision: u64,
    host_task: Option<gpui::Task<()>>,
    pending_source: Option<ColorPickerSource>,
    layer: std::cell::Cell<Option<layers::PopupTicket>>,
    _subscriptions: Vec<Subscription>,
}

impl ColorPickerState {
    fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let state = cx.entity();
        let focus_in = window.on_focus_in(&focus, cx, {
            let state = state.clone();
            move |window, cx| {
                state.update(cx, |state, cx| {
                    state.focused = true;
                    let handler = state.handlers.onfocus.clone();
                    if let Some(handler) = handler {
                        handler(window, cx);
                    }
                });
            }
        });
        let focus_out = window.on_focus_out(&focus, cx, {
            let state = state.clone();
            move |_event, window, cx| {
                state.update(cx, |state, cx| {
                    state.focused = false;
                    let handler = state.handlers.onblur.clone();
                    if let Some(handler) = handler {
                        handler(window, cx);
                    }
                });
            }
        });
        Self {
            color: Color::PRIMARY,
            open: false,
            focused: false,
            drag: None,
            focus,
            bounds: None,
            popup_bounds: None,
            sv_bounds: None,
            hue_bounds: None,
            alpha_bounds: None,
            props: ColorPickerProps {
                value: None,
                format: ColorFormat::Hex,
                show_alpha: false,
                disabled: false,
            },
            handlers: ColorPickerHandlers::default(),
            last_value: None,
            text_draft: None,
            invalid_value: false,
            recent: Vec::new(),
            host_revision: 0,
            host_task: None,
            pending_source: None,
            layer: Default::default(),
            _subscriptions: vec![focus_in, focus_out],
        }
    }

    fn cancel_host_request(&mut self) {
        self.host_revision = self.host_revision.wrapping_add(1);
        self.pending_source = None;
        self.host_task = None;
    }

    fn sync_value(&mut self, value: Option<SharedString>) {
        if self.last_value == value {
            return;
        }
        self.cancel_host_request();
        self.last_value = value.clone();
        if self.open {
            return;
        }
        let parsed = value.as_deref().and_then(Color::parse);
        // An unparsable host value keeps the last usable color visible but is
        // reported below the input instead of silently reading as the primary
        // blue; an empty value clears the color without an error.
        self.invalid_value =
            value.is_some_and(|value| !value.trim().is_empty()) && parsed.is_none();
        self.color = parsed.map_or(Color::PRIMARY, |color| self.opaque(color));
    }

    /// Drops the alpha channel while the picker hides it, so parsing, export
    /// and the swatch stay on the same channel set.
    fn opaque(&self, color: Color) -> Color {
        if self.props.show_alpha {
            color
        } else {
            Color { a: 1., ..color }
        }
    }

    /// Width of the full-width tracks; the measured hue bar is exact once the
    /// panel has painted, and the 304 LP panel minus its 12 LP padding is the
    /// starting guess.
    fn track_width(&self) -> f32 {
        self.hue_bounds
            .map(|bounds| f32::from(bounds.size.width))
            .filter(|width| *width > 0.)
            .unwrap_or(280.)
    }

    /// Height of the saturation/value panel, measured like the tracks.
    fn sv_height(&self) -> f32 {
        self.sv_bounds
            .map(|bounds| f32::from(bounds.size.height))
            .filter(|height| *height > 0.)
            .unwrap_or(180.)
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.open == open {
            return;
        }
        self.cancel_host_request();
        self.open = open;
        self.drag = None;
        let parsed = self.props.value.as_deref().and_then(Color::parse);
        self.invalid_value = open
            && self
                .props
                .value
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty())
            && parsed.is_none();
        self.color = parsed.map_or(Color::PRIMARY, |color| self.opaque(color));
        self.text_draft = open.then(|| {
            self.color
                .format(self.props.format, self.props.show_alpha)
                .to_string()
        });
        let _ = window;
        let _ = cx;
    }

    fn update_color(&mut self, color: Color, window: &mut Window, cx: &mut App) {
        if self.props.disabled {
            return;
        }
        self.cancel_host_request();
        let color = self.opaque(color);
        self.invalid_value = false;
        self.color = color;
        self.text_draft = Some(
            color
                .format(self.props.format, self.props.show_alpha)
                .to_string(),
        );
        if let Some(handler) = self.handlers.onactivechange.clone() {
            handler(
                Some(color.format(self.props.format, self.props.show_alpha)),
                window,
                cx,
            );
        }
    }

    fn update_text(&mut self, value: SharedString, window: &mut Window, cx: &mut App) {
        if self.props.disabled {
            return;
        }
        self.cancel_host_request();
        self.text_draft = Some(value.to_string());
        match Color::parse(value.as_ref()) {
            Some(parsed) => {
                let parsed = self.opaque(parsed);
                self.invalid_value = false;
                self.color = parsed;
                if let Some(handler) = self.handlers.onactivechange.clone() {
                    handler(
                        Some(parsed.format(self.props.format, self.props.show_alpha)),
                        window,
                        cx,
                    );
                }
            }
            None => self.invalid_value = true,
        }
    }

    fn commit_text(&mut self, value: SharedString, window: &mut Window, cx: &mut App) {
        self.update_text(value, window, cx);
        if let Some(parsed) = Color::parse(self.text_draft.as_deref().unwrap_or_default()) {
            let parsed = self.opaque(parsed);
            self.text_draft = Some(
                parsed
                    .format(self.props.format, self.props.show_alpha)
                    .to_string(),
            );
        }
    }

    fn update_sv(&mut self, position: gpui::Point<Pixels>) {
        let Some(bounds) = self.sv_bounds else {
            return;
        };
        let saturation = ((position.x - bounds.left()) / bounds.size.width).clamp(0., 1.);
        let value = ((bounds.bottom() - position.y) / bounds.size.height).clamp(0., 1.);
        let (hue, _, _) = self.color.to_hsv();
        self.color = Color::from_hsv(hue, saturation, value, self.color.a);
    }

    fn update_hue(&mut self, position: gpui::Point<Pixels>) {
        let Some(bounds) = self.hue_bounds else {
            return;
        };
        let hue = ((position.x - bounds.left()) / bounds.size.width).clamp(0., 1.);
        let (_, saturation, value) = self.color.to_hsv();
        self.color = Color::from_hsv(hue, saturation, value, self.color.a);
    }

    fn update_alpha(&mut self, position: gpui::Point<Pixels>) {
        let Some(bounds) = self.alpha_bounds else {
            return;
        };
        self.color.a = ((position.x - bounds.left()) / bounds.size.width).clamp(0., 1.);
    }

    fn drag_to(
        &mut self,
        target: DragTarget,
        position: gpui::Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        match target {
            DragTarget::SaturationValue => self.update_sv(position),
            DragTarget::Hue => self.update_hue(position),
            DragTarget::Alpha => self.update_alpha(position),
        }
        self.update_color(self.color, window, cx);
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut App) {
        if self.props.disabled || self.invalid_value {
            // Confirming an unparsed draft would silently commit the previous
            // color; keep the panel open until the input is valid again.
            return;
        }
        self.recent.retain(|color| *color != self.color);
        self.recent.insert(0, self.color);
        self.recent.truncate(8);
        if let Some(handler) = self.handlers.onchange.clone() {
            handler(
                Some(self.color.format(self.props.format, self.props.show_alpha)),
                window,
                cx,
            );
        }
        self.set_open(false, window, cx);
    }

    fn clear(&mut self, window: &mut Window, cx: &mut App) {
        if self.props.disabled {
            return;
        }
        if let Some(handler) = self.handlers.onchange.clone() {
            handler(None, window, cx);
        }
        if let Some(handler) = self.handlers.onclear.clone() {
            handler(window, cx);
        }
        self.set_open(false, window, cx);
    }

    fn key(&mut self, key: &str, window: &mut Window, cx: &mut App) -> bool {
        if self.props.disabled {
            return false;
        }
        if self.open {
            let (hue, saturation, value) = self.color.to_hsv();
            let next = match key {
                "left" => (hue - 0.01, saturation, value),
                "right" => (hue + 0.01, saturation, value),
                "up" => (hue, saturation, value + 0.01),
                "down" => (hue, saturation, value - 0.01),
                "pageup" => (hue, saturation + 0.05, value),
                "pagedown" => (hue, saturation - 0.05, value),
                _ => return self.key_fallback(key, window, cx),
            };
            self.color = Color::from_hsv(
                next.0.rem_euclid(1.),
                next.1.clamp(0., 1.),
                next.2.clamp(0., 1.),
                self.color.a,
            );
            self.update_color(self.color, window, cx);
            return true;
        }
        self.key_fallback(key, window, cx)
    }

    /// Applies one navigation key to a single focused track, so saturation and
    /// brightness, hue, and opacity each have their own keyboard channel.
    fn key_channel(
        &mut self,
        channel: DragTarget,
        key: &str,
        big_step: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        if self.props.disabled || (channel == DragTarget::Alpha && !self.props.show_alpha) {
            return false;
        }
        let Some(color) = channel_key(self.color, channel, key, big_step) else {
            return false;
        };
        self.update_color(color, window, cx);
        true
    }

    fn key_fallback(&mut self, key: &str, window: &mut Window, cx: &mut App) -> bool {
        match key {
            "enter" | "space" => {
                self.set_open(!self.open, window, cx);
                true
            }
            "escape" => {
                self.set_open(false, window, cx);
                true
            }
            _ => false,
        }
    }
}

/// An Element Plus color picker.
#[derive(IntoElement)]
#[must_use]
pub struct ColorPicker {
    scrollbar_always: bool,
    id: ElementId,
    value: Option<SharedString>,
    format: ColorFormat,
    show_alpha: bool,
    size: InputSize,
    disabled: bool,
    clearable: bool,
    predefine: Vec<SharedString>,
    recent_colors: bool,
    system_panel: Option<HostColorProvider>,
    eyedropper: Option<HostColorProvider>,
    accessibility_label: Option<SharedString>,
    onchange: Option<ChangeHandler>,
    onactivechange: Option<ChangeHandler>,
    onclear: Option<FocusHandler>,
    onfocus: Option<FocusHandler>,
    onblur: Option<FocusHandler>,
}

/// Creates a color picker.
#[track_caller]
pub fn el_color_picker() -> ColorPicker {
    ColorPicker::new()
}

impl Default for ColorPicker {
    fn default() -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            value: None,
            format: ColorFormat::Hex,
            show_alpha: false,
            size: InputSize::Default,
            disabled: false,
            clearable: true,
            predefine: Vec::new(),
            recent_colors: false,
            system_panel: None,
            eyedropper: None,
            accessibility_label: None,
            onchange: None,
            onactivechange: None,
            onclear: None,
            onfocus: None,
            onblur: None,
        }
    }
}

impl ColorPicker {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn value(mut self, value: Option<SharedString>) -> Self {
        self.value = value;
        self
    }

    pub fn format(mut self, format: ColorFormat) -> Self {
        self.format = format;
        self
    }

    pub fn show_alpha(mut self, show: bool) -> Self {
        self.show_alpha = show;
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Installs an opt-in platform color service. The provider receives the
    /// current sRGB draft and returns an accepted sRGB color or `None` for
    /// cancellation/unavailability. No service is shown without a provider.
    /// The future runs on the UI executor and may be dropped when superseded;
    /// the host owns native panel lifetime, cleanup, and focus restoration.
    pub fn color_source<F>(
        mut self,
        source: ColorPickerSource,
        provider: impl Fn(gpui::Rgba, &mut Window, &mut App) -> F + 'static,
    ) -> Self
    where
        F: Future<Output = Option<gpui::Rgba>> + 'static,
    {
        let provider: HostColorProvider =
            Rc::new(move |color, window, cx| Box::pin(provider(color, window, cx)));
        match source {
            ColorPickerSource::SystemPanel => self.system_panel = Some(provider),
            ColorPickerSource::Eyedropper => self.eyedropper = Some(provider),
        }
        self
    }

    /// Shows up to eight recently confirmed colors for this picker instance.
    /// The list is kept in memory and canceled previews are not recorded.
    pub fn recent_colors(mut self, enabled: bool) -> Self {
        self.recent_colors = enabled;
        self
    }

    pub fn predefine(mut self, colors: impl IntoIterator<Item = SharedString>) -> Self {
        self.predefine = colors.into_iter().collect();
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    #[track_caller]
    pub fn onchange(
        mut self,
        handler: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onchange = Some(Rc::new(handler));
        self
    }

    #[track_caller]
    pub fn onactivechange(
        mut self,
        handler: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onactivechange = Some(Rc::new(handler));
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

fn checkerboard() -> AnyElement {
    gpui::canvas(
        |_: Bounds<Pixels>, _: &mut Window, _: &mut App| {},
        move |bounds: Bounds<Pixels>, _: (), window: &mut Window, _: &mut App| {
            let cell = 6.;
            let columns = (bounds.size.width.as_f32() / cell).ceil() as i32;
            let rows = (bounds.size.height.as_f32() / cell).ceil() as i32;
            for row in 0..rows {
                for column in 0..columns {
                    let color = if (row + column) % 2 == 0 {
                        rgb(0xcccccc)
                    } else {
                        rgb(0x333333)
                    };
                    let origin = point(
                        bounds.left() + px(column as f32 * cell),
                        bounds.top() + px(row as f32 * cell),
                    );
                    let size = gpui::size(
                        px(cell.min((bounds.right() - origin.x).as_f32())),
                        px(cell.min((bounds.bottom() - origin.y).as_f32())),
                    );
                    window.paint_quad(gpui::fill(gpui::Bounds::new(origin, size), color));
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

fn measure<F>(state: gpui::Entity<ColorPickerState>, set: F) -> AnyElement
where
    F: Fn(&mut ColorPickerState, Bounds<Pixels>) + 'static,
{
    gpui::canvas(
        move |bounds: Bounds<Pixels>, _, cx: &mut App| {
            state.update(cx, |state, _| set(state, bounds));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

fn measure_control<F>(state: gpui::Entity<ColorPickerState>, height: f32, set: F) -> AnyElement
where
    F: Fn(&mut ColorPickerState, Bounds<Pixels>) + 'static,
{
    gpui::canvas(
        move |bounds: Bounds<Pixels>, _, cx: &mut App| {
            let bounds =
                gpui::Bounds::new(bounds.origin, gpui::size(bounds.size.width, px(height)));
            state.update(cx, |state, _| set(state, bounds));
        },
        |_, _, _, _| {},
    )
    .w_full()
    .h(px(0.))
    .into_any_element()
}

fn paint_hue_gradient(bounds: Bounds<Pixels>, window: &mut Window) {
    let segments = f32::from(bounds.size.width).max(1.).ceil() as usize;
    for index in 0..segments {
        let left = bounds.left() + px(index as f32);
        let right = bounds.left() + px((index + 1) as f32);
        let hue = index as f32 / segments as f32;
        window.paint_quad(gpui::fill(
            gpui::Bounds::new(
                gpui::point(left, bounds.top()),
                gpui::size(right - left, bounds.size.height),
            ),
            Color::from_hsv(hue, 1., 1., 1.).hsla(),
        ));
    }
}

fn request_host_color(
    state: &gpui::Entity<ColorPickerState>,
    source: ColorPickerSource,
    provider: &HostColorProvider,
    window: &mut Window,
    cx: &mut App,
) {
    let revision = state.update(cx, |state, _| {
        if !state.open || state.props.disabled || state.pending_source == Some(source) {
            return None;
        }
        state.cancel_host_request();
        state.pending_source = Some(source);
        Some(state.host_revision)
    });
    let Some(revision) = revision else {
        return;
    };
    let color = state.read(cx).color;
    let future = provider(
        gpui::Rgba {
            r: color.r,
            g: color.g,
            b: color.b,
            a: color.a,
        },
        window,
        cx,
    );
    let weak = state.downgrade();
    let task = window.spawn(cx, async move |cx| {
        let result = future.await;
        let _ = cx.update(|window, cx| {
            let Some(state) = weak.upgrade() else {
                return;
            };
            state.update(cx, |state, cx| {
                if state.host_revision != revision || state.pending_source != Some(source) {
                    return;
                }
                state.pending_source = None;
                if let Some(task) = state.host_task.take() {
                    task.detach();
                }
                if state.open
                    && !state.props.disabled
                    && state.focus.is_rendered(window)
                    && let Some(gpui::Rgba { r, g, b, a }) = result
                    && [r, g, b, a].iter().all(|channel| channel.is_finite())
                {
                    let color = Color {
                        r: r.clamp(0., 1.),
                        g: g.clamp(0., 1.),
                        b: b.clamp(0., 1.),
                        a: if state.props.show_alpha {
                            a.clamp(0., 1.)
                        } else {
                            1.
                        },
                    };
                    state.update_color(color, window, cx);
                    if source == ColorPickerSource::SystemPanel {
                        state.confirm(window, cx);
                    }
                }
            });
            window.refresh();
        });
    });
    state.update(cx, |state, _| state.host_task = Some(task));
    window.refresh();
}

fn trigger_radii(theme: &Theme, size: InputSize) -> (f32, f32) {
    let radii = theme.radii();
    let outer = if size == InputSize::Small {
        radii.small_control
    } else {
        radii.control
    };
    // The color sample sits inside a 1 px border and 4 px inset.
    (outer, (outer - 5.).max(0.))
}

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ColorPicker {
            scrollbar_always,
            id,
            value,
            format,
            show_alpha,
            size,
            disabled,
            clearable,
            predefine,
            recent_colors,
            system_panel,
            eyedropper,
            accessibility_label,
            onchange,
            onactivechange,
            onclear,
            onfocus,
            onblur,
        } = self;
        let props = ColorPickerProps {
            value: value.clone(),
            format,
            show_alpha,
            disabled,
        };
        let handlers = ColorPickerHandlers {
            onchange,
            onactivechange,
            onclear,
            onfocus,
            onblur,
        };
        let state = window.use_keyed_state(id.clone(), cx, |window, cx| {
            ColorPickerState::new(window, cx)
        });
        state.update(cx, |state, _| {
            if disabled
                || state.props.format != format
                || state.props.show_alpha != show_alpha
                || match state.pending_source {
                    Some(ColorPickerSource::SystemPanel) => system_panel.is_none(),
                    Some(ColorPickerSource::Eyedropper) => eyedropper.is_none(),
                    None => false,
                }
            {
                state.cancel_host_request();
            }
            state.props = props.clone();
            state.handlers = handlers;
        });
        state.update(cx, |state, _| state.sync_value(value.clone()));
        let open = state.read(cx).open && !disabled;
        let popup_layer = layers::sync(window, cx, open, &state, |state| &state.layer);
        let color = state.read(cx).color;
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let trigger_size = size.height();
        let (trigger_radius, swatch_radius) = trigger_radii(&theme, size);
        let trigger_color = if value.is_some() || open {
            color.hsla()
        } else {
            gpui::transparent_black()
        };
        let mut trigger = div()
            .id(id.clone())
            .relative()
            .w(px(trigger_size))
            .h(px(trigger_size))
            .p(px(4.))
            .border_1()
            .border_color(rgb(if disabled {
                theme.border(true)
            } else if state.read(cx).focused {
                theme.colors().brand_u32()
            } else {
                theme.border(false)
            }))
            .rounded(px(trigger_radius))
            .bg(rgb(if disabled {
                theme.fill(crate::theme::Fill::Light)
            } else {
                theme.background()
            }))
            .track_focus(&state.read(cx).focus)
            .tab_stop(!disabled)
            .aria_label(
                accessibility_label.unwrap_or_else(|| locale.color_picker_default_label().into()),
            )
            .on_click({
                let state = state.clone();
                move |_, window, cx| {
                    cx.stop_propagation();
                    let open = !state.read(cx).open;
                    state.update(cx, |state, cx| state.set_open(open, window, cx));
                    window.refresh();
                }
            })
            .on_key_down({
                let state = state.clone();
                move |event, window, cx| {
                    if state.update(cx, |state, cx| state.key(&event.keystroke.key, window, cx)) {
                        cx.stop_propagation();
                        window.refresh();
                    }
                }
            });
        if value.is_some() || open {
            trigger = trigger.child(
                div()
                    .relative()
                    .size_full()
                    .rounded(px(swatch_radius))
                    .border_1()
                    .border_color(rgb(theme.secondary_text()))
                    .when(show_alpha, |el| el.child(checkerboard()))
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(px(swatch_radius))
                            .bg(trigger_color)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                el_component_icon("arrow-down")
                                    .size(12.)
                                    .color(rgb(0xffffff)),
                            ),
                    ),
            );
        } else {
            trigger = trigger.child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(rgb(theme.secondary_text()))
                    .child(el_component_icon("close").size(12.)),
            );
        }
        let measure_trigger = state.clone();
        let mut root = div()
            .relative()
            .child(measure_control(
                measure_trigger,
                trigger_size,
                |state, bounds| state.bounds = Some(bounds),
            ))
            .child(trigger)
            .on_mouse_down_out({
                let state = state.clone();
                move |event, window, cx| {
                    let inside_popup = state
                        .read(cx)
                        .popup_bounds
                        .is_some_and(|bounds| bounds.contains(&event.position))
                        || state
                            .read(cx)
                            .bounds
                            .is_some_and(|target| target.contains(&event.position));
                    if !inside_popup {
                        state.update(cx, |state, cx| {
                            state.drag = None;
                            state.set_open(false, window, cx)
                        });
                        window.refresh();
                    }
                }
            });
        if open && let Some(target) = state.read(cx).bounds {
            let viewport = window.viewport_size();
            let max_h = (viewport.height - px(8.)).max(px(120.));
            let (hue, saturation, value) = color.to_hsv();
            // The indicators share the measured track geometry instead of a
            // hard-coded 280 LP, which a narrow window shrinks.
            let track_width = state.read(cx).track_width();
            let sv_height = state.read(cx).sv_height();
            let focus_color = theme.colors().focus;
            let pure = Color::from_hsv(hue, 1., 1., 1.).hsla();
            let scroll = window
                .use_keyed_state((id.clone(), "panel-scroll"), cx, |_, _| {
                    gpui::ScrollHandle::new()
                })
                .read(cx)
                .clone();
            let viewport_panel = div()
                .id(ElementId::NamedChild(Arc::new(id.clone()), "panel".into()))
                .debug_selector(|| "color-picker-panel".into())
                .w(px(304.).min((viewport.width - px(8.)).max(px(0.))))
                .max_h(max_h)
                .flex()
                .flex_col()
                .rounded(px(theme.radii().multiline))
                .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
                .border_1()
                .border_color(rgb(theme.border_lighter()))
                .bg(rgb(theme.overlay_background()))
                .shadow(theme.overlay_shadow())
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .on_scroll(|_, _, cx| cx.stop_propagation())
                .occlude();
            // Preserve the controls' natural height; only the viewport is clamped.
            let mut panel = div().flex().flex_col().flex_none().p(px(12.));
            let sv = div()
                .id(ElementId::NamedChild(Arc::new(id.clone()), "sv".into()))
                .relative()
                .w_full()
                .h(px(180.))
                .bg(pure)
                .child(div().absolute().inset_0().bg(gpui::linear_gradient(
                    90.,
                    gpui::linear_color_stop(gpui::rgb(0xffffff), 0.),
                    gpui::linear_color_stop(gpui::Hsla::white().opacity(0.), 1.),
                )))
                .child(div().absolute().inset_0().bg(gpui::linear_gradient(
                    0.,
                    gpui::linear_color_stop(gpui::Hsla::black().opacity(0.), 0.),
                    gpui::linear_color_stop(gpui::rgb(0x000000), 1.),
                )))
                .child(
                    div()
                        .absolute()
                        .left(px(saturation * track_width - 2.))
                        .top(px((1. - value) * sv_height - 2.))
                        .w(px(4.))
                        .h(px(4.))
                        .rounded_full()
                        .bg(gpui::rgb(0xffffff))
                        .border_1()
                        .border_color(gpui::rgb(0x333333)),
                )
                .child(measure(state.clone(), |state, bounds| {
                    state.sv_bounds = Some(bounds)
                }))
                .role(gpui::Role::Slider)
                .aria_label(locale.color_picker_saturation().to_string())
                .aria_value(format!("{:.0}% / {:.0}%", saturation * 100., value * 100.))
                .focusable()
                .tab_stop(true)
                .focus_visible(move |style| {
                    style.shadow(vec![gpui::BoxShadow {
                        color: focus_color,
                        offset: point(px(0.), px(0.)),
                        blur_radius: px(0.),
                        spread_radius: px(1.),
                        inset: false,
                    }])
                })
                .on_key_down({
                    let state = state.clone();
                    move |event, window, cx| {
                        let big = event.keystroke.modifiers.shift;
                        if state.update(cx, |state, cx| {
                            state.key_channel(
                                DragTarget::SaturationValue,
                                &event.keystroke.key,
                                big,
                                window,
                                cx,
                            )
                        }) {
                            cx.stop_propagation();
                            window.refresh();
                        }
                    }
                })
                .on_mouse_down(MouseButton::Left, {
                    let state = state.clone();
                    move |event: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        state.update(cx, |state, cx| {
                            state.drag = Some(DragTarget::SaturationValue);
                            state.drag_to(DragTarget::SaturationValue, event.position, window, cx);
                        });
                        window.refresh();
                    }
                })
                .on_mouse_move({
                    let state = state.clone();
                    move |event: &MouseMoveEvent, window, cx| {
                        if event.pressed_button != Some(MouseButton::Left)
                            || state.read(cx).drag != Some(DragTarget::SaturationValue)
                        {
                            return;
                        }
                        state.update(cx, |state, cx| {
                            state.drag_to(DragTarget::SaturationValue, event.position, window, cx)
                        });
                        window.refresh();
                    }
                })
                .on_mouse_up(MouseButton::Left, {
                    let state = state.clone();
                    move |_, _, cx| state.update(cx, |state, _| state.drag = None)
                });
            panel = panel.child(sv);
            let mut hue_bar = div()
                .id(ElementId::NamedChild(Arc::new(id.clone()), "hue".into()))
                .relative()
                .w_full()
                .h(px(12.))
                .mt(px(8.))
                .rounded(px(2.))
                .overflow_hidden()
                .child(
                    gpui::canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| paint_hue_gradient(bounds, window),
                    )
                    .absolute()
                    .inset_0(),
                );
            hue_bar = hue_bar
                .child(
                    div()
                        .absolute()
                        .left(px(hue * track_width - 2.))
                        .top(px(0.))
                        .w(px(4.))
                        .h(px(12.))
                        .rounded(px(1.))
                        .bg(gpui::rgb(0xffffff))
                        .border_1()
                        .border_color(rgb(theme.border_lighter())),
                )
                .child(measure(state.clone(), |state, bounds| {
                    state.hue_bounds = Some(bounds)
                }))
                .role(gpui::Role::Slider)
                .aria_label(locale.color_picker_hue().to_string())
                .aria_value(format!("{:.0}°", hue * 360.))
                .focusable()
                .tab_stop(true)
                // A clipped hue bar cannot show an outer ring, so the focus
                // indicator is an inset border.
                .focus_visible(move |style| style.border_2().border_color(focus_color))
                .on_key_down({
                    let state = state.clone();
                    move |event, window, cx| {
                        let big = event.keystroke.modifiers.shift;
                        if state.update(cx, |state, cx| {
                            state.key_channel(
                                DragTarget::Hue,
                                &event.keystroke.key,
                                big,
                                window,
                                cx,
                            )
                        }) {
                            cx.stop_propagation();
                            window.refresh();
                        }
                    }
                })
                .on_mouse_down(MouseButton::Left, {
                    let state = state.clone();
                    move |event: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        state.update(cx, |state, cx| {
                            state.drag = Some(DragTarget::Hue);
                            state.drag_to(DragTarget::Hue, event.position, window, cx);
                        });
                        window.refresh();
                    }
                })
                .on_mouse_move({
                    let state = state.clone();
                    move |event: &MouseMoveEvent, window, cx| {
                        if event.pressed_button != Some(MouseButton::Left)
                            || state.read(cx).drag != Some(DragTarget::Hue)
                        {
                            return;
                        }
                        state.update(cx, |state, cx| {
                            state.drag_to(DragTarget::Hue, event.position, window, cx)
                        });
                        window.refresh();
                    }
                })
                .on_mouse_up(MouseButton::Left, {
                    let state = state.clone();
                    move |_, _, cx| state.update(cx, |state, _| state.drag = None)
                });
            panel = panel.child(hue_bar);
            if show_alpha {
                let opaque = Color::from_hsv(hue, saturation, value, 1.).hsla();
                let alpha = div()
                    .id(ElementId::NamedChild(Arc::new(id.clone()), "alpha".into()))
                    .relative()
                    .w_full()
                    .h(px(12.))
                    .mt(px(8.))
                    .child(checkerboard())
                    .child(div().absolute().inset_0().bg(gpui::linear_gradient(
                        90.,
                        gpui::linear_color_stop(gpui::Hsla::black().opacity(0.), 0.),
                        gpui::linear_color_stop(opaque, 1.),
                    )))
                    .child(
                        div()
                            .absolute()
                            .left(px(color.a * track_width - 2.))
                            .top(px(0.))
                            .w(px(4.))
                            .h(px(12.))
                            .rounded(px(1.))
                            .bg(gpui::rgb(0xffffff))
                            .border_1()
                            .border_color(rgb(theme.border_lighter())),
                    )
                    .child(measure(state.clone(), |state, bounds| {
                        state.alpha_bounds = Some(bounds)
                    }))
                    .role(gpui::Role::Slider)
                    .aria_label(locale.color_picker_alpha().to_string())
                    .aria_value(format!("{:.0}%", color.a * 100.))
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |style| {
                        style.shadow(vec![gpui::BoxShadow {
                            color: focus_color,
                            offset: point(px(0.), px(0.)),
                            blur_radius: px(0.),
                            spread_radius: px(1.),
                            inset: false,
                        }])
                    })
                    .on_key_down({
                        let state = state.clone();
                        move |event, window, cx| {
                            let big = event.keystroke.modifiers.shift;
                            if state.update(cx, |state, cx| {
                                state.key_channel(
                                    DragTarget::Alpha,
                                    &event.keystroke.key,
                                    big,
                                    window,
                                    cx,
                                )
                            }) {
                                cx.stop_propagation();
                                window.refresh();
                            }
                        }
                    })
                    .on_mouse_down(MouseButton::Left, {
                        let state = state.clone();
                        move |event: &MouseDownEvent, window, cx| {
                            cx.stop_propagation();
                            state.update(cx, |state, cx| {
                                state.drag = Some(DragTarget::Alpha);
                                state.drag_to(DragTarget::Alpha, event.position, window, cx);
                            });
                            window.refresh();
                        }
                    })
                    .on_mouse_move({
                        let state = state.clone();
                        move |event: &MouseMoveEvent, window, cx| {
                            if event.pressed_button != Some(MouseButton::Left)
                                || state.read(cx).drag != Some(DragTarget::Alpha)
                            {
                                return;
                            }
                            state.update(cx, |state, cx| {
                                state.drag_to(DragTarget::Alpha, event.position, window, cx)
                            });
                            window.refresh();
                        }
                    })
                    .on_mouse_up(MouseButton::Left, {
                        let state = state.clone();
                        move |_, _, cx| state.update(cx, |state, _| state.drag = None)
                    });
                panel = panel.child(alpha);
            }
            let presets = predefine.iter().filter_map(|preset| Color::parse(preset));
            let recent = state
                .read(cx)
                .recent
                .iter()
                .copied()
                .filter(|_| recent_colors);
            let swatches = presets.chain(recent).fold(Vec::new(), |mut colors, color| {
                if !colors.contains(&color) {
                    colors.push(color);
                }
                colors
            });
            if !swatches.is_empty() {
                let mut colors = div().flex().flex_wrap().gap(px(8.)).mt(px(8.));
                let focus_color = theme.colors().focus;
                for (index, preset_color) in swatches.into_iter().enumerate() {
                    let selected = (preset_color.r - color.r).abs() < 0.005
                        && (preset_color.g - color.g).abs() < 0.005
                        && (preset_color.b - color.b).abs() < 0.005
                        && (!show_alpha || (preset_color.a - color.a).abs() < 0.005);
                    colors = colors.child(
                        div()
                            .id(ElementId::NamedChild(
                                Arc::new(id.clone()),
                                format!("preset-{index}").into(),
                            ))
                            .debug_selector(move || format!("color-swatch-{index}"))
                            .w(px(24.))
                            .h(px(24.))
                            .role(gpui::Role::Button)
                            .aria_label(preset_color.format(format, show_alpha))
                            .aria_selected(selected)
                            .focusable()
                            .tab_stop(true)
                            .focus_visible(move |style| style.border_2().border_color(focus_color))
                            .rounded(px(theme.radii().small_control))
                            .bg(preset_color.hsla())
                            .when(show_alpha && preset_color.a < 1., |el| {
                                el.child(checkerboard())
                            })
                            .when(selected, |el| {
                                el.shadow(vec![gpui::BoxShadow {
                                    color: theme.colors().brand,
                                    offset: point(px(0.), px(0.)),
                                    blur_radius: px(0.),
                                    spread_radius: px(2.),
                                    inset: false,
                                }])
                            })
                            .on_click({
                                let state = state.clone();
                                move |_, window, cx| {
                                    cx.stop_propagation();
                                    state.update(cx, |state, cx| {
                                        state.update_color(preset_color, window, cx)
                                    });
                                    window.refresh();
                                }
                            }),
                    );
                }
                panel = panel.child(colors);
            }
            let mut source_actions = div().flex().flex_wrap().gap(px(8.)).mt(px(8.));
            let mut has_sources = false;
            let (panel_label, eyedropper_label) = locale.color_picker_sources();
            for (source, provider, key, label) in [
                (
                    ColorPickerSource::SystemPanel,
                    system_panel,
                    "system-panel",
                    panel_label,
                ),
                (
                    ColorPickerSource::Eyedropper,
                    eyedropper,
                    "eyedropper",
                    eyedropper_label,
                ),
            ] {
                let Some(provider) = provider else {
                    continue;
                };
                has_sources = true;
                let state = state.clone();
                source_actions = source_actions.child(
                    div()
                        .debug_selector(move || format!("color-picker-{key}"))
                        .child(
                            el_button()
                                .id(ElementId::NamedChild(Arc::new(id.clone()), key.into()))
                                .small()
                                .label(label)
                                .disabled(state.read(cx).pending_source == Some(source))
                                .onclick(move |_, window, cx| {
                                    request_host_color(&state, source, &provider, window, cx)
                                }),
                        ),
                );
            }
            if has_sources {
                panel = panel.child(source_actions);
            }
            let current = color.format(format, show_alpha);
            let text_value = state
                .read(cx)
                .text_draft
                .clone()
                .unwrap_or_else(|| current.to_string());
            let mut actions = div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(8.))
                .mt(px(12.));
            if clearable {
                actions = actions.child(
                    el_button()
                        .id(ElementId::NamedChild(Arc::new(id.clone()), "clear".into()))
                        .small()
                        .text()
                        .label(locale.color_picker_clear())
                        .onclick({
                            let state = state.clone();
                            move |_, window, cx| {
                                state.update(cx, |state, cx| state.clear(window, cx));
                                window.refresh();
                            }
                        }),
                );
            }
            actions = actions.child(
                div()
                    .debug_selector(|| "color-picker-confirm".into())
                    .child(
                        el_button()
                            .id(ElementId::NamedChild(
                                Arc::new(id.clone()),
                                "confirm".into(),
                            ))
                            .small()
                            .primary()
                            .label(locale.color_picker_confirm())
                            .onclick({
                                let state = state.clone();
                                move |_, window, cx| {
                                    state.update(cx, |state, cx| state.confirm(window, cx));
                                    window.refresh();
                                }
                            }),
                    ),
            );
            panel = panel.child(
                div()
                    .mt(px(12.))
                    .debug_selector(|| "color-picker-text-input".into())
                    .child(
                        el_input()
                            .id(ElementId::NamedChild(
                                Arc::new(id.clone()),
                                "text-input".into(),
                            ))
                            .value(text_value)
                            .small()
                            .aria_label(locale.color_picker_default_label())
                            .oninput({
                                let state = state.clone();
                                move |value, window, cx| {
                                    state.update(cx, |state, cx| {
                                        state.update_text(value, window, cx)
                                    });
                                    window.refresh();
                                }
                            })
                            .onchange({
                                let state = state.clone();
                                move |reported, window, cx| {
                                    state.update(cx, |state, cx| {
                                        state.commit_text(reported, window, cx)
                                    });
                                    window.refresh();
                                }
                            }),
                    ),
            );
            if state.read(cx).invalid_value {
                panel = panel.child(
                    div()
                        .debug_selector(|| "color-picker-invalid".into())
                        .mt(px(4.))
                        .text_size(px(12.))
                        .text_color(rgb(theme.colors().danger_u32()))
                        .child(locale.color_picker_invalid()),
                );
            }
            panel = panel.child(actions);
            // Measuring the frame inside this padded viewport would create overflow.
            let popup_bounds = measure(state.clone(), |state, bounds| {
                state.popup_bounds = Some(bounds)
            });
            root = root.child(
                deferred(
                    anchored()
                        .attach(target, gpui::Anchor::BottomLeft)
                        .offset(point(px(0.), px(4.)))
                        .snap_to_window_with_margin(px(4.))
                        .child(
                            crate::el_scrollbar()
                                .id((id.clone(), "panel-scrollbar"))
                                .axis(gpui::Axis::Vertical)
                                .always(scrollbar_always)
                                .decorate(viewport_panel.child(panel), scroll)
                                .child(popup_bounds),
                        ),
                )
                .with_priority(popup_layer),
            );
        } else {
            state.update(cx, |state, _| state.popup_bounds = None);
        }
        root.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats_hex_and_rgb() {
        let color = Color::parse("#409eff").unwrap();
        assert_eq!(color.format(ColorFormat::Hex, false).as_ref(), "#409eff");
        assert_eq!(
            color.format(ColorFormat::Rgb, false).as_ref(),
            "rgb(64, 158, 255)"
        );
        assert_eq!(Color::parse("#f008").unwrap().a, 136. / 255.);
        assert_eq!(Color::parse("rgba(64, 158, 255, 0.5)").unwrap().a, 0.5);
        assert!(Color::parse("not-a-color").is_none());
    }

    #[test]
    fn a_hidden_alpha_channel_never_reaches_the_output() {
        let translucent = Color::parse("#409eff80").unwrap();
        // With alpha exposed the byte survives both the hex and rgba forms.
        assert_eq!(
            translucent.format(ColorFormat::Hex, true).as_ref(),
            "#409eff80"
        );
        assert_eq!(
            translucent.format(ColorFormat::Rgba, true).as_ref(),
            "rgba(64, 158, 255, 0.502)"
        );
        // With alpha hidden the same color formats opaque instead of emitting
        // a Hex8 the host did not ask for.
        assert_eq!(
            translucent.format(ColorFormat::Hex, false).as_ref(),
            "#409eff"
        );
        assert_eq!(
            translucent.format(ColorFormat::Rgba, false).as_ref(),
            "rgba(64, 158, 255, 1.000)"
        );
    }

    #[test]
    fn each_track_steps_its_own_channel() {
        let color = Color::parse("#409eff").unwrap();
        let (hue, saturation, value) = color.to_hsv();
        // Alpha: left/right step 1%, Shift or Page Up/Down step 10%, and
        // Home/End reach the ends.
        let darker = channel_key(color, DragTarget::Alpha, "left", false).unwrap();
        assert!((darker.a - (color.a - 0.01)).abs() < 1e-6);
        let bigger = channel_key(color, DragTarget::Alpha, "right", true).unwrap();
        assert!((bigger.a - 1.).abs() < 1e-6);
        assert_eq!(
            channel_key(color, DragTarget::Alpha, "home", false)
                .unwrap()
                .a,
            0.
        );
        assert_eq!(
            channel_key(color, DragTarget::Alpha, "end", false)
                .unwrap()
                .a,
            1.
        );
        // Hue moves without touching saturation or brightness.
        let turned = channel_key(color, DragTarget::Hue, "right", false).unwrap();
        let (next_hue, next_saturation, next_value) = turned.to_hsv();
        assert!((next_hue - (hue + 0.01).rem_euclid(1.)).abs() < 1e-4);
        assert!((next_saturation - saturation).abs() < 1e-4);
        assert!((next_value - value).abs() < 1e-4);
        // Brightness moves on Up/Down while saturation stays put.
        let brighter = channel_key(color, DragTarget::SaturationValue, "down", false).unwrap();
        let (_, next_saturation, next_value) = brighter.to_hsv();
        assert!((next_saturation - saturation).abs() < 1e-4);
        assert!((next_value - (value - 0.01)).abs() < 1e-4);
        // Home/End of the saturation/brightness track are its white and
        // saturated-black corners.
        let white = channel_key(color, DragTarget::SaturationValue, "home", false).unwrap();
        assert!((white.r - 1.).abs() < 1e-4 && (white.g - 1.).abs() < 1e-4);
        assert!(channel_key(color, DragTarget::Hue, "a", false).is_none());
    }

    #[test]
    fn hsv_round_trips_primary_and_black() {
        for color in [
            Color::PRIMARY,
            Color {
                r: 0.,
                g: 0.,
                b: 0.,
                a: 1.,
            },
        ] {
            let (h, s, v) = color.to_hsv();
            let round_trip = Color::from_hsv(h, s, v, color.a);
            assert!((round_trip.r - color.r).abs() < 1e-6);
            assert!((round_trip.g - color.g).abs() < 1e-6);
            assert!((round_trip.b - color.b).abs() < 1e-6);
        }
    }

    #[gpui::test]
    fn panel_scrollbar_visibility_requires_overflow(cx: &mut gpui::TestAppContext) {
        struct Harness(bool);
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().p(px(20.)).child(
                    el_color_picker()
                        .id("color-picker-scrollbar-visibility")
                        .show_alpha(true)
                        .when(self.0, |el| el.scrollbar_always(true)),
                )
            }
        }
        for (always, height, visible) in [
            (false, 220., false),
            (true, 220., true),
            (true, 600., false),
        ] {
            let (_, view) = cx.add_window_view(|_, cx| {
                cx.set_reduce_motion(true);
                Harness(always)
            });
            view.simulate_resize(gpui::size(px(640.), px(height)));
            view.simulate_click(point(px(36.), px(36.)), Default::default());
            view.simulate_mouse_move(point(px(500.), px(100.)), None, Default::default());
            for _ in 0..3 {
                view.update(|window, cx| window.draw(cx).clear(cx));
            }
            assert!(view.debug_bounds("color-picker-panel").is_some());
            assert!(view.debug_bounds("scrollbar-thumb-h").is_none());
            assert_eq!(
                view.debug_bounds("scrollbar-thumb-v").is_some(),
                visible,
                "always={always}, height={height}"
            );
        }
    }

    #[gpui::test]
    fn rendered_presets_report_active_changes(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;
        struct Harness {
            active: Rc<RefCell<Vec<Option<SharedString>>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let active = self.active.clone();
                div().p(px(20.)).child(
                    el_color_picker()
                        .id("rendered-color-picker")
                        .value(Some("#409eff".into()))
                        .predefine([
                            SharedString::from("#ff0000"),
                            SharedString::from("#00ff00"),
                            SharedString::from("#0000ff"),
                        ])
                        .onactivechange(move |value, _, _| active.borrow_mut().push(value)),
                )
            }
        }
        let active = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view({
            let active = active.clone();
            move |_, _| Harness { active }
        });
        view.simulate_click(gpui::point(px(36.), px(36.)), gpui::Modifiers::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.simulate_click(gpui::point(px(42.), px(286.)), gpui::Modifiers::default());
        assert_eq!(
            active.borrow().as_slice(),
            [Some(SharedString::from("#ff0000"))]
        );
    }

    #[gpui::test]
    fn host_color_sources_preview_commit_cancel_and_discard_stale_results(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::{
            cell::{Cell, RefCell},
            time::Duration,
        };
        struct Harness {
            result: Rc<Cell<Option<gpui::Rgba>>>,
            committed: Rc<RefCell<Vec<Option<SharedString>>>>,
            active: Rc<RefCell<Vec<Option<SharedString>>>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let result = self.result.clone();
                let device = result.clone();
                let committed = self.committed.clone();
                let active = self.active.clone();
                div().p(px(20.)).child(
                    el_color_picker()
                        .id("host-test")
                        .value(Some("#000000".into()))
                        .color_source(ColorPickerSource::SystemPanel, move |_, _, cx| {
                            let timer = cx.background_executor().timer(Duration::from_millis(10));
                            let value = result.get();
                            async move {
                                timer.await;
                                value
                            }
                        })
                        .color_source(ColorPickerSource::Eyedropper, move |_, _, _| {
                            std::future::ready(device.get())
                        })
                        .onactivechange(move |value, _, _| active.borrow_mut().push(value))
                        .onchange(move |value, _, _| committed.borrow_mut().push(value)),
                )
            }
        }
        let result = Rc::new(Cell::new(Some(gpui::Rgba {
            r: 1.,
            g: 0.,
            b: 0.,
            a: 0.5,
        })));
        let committed = Rc::new(RefCell::new(Vec::new()));
        let active = Rc::new(RefCell::new(Vec::new()));
        let (_, view) = cx.add_window_view(|_, _| Harness {
            result: result.clone(),
            committed: committed.clone(),
            active: active.clone(),
        });
        view.simulate_resize(gpui::size(px(800.), px(600.)));
        let draw = |view: &mut gpui::VisualTestContext| {
            view.update(|window, cx| window.draw(cx).clear(cx));
            view.run_until_parked();
        };
        let click = |view: &mut gpui::VisualTestContext, id| {
            let center = view.debug_bounds(id).expect(id).center();
            view.simulate_click(center, Default::default());
            draw(view);
        };
        let wait = |view: &mut gpui::VisualTestContext| {
            view.executor().advance_clock(Duration::from_millis(20));
            draw(view);
        };
        draw(view);
        view.simulate_click(point(px(36.), px(36.)), Default::default());
        draw(view);
        click(view, "color-picker-eyedropper");
        assert_eq!(active.borrow().last(), Some(&Some("#ff0000".into())));
        assert!(committed.borrow().is_empty());

        result.set(None);
        click(view, "color-picker-system-panel");
        let before = active.borrow().len();
        wait(view);
        assert_eq!(active.borrow().len(), before);
        assert!(committed.borrow().is_empty());

        result.set(Some(gpui::Rgba {
            r: 0.,
            g: 1.,
            b: 0.,
            a: 1.,
        }));
        click(view, "color-picker-system-panel");
        // Newer eyedropper request wins over the delayed panel response.
        result.set(Some(gpui::Rgba {
            r: 0.,
            g: 0.,
            b: 1.,
            a: 1.,
        }));
        click(view, "color-picker-eyedropper");
        wait(view);
        assert_eq!(active.borrow().last(), Some(&Some("#0000ff".into())));
        assert!(committed.borrow().is_empty());

        click(view, "color-picker-system-panel");
        wait(view);
        assert_eq!(committed.borrow().as_slice(), [Some("#0000ff".into())]);
        assert!(view.debug_bounds("color-picker-panel").is_none());
    }

    #[gpui::test]
    fn confirm_and_clear_report_controlled_values(cx: &mut gpui::TestAppContext) {
        struct Harness {
            state: gpui::Entity<ColorPickerState>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (harness, view) = cx.add_window_view({
            let changes = changes.clone();
            move |window, cx| {
                let state = cx.new(|cx| ColorPickerState::new(window, cx));
                state.update(cx, |state, _| {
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
            state.update(cx, |state, cx| {
                state.color = Color::parse("#ff0000").unwrap();
                state.confirm(window, cx);
            });
            state.update(cx, |state, cx| state.clear(window, cx));
        });
        assert_eq!(
            *changes.borrow(),
            [Some(SharedString::from("#ff0000")), None]
        );
    }
    #[test]
    fn trigger_radii_follow_the_platform_control_radius() {
        use crate::PlatformPreset;
        for preset in [
            PlatformPreset::MacOs,
            PlatformPreset::Windows,
            PlatformPreset::LinuxKde,
            PlatformPreset::LinuxGnome,
        ] {
            let theme = Theme::light().preset(preset);
            let radii = theme.radii();
            assert_eq!(
                trigger_radii(&theme, InputSize::Default),
                (radii.control, (radii.control - 5.).max(0.))
            );
            assert_eq!(
                trigger_radii(&theme, InputSize::Small),
                (radii.small_control, (radii.small_control - 5.).max(0.))
            );
        }
    }
}

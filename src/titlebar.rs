//! Custom window titlebar.
//!
//! [`TitleBar`] owns the draggable window chrome, platform window controls,
//! optional rounded top corners, and three content slots:
//!
//! ```text
//! [macOS traffic lights] | left | center | right | [Windows/Linux controls]
//! ```
//!
//! The component consumes [`Theme`] colors, so the same bar follows light and
//! dark appearance without per-instance overrides.
//!
//! # Platform behavior
//!
//! - macOS keeps the native traffic lights on the left. Use
//!   [`TitleBar::window_options`] so AppKit leaves the titlebar transparent and
//!   the app owns dragging.
//! - Windows uses the platform caption hit-test area and native
//!   `WindowControlArea` buttons, positioned on the right.
//! - Linux draws window controls on the right only for client-decorated
//!   windows; server decorations already provide their own titlebar.
//!   Right-clicking the bar opens the window menu when supported. Under the
//!   `LinuxKde` theme preset, those controls are compact 24 px circular gray
//!   buttons using `∨` minimize, `∧` maximize, and `×` close glyphs.
//!
//! # Rounded windows
//!
//! [`TitleBar::window_radius`] controls the titlebar's top corners with an
//! integer logical-pixel radius. `0` leaves rounding to the platform window
//! shape. macOS always uses its system window shape, so the value is ignored
//! there.
//!
//! [`TitleBar::window_radius`] and [`TitleBar::glass`] are independent: the
//! radius only affects client-decorated windows and respects the window
//! manager's edge tiling state.
//!
//! # Slots
//!
//! `left`, `center`, and `right` are all draggable. Interactive content must
//! call [`Window::prevent_default`] on mouse-down to own the press; the
//! library's [`crate::Button`] does this automatically, so a titlebar with
//! buttons still moves the window from every non-button area.

use std::{rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, ClickEvent, Decorations, ElementId, Hsla, IntoElement, MouseButton, Pixels,
    Point, RenderOnce, TitlebarOptions, Window, WindowControlArea, WindowOptions, div, prelude::*,
    px, rgb,
};

use crate::{
    Locale, PlatformPreset, Theme, el_component_icon,
    theme::{Fill, SemanticColors, mix},
    tokens,
};

type CloseHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type ZoomHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Creates a custom titlebar with a call-site element id.
#[track_caller]
pub fn el_titlebar() -> TitleBar {
    TitleBar::new()
}

/// A custom titlebar with left, center, and right slots.
#[must_use]
#[derive(IntoElement)]
pub struct TitleBar {
    id: ElementId,
    left: Option<AnyElement>,
    center: Option<AnyElement>,
    right: Option<AnyElement>,
    height: f32,
    macos_controls_inset: Option<f32>,
    separator: bool,
    show_controls: bool,
    native_controls: bool,
    draggable: bool,
    glass: bool,
    bottom_shadow: bool,
    window_radius: u32,
    background: Option<Hsla>,
    border_color: Option<Hsla>,
    content_inset: Option<f32>,
    center_flex: bool,
    onclose: Option<CloseHandler>,
    show_maximize: bool,
    double_click_zoom: bool,
    custom_zoom: Option<(bool, ZoomHandler)>,
}

impl Default for TitleBar {
    fn default() -> Self {
        Self::new()
    }
}

impl TitleBar {
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            left: None,
            center: None,
            right: None,
            height: Self::default_height(),
            macos_controls_inset: None,
            separator: !cfg!(target_os = "macos"),
            show_controls: true,
            native_controls: true,
            draggable: true,
            glass: false,
            bottom_shadow: false,
            window_radius: tokens::radius::WINDOW as u32,
            background: None,
            border_color: None,
            content_inset: None,
            center_flex: false,
            onclose: None,
            show_maximize: true,
            double_click_zoom: true,
            custom_zoom: None,
        }
    }

    /// Default logical height for the custom chrome, not a measured platform frame.
    pub const fn default_height() -> f32 {
        if cfg!(target_os = "windows") {
            32.
        } else {
            tokens::titlebar::HEIGHT
        }
    }

    /// Returns transparent titlebar options. On macOS, AppKit places the
    /// traffic lights by default. A host can set `traffic_light_position` on
    /// the returned options when it owns custom toolbar geometry.
    /// Install the system menu separately with [`App::set_menus`].
    pub fn window_options() -> WindowOptions {
        WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: None,
                appears_transparent: true,
                traffic_light_position: None,
            }),
            app_owns_titlebar_drag: true,
            ..Default::default()
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn left(mut self, left: impl IntoElement) -> Self {
        self.left = Some(left.into_any_element());
        self
    }

    pub fn center(mut self, center: impl IntoElement) -> Self {
        self.center = Some(center.into_any_element());
        self
    }

    pub fn right(mut self, right: impl IntoElement) -> Self {
        self.right = Some(right.into_any_element());
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = if height.is_finite() {
            height.max(24.)
        } else {
            Self::default_height()
        };
        self
    }

    /// Overrides the total left inset when macOS traffic lights are shown.
    /// By default, the slot starts one content inset after the native buttons.
    pub fn macos_controls_inset(mut self, inset: f32) -> Self {
        if inset.is_finite() {
            self.macos_controls_inset = Some(inset.max(0.));
        }
        self
    }

    /// Controls the bottom divider. Off on macOS by default.
    pub fn separator(mut self, enabled: bool) -> Self {
        self.separator = enabled;
        self
    }

    /// Shows the platform window controls. macOS keeps its native traffic
    /// lights; Windows and Linux draw the right-side controls.
    pub fn show_controls(mut self, show: bool) -> Self {
        self.show_controls = show;
        self
    }

    /// Keeps custom window buttons clickable on Windows instead of relying on
    /// the native caption hit-test area. Use this when closing must run an app
    /// handler such as hiding to the tray.
    pub fn native_controls(mut self, native: bool) -> Self {
        self.native_controls = native;
        self
    }

    /// Hides the custom maximize/restore button without removing the other
    /// window controls. Use it for fixed-size windows.
    pub fn show_maximize(mut self, show: bool) -> Self {
        self.show_maximize = show;
        self
    }

    /// Leaves the titlebar double-click gesture inert. The press is still
    /// consumed so it cannot start a drag.
    pub fn double_click_zoom(mut self, enabled: bool) -> Self {
        self.double_click_zoom = enabled;
        self
    }

    /// Replaces platform zoom for both the client button and titlebar double-click.
    /// `zoomed` selects the restore glyph and accessible label. On macOS this
    /// draws a separate button; the host owns the native green button policy.
    pub fn onzoom(
        mut self,
        zoomed: bool,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.custom_zoom = Some((zoomed, Rc::new(handler)));
        self
    }

    /// Enables titlebar dragging, double-click zoom, and the window menu.
    /// Dialog windows usually disable this because they are not movable.
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    /// Uses a translucent, blurred titlebar material.
    ///
    /// GPUI exposes window-level blur, not per-view backdrop blur. For the
    /// native result, create the window with
    /// [`WindowBackgroundAppearance::Blurred`](gpui::WindowBackgroundAppearance::Blurred)
    /// and keep the host background transparent behind this bar; opaque content
    /// below the bar still covers the blur. Do not enable it on an opaque host:
    /// it would only be a translucent tint, not a material. macOS uses
    /// `NSVisualEffectView`, Windows uses DWM blur, and Wayland uses the
    /// compositor blur protocol when available. Without window blur this is
    /// only a translucent tint, so the bar stays readable on unsupported
    /// compositors.
    pub fn glass(mut self, glass: bool) -> Self {
        self.glass = glass;
        self
    }

    /// Adds a 3 logical-pixel downward gradient shadow along the bottom edge.
    ///
    /// The shadow is off by default and resolves from the active theme so it
    /// stays visible in both light and dark appearances. It starts on the
    /// bottom border and fades into the content below without consuming
    /// pointer input.
    pub fn bottom_shadow(mut self, enabled: bool) -> Self {
        self.bottom_shadow = enabled;
        self
    }

    /// Overrides the bar surface without changing the theme's text colors.
    pub fn background(mut self, color: Hsla) -> Self {
        self.background = Some(color);
        self
    }

    /// Overrides the separator color; the separator itself stays controlled by
    /// [`TitleBar::separator`].
    pub fn border_color(mut self, color: Hsla) -> Self {
        self.border_color = Some(color);
        self
    }

    /// Gap in logical pixels between slot content and the window edge or adjacent controls.
    /// Defaults to 16.
    pub fn content_inset(mut self, inset: f32) -> Self {
        self.content_inset = Some(inset.max(0.));
        self
    }

    /// Lets the center slot consume the remaining width instead of keeping the
    /// left and center groups balanced.
    pub fn center_flex(mut self, flex: bool) -> Self {
        self.center_flex = flex;
        self
    }

    /// Sets the top corner radius in logical pixels. `0` disables app-drawn
    /// rounding and leaves the corner shape to the platform window. macOS
    /// ignores this value because the system window shape is authoritative.
    pub fn window_radius(mut self, radius: u32) -> Self {
        self.window_radius = radius;
        self
    }

    /// Replaces the close action on Linux. Windows uses the native caption
    /// control and macOS uses the native traffic lights, so this callback is
    /// only invoked where the component draws its own close button.
    pub fn onclose(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onclose = Some(Rc::new(handler));
        self
    }

    fn control_width(show_minimize: bool, show_maximize: bool, kde: bool) -> Pixels {
        let count = usize::from(show_minimize) + usize::from(show_maximize) + 1;
        if kde {
            let size = 24.;
            let gap = 4.;
            px(size * count as f32 + gap * count.saturating_sub(1) as f32)
        } else {
            px(tokens::titlebar::CONTROL_WIDTH * count as f32)
        }
    }

    fn top_radii(&self, window: &Window) -> (Pixels, Pixels) {
        if cfg!(target_os = "macos") || self.window_radius == 0 || window.is_fullscreen() {
            return (px(0.), px(0.));
        }
        match window.window_decorations() {
            Decorations::Client { tiling } => {
                let radius = px(self.window_radius as f32);
                (
                    if !tiling.top && !tiling.left {
                        radius
                    } else {
                        px(0.)
                    },
                    if !tiling.top && !tiling.right {
                        radius
                    } else {
                        px(0.)
                    },
                )
            }
            Decorations::Server => (px(0.), px(0.)),
        }
    }
}

#[derive(Default)]
struct TitleBarState {
    origin: Option<Point<Pixels>>,
}

#[derive(Clone, Copy)]
struct ControlColors {
    focus: Hsla,
    control_bg: Hsla,
    text: gpui::Hsla,
    hover_text: gpui::Hsla,
    hover_bg: gpui::Hsla,
    active_bg: gpui::Hsla,
    close_text: gpui::Hsla,
    close_hover_text: gpui::Hsla,
    close_hover_bg: gpui::Hsla,
    close_active_bg: gpui::Hsla,
}

enum WindowButton {
    Minimize,
    Maximize,
    Restore,
    Close,
}

impl WindowButton {
    /// Window chrome must not follow the application's icon-pack preference:
    /// Window chrome does not use the application icon pack. Text glyphs keep
    /// the controls stable when the gallery or host switches icon families.
    fn glyph(&self, kde: bool) -> AnyElement {
        if kde {
            return match self {
                Self::Minimize => el_component_icon("arrow-down").size(14.).into_any_element(),
                Self::Maximize => el_component_icon("arrow-up").size(14.).into_any_element(),
                Self::Restore => div()
                    .relative()
                    .w(px(12.))
                    .h(px(12.))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .right_0()
                            .text_size(px(8.))
                            .line_height(px(8.))
                            .child("□"),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .text_size(px(8.))
                            .line_height(px(8.))
                            .child("□"),
                    )
                    .into_any_element(),
                Self::Close => el_component_icon("close").size(14.).into_any_element(),
            };
        }
        match self {
            Self::Minimize => div()
                .text_size(px(16.))
                .line_height(px(16.))
                .child("−")
                .into_any_element(),
            Self::Maximize => div()
                .text_size(px(14.))
                .line_height(px(14.))
                .child("□")
                .into_any_element(),
            Self::Restore => div()
                .relative()
                .w(px(14.))
                .h(px(14.))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .right_0()
                        .text_size(px(9.))
                        .line_height(px(9.))
                        .child("□"),
                )
                .child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .text_size(px(9.))
                        .line_height(px(9.))
                        .child("□"),
                )
                .into_any_element(),
            Self::Close => div()
                .text_size(px(14.))
                .line_height(px(14.))
                .child("✕")
                .into_any_element(),
        }
    }

    fn area(&self) -> WindowControlArea {
        match self {
            Self::Minimize => WindowControlArea::Min,
            Self::Maximize | Self::Restore => WindowControlArea::Max,
            Self::Close => WindowControlArea::Close,
        }
    }

    fn is_close(&self) -> bool {
        matches!(self, Self::Close)
    }

    fn is_minimize(&self) -> bool {
        matches!(self, Self::Minimize)
    }

    fn is_maximize(&self) -> bool {
        matches!(self, Self::Maximize | Self::Restore)
    }
}

fn window_button(
    button: WindowButton,
    label: &'static str,
    is_windows: bool,
    kde: bool,
    colors: ControlColors,
    onclose: Option<CloseHandler>,
    onzoom: Option<ZoomHandler>,
) -> AnyElement {
    let area = button.area();
    let is_close = button.is_close();
    let is_minimize = button.is_minimize();
    let is_maximize = button.is_maximize();
    let hover_text = if is_close {
        colors.close_hover_text
    } else {
        colors.hover_text
    };
    let hover_bg = if is_close {
        colors.close_hover_bg
    } else {
        colors.hover_bg
    };
    let active_bg = if is_close {
        colors.close_active_bg
    } else {
        colors.active_bg
    };
    let text = if is_close {
        colors.close_text
    } else {
        colors.text
    };
    let on_mouse_down = move |_: &gpui::MouseDownEvent, window: &mut Window, cx: &mut App| {
        // Keep the control press out of the titlebar move gesture.
        window.prevent_default();
        cx.stop_propagation();
    };
    let custom_zoom = onzoom.is_some();
    let on_click = move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
        cx.stop_propagation();
        if let Some(handler) = onzoom.as_ref() {
            handler(window, cx);
        } else if is_minimize {
            window.minimize_window();
        } else if is_maximize {
            window.zoom_window();
        } else if let Some(handler) = onclose.as_ref() {
            handler(event, window, cx);
        } else {
            window.remove_window();
        }
    };
    div()
        .id(match &button {
            WindowButton::Minimize => "titlebar-minimize",
            WindowButton::Maximize => "titlebar-maximize",
            WindowButton::Restore => "titlebar-restore",
            WindowButton::Close => "titlebar-close",
        })
        .debug_selector(move || {
            if custom_zoom {
                "titlebar-custom-zoom".into()
            } else {
                "titlebar-control".into()
            }
        })
        .when(custom_zoom, |el| {
            el.focusable()
                .tab_stop(true)
                .focus_visible(move |style| style.border_1().border_color(colors.focus))
        })
        .role(gpui::Role::Button)
        .aria_label(label)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .when(kde, |el| {
            el.size(px(24.)).rounded(px(12.)).bg(colors.control_bg)
        })
        .when(!kde, |el| {
            el.w(px(tokens::titlebar::CONTROL_WIDTH)).h_full()
        })
        .text_color(text)
        .hover(move |style| style.bg(hover_bg).text_color(hover_text))
        .active(move |style| style.bg(active_bg).text_color(hover_text))
        .when(is_windows, |el| el.window_control_area(area))
        .when(!is_windows, |el| {
            el.on_mouse_down(MouseButton::Left, on_mouse_down)
                .on_click(on_click)
        })
        .child(button.glyph(kde))
        .into_any_element()
}

#[cfg(target_os = "macos")]
fn macos_traffic_lights_right_edge(window: &Window) -> Option<Pixels> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSView, NSWindowButton};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let _main_thread = MainThreadMarker::new()?;
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return None;
    };
    // SAFETY: The borrowed AppKit handle provides a live NSView for this window.
    // It is accessed on the main thread and never retained past this call.
    let view = unsafe { &*appkit.ns_view.cast::<NSView>().as_ptr() };
    let native_window = view.window()?;
    let right_edge = [
        NSWindowButton::CloseButton,
        NSWindowButton::MiniaturizeButton,
        NSWindowButton::ZoomButton,
    ]
    .into_iter()
    .filter_map(|kind| native_window.standardWindowButton(kind))
    .filter(|button| !button.isHiddenOrHasHiddenAncestor())
    .map(|button| {
        // AppKit view coordinates are already in logical points.
        let bounds = view.convertRect_fromView(button.bounds(), Some(&button));
        (bounds.origin.x + bounds.size.width) as f32
    })
    .filter(|edge| edge.is_finite() && *edge > 0.)
    .fold(0., f32::max);
    Some(px(right_edge))
}

/// Composites the titlebar surface over the window background so control fills
/// remain opaque when the bar uses a translucent glass or custom color.
fn opaque_titlebar_surface(background: Hsla, window_background: Hsla) -> u32 {
    let top = background.to_rgb();
    let under = window_background.to_rgb();
    let alpha = background.a.clamp(0., 1.);
    let channel = |top: f32, under: f32| {
        ((top * alpha + under * (1. - alpha)).clamp(0., 1.) * 255.).round() as u32
    };
    (channel(top.r, under.r) << 16) | (channel(top.g, under.g) << 8) | channel(top.b, under.b)
}

/// KDE paints circular window controls, so their rest, hover and pressed fills
/// are mixed from the resolved titlebar surface instead of fixed theme fills.
/// The blend moves toward whichever of black/white contrasts with the bar, so
/// default light bars keep the reference `#EBEBEB` and dark/custom bars stay
/// legible across all interaction states.
fn kde_control_fills(background: Hsla, theme: &Theme) -> (Hsla, Hsla, Hsla) {
    let surface_u32 = opaque_titlebar_surface(background, rgb(theme.background()).into());
    let surface: Hsla = rgb(surface_u32).into();
    let white: Hsla = rgb(crate::theme::WHITE).into();
    let black: Hsla = rgb(0).into();
    let toward_white = SemanticColors::contrast_ratio(white, surface)
        >= SemanticColors::contrast_ratio(black, surface);
    let (target, weights) = if toward_white {
        (0xfafcff, [14, 24, 32])
    } else {
        (0, [8, 16, 24])
    };
    let blend = |weight| rgb(mix(surface_u32, target, weight)).into();
    (blend(weights[0]), blend(weights[1]), blend(weights[2]))
}

fn titlebar_shadow_color(theme: &Theme) -> Hsla {
    // Mirror the host window: a neutral border tint in light mode and a black
    // edge in dark mode. The dark chrome is nearly black, so a border-colored
    // shadow would be indistinguishable; black preserves the reference fade.
    let color = if theme.dark {
        rgb(0)
    } else {
        rgb(theme.border(false))
    };
    Hsla::from(color).opacity(0.55)
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let locale = Locale::current(cx);
        let colors = theme.colors();
        let is_macos = cfg!(target_os = "macos");
        let is_windows = cfg!(target_os = "windows") && self.native_controls;
        let is_linux = cfg!(target_os = "linux");
        let kde_controls = theme.preset == PlatformPreset::LinuxKde;
        let client_decorated = matches!(window.window_decorations(), Decorations::Client { .. });
        let supported = window.window_controls();
        let show_custom_controls =
            !is_macos && self.show_controls && (!is_linux || client_decorated);
        let show_minimize = show_custom_controls && supported.minimize;
        let custom_zoom = self.show_controls && self.show_maximize && self.custom_zoom.is_some();
        let show_maximize =
            custom_zoom || (show_custom_controls && supported.maximize && self.show_maximize);
        let inset = px(self.content_inset.unwrap_or(tokens::titlebar::PADDING_X));
        #[cfg(target_os = "macos")]
        let left_pad =
            if self.show_controls && !window.is_fullscreen() && !window.is_simple_fullscreen() {
                self.macos_controls_inset.map(px).unwrap_or_else(|| {
                    let extent = macos_traffic_lights_right_edge(window)
                        .unwrap_or(px(tokens::titlebar::MACOS_CONTROLS_INSET));
                    extent + inset
                })
            } else {
                inset
            };
        #[cfg(not(target_os = "macos"))]
        let left_pad = inset;
        let close_inset = if kde_controls {
            px(8.)
        } else {
            px(tokens::spacing::SMALL)
        };
        let right_reserve = if show_custom_controls {
            Self::control_width(show_minimize, show_maximize, kde_controls) + inset + close_inset
        } else if custom_zoom {
            if kde_controls {
                px(24.) + inset + close_inset
            } else {
                px(tokens::titlebar::CONTROL_WIDTH) + inset + close_inset
            }
        } else {
            inset
        };
        let (top_left, top_right) = self.top_radii(window);
        let background = self.background.unwrap_or_else(|| {
            if self.glass && !theme.high_contrast {
                gpui::Hsla::from(rgb(theme.background())).opacity(if theme.dark {
                    0.62
                } else {
                    0.74
                })
            } else {
                gpui::Hsla::from(rgb(theme.background()))
            }
        });
        let state = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(self.id.clone()), "drag".into()),
            cx,
            |_, _| TitleBarState::default(),
        );
        let drag_state = state.clone();
        let up_state = state.clone();
        let move_state = state.clone();
        let double_click_macos = is_macos;
        let double_click_zoom = self.double_click_zoom;
        let double_click_handler = self
            .custom_zoom
            .as_ref()
            .map(|(_, handler)| handler.clone());
        let (control_bg, hover_bg, active_bg) = if kde_controls {
            kde_control_fills(background, &theme)
        } else {
            (
                gpui::transparent_black(),
                rgb(theme.fill(Fill::Light)).into(),
                rgb(theme.fill(Fill::Base)).into(),
            )
        };
        let drag_colors = ControlColors {
            focus: colors.focus,
            control_bg,
            text: colors.text_secondary,
            hover_text: colors.text_primary,
            hover_bg,
            active_bg,
            close_text: colors.text_secondary,
            close_hover_text: rgb(crate::theme::DANGER).into(),
            close_hover_bg: gpui::transparent_black(),
            close_active_bg: gpui::transparent_black(),
        };
        let left = div()
            .when(self.center_flex, |el| el.flex_none())
            .when(!self.center_flex, |el| el.flex_1())
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(tokens::spacing::SMALL))
            .when_some(self.left, |el, left| el.child(left));
        let center = div()
            .when(self.center_flex, |el| el.flex_1())
            .when(!self.center_flex, |el| el.flex_none())
            .min_w_0()
            .flex()
            .items_center()
            .justify_center()
            .when_some(self.center, |el, center| el.child(center));
        let right = div()
            .flex_none()
            .min_w_0()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(tokens::spacing::SMALL))
            .when_some(self.right, |el, right| el.child(right));
        let mut controls = div()
            .id("titlebar-controls")
            .debug_selector(|| "titlebar-controls".into())
            .absolute()
            .right_0()
            .top_0()
            .h_full()
            .flex()
            .items_center()
            .gap(px(if kde_controls { 4. } else { 0. }))
            .pr(close_inset)
            .occlude();
        if show_minimize {
            controls = controls.child(window_button(
                WindowButton::Minimize,
                locale.titlebar_minimize(),
                is_windows,
                kde_controls,
                drag_colors,
                None,
                None,
            ));
        }
        if show_maximize {
            let (maximized, handler) = match self.custom_zoom {
                Some((zoomed, handler)) => (zoomed, Some(handler)),
                None => (window.is_maximized(), None),
            };
            controls = controls.child(window_button(
                if maximized {
                    WindowButton::Restore
                } else {
                    WindowButton::Maximize
                },
                if maximized {
                    locale.titlebar_restore()
                } else {
                    locale.titlebar_maximize()
                },
                is_windows && !custom_zoom,
                kde_controls,
                drag_colors,
                None,
                handler,
            ));
        }
        if show_custom_controls {
            controls = controls.child(window_button(
                WindowButton::Close,
                locale.titlebar_close(),
                is_windows,
                kde_controls,
                drag_colors,
                self.onclose,
                None,
            ));
        }

        div()
            .id(self.id.clone())
            .debug_selector(|| "titlebar".into())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h(px(self.height))
            .pl(left_pad)
            .rounded_tl(top_left)
            .rounded_tr(top_right)
            .bg(background)
            .text_color(rgb(theme.primary_text()))
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .when(self.separator, |el| {
                el.border_b_1()
                    .border_color(self.border_color.unwrap_or(colors.border_light))
            })
            .when(self.bottom_shadow, |el| {
                let shadow = titlebar_shadow_color(&theme);
                el.child(gpui::deferred(
                    div()
                        .debug_selector(|| "titlebar-shadow".into())
                        .absolute()
                        .top(px(self.height - 1.))
                        .left(px(1.))
                        .right(px(1.))
                        .h(px(3.))
                        .bg(gpui::linear_gradient(
                            180.,
                            gpui::linear_color_stop(shadow, 0.),
                            gpui::linear_color_stop(shadow.opacity(0.), 1.),
                        )),
                ))
            })
            .child(
                div()
                    .id("titlebar-drag-area")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .pr(right_reserve)
                    .when(self.draggable, |el| {
                        el.window_control_area(WindowControlArea::Drag)
                            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                                // A focusable child (or an explicit window control)
                                // already owns this press, including double-clicks.
                                if window.default_prevented() {
                                    drag_state.update(cx, |state, _| state.origin = None);
                                    return;
                                }
                                if event.click_count == 2 {
                                    drag_state.update(cx, |state, _| state.origin = None);
                                    if double_click_zoom {
                                        if let Some(handler) = double_click_handler.as_ref() {
                                            handler(window, cx);
                                        } else if double_click_macos {
                                            window.titlebar_double_click();
                                        } else {
                                            window.zoom_window();
                                        }
                                    }
                                    cx.stop_propagation();
                                    return;
                                }
                                drag_state
                                    .update(cx, |state, _| state.origin = Some(event.position));
                            })
                            .on_mouse_move(move |event, _window, cx| {
                                if !event.dragging() {
                                    move_state.update(cx, |state, _| state.origin = None);
                                    return;
                                }
                                let Some(origin) = move_state.read(cx).origin else {
                                    return;
                                };
                                let delta = event.position - origin;
                                if f32::from(delta.x).abs() >= 1. || f32::from(delta.y).abs() >= 1.
                                {
                                    move_state.update(cx, |state, _| state.origin = None);
                                    // Windows uses the native caption hit-test
                                    // (`WindowControlArea::Drag`). Starting our
                                    // own move loop there races the native one.
                                    #[cfg(not(target_os = "windows"))]
                                    _window.start_window_move();
                                    cx.stop_propagation();
                                }
                            })
                            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                                up_state.update(cx, |state, _| state.origin = None);
                            })
                            .on_mouse_down_out(move |_, _, cx| {
                                state.update(cx, |state, _| state.origin = None);
                            })
                            .on_mouse_down(MouseButton::Right, move |event, window, _| {
                                if is_linux && client_decorated {
                                    window.show_window_menu(event.position);
                                }
                            })
                    })
                    .child(left)
                    .child(center)
                    .when(!self.center_flex, |el| el.child(div().flex_1()))
                    .child(right),
            )
            .when(show_custom_controls || custom_zoom, |el| el.child(controls))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Theme;

    struct Harness;

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            el_titlebar()
                .id("test-titlebar")
                .left(
                    div()
                        .debug_selector(|| "titlebar-left".into())
                        .child("gpui-el"),
                )
                .center(
                    div()
                        .debug_selector(|| "titlebar-center".into())
                        .child("Center"),
                )
                .right(
                    div()
                        .debug_selector(|| "titlebar-right".into())
                        .child("Tools"),
                )
        }
    }

    #[test]
    fn window_control_options_are_opt_out() {
        let default = el_titlebar();
        assert!(default.show_maximize);
        assert!(default.double_click_zoom);

        let custom = el_titlebar().show_maximize(false).double_click_zoom(false);
        assert!(!custom.show_maximize);
        assert!(!custom.double_click_zoom);
    }

    #[gpui::test]
    fn custom_zoom_handles_double_click_button_and_keyboard(cx: &mut gpui::TestAppContext) {
        use std::cell::Cell;
        struct Zoom(Rc<Cell<u32>>);
        impl gpui::Render for Zoom {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let count = self.0.clone();
                el_titlebar().onzoom(false, move |_, _| count.set(count.get() + 1))
            }
        }
        let calls = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view(|_, _| Zoom(calls.clone()));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let bar = view.debug_bounds("titlebar").expect("titlebar");
        view.simulate_event(gpui::MouseDownEvent {
            button: MouseButton::Left,
            position: bar.center(),
            modifiers: gpui::Modifiers::default(),
            click_count: 2,
            first_mouse: false,
        });
        assert_eq!(calls.get(), 1);
        let button = view
            .debug_bounds("titlebar-custom-zoom")
            .expect("custom zoom button");
        view.simulate_click(button.center(), gpui::Modifiers::default());
        assert_eq!(calls.get(), 2);
        view.update(|window, cx| window.focus_next(cx));
        let keystroke = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap()
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.simulate_event(gpui::KeyUpEvent { keystroke });
        assert_eq!(calls.get(), 3);
    }

    #[gpui::test]
    fn custom_zoom_handles_double_click_with_controls_hidden(cx: &mut gpui::TestAppContext) {
        use std::cell::Cell;

        struct Zoom(Rc<Cell<u32>>);
        impl gpui::Render for Zoom {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let calls = self.0.clone();
                el_titlebar()
                    .show_controls(false)
                    .onzoom(false, move |_, _| calls.set(calls.get() + 1))
            }
        }

        let calls = Rc::new(Cell::new(0));
        let (_, view) = cx.add_window_view(|_, _| Zoom(calls.clone()));
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("titlebar-custom-zoom").is_none());
        let bar = view.debug_bounds("titlebar").expect("titlebar");
        view.simulate_event(gpui::MouseDownEvent {
            button: MouseButton::Left,
            position: bar.center(),
            modifiers: gpui::Modifiers::default(),
            click_count: 2,
            first_mouse: false,
        });
        assert_eq!(calls.get(), 1);
    }

    #[gpui::test]
    fn titlebar_renders_all_three_slots(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        let (_, view) = cx.add_window_view(|_, _| Harness);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("titlebar").is_some());
        assert!(view.debug_bounds("titlebar-left").is_some());
        assert!(view.debug_bounds("titlebar-center").is_some());
        assert!(view.debug_bounds("titlebar-right").is_some());
        assert!(view.debug_bounds("titlebar-shadow").is_none());
    }

    #[gpui::test]
    fn titlebar_slots_use_the_same_gap_from_window_edges_without_controls(
        cx: &mut gpui::TestAppContext,
    ) {
        struct BarWithoutControls;
        impl gpui::Render for BarWithoutControls {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_titlebar()
                    .show_controls(false)
                    .left(div().debug_selector(|| "edge-left".into()).size(px(24.)))
                    .right(div().debug_selector(|| "edge-right".into()).size(px(24.)))
            }
        }
        let (_, view) = cx.add_window_view(|_, _| BarWithoutControls);
        view.update(|window, cx| window.draw(cx).clear(cx));
        let bar = view.debug_bounds("titlebar").expect("titlebar");
        let left = view.debug_bounds("edge-left").expect("left slot content");
        let right = view.debug_bounds("edge-right").expect("right slot content");
        assert_eq!(left.left() - bar.left(), px(16.));
        assert_eq!(bar.right() - right.right(), px(16.));
    }

    #[cfg(target_os = "macos")]
    #[gpui::test]
    fn macos_titlebar_reserves_right_space_only_for_right_controls(cx: &mut gpui::TestAppContext) {
        struct MacBar {
            left_override: Option<f32>,
            zoom: bool,
        }
        impl gpui::Render for MacBar {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_titlebar()
                    .when_some(self.left_override, |bar, inset| {
                        bar.macos_controls_inset(inset)
                    })
                    .left(div().debug_selector(|| "macbar-left".into()).size(px(24.)))
                    .right(div().debug_selector(|| "macbar-right".into()).size(px(24.)))
                    .when(self.zoom, |bar| bar.onzoom(false, |_, _| {}))
            }
        }
        let (_, view) = cx.add_window_view(|_, _| MacBar {
            left_override: None,
            zoom: false,
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let bar = view.debug_bounds("titlebar").expect("titlebar");
        let left = view.debug_bounds("macbar-left").expect("left slot content");
        let right = view
            .debug_bounds("macbar-right")
            .expect("right slot content");
        // The GPUI test window has no AppKit handle, so the group extent falls back to 80 px.
        assert_eq!(left.left() - bar.left(), px(80. + 16.));
        assert_eq!(bar.right() - right.right(), px(16.));
        assert!(view.debug_bounds("titlebar-controls").is_none());

        let (_, view) = cx.add_window_view(|_, _| MacBar {
            left_override: Some(100.),
            zoom: true,
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let bar = view.debug_bounds("titlebar").expect("titlebar");
        let left = view.debug_bounds("macbar-left").expect("left slot content");
        let right = view
            .debug_bounds("macbar-right")
            .expect("right slot content");
        let zoom = view
            .debug_bounds("titlebar-custom-zoom")
            .expect("custom zoom button");
        assert_eq!(left.left() - bar.left(), px(100.));
        assert_eq!(zoom.left() - right.right(), px(16.));
    }

    #[gpui::test]
    fn bottom_shadow_is_opt_in_and_starts_at_the_bottom_edge(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Shadowed;
        impl gpui::Render for Shadowed {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_titlebar()
                    .id("shadowed-titlebar")
                    .height(40.)
                    .bottom_shadow(true)
                    .left("Title")
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Shadowed);
        view.update(|window, cx| window.draw(cx).clear(cx));
        let bar = view.debug_bounds("titlebar").expect("titlebar");
        let shadow = view
            .debug_bounds("titlebar-shadow")
            .expect("titlebar shadow");
        assert_eq!(shadow.size.height, px(3.));
        assert_eq!(shadow.top(), bar.bottom() - px(1.));
        assert_eq!(shadow.left(), bar.left() + px(1.));
        assert_eq!(shadow.right(), bar.right() - px(1.));
        assert_eq!(titlebar_shadow_color(&Theme::light()).a, 0.55);
        assert_eq!(titlebar_shadow_color(&Theme::dark()).a, 0.55);
    }

    #[test]
    fn dark_shadow_keeps_contrast_on_the_gallery_workspace() {
        let dark = Theme::dark();
        let shadow = titlebar_shadow_color(&dark);
        let surface: Hsla = rgb(0x202122).into();
        let blended = surface.blend(shadow);
        assert!(
            surface.l - blended.l > 0.02,
            "dark titlebar shadow must stay visible on the #202122 gallery surface"
        );
    }

    #[gpui::test]
    fn titlebar_uses_the_configured_height_and_square_corners(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            reduced_motion: true,
            ..Theme::light()
        });
        struct Square;
        impl gpui::Render for Square {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_titlebar()
                    .id("square-titlebar")
                    .height(48.)
                    .window_radius(0)
                    .left("Title")
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Square);
        view.update(|window, cx| window.draw(cx).clear(cx));
        let bounds = view.debug_bounds("titlebar").expect("titlebar");
        assert_eq!(bounds.size.height, px(48.));
    }

    #[gpui::test]
    fn glass_titlebar_renders_in_dark_theme(cx: &mut gpui::TestAppContext) {
        cx.set_global(Theme {
            dark: true,
            reduced_motion: true,
            ..Theme::dark()
        });
        struct Glass;
        impl gpui::Render for Glass {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_titlebar().id("glass-titlebar").glass(true).left("Glass")
            }
        }
        let (_, view) = cx.add_window_view(|_, _| Glass);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("titlebar").is_some());
    }
    #[gpui::test]
    fn kde_titlebar_controls_use_compact_circular_targets(cx: &mut gpui::TestAppContext) {
        struct Zoom;
        impl gpui::Render for Zoom {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_titlebar().onzoom(false, |_, _| {})
            }
        }
        cx.set_global(Theme::light().preset(PlatformPreset::LinuxKde));
        let (_, view) = cx.add_window_view(|_, _| Zoom);
        view.simulate_resize(gpui::size(px(600.), px(300.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let button = view
            .debug_bounds("titlebar-custom-zoom")
            .expect("custom zoom button");
        assert_eq!(button.size, gpui::size(px(24.), px(24.)));
        let expected: Hsla = rgb(0xebebeb).into();
        let fill = gpui::solid_background(expected);
        assert!(
            view.update(|window, _| window
                .painted_quads()
                .iter()
                .any(|quad| quad.background == fill)),
            "KDE light window controls should use the #EBEBEB background"
        );
    }
    #[gpui::test]
    fn kde_dark_titlebar_controls_derive_visible_base_and_hover_fills(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Zoom;
        impl gpui::Render for Zoom {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                el_titlebar().onzoom(false, |_, _| {})
            }
        }
        cx.set_global(Theme::dark().preset(PlatformPreset::LinuxKde));
        let (_, view) = cx.add_window_view(|_, _| Zoom);
        view.simulate_resize(gpui::size(px(600.), px(300.)));
        view.update(|window, cx| window.draw(cx).clear(cx));
        let button = view
            .debug_bounds("titlebar-custom-zoom")
            .expect("custom zoom button");
        let surface = 0x141414;
        let base: Hsla = rgb(mix(surface, 0xfafcff, 14)).into();
        let hover: Hsla = rgb(mix(surface, 0xfafcff, 24)).into();
        assert_ne!(base, hover);
        let has_fill = |view: &mut gpui::VisualTestContext, color: Hsla| {
            let fill = gpui::solid_background(color);
            view.update(|window, _| {
                window
                    .painted_quads()
                    .iter()
                    .any(|quad| quad.background == fill)
            })
        };
        assert!(
            has_fill(view, base),
            "KDE dark controls should derive their rest fill from the titlebar surface"
        );
        assert!(!has_fill(view, hover));
        view.simulate_mouse_move(button.center(), None, Default::default());
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            has_fill(view, hover),
            "KDE dark hover should be visibly stronger than the rest fill"
        );
    }
}

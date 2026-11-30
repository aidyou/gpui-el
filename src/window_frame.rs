//! Client-side window frame and shadow.
//!
//! On Linux, compositors do not add a shadow to a client-decorated GPUI window
//! unless the application draws one. macOS and Windows provide a system window
//! shadow, so [`WindowFrame`] passes its child through unchanged there.
//!
//! On Linux client decorations the frame reserves a transparent shadow gutter,
//! reports it through [`Window::set_client_inset`], and draws a rounded border
//! and shadow around the child. The host window must use a transparent window
//! background on Linux for the gutter to composite over the desktop.
//!
//! This is a visual frame, not a resize implementation. Windows that already
//! have resize handles keep them inside the frame.

use gpui::{
    AnyElement, App, BoxShadow, Corners, Decorations, Hsla, IntoElement, RenderOnce, Window, div,
    point, prelude::*, px, rgb, transparent_black,
};

use crate::{Theme, tokens};

/// Default Linux CSD shadow gutter in logical pixels.
pub const WINDOW_SHADOW_SIZE: f32 = 20.;

/// Creates a client-side window frame with a shadow on Linux.
#[track_caller]
pub fn el_window_frame() -> WindowFrame {
    WindowFrame::new()
}

/// Wraps a window root with a rounded border and CSD shadow where needed.
#[derive(IntoElement)]
pub struct WindowFrame {
    content: Option<AnyElement>,
    radius: u32,
    shadow_size: f32,
}

impl Default for WindowFrame {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowFrame {
    pub fn new() -> Self {
        Self {
            content: None,
            radius: tokens::radius::WINDOW as u32,
            shadow_size: WINDOW_SHADOW_SIZE,
        }
    }

    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Sets the visible window corner radius in logical pixels.
    pub fn radius(mut self, radius: u32) -> Self {
        self.radius = radius;
        self
    }

    /// Sets the Linux shadow gutter. `0` disables the shadow.
    pub fn shadow_size(mut self, size: f32) -> Self {
        self.shadow_size = if size.is_finite() {
            size.max(0.)
        } else {
            WINDOW_SHADOW_SIZE
        };
        self
    }
}

impl RenderOnce for WindowFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let content = self.content.unwrap_or_else(|| div().into_any_element());
        if !cfg!(target_os = "linux") {
            return div().size_full().child(content).into_any_element();
        }
        let Decorations::Client { tiling } = window.window_decorations() else {
            return div().size_full().child(content).into_any_element();
        };

        let theme = Theme::current(cx);
        let radius = px(self.radius as f32);
        let fullscreen = window.is_fullscreen();
        let radii = if fullscreen {
            Corners::default()
        } else {
            let corner = |a: bool, b: bool| if !a && !b { radius } else { px(0.) };
            Corners {
                top_left: corner(tiling.top, tiling.left),
                top_right: corner(tiling.top, tiling.right),
                bottom_left: corner(tiling.bottom, tiling.left),
                bottom_right: corner(tiling.bottom, tiling.right),
            }
        };
        let tiled = tiling.top && tiling.bottom && tiling.left && tiling.right;
        let shadow = if fullscreen || tiled {
            px(0.)
        } else {
            px(self.shadow_size)
        };
        window.set_client_inset(shadow);
        window.set_client_corner_radii(radii.clone());

        let shadow_color = Hsla::from(rgb(0)).opacity(if theme.dark { 0.45 } else { 0.18 });
        let shadow_layers = vec![
            BoxShadow {
                color: shadow_color,
                offset: point(px(0.), px(2.)),
                blur_radius: px(10.),
                spread_radius: px(-1.),
                inset: false,
            },
            BoxShadow {
                color: shadow_color,
                offset: point(px(0.), px(1.)),
                blur_radius: px(3.),
                spread_radius: px(0.),
                inset: false,
            },
        ];

        div()
            .id("window-frame")
            .size_full()
            .flex()
            .flex_col()
            .bg(transparent_black())
            .when(!tiling.top, |el| el.pt(shadow))
            .when(!tiling.bottom, |el| el.pb(shadow))
            .when(!tiling.left, |el| el.pl(shadow))
            .when(!tiling.right, |el| el.pr(shadow))
            .child(
                div()
                    .id("window-surface")
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .rounded_tl(radii.top_left)
                    .rounded_tr(radii.top_right)
                    .rounded_bl(radii.bottom_left)
                    .rounded_br(radii.bottom_right)
                    .border_1()
                    .border_color(rgb(theme.border_lighter()))
                    .when(!tiled, |el| el.shadow(shadow_layers))
                    .child(content),
            )
            .into_any_element()
    }
}
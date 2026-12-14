//! Element Plus Image.
//!
//! A native image element with fit modes, loading/error placeholders, optional
//! lazy start, and a keyboard-accessible preview viewer. The viewer reuses the
//! library Dialog for focus trapping, Escape handling, and native layer order.

use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Entity, FocusHandle, ImageCacheError, ImageSource,
    ImgResourceLoader, IntoElement, ObjectFit, RenderOnce, SharedString, Window, div, img,
    prelude::*, px,
};

use crate::{AvatarFit, Locale, Theme, el_button, el_dialog, tokens};

/// Image object-fit behavior, shared with Avatar.
pub type ImageFit = AvatarFit;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type SwitchHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type ViewerKeyHandler = Rc<dyn Fn(&gpui::KeyDownEvent, &mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum ImageStatus {
    #[default]
    Loading,
    Loaded,
    Error,
}

struct ImageState {
    source_key: Option<u64>,
    status: ImageStatus,
    started: bool,
    lazy_scheduled: bool,
    lazy_task: Option<gpui::Task<()>>,
    show_viewer: bool,
    index: usize,
    scale: f32,
    focus: FocusHandle,
    viewer_focus: FocusHandle,
    viewer_scroll: gpui::ScrollHandle,
    stage_bounds: Option<gpui::Bounds<gpui::Pixels>>,
    pan_start: Option<(gpui::Point<gpui::Pixels>, gpui::Point<gpui::Pixels>)>,
}

impl ImageState {
    fn new(
        cx: &mut gpui::Context<Self>,
        index: usize,
        scale: f32,
        focus: Option<FocusHandle>,
    ) -> Self {
        Self {
            source_key: None,
            status: ImageStatus::Loading,
            started: false,
            lazy_scheduled: false,
            lazy_task: None,
            show_viewer: false,
            index,
            scale,
            focus: focus.unwrap_or_else(|| cx.focus_handle()),
            viewer_focus: cx.focus_handle(),
            viewer_scroll: gpui::ScrollHandle::new(),
            stage_bounds: None,
            pan_start: None,
        }
    }
}

/// Creates an Image with a stable call-site ID.
#[track_caller]
pub fn el_image(source: impl Into<ImageSource>) -> Image {
    Image::new(source)
}

/// An Element Plus image with optional preview viewer.
#[derive(IntoElement)]
#[must_use]
pub struct Image {
    scrollbar_always: bool,
    id: ElementId,
    source: ImageSource,
    alt: Option<SharedString>,
    fit: ImageFit,
    width: Option<f32>,
    height: Option<f32>,
    lazy: bool,
    placeholder: Option<AnyElement>,
    error: Option<AnyElement>,
    preview: bool,
    preview_sources: Vec<ImageSource>,
    initial_index: usize,
    infinite: bool,
    close_on_press_escape: bool,
    hide_on_click_modal: bool,
    zoom_rate: f32,
    scale: f32,
    min_scale: f32,
    max_scale: f32,
    onload: Option<Handler>,
    onerror: Option<Handler>,
    onshow: Option<Handler>,
    onclose: Option<Handler>,
    onswitch: Option<SwitchHandler>,
    accessibility_label: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
}

impl Image {
    crate::scrollbar::scrollbar_always_setter!(scrollbar_always);
    /// Creates an image with a stable call-site ID.
    #[track_caller]
    pub fn new(source: impl Into<ImageSource>) -> Self {
        Self {
            scrollbar_always: false,
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            source: source.into(),
            alt: None,
            fit: ImageFit::Fill,
            width: None,
            height: None,
            lazy: false,
            placeholder: None,
            error: None,
            preview: false,
            preview_sources: Vec::new(),
            initial_index: 0,
            infinite: true,
            close_on_press_escape: true,
            hide_on_click_modal: false,
            zoom_rate: 1.2,
            scale: 1.,
            min_scale: 0.2,
            max_scale: 7.,
            onload: None,
            onerror: None,
            onshow: None,
            onclose: None,
            onswitch: None,
            accessibility_label: None,
            focus_handle: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Uses a host-owned focus handle for the preview trigger.
    ///
    /// Without this the image creates its own handle. A host handle lets the
    /// application restore or inspect focus around the preview viewer.
    pub fn focus_handle(mut self, focus: FocusHandle) -> Self {
        self.focus_handle = Some(focus);
        self
    }

    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = Some(alt.into());
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.));
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(0.));
        self
    }

    /// Defers image loading until the first scheduled frame. This is a native
    /// one-frame deferral, not a Web intersection observer.
    pub fn lazy(mut self, lazy: bool) -> Self {
        self.lazy = lazy;
        self
    }

    pub fn placeholder(mut self, placeholder: impl IntoElement) -> Self {
        self.placeholder = Some(placeholder.into_any_element());
        self
    }

    pub fn error(mut self, error: impl IntoElement) -> Self {
        self.error = Some(error.into_any_element());
        self
    }

    pub fn preview(mut self, preview: bool) -> Self {
        self.preview = preview;
        self
    }

    pub fn preview_sources(mut self, sources: impl IntoIterator<Item = ImageSource>) -> Self {
        self.preview_sources = sources.into_iter().collect();
        self.preview = true;
        self
    }

    pub fn initial_index(mut self, index: usize) -> Self {
        self.initial_index = index;
        self
    }

    pub fn infinite(mut self, infinite: bool) -> Self {
        self.infinite = infinite;
        self
    }

    pub fn close_on_press_escape(mut self, close: bool) -> Self {
        self.close_on_press_escape = close;
        self
    }

    pub fn hide_on_click_modal(mut self, hide: bool) -> Self {
        self.hide_on_click_modal = hide;
        self
    }

    pub fn zoom_rate(mut self, rate: f32) -> Self {
        self.zoom_rate = rate.max(1.01);
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    pub fn min_scale(mut self, scale: f32) -> Self {
        self.min_scale = scale.max(0.01);
        self
    }

    pub fn max_scale(mut self, scale: f32) -> Self {
        self.max_scale = scale.max(0.01);
        self
    }

    pub fn onload(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onload = Some(Rc::new(handler));
        self
    }

    pub fn onerror(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onerror = Some(Rc::new(handler));
        self
    }

    pub fn onshow(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onshow = Some(Rc::new(handler));
        self
    }

    pub fn onclose(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.onclose = Some(Rc::new(handler));
        self
    }

    pub fn onswitch(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.onswitch = Some(Rc::new(handler));
        self
    }

    fn accessible_name(&self, locale: Locale) -> SharedString {
        self.accessibility_label
            .clone()
            .or_else(|| self.alt.clone())
            .unwrap_or_else(|| locale.image_label().into())
    }

    fn clamp_scale(&self, scale: f32) -> f32 {
        scale.clamp(
            self.min_scale.min(self.max_scale),
            self.min_scale.max(self.max_scale),
        )
    }
}

fn next_index(current: usize, len: usize, forward: bool, infinite: bool) -> usize {
    if len == 0 {
        return 0;
    }
    let current = current.min(len - 1);
    if forward {
        if current.saturating_add(1) >= len {
            if infinite { 0 } else { current }
        } else {
            current + 1
        }
    } else if current == 0 {
        if infinite { len - 1 } else { current }
    } else {
        current - 1
    }
}

fn image_source_key(source: &ImageSource) -> u64 {
    let mut hasher = DefaultHasher::new();
    match source {
        ImageSource::Resource(resource) => {
            0_u8.hash(&mut hasher);
            resource.hash(&mut hasher);
        }
        ImageSource::Render(image) => {
            1_u8.hash(&mut hasher);
            (Arc::as_ptr(image) as usize).hash(&mut hasher);
        }
        ImageSource::Image(image) => {
            2_u8.hash(&mut hasher);
            (Arc::as_ptr(image) as usize).hash(&mut hasher);
        }
        ImageSource::Custom(loader) => {
            3_u8.hash(&mut hasher);
            (Arc::as_ptr(loader) as *const () as usize).hash(&mut hasher);
        }
    }
    hasher.finish()
}

// GPUI's ImageSource::Custom stores its loader in Arc even though window and
// view state are intentionally single-threaded here.
#[allow(clippy::arc_with_non_send_sync)]
fn observe_image(
    source: ImageSource,
    state: Entity<ImageState>,
    onload: Option<Handler>,
    onerror: Option<Handler>,
) -> ImageSource {
    match source {
        ImageSource::Resource(resource) => ImageSource::Custom(Arc::new(move |window, cx| {
            let result = window.use_asset::<ImgResourceLoader>(&resource, cx);
            report_image_result(
                &result,
                &state,
                onload.as_ref(),
                onerror.as_ref(),
                window,
                cx,
            );
            result
        })),
        ImageSource::Custom(loader) => ImageSource::Custom(Arc::new(move |window, cx| {
            let result = loader(window, cx);
            report_image_result(
                &result,
                &state,
                onload.as_ref(),
                onerror.as_ref(),
                window,
                cx,
            );
            result
        })),
        ImageSource::Render(image) => ImageSource::Custom(Arc::new(move |window, cx| {
            let result = Some(Ok(image.clone()));
            report_image_result(
                &result,
                &state,
                onload.as_ref(),
                onerror.as_ref(),
                window,
                cx,
            );
            result
        })),
        ImageSource::Image(image) => ImageSource::Custom(Arc::new(move |window, cx| {
            let result = Some(
                image
                    .to_image_data(cx.svg_renderer())
                    .map_err(ImageCacheError::from),
            );
            report_image_result(
                &result,
                &state,
                onload.as_ref(),
                onerror.as_ref(),
                window,
                cx,
            );
            result
        })),
    }
}

fn report_image_result(
    result: &Option<Result<Arc<gpui::RenderImage>, ImageCacheError>>,
    state: &Entity<ImageState>,
    onload: Option<&Handler>,
    onerror: Option<&Handler>,
    window: &mut Window,
    cx: &mut App,
) {
    let next = match result {
        Some(Ok(_)) => ImageStatus::Loaded,
        Some(Err(_)) => ImageStatus::Error,
        None => return,
    };
    let changed = state.update(cx, |state, _| {
        if state.status == next {
            false
        } else {
            state.status = next;
            true
        }
    });
    if changed {
        match next {
            ImageStatus::Loaded => {
                if let Some(handler) = onload {
                    handler(window, cx);
                }
            }
            ImageStatus::Error => {
                if let Some(handler) = onerror {
                    handler(window, cx);
                }
            }
            ImageStatus::Loading => {}
        }
        window.refresh();
    }
}

impl RenderOnce for Image {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = Locale::current(cx);
        let theme = Theme::current(cx);
        let colors = theme.colors();
        let source = self.source.clone();
        let source_key = image_source_key(&source);
        let initial_index = self.initial_index;
        let initial_scale = self.clamp_scale(self.scale);
        let initial_focus = self.focus_handle.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, move |_, cx| {
            ImageState::new(cx, initial_index, initial_scale, initial_focus)
        });
        if state.read(cx).source_key != Some(source_key) {
            state.update(cx, |state, _| {
                state.source_key = Some(source_key);
                state.status = ImageStatus::Loading;
                state.started = false;
                state.lazy_scheduled = false;
                state.lazy_task = None;
            });
        }
        let status = state.read(cx).status;
        let started = state.read(cx).started;
        if self.lazy && !started && !state.read(cx).lazy_scheduled {
            state.update(cx, |state, _| state.lazy_scheduled = true);
            let current_view = window.current_view();
            let task_state = state.clone();
            let task = window.spawn(cx, async move |cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(1))
                    .await;
                cx.update(move |_, cx| {
                    task_state.update(cx, |state, _| state.started = true);
                    cx.notify(current_view);
                })
                .ok();
            });
            state.update(cx, |state, _| state.lazy_task = Some(task));
        }
        let show_image = !self.lazy || started;
        let accessible_name = self.accessible_name(locale);
        let preview_state = state.clone();
        let preview_onshow = self.onshow.clone();
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "image".into())
            .relative()
            .overflow_hidden()
            .flex_none()
            .when_some(self.width, |el, width| el.w(px(width)))
            .when_some(self.height, |el, height| el.h(px(height)))
            .when(self.preview, |el| {
                el.track_focus(&state.read(cx).focus)
                    .tab_stop(true)
                    .focusable()
                    .role(gpui::Role::Button)
                    .focus_visible(move |style| style.border_color(colors.focus).border_2())
                    .on_click(move |_: &ClickEvent, window, cx| {
                        preview_state.update(cx, |state, _| state.show_viewer = true);
                        if let Some(handler) = preview_onshow.as_ref() {
                            handler(window, cx);
                        }
                        window.refresh();
                    })
            })
            .when(!self.preview, |el| el.role(gpui::Role::Image))
            .aria_label(accessible_name);
        if status == ImageStatus::Error {
            root = root.child(
                div()
                    .w_full()
                    .h_full()
                    .min_w(px(160.))
                    .min_h(px(120.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(colors.surface_muted)
                    .text_color(colors.text_placeholder)
                    .text_size(px(tokens::font_size::BASE))
                    .child(
                        self.error
                            .unwrap_or_else(|| locale.image_error().into_any_element()),
                    ),
            );
        } else {
            if show_image {
                let observed = observe_image(
                    source,
                    state.clone(),
                    self.onload.clone(),
                    self.onerror.clone(),
                );
                root = root.child(
                    img(observed)
                        .id((self.id.clone(), "inner"))
                        .when_some(self.width, |el, width| el.w(px(width)))
                        .when_some(self.height, |el, height| el.h(px(height)))
                        .object_fit(ObjectFit::from(self.fit))
                        .when(status == ImageStatus::Loading, |el| el.opacity(0.)),
                );
            }
            if status == ImageStatus::Loading || !show_image {
                root = root.child(
                    div()
                        .absolute()
                        .inset_0()
                        .bg(colors.surface_muted)
                        .child(self.placeholder.unwrap_or_else(|| div().into_any_element())),
                );
            }
        }

        let mut preview_sources = self.preview_sources;
        if preview_sources.is_empty() {
            preview_sources.push(self.source.clone());
        }
        let preview_len = preview_sources.len();
        let index = state.read(cx).index.min(preview_len.saturating_sub(1));
        let scale = state.read(cx).scale;
        let show_viewer = state.read(cx).show_viewer;
        if self.preview && show_viewer && preview_len > 0 {
            let viewport = window.viewport_size();
            let base_width = (viewport.width * 0.75).min(px(1200.)).max(px(240.));
            let base_height = (viewport.height * 0.65).min(px(800.)).max(px(180.));
            let preview_source = preview_sources
                .get(index)
                .cloned()
                .unwrap_or_else(|| self.source.clone());
            let state = state.clone();
            let onclose = self.onclose.clone();
            let onswitch = self.onswitch.clone();
            let infinite = self.infinite;
            let zoom_rate = self.zoom_rate;
            let min_scale = self.min_scale.min(self.max_scale);
            let max_scale = self.min_scale.max(self.max_scale);
            let viewer_focus = state.read(cx).viewer_focus.clone();
            let viewer_scroll = state.read(cx).viewer_scroll.clone();
            let viewer_keys: ViewerKeyHandler = {
                let state = state.clone();
                let onswitch = onswitch.clone();
                let viewer_scroll = viewer_scroll.clone();
                Rc::new(move |event, window, cx| {
                    let handled = match event.keystroke.key.as_str() {
                        "left" | "right" => {
                            let current = state.read(cx).index;
                            let target = next_index(
                                current,
                                preview_len,
                                event.keystroke.key == "right",
                                infinite,
                            );
                            if target == current {
                                false
                            } else {
                                state.update(cx, |state, _| state.index = target);
                                if let Some(handler) = onswitch.as_ref() {
                                    handler(target, window, cx);
                                }
                                true
                            }
                        }
                        "+" | "=" => {
                            let old = state.read(cx).scale;
                            let next = (old * zoom_rate).clamp(min_scale, max_scale);
                            if let Some(stage) = state.read(cx).stage_bounds {
                                let pointer = window.mouse_position();
                                if stage.contains(&pointer) {
                                    let local = pointer - stage.origin;
                                    let ratio = next / old;
                                    let offset = viewer_scroll.offset();
                                    viewer_scroll.set_offset(gpui::point(
                                        offset.x + local.x * (1. - ratio),
                                        offset.y + local.y * (1. - ratio),
                                    ));
                                }
                            }
                            state.update(cx, |state, _| state.scale = next);
                            true
                        }
                        "-" => {
                            let old = state.read(cx).scale;
                            let next = (old / zoom_rate).clamp(min_scale, max_scale);
                            if let Some(stage) = state.read(cx).stage_bounds {
                                let pointer = window.mouse_position();
                                if stage.contains(&pointer) {
                                    let local = pointer - stage.origin;
                                    let ratio = next / old;
                                    let offset = viewer_scroll.offset();
                                    viewer_scroll.set_offset(gpui::point(
                                        offset.x + local.x * (1. - ratio),
                                        offset.y + local.y * (1. - ratio),
                                    ));
                                }
                            }
                            state.update(cx, |state, _| state.scale = next);
                            true
                        }
                        "0" => {
                            state.update(cx, |state, _| state.scale = 1.);
                            true
                        }
                        _ => false,
                    };
                    if handled {
                        window.refresh();
                        cx.stop_propagation();
                    }
                })
            };
            let content_keys = viewer_keys.clone();
            let footer_keys = viewer_keys;
            let previous = el_button()
                .id("image-preview-previous")
                .small()
                .label(locale.image_previous())
                .disabled(index == 0 && !infinite)
                .onclick({
                    let state = state.clone();
                    let onswitch = onswitch.clone();
                    move |_, window, cx| {
                        let next = state.update(cx, |state, _| {
                            state.index = next_index(state.index, preview_len, false, infinite);
                            state.index
                        });
                        if let Some(handler) = onswitch.as_ref() {
                            handler(next, window, cx);
                        }
                        window.refresh();
                    }
                });
            let next = el_button()
                .id("image-preview-next")
                .small()
                .label(locale.image_next())
                .disabled(index + 1 >= preview_len && !infinite)
                .onclick({
                    let state = state.clone();
                    move |_, window, cx| {
                        let next = state.update(cx, |state, _| {
                            state.index = next_index(state.index, preview_len, true, infinite);
                            state.index
                        });
                        if let Some(handler) = onswitch.as_ref() {
                            handler(next, window, cx);
                        }
                        window.refresh();
                    }
                });
            let zoom_out = el_button()
                .id("image-preview-zoom-out")
                .small()
                .label(locale.image_zoom_out())
                .onclick({
                    let state = state.clone();
                    move |_, window, cx| {
                        state.update(cx, |state, _| {
                            state.scale = (state.scale / zoom_rate).clamp(min_scale, max_scale);
                        });
                        window.refresh();
                    }
                });
            let zoom_in = el_button()
                .id("image-preview-zoom-in")
                .small()
                .label(locale.image_zoom_in())
                .onclick({
                    let state = state.clone();
                    move |_, window, cx| {
                        state.update(cx, |state, _| {
                            state.scale = (state.scale * zoom_rate).clamp(min_scale, max_scale);
                        });
                        window.refresh();
                    }
                });
            root = root.child(
                el_dialog()
                    .id((self.id.clone(), "preview"))
                    .open(true)
                    .fullscreen(true)
                    .initial_focus(viewer_focus.clone())
                    .close_on_click_modal(self.hide_on_click_modal)
                    .close_on_press_escape(self.close_on_press_escape)
                    .accessibility_label(locale.image_preview())
                    .child(
                        crate::el_scrollbar()
                            .id((self.id.clone(), "preview-chrome"))
                            .always(self.scrollbar_always)
                            .decorate(
                                div()
                                    .id((self.id.clone(), "preview-scroll"))
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .overflow_scroll()
                                    .track_scroll(&viewer_scroll)
                                    .cursor(gpui::CursorStyle::OpenHand)
                                    .track_focus(&viewer_focus)
                                    .tab_stop(false)
                                    .on_key_down(move |event, window, cx| {
                                        content_keys(event, window, cx)
                                    })
                                    .on_mouse_down(gpui::MouseButton::Left, {
                                        let state = state.clone();
                                        let viewer_scroll = viewer_scroll.clone();
                                        let viewer_focus = viewer_focus.clone();
                                        move |event, window, cx| {
                                            viewer_focus.focus(window, cx);
                                            state.update(cx, |state, _| {
                                                state.pan_start =
                                                    Some((event.position, viewer_scroll.offset()));
                                            });
                                            cx.stop_propagation();
                                        }
                                    })
                                    .on_mouse_move({
                                        let state = state.clone();
                                        let viewer_scroll = viewer_scroll.clone();
                                        move |event, window, cx| {
                                            if event.pressed_button != Some(gpui::MouseButton::Left)
                                            {
                                                return;
                                            }
                                            let Some((start, offset)) = state.read(cx).pan_start
                                            else {
                                                return;
                                            };
                                            let delta = event.position - start;
                                            viewer_scroll.set_offset(gpui::point(
                                                offset.x + delta.x,
                                                offset.y + delta.y,
                                            ));
                                            window.refresh();
                                            cx.stop_propagation();
                                        }
                                    })
                                    .on_mouse_up(gpui::MouseButton::Left, {
                                        let state = state.clone();
                                        move |_, _, cx| {
                                            state.update(cx, |state, _| state.pan_start = None);
                                            cx.stop_propagation();
                                        }
                                    })
                                    .child(
                                        div()
                                            .id((self.id.clone(), "preview-stage"))
                                            .debug_selector(|| "image-preview-stage".into())
                                            .w(base_width * scale)
                                            .h(base_height * scale)
                                            .child(
                                                gpui::canvas(|_, _, _| {}, {
                                                    let state = state.clone();
                                                    move |bounds, _, _, cx| {
                                                        if state.read(cx).stage_bounds
                                                            != Some(bounds)
                                                        {
                                                            state.update(cx, |state, _| {
                                                                state.stage_bounds = Some(bounds);
                                                            });
                                                        }
                                                    }
                                                })
                                                .absolute()
                                                .inset_0(),
                                            )
                                            .child(
                                                img(preview_source)
                                                    .id("image-preview-source")
                                                    .size_full()
                                                    .object_fit(ObjectFit::Contain)
                                                    .with_fallback(move || {
                                                        locale.image_error().into_any_element()
                                                    }),
                                            ),
                                    ),
                                viewer_scroll.clone(),
                            ),
                    )
                    .footer(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(8.))
                            .on_key_down(move |event, window, cx| footer_keys(event, window, cx))
                            .child(previous)
                            .child(
                                div()
                                    .debug_selector(|| "image-preview-next".into())
                                    .child(next),
                            )
                            .child(zoom_out)
                            .child(zoom_in),
                    )
                    .onclose(move |window, cx| {
                        state.update(cx, |state, _| state.show_viewer = false);
                        if let Some(handler) = onclose.as_ref() {
                            handler(window, cx);
                        }
                        window.refresh();
                    }),
            );
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn defaults_and_scale_bounds_are_safe() {
        let image = el_image("image.png");
        assert_eq!(image.fit, ImageFit::Fill);
        assert!(!image.preview);
        assert_eq!(image.zoom_rate, 1.2);
        assert_eq!(image.scale, 1.);
        assert_eq!(image.min_scale, 0.2);
        assert_eq!(image.max_scale, 7.);
        assert_eq!(image.clamp_scale(0.), 0.2);
        assert_eq!(image.clamp_scale(99.), 7.);
        assert_eq!(el_image("image.png").zoom_rate(0.).zoom_rate, 1.01);
    }

    #[test]
    fn preview_navigation_respects_infinite_mode() {
        assert_eq!(next_index(0, 3, true, true), 1);
        assert_eq!(next_index(2, 3, true, true), 0);
        assert_eq!(next_index(2, 3, true, false), 2);
        assert_eq!(next_index(0, 3, false, true), 2);
        assert_eq!(next_index(0, 3, false, false), 0);
        assert_eq!(next_index(0, 0, true, true), 0);
    }

    #[test]
    fn source_identity_changes_with_resource_and_loader() {
        assert_ne!(
            image_source_key(&ImageSource::from("one.png")),
            image_source_key(&ImageSource::from("two.png"))
        );
    }

    struct Harness {
        source: ImageSource,
        focus: FocusHandle,
        errors: Rc<Cell<usize>>,
        shows: Rc<Cell<usize>>,
        closes: Rc<Cell<usize>>,
        switches: Rc<RefCell<Vec<usize>>>,
    }

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            let errors = self.errors.clone();
            let shows = self.shows.clone();
            let closes = self.closes.clone();
            let switches = self.switches.clone();
            div().size_full().p(px(20.)).child(
                el_image(self.source.clone())
                    .id("image-test")
                    .focus_handle(self.focus.clone())
                    .width(160.)
                    .height(120.)
                    .alt("Demo")
                    .preview(true)
                    .preview_sources([self.source.clone(), self.source.clone()])
                    .onerror(move |_, _| errors.set(errors.get() + 1))
                    .onshow(move |_, _| shows.set(shows.get() + 1))
                    .onclose(move |_, _| closes.set(closes.get() + 1))
                    .onswitch(move |index, _, _| switches.borrow_mut().push(index)),
            )
        }
    }

    #[gpui::test]
    fn error_reports_once_and_preview_events_work(cx: &mut gpui::TestAppContext) {
        let errors = Rc::new(Cell::new(0));
        let shows = Rc::new(Cell::new(0));
        let closes = Rc::new(Cell::new(0));
        let switches = Rc::new(RefCell::new(Vec::new()));
        let source = ImageSource::Custom(Arc::new(|_: &mut Window, _: &mut App| {
            Some(Err(ImageCacheError::Asset("missing".into())))
        }));
        let focus = cx.update(|cx| cx.focus_handle().tab_stop(true));
        let (host, view) = cx.add_window_view({
            let focus = focus.clone();
            let errors = errors.clone();
            let shows = shows.clone();
            let closes = closes.clone();
            let switches = switches.clone();
            move |_, cx| {
                cx.set_reduce_motion(true);
                Harness {
                    source: source.clone(),
                    focus,
                    errors,
                    shows,
                    closes,
                    switches,
                }
            }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        view.run_until_parked();
        assert_eq!(errors.get(), 1);
        let image = view.debug_bounds("image").expect("image bounds");
        view.simulate_click(image.center(), gpui::Modifiers::default());
        assert_eq!(shows.get(), 1);
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.debug_bounds("dialog-panel").is_some());
        let next = view
            .debug_bounds("image-preview-next")
            .expect("next preview button");
        view.simulate_click(next.center(), gpui::Modifiers::default());
        assert_eq!(*switches.borrow(), vec![1]);
        let close = view
            .debug_bounds("dialog-close")
            .expect("close preview button");
        view.simulate_click(close.center(), gpui::Modifiers::default());
        assert_eq!(closes.get(), 1);

        let image_focus = host.read_with(view, |harness, _| harness.focus.clone());
        view.update(|window, cx| {
            image_focus.focus(window, cx);
            window.draw(cx).clear(cx);
        });
        let enter = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap()
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: enter.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.simulate_event(gpui::KeyUpEvent { keystroke: enter });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(shows.get(), 2);
        assert!(view.debug_bounds("dialog-panel").is_some());

        let right = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os("right", cx.platform_info().os).unwrap()
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: right,
            is_held: false,
            prefer_character_input: false,
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(*switches.borrow(), vec![1, 0]);

        let before = view
            .debug_bounds("image-preview-stage")
            .expect("preview source")
            .size
            .width;
        let plus = view
            .update(|_, cx| gpui::Keystroke::parse_with_os("=", cx.platform_info().os).unwrap());
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: plus,
            is_held: false,
            prefer_character_input: false,
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let after = view
            .debug_bounds("image-preview-stage")
            .expect("scaled preview source")
            .size
            .width;
        assert!(after > before);
    }
}

use gpui::{
    App, Bounds, Context, Render, Window, WindowAppearance, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, div, point, prelude::*, px, rgb, size,
};
use gpui_el::{Space, TitleBar, el_button, el_titlebar, el_window_frame};

use crate::{Gallery, copy::Copy, dark_shell, demo::stack};

struct TitleBarDemo {
    s: &'static Copy,
    glass: bool,
    radius: u32,
    show_slots: bool,
    show_controls: bool,
    draggable: bool,
    bottom_shadow: bool,
}

impl TitleBarDemo {
    fn new(s: &'static Copy, _: &mut Context<Self>) -> Self {
        Self {
            s,
            glass: false,
            radius: 10,
            show_slots: true,
            show_controls: true,
            draggable: true,
            bottom_shadow: true,
        }
    }
}

impl Render for TitleBarDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        let background = rgb(if dark {
            dark_shell::BACKGROUND
        } else {
            0xffffff
        });
        let muted = rgb(if dark { dark_shell::MUTED } else { 0x909399 });
        let bar = el_titlebar()
            .id("titlebar-demo-bar")
            .glass(self.glass)
            .window_radius(self.radius)
            .show_controls(self.show_controls)
            .draggable(self.draggable)
            .bottom_shadow(self.bottom_shadow);
        let bar = if dark {
            bar.background(rgb(dark_shell::TITLEBAR).into())
                .border_color(rgb(dark_shell::TITLEBAR_BORDER).into())
        } else {
            bar
        };
        let bar = if self.show_slots {
            bar.left(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(self.s.titlebar_left.as_str()),
            )
            .center(
                div()
                    .text_size(px(12.))
                    .text_color(muted)
                    .child(self.s.titlebar_center.as_str()),
            )
            .right(
                div().flex().items_center().gap(px(6.)).child(
                    el_button()
                        .id("titlebar-demo-tool")
                        .small()
                        .label(self.s.titlebar_right.as_str()),
                ),
            )
        } else {
            bar
        };
        let bar = bar.onclose(|_, window, _| window.remove_window());
        let controls = div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(12.))
            .bg(background)
            .p(px(24.))
            .child(
                div()
                    .text_size(px(18.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("TitleBar demo"),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(muted)
                    .child(self.s.titlebar_demo_note.as_str()),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(
                        el_button()
                            .id("titlebar-demo-transparent")
                            .label(if self.glass {
                                "Transparent: on"
                            } else {
                                "Transparent: off"
                            })
                            .onclick(cx.listener(|this, _, _, cx| {
                                this.glass = !this.glass;
                                cx.notify();
                            })),
                    )
                    .child(
                        el_button()
                            .id("titlebar-demo-rounded")
                            .label("Rounded (10)")
                            .onclick(cx.listener(|this, _, _, cx| {
                                this.radius = 10;
                                cx.notify();
                            })),
                    )
                    .child(
                        el_button()
                            .id("titlebar-demo-square")
                            .label("Square (0)")
                            .onclick(cx.listener(|this, _, _, cx| {
                                this.radius = 0;
                                cx.notify();
                            })),
                    )
                    .child(
                        el_button()
                            .id("titlebar-demo-slots")
                            .label(if self.show_slots {
                                "Slots: on"
                            } else {
                                "Slots: off"
                            })
                            .onclick(cx.listener(|this, _, _, cx| {
                                this.show_slots = !this.show_slots;
                                cx.notify();
                            })),
                    )
                    .child(
                        el_button()
                            .id("titlebar-demo-controls")
                            .label(if self.show_controls {
                                "Controls: on"
                            } else {
                                "Controls: off"
                            })
                            .onclick(cx.listener(|this, _, _, cx| {
                                this.show_controls = !this.show_controls;
                                cx.notify();
                            })),
                    )
                    .child(
                        el_button()
                            .id("titlebar-demo-draggable")
                            .label(if self.draggable {
                                "Draggable: on"
                            } else {
                                "Draggable: off"
                            })
                            .onclick(cx.listener(|this, _, _, cx| {
                                this.draggable = !this.draggable;
                                cx.notify();
                            })),
                    )
                    .child(
                        el_button()
                            .id("titlebar-demo-shadow")
                            .label(if self.bottom_shadow {
                                "Shadow: on"
                            } else {
                                "Shadow: off"
                            })
                            .onclick(cx.listener(|this, _, _, cx| {
                                this.bottom_shadow = !this.bottom_shadow;
                                cx.notify();
                            })),
                    )
                    .child(
                        el_button()
                            .id("titlebar-demo-close")
                            .label("Close window")
                            .onclick(|_, window, _| window.remove_window()),
                    ),
            )
            .child(div().text_size(px(12.)).text_color(muted).child(
                "Drag the bar, double-click to zoom, and use the platform window controls.",
            ));
        let demo = div()
            .size_full()
            .flex()
            .flex_col()
            .child(bar)
            .child(controls);
        el_window_frame().child(demo)
    }
}

fn open_titlebar_demo(cx: &mut App, parent: &Window, s: &'static Copy) {
    let demo_size = size(px(640.), px(420.));
    let center = parent.bounds().center();
    let origin = point(
        center.x - demo_size.width * 0.5,
        center.y - demo_size.height * 0.5,
    );
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(WindowBounds::Windowed(Bounds::new(origin, demo_size)));
    options.window_min_size = Some(size(px(420.), px(260.)));
    options.window_decorations = if cfg!(target_os = "macos") {
        None
    } else {
        Some(WindowDecorations::Client)
    };
    // Glass is only meaningful with a blurred window background and a
    // transparent host behind the titlebar; the demo owns both.
    options.window_background = WindowBackgroundAppearance::Blurred;
    options.app_id = Some("gpui-el-titlebar-demo".into());
    let open = cx.open_window(options, move |_, cx| cx.new(|cx| TitleBarDemo::new(s, cx)));
    cx.spawn(async move |_| {
        if let Err(error) = open.await {
            eprintln!("Could not open the titlebar demo: {error}");
        }
    })
    .detach();
}

impl Gallery {
    pub(crate) fn titlebars(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        let muted = rgb(if self.dark {
            dark_shell::MUTED
        } else {
            0x909399
        });
        self.section(
            cx,
            "titlebar-demo",
            &s.titlebar_demo,
            || {
                "let mut options = TitleBar::window_options();\noptions.window_background = WindowBackgroundAppearance::Blurred;\ncx.open_window(options, |_, cx| cx.new(|cx| TitleBarDemo::new(s, cx))).await?;"
                    .into()
            },
            stack(10.)
                .child(
                    el_button()
                        .id("titlebar-open-demo")
                        .primary()
                        .label(s.titlebar_open.as_str())
                        .onclick(cx.listener(move |_, _, window, cx| {
                            open_titlebar_demo(cx, window, s);
                        })),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(muted)
                        .child(s.titlebar_demo_note.as_str()),
                ),
        )
    }
}

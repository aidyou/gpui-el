use gpui::{Context, Div, div, prelude::*, px};
use gpui_el::{ImageFit, el_icon, el_image};

use crate::{Gallery, copy::Copy, demo::row};

impl Gallery {
    pub(crate) fn images(&self, s: &'static Copy, cx: &Context<Self>) -> Div {
        let section =
            |id, title, code: &str, controls| self.section(cx, id, title, || code.into(), controls);
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(section(
                "image-basic",
                &s.image_basic,
                r#"el_image("images/landscape.svg")
    .width(320.)
    .height(180.)
    .alt("Landscape")
    .fit(ImageFit::Cover);"#,
                row().child(
                    el_image("images/landscape.svg")
                        .id("image-basic")
                        .width(320.)
                        .height(180.)
                        .alt("Landscape")
                        .fit(ImageFit::Cover),
                ),
            ))
            .child(section(
                "image-preview",
                &s.image_preview,
                r#"el_image("images/landscape.svg")
    .width(240.)
    .height(135.)
    .preview_sources([
        "images/landscape.svg".into(),
        "images/detail.svg".into(),
    ]);"#,
                row().child(
                    div().debug_selector(|| "image-preview-demo".into()).child(
                        el_image("images/landscape.svg")
                            .id("image-preview")
                            .width(240.)
                            .height(135.)
                            .alt("Preview landscape")
                            .preview_sources([
                                "images/landscape.svg".into(),
                                "images/detail.svg".into(),
                            ]),
                    ),
                ),
            ))
            .child(section(
                "image-error",
                &s.image_error,
                r#"el_image("images/missing.svg")
    .width(240.)
    .height(135.)
    .error(div().child("Image unavailable"));"#,
                row()
                    .child(
                        el_image("images/missing.svg")
                            .id("image-error")
                            .width(240.)
                            .height(135.)
                            .alt("Missing image")
                            .error(div().child("Image unavailable")),
                    )
                    .child(
                        el_image("images/detail.svg")
                            .id("image-lazy")
                            .width(240.)
                            .height(135.)
                            .lazy(true)
                            .placeholder(el_icon("picture").size(32.)),
                    ),
            ))
    }
}

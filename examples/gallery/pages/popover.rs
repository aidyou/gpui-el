use gpui::{Context, div, prelude::*};
use gpui_el::{Space, TooltipTrigger, el_button, el_popover};

use crate::{Gallery, copy::Copy, demo::stack};

#[derive(Default)]
pub(crate) struct State {
    /// Clicks on the action inside the rich popover, so the nested control has
    /// visible feedback without closing the panel.
    actions: usize,
}

impl Gallery {
    pub(crate) fn popovers(&self, s: &'static Copy, cx: &Context<Self>) -> Space {
        stack(16.)
            .child(self.section(
                cx,
                "popover-basic",
                &s.popover_basic,
                || "el_popover().title(\"Details\").content(\"Native content\").child(el_button().label(\"Hover me\"));".into(),
                div()
                    .debug_selector(|| "popover-basic-area".into())
                    .child(
                        el_popover()
                            .id("popover-basic-demo")
                            .title(s.popover_title.as_str())
                            .content(s.popover_content.as_str())
                            .child(el_button().id("popover-basic-trigger").label(s.tooltip_hover.as_str())),
                    ),
            ))
            .child(self.section(
                cx,
                "popover-rich",
                &s.popover_rich,
                || "el_popover().content(div().child(\"Rich native content\"));".into(),
                el_popover()
                    .id("popover-rich-demo")
                    .title(s.popover_title.as_str())
                    .width(240.)
                    .content(
                        stack(8.)
                            .child(s.popover_rich_body.as_str())
                            .child(
                                el_button()
                                    .id("popover-rich-action")
                                    .small()
                                    .label(format!(
                                        "{} ({})",
                                        s.popover_action, self.popover.actions
                                    ))
                                    .onclick(cx.listener(|this, _, _, cx| {
                                        this.popover.actions += 1;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(el_button().label(s.popover_rich.as_str())),
            ))
            .child(self.section(
                cx,
                "popover-click",
                &s.popover_click,
                || "el_popover().trigger(TooltipTrigger::Click).content(\"Click content\");".into(),
                el_popover()
                    .id("popover-click-demo")
                    .trigger(TooltipTrigger::Click)
                    .title(s.popover_title.as_str())
                    .content(s.popover_content.as_str())
                    .child(el_button().id("popover-click-trigger").label(s.tooltip_click.as_str())),
            ))
    }
}

//! Element Plus Collapse and CollapseItem.
//!
//! A controlled or uncontrolled disclosure list with optional accordion mode,
//! left/right icons, disabled panels, custom titles/content, keyboard activation,
//! and a synchronous `before_collapse` gate. Content uses the shared collapse
//! transition and therefore honors reduced motion.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, IntoElement, RenderOnce, SharedString, Window, div,
    prelude::*, px,
};

use crate::{Icon, Locale, Theme, TransitionEffect, el_component_icon, el_transition, tokens};

type BeforeCollapse = Rc<dyn Fn(&SharedString) -> bool>;
type ChangeHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;

/// Position of the default expand icon.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CollapseIconPosition {
    Left,
    #[default]
    Right,
}

#[derive(Default)]
struct CollapseState {
    active: Vec<SharedString>,
}

/// Creates a Collapse with a stable call-site ID.
#[track_caller]
pub fn el_collapse() -> Collapse {
    Collapse::new()
}

/// An Element Plus collapse disclosure list.
#[derive(IntoElement)]
#[must_use]
pub struct Collapse {
    id: ElementId,
    items: Vec<CollapseItem>,
    accordion: bool,
    active: Option<Vec<SharedString>>,
    default_active: Vec<SharedString>,
    icon_position: CollapseIconPosition,
    before_collapse: Option<BeforeCollapse>,
    onchange: Option<ChangeHandler>,
    accessibility_label: Option<SharedString>,
}

impl Default for Collapse {
    fn default() -> Self {
        Self::new()
    }
}

impl Collapse {
    /// Creates an uncontrolled collapse with no active panels.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            items: Vec::new(),
            accordion: false,
            active: None,
            default_active: Vec::new(),
            icon_position: CollapseIconPosition::Right,
            before_collapse: None,
            onchange: None,
            accessibility_label: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn item(mut self, item: CollapseItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = CollapseItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn accordion(mut self, accordion: bool) -> Self {
        self.accordion = accordion;
        self
    }

    /// Sets the controlled active panel names.
    pub fn active(mut self, active: impl IntoIterator<Item = SharedString>) -> Self {
        self.active = Some(active.into_iter().collect());
        self
    }

    /// Sets the initial active names for uncontrolled use.
    pub fn default_active(mut self, active: impl IntoIterator<Item = SharedString>) -> Self {
        self.default_active = active.into_iter().collect();
        self
    }

    pub fn icon_position(mut self, position: CollapseIconPosition) -> Self {
        self.icon_position = position;
        self
    }

    /// Sets a synchronous gate. Returning false prevents the toggle.
    pub fn before_collapse(mut self, gate: impl Fn(&SharedString) -> bool + 'static) -> Self {
        self.before_collapse = Some(Rc::new(gate));
        self
    }

    /// Reports the complete active-name vector after a successful toggle.
    pub fn onchange(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.onchange = Some(Rc::new(handler));
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

fn next_active(
    current: &[SharedString],
    name: &SharedString,
    accordion: bool,
) -> Vec<SharedString> {
    if accordion {
        return if current.first().is_some_and(|active| active == name) {
            Vec::new()
        } else {
            vec![name.clone()]
        };
    }
    let mut next = current.to_vec();
    if let Some(index) = next.iter().position(|active| active == name) {
        next.remove(index);
    } else {
        next.push(name.clone());
    }
    next
}

impl RenderOnce for Collapse {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = Locale::current(cx);
        let theme = Theme::current(cx);
        let colors = theme.colors();
        let default_active = self.default_active.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, move |_, _| CollapseState {
            active: default_active,
        });
        if let Some(active) = self.active.as_ref()
            && state.read(cx).active != *active
        {
            state.update(cx, |state, _| state.active = active.clone());
        }
        let label = self
            .accessibility_label
            .clone()
            .unwrap_or_else(|| locale.collapse_label().into());
        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| "collapse".into())
            .role(gpui::Role::Group)
            .aria_label(label)
            .w_full()
            .when_some(theme.resolved_font(cx), |el, family| el.font_family(family))
            .border_color(colors.border_light);
        root = root
            .rounded(px(theme.radii().panel))
            .overflow_hidden()
            .border_1();
        let item_count = self.items.len();
        for (index, item) in self.items.into_iter().enumerate() {
            let last = index + 1 == item_count;
            let active = state.read(cx).active.contains(&item.name);
            let focus = window
                .use_keyed_state((item.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone();
            let title = item.title.clone().unwrap_or_else(|| item.name.clone());
            let state = state.clone();
            let name = item.name.clone();
            let accordion = self.accordion;
            let before = self.before_collapse.clone();
            let onchange = self.onchange.clone();
            let mut header = div()
                .id((item.id.clone(), "header"))
                .debug_selector(move || format!("collapse-header-{}", item.name))
                .track_focus(&focus)
                .tab_stop(!item.disabled)
                .role(gpui::Role::Button)
                .aria_label(title.clone())
                .aria_expanded(active)
                .w_full()
                .min_h(px(tokens::control_height::DEFAULT))
                .flex()
                .items_center()
                .px(px(8.))
                .bg(colors.surface)
                .text_size(px(tokens::font_size::BASE))
                .font_weight(tokens::FONT_WEIGHT_PRIMARY)
                .text_color(if item.disabled {
                    colors.text_disabled
                } else {
                    colors.text_primary
                })
                .border_b_1()
                .border_color(if active || last {
                    colors.border_light.opacity(0.)
                } else {
                    colors.border_light
                })
                .focus_visible(move |style| {
                    style.border_color(colors.focus).bg(colors.surface_muted)
                });
            if !item.disabled {
                header = header.on_click(move |_: &ClickEvent, window, cx| {
                    if before.as_ref().is_some_and(|gate| !gate(&name)) {
                        return;
                    }
                    let next = state.update(cx, |state, _| {
                        let next = next_active(&state.active, &name, accordion);
                        state.active = next.clone();
                        next
                    });
                    if let Some(handler) = onchange.as_ref() {
                        handler(next, window, cx);
                    }
                    window.refresh();
                });
            }
            let arrow = item.icon.clone().unwrap_or_else(|| {
                if active {
                    el_component_icon("arrow-down")
                } else {
                    el_component_icon("arrow-right")
                }
            });
            let arrow = div()
                .flex_none()
                .text_color(if item.disabled {
                    colors.text_disabled
                } else {
                    colors.text_secondary
                })
                .child(arrow.size(14.));
            let title_content = item
                .title_content
                .unwrap_or_else(|| title.clone().into_any_element());
            match self.icon_position {
                CollapseIconPosition::Left => {
                    header = header
                        .gap(px(8.))
                        .child(arrow)
                        .child(div().flex_1().text_left().child(title_content));
                }
                CollapseIconPosition::Right => {
                    header = header
                        .child(div().flex_1().text_left().child(title_content))
                        .child(arrow);
                }
            }
            root = root.child(header);
            if let Some(content) = item.content {
                root = root.child(
                    el_transition(
                        (item.id.clone(), "content"),
                        active,
                        TransitionEffect::Collapse,
                    )
                    .child(
                        div()
                            .id((item.id.clone(), "content"))
                            .debug_selector(|| "collapse-content".into())
                            .role(gpui::Role::Region)
                            .aria_label(title)
                            .pb(px(24.))
                            .bg(colors.surface)
                            .text_size(px(tokens::font_size::BASE))
                            .line_height(px(23.))
                            .text_color(colors.text_primary)
                            .child(content),
                    ),
                );
            }
        }
        root
    }
}

/// Creates a CollapseItem with the given stable panel name.
#[track_caller]
pub fn el_collapse_item(name: impl Into<SharedString>) -> CollapseItem {
    CollapseItem::new(name)
}

/// One Element Plus collapse panel.
#[must_use]
pub struct CollapseItem {
    id: ElementId,
    name: SharedString,
    title: Option<SharedString>,
    title_content: Option<AnyElement>,
    icon: Option<Icon>,
    disabled: bool,
    content: Option<AnyElement>,
}

impl CollapseItem {
    /// Creates a panel with a stable call-site ID and explicit active name.
    #[track_caller]
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            name: name.into(),
            title: None,
            title_content: None,
            icon: None,
            disabled: false,
            content: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self.title_content = None;
        self
    }

    pub fn title_content(mut self, title: impl IntoElement) -> Self {
        self.title_content = Some(title.into_any_element());
        self.title = None;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn active_names_toggle_and_accordion_replaces() {
        let a = SharedString::from("a");
        let b = SharedString::from("b");
        assert_eq!(next_active(&[], &a, false), vec![a.clone()]);
        assert_eq!(
            next_active(std::slice::from_ref(&a), &a, false),
            Vec::<SharedString>::new()
        );
        assert_eq!(
            next_active(std::slice::from_ref(&a), &b, false),
            vec![a.clone(), b.clone()]
        );
        assert_eq!(
            next_active(std::slice::from_ref(&a), &b, true),
            vec![b.clone()]
        );
        assert_eq!(
            next_active(std::slice::from_ref(&b), &b, true),
            Vec::<SharedString>::new()
        );
    }

    #[test]
    fn item_dimensions_are_independent() {
        let item = el_collapse_item("panel")
            .title("Panel")
            .icon(el_component_icon("setting"))
            .disabled(true)
            .content(div().child("Content"));
        assert_eq!(item.name.as_ref(), "panel");
        assert_eq!(item.title.as_deref(), Some("Panel"));
        assert!(item.icon.is_some());
        assert!(item.disabled);
        assert!(item.content.is_some());
    }

    struct Harness {
        active: Rc<RefCell<Vec<SharedString>>>,
        changes: Rc<std::cell::Cell<usize>>,
    }

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            let active = self.active.clone();
            let changes = self.changes.clone();
            div().size_full().p(px(20.)).child(
                el_collapse()
                    .id("collapse-test")
                    .accordion(true)
                    .item(
                        el_collapse_item("a")
                            .id("collapse-a")
                            .title("First")
                            .content(div().child("First content")),
                    )
                    .item(
                        el_collapse_item("b")
                            .id("collapse-b")
                            .title("Second")
                            .content(div().child("Second content")),
                    )
                    .item(
                        el_collapse_item("disabled")
                            .id("collapse-disabled")
                            .title("Disabled")
                            .disabled(true)
                            .content(div().child("Disabled content")),
                    )
                    .onchange(move |next, _, _| {
                        *active.borrow_mut() = next;
                        changes.set(changes.get() + 1);
                    }),
            )
        }
    }

    fn press_enter(view: &mut gpui::VisualTestContext) {
        let keystroke = view.update(|_, cx| {
            gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap()
        });
        view.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.simulate_event(gpui::KeyUpEvent { keystroke });
        view.update(|window, cx| window.draw(cx).clear(cx));
    }

    #[gpui::test]
    fn pointer_keyboard_accordion_and_disabled_behavior(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            Theme::light()
                .corner_radii(crate::CornerRadii {
                    panel: Some(16.),
                    ..Default::default()
                })
                .set(cx);
        });
        let active = Rc::new(RefCell::new(Vec::new()));
        let changes = Rc::new(std::cell::Cell::new(0));
        let (_, view) = cx.add_window_view({
            let active = active.clone();
            let changes = changes.clone();
            move |_, cx| {
                cx.set_reduce_motion(true);
                Harness { active, changes }
            }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let first = view
            .debug_bounds("collapse-header-a")
            .expect("first header");
        view.simulate_click(first.center(), gpui::Modifiers::default());
        assert_eq!(*active.borrow(), vec![SharedString::from("a")]);
        assert_eq!(changes.get(), 1);
        let second = view
            .debug_bounds("collapse-header-b")
            .expect("second header");
        view.simulate_click(second.center(), gpui::Modifiers::default());
        assert_eq!(*active.borrow(), vec![SharedString::from("b")]);
        assert_eq!(changes.get(), 2);
        press_enter(view);
        assert!(active.borrow().is_empty());
        assert_eq!(changes.get(), 3);
        let disabled = view
            .debug_bounds("collapse-header-disabled")
            .expect("disabled header");
        view.simulate_click(disabled.center(), gpui::Modifiers::default());
        assert_eq!(changes.get(), 3);
    }

    struct VetoHarness {
        changes: Rc<std::cell::Cell<usize>>,
    }

    impl gpui::Render for VetoHarness {
        fn render(&mut self, _: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            let changes = self.changes.clone();
            div().size_full().p(px(20.)).child(
                el_collapse()
                    .id("collapse-veto")
                    .before_collapse(|_| false)
                    .item(
                        el_collapse_item("a")
                            .id("collapse-veto-a")
                            .title("Veto")
                            .content(div().child("Content")),
                    )
                    .onchange(move |_, _, _| changes.set(changes.get() + 1)),
            )
        }
    }

    #[gpui::test]
    fn before_collapse_can_veto(cx: &mut gpui::TestAppContext) {
        let changes = Rc::new(std::cell::Cell::new(0));
        let (_, view) = cx.add_window_view({
            let changes = changes.clone();
            move |_, cx| {
                cx.set_reduce_motion(true);
                VetoHarness { changes }
            }
        });
        view.update(|window, cx| window.draw(cx).clear(cx));
        let header = view.debug_bounds("collapse-header-a").expect("veto header");
        view.simulate_click(header.center(), gpui::Modifiers::default());
        assert_eq!(changes.get(), 0);
    }
}

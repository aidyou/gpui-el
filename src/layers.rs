//! Window-scoped ownership and ordering for anchored popups and modals.
//!
//! Element Plus stacks popper layers per window: a dropdown opened inside a
//! dialog belongs to that dialog, sits above it, and stays below a dialog that
//! opens later. A fixed depth per component kind cannot express that, so each
//! window keeps a small registry here.
//!
//! Modals register when they open and unregister once their leave animation
//! settles. A popup captures the registry state when it opens, so a popup that
//! belongs to an older modal keeps its lower slot even after a newer modal
//! appears. Priorities live in three bands:
//!
//! - non-modal poppers: `10..19`
//! - a modal and its poppers: `20 + rank * STEP .. 20 + (rank + 1) * STEP`
//! - transient messages: above every modal band
//!
//! The registry is stored as keyed window state, so windows stay independent.

use gpui::{App, ElementId, Entity, Window};

/// Priority of poppers that are not owned by a modal.
const POPPER_BASE: usize = 10;
/// Priority of the first modal in a window.
const MODAL_BASE: usize = 20;
/// Space reserved for one modal and every layer opened inside it.
const STEP: usize = 1_000_000;
/// Messages and notifications stay above every modal band.
const MESSAGE_BASE: usize = 1 << 40;

const REGISTRY_ID: &str = "gpui-el:popup-layers";

/// A modal's claim on a slot in the window's layer stack.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ModalTicket {
    seq: u64,
}

/// The layer a popup belongs to, captured when the popup opens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct PopupTicket {
    modal: Option<u64>,
    ordinal: u64,
}

#[derive(Default)]
pub(crate) struct LayerRegistry {
    /// Open modals, oldest first. Their position is their rank.
    modals: Vec<u64>,
    next_modal: u64,
    next_popup: u64,
}

impl LayerRegistry {
    /// Claims the next layer slot for a modal that is opening.
    pub(crate) fn open_modal(&mut self) -> ModalTicket {
        self.next_modal = self.next_modal.wrapping_add(1);
        let seq = self.next_modal;
        if !self.modals.contains(&seq) {
            self.modals.push(seq);
        }
        ModalTicket { seq }
    }

    /// Priority for a modal that has not claimed a slot yet.
    pub(crate) fn modal_priority(&self, ticket: ModalTicket) -> usize {
        let rank = self
            .modals
            .iter()
            .position(|seq| *seq == ticket.seq)
            .unwrap_or_default();
        MODAL_BASE + rank * STEP
    }

    /// Releases a modal slot once it can no longer paint or take input.
    pub(crate) fn close_modal(&mut self, ticket: ModalTicket) {
        self.modals.retain(|seq| *seq != ticket.seq);
    }

    /// Whether this modal is the newest open one, and therefore owns Tab
    /// traversal and Escape before any modal behind it.
    pub(crate) fn is_topmost(&self, ticket: ModalTicket) -> bool {
        self.modals.last().is_some_and(|seq| *seq == ticket.seq)
    }

    /// Captures the window's topmost modal for a popup that is opening.
    pub(crate) fn capture_popup(&mut self) -> PopupTicket {
        self.next_popup = self.next_popup.wrapping_add(1);
        PopupTicket {
            modal: self.modals.last().copied(),
            ordinal: self.next_popup,
        }
    }

    /// The priority of an open popup. A popup owned by a modal stays within
    /// that modal's band; a popup opened when its modal has already closed
    /// falls back to the unowned band instead of covering a newer modal.
    pub(crate) fn popup_priority(&self, ticket: PopupTicket) -> usize {
        match ticket
            .modal
            .and_then(|seq| self.modals.iter().position(|open| *open == seq))
        {
            Some(rank) => MODAL_BASE + rank * STEP + 1 + (ticket.ordinal as usize % (STEP - 1)),
            None => POPPER_BASE + (ticket.ordinal as usize % 9),
        }
    }
}

/// The registry shared by every layer in one window.
pub(crate) fn registry(window: &mut Window, cx: &mut App) -> Entity<LayerRegistry> {
    window.use_keyed_state(ElementId::Name(REGISTRY_ID.into()), cx, |_, _| {
        LayerRegistry::default()
    })
}

/// Keeps one popup's layer slot in step with its open state and returns the
/// priority to paint it at. Capturing happens when the popup opens, so the
/// slot belongs to the modal that was open at that moment; closing releases it.
pub(crate) fn sync<T: 'static>(
    window: &mut Window,
    cx: &mut App,
    open: bool,
    state: &Entity<T>,
    slot: impl Fn(&T) -> &std::cell::Cell<Option<PopupTicket>>,
) -> usize {
    let registry = registry(window, cx);
    if !open {
        if state.read_with(cx, |state, _| slot(state).get()).is_some() {
            state.update(cx, |state, _| slot(state).set(None));
        }
        return POPPER_BASE;
    }
    let ticket = match state.read_with(cx, |state, _| slot(state).get()) {
        Some(ticket) => ticket,
        None => {
            let ticket = registry.update(cx, |registry, _| registry.capture_popup());
            state.update(cx, |state, _| slot(state).set(Some(ticket)));
            ticket
        }
    };
    registry.read(cx).popup_priority(ticket)
}

/// Priority for transient messages, independent of modal ranks.
pub(crate) fn message_priority(order: usize) -> usize {
    MESSAGE_BASE + order
}

/// The base band for a modal without a claimed slot.
pub(crate) fn default_modal_priority() -> usize {
    MODAL_BASE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popups_belong_to_the_modal_that_was_open_when_they_opened() {
        let mut layers = LayerRegistry::default();
        let first = layers.open_modal();
        let first_popup = layers.capture_popup();
        let first_priority = layers.modal_priority(first);
        let first_popup_priority = layers.popup_priority(first_popup);
        assert!(first_popup_priority > first_priority);

        let second = layers.open_modal();
        let second_priority = layers.modal_priority(second);
        assert!(second_priority > first_popup_priority);
        // The older popup must not move above the newer modal.
        assert_eq!(layers.popup_priority(first_popup), first_popup_priority);

        let second_popup = layers.capture_popup();
        assert!(layers.popup_priority(second_popup) > second_priority);
        assert!(layers.is_topmost(second));
        assert!(!layers.is_topmost(first));

        layers.close_modal(second);
        // Closing the newer modal promotes the older one back to the base band.
        assert_eq!(layers.modal_priority(first), MODAL_BASE);
        assert!(layers.popup_priority(first_popup) > layers.modal_priority(first));
        assert!(layers.is_topmost(first));
    }

    #[test]
    fn unowned_popups_stay_below_every_modal() {
        let mut layers = LayerRegistry::default();
        let popup = layers.capture_popup();
        let modal = layers.open_modal();
        assert!(layers.popup_priority(popup) < layers.modal_priority(modal));
        let inside = layers.capture_popup();
        assert!(layers.popup_priority(inside) > layers.modal_priority(modal));
    }

    #[test]
    fn closed_modal_promotes_the_next_modal_but_not_its_own_popup() {
        let mut layers = LayerRegistry::default();
        let first = layers.open_modal();
        let popup = layers.capture_popup();
        let second = layers.open_modal();
        assert!(layers.popup_priority(popup) < layers.modal_priority(second));
        layers.close_modal(first);
        // The popup captured a modal that no longer owns a slot; it must not
        // rise above the remaining modal.
        assert!(layers.popup_priority(popup) < layers.modal_priority(second));
    }
}

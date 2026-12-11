use gpui::prelude::*;
use gpui_el::{Space, el_icon};

use crate::{catalog, demo::row};

pub(super) fn explicit_icons() -> Space {
    row()
        .child(el_icon("Plus").size(24.))
        .child(catalog::icon("Plus").size(24.))
}

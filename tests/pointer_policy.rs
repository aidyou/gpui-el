//! Pins the desktop pointer policy from `DESKTOP_UI_AUDIT.md` §1.1.
//!
//! Native desktop controls keep the default arrow; disabled state is carried by
//! the drawn colors and accessibility state, not by a forbidden pointer. Only
//! links, text fields and drag/resize handles change the pointer. This test
//! guards the already-cleaned components so a new handler cannot quietly bring
//! the Web hand/forbidden cursors back.

const CONTROL_SOURCES: &[(&str, &str)] = &[
    ("cascader", include_str!("../src/cascader.rs")),
    ("checkbox", include_str!("../src/checkbox.rs")),
    ("color_picker", include_str!("../src/color_picker.rs")),
    ("date_picker", include_str!("../src/date_picker.rs")),
    ("dialog", include_str!("../src/dialog.rs")),
    ("input_number", include_str!("../src/input_number.rs")),
    ("menu", include_str!("../src/menu.rs")),
    ("pagination", include_str!("../src/pagination.rs")),
    ("radio", include_str!("../src/radio.rs")),
    ("select", include_str!("../src/select.rs")),
    ("slider", include_str!("../src/slider.rs")),
    ("switch", include_str!("../src/switch.rs")),
    ("table", include_str!("../src/table.rs")),
    ("tabs", include_str!("../src/tabs.rs")),
    ("tag", include_str!("../src/tag.rs")),
    ("time_picker", include_str!("../src/time_picker.rs")),
    ("tree", include_str!("../src/tree.rs")),
    ("tree_select", include_str!("../src/tree_select.rs")),
];

#[test]
fn controls_keep_the_default_arrow() {
    for (name, source) in CONTROL_SOURCES {
        assert!(
            !source.contains("cursor_not_allowed"),
            "{name} still shows a forbidden pointer on a disabled control"
        );
        assert!(
            !source.contains("cursor_pointer"),
            "{name} still shows a hand pointer on a control"
        );
    }
}

#[test]
fn links_text_and_drag_handles_keep_their_semantic_cursors() {
    // Clickable URLs are the one place a hand pointer stays.
    assert!(include_str!("../src/link.rs").contains("cursor_pointer"));
    assert!(include_str!("../src/breadcrumb.rs").contains("cursor_pointer"));
    // Editable text gets an I-beam.
    assert!(include_str!("../src/input.rs").contains("cursor_text"));
    // Column resize, splitter/drawer resize and image panning keep their own
    // cursors.
    assert!(include_str!("../src/table.rs").contains("CursorStyle::ResizeLeftRight"));
    assert!(include_str!("../src/splitter.rs").contains("CursorStyle::ResizeLeftRight"));
    assert!(include_str!("../src/image.rs").contains("CursorStyle::OpenHand"));
}

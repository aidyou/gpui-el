---
name: gpui-el
description: Build native Rust GPUI interfaces with gpui-el. Use when integrating the crate, choosing Element Plus-inspired desktop components, wiring controlled state and events, or looking up a gpui-el builder, setting, dialog, file tree, or table API.
---

# gpui-el

`gpui-el` is in early development: not every component is fully tested or accepted on every platform, and public APIs may change. Check the version in `Cargo.lock` and verify the affected flow in the host.

Use [the component index](references/index.md) to choose a reference. Read only the pages needed for the task. For a known component, open its page directly, e.g. `references/settings-list.md`, `references/capsule.md`, or `references/tree.md`.

## Workflow

1. **Check the dependency.** The documented baseline uses crates.io `gpui-fast` (`>=0.1.22, <0.2`, tested baseline `0.1.22`) under the crate name `gpui`; use the same package and a Cargo-compatible version as `gpui-el`. `gpui-fast` is API-compatible with upstream `gpui`, but Cargo treats them as distinct packages, so do not mix both in one build. See [application setup](references/application.md) for `init`, locale, theme and icons.
2. **Choose the native component.** Prefer a public `gpui_el::el_*` builder and the typed data it expects. Do not assume Vue props, slots or `v-model` map directly. For read-only key/value details use Card + Row/Col + Text: `Descriptions` was removed. For compact exclusive options use CapsuleSegments; for groups of editable settings use SettingsList.
3. **Wire state and events.** Start with required content; choose controlled state or a documented initial value. A controlled component proposes a value—update the application model, notify the GPUI view and pass the new value back on render. Register the exact event method documented by the component (usually `on` plus the event name, e.g. `onchange`). Give repeated stateful elements stable IDs; use distinct data keys for rows and options. Do not invent setters or callback arguments.
4. **Compose for desktop usability.** Preserve focus and keyboard paths, use native slots, and keep modal and scrolling ownership clear. Use [Dialog](references/dialog.md) or [Drawer](references/drawer.md) for in-window overlays, and [DialogWindow](references/dialog-window.md) for a separate platform window. Do not use a modal overlay to replace a tooltip or a row action.
5. **Check the installed version and the affected flow.** These are API guides, not an exhaustive Rust signature dump. When working from the repo, inspect the linked component source (`src/lib.rs` lists public exports) and the corresponding gallery page. The relative Source and Gallery links require the full repository. In a standalone Skill installation, use [gpui-el Rustdoc](https://docs.rs/gpui-el) for the version in the host's lockfile, or inspect the source of its locked dependency. Treat `cargo check` as a type check; separately try the relevant pointer/keyboard actions in the host. Do not claim platform accessibility or native-window acceptance from headless tests.

## Fast paths

- [SettingsList](references/settings-list.md) · setting descriptions, trailing controls, details, reordering
- [CapsuleSegments](references/capsule.md) · compact exclusive options
- [FilePicker](references/file-picker.md) · in-window file/directory selection, filters, multi-select
- [Tree](references/tree.md) · file sidebars, no caret, branch activation, lazy children
- [Table](references/table.md) · large data, row keys, text copy, sorting and disclosure
- [Form](references/form.md) · form model, validation, binding inputs

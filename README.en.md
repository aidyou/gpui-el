# gpui-el

[简体中文](README.md) | English

**gpui-el is a native GPUI component library for Rust desktop applications.** It takes component functionality and the default theme from [Element Plus](https://element-plus.org/) as a reference, then adapts the experience for desktop use. It is built directly on GPUI: no Vue, DOM, WebView, or Element Plus runtime. It is not a drop-in port of the Element Plus API.

- **Usability first.** Preserve the main operations, then refine the presentation. Where appropriate, components support keyboard navigation, focus, disabled states, IME input, contained scrolling and native popups. The [desktop parity audit](ELEMENT_PLUS_DESKTOP_PARITY_AUDIT.md) records supported behavior and what still needs platform testing.
- **Port useful components, not every upstream page.** Border, Color and Typography are design references, not standalone components. **Descriptions** was removed: compose `Card` + `Row`/`Col` + `Text` for read-only key/value details, or use `Table` for comparing, sorting or copying multiple records. See the [exclusion list](COMPONENT_EXCLUSIONS.md).
- **Add practical desktop controls.** `CapsuleSegments` presents a small set of mutually exclusive options. `SettingsList` arranges titles, descriptions, trailing controls and expandable details, with optional host-managed reordering. `Tree` can hide its caret and toggle branches on a whole-row click, for example in a file sidebar. `FilePicker` provides in-window native file and directory selection with an initial directory, extension filters and multi-select.

## Use in a Rust application

Clone this repository next to the host project and add the following to the host's `Cargo.toml`:

```toml
[dependencies]
gpui-el = { path = "../gpui-el" }
gpui = { package = "gpui-fast", version = "=0.1.17" }
```

Use the same GPUI package source and version in the host and library so `App`, `Window` and other types agree. The host owns application startup, windows and business state. To set the application locale and icon pack or register fonts, call [`gpui_el::init`](api/references/application.md) before opening windows and handle its `Result`.

In a GPUI render method, construct a component with its Rust builder:

```rust
use gpui_el::el_button;

let button = el_button()
    .label("Save")
    .onclick(|_, _, _| {
        // Perform the save in the host application.
    });
```

Component event methods join `on` and the event name without an underscore (`.onclick(...)`, `.onchange(...)`, `.onclose(...)`). Update controlled values in the host and render them again. Give repeated or stateful elements stable IDs that are unique among siblings, using `.id(...)` where available.

## Run the gallery

From this repository's root:

```bash
cargo run --example gallery
```

The gallery uses `gpui-fast-platform =0.1.17` and needs a graphical desktop session and its native dependencies. The Linux example enables X11 and Wayland; install the relevant window-system, graphics and font libraries (such as FreeType and, for X11, `libxcb.so.1`).

The bilingual gallery has interactive demos, copyable Rust snippets and API/event tables. Find **Settings list** under **Data display** and the caret-free file directory example on the **Tree** page. See the [gallery entry point](examples/gallery.rs) and [component demos](examples/gallery/pages/).

## API reference and Agent Skill

- [Component index](api/references/index.md): find the Markdown reference for the component you need.
- [Skill entry point](api/SKILL.md): read this first, then load only the relevant files under `references/`. To install it in a client that supports local Agent Skills, follow that client's instructions; if it requires a directory matching the skill name, copy `api/` as `gpui-el/` with its structure intact. The same Markdown works without a skill loader.
- [Public Rust exports](src/lib.rs) are the starting point for exact signatures and defaults. Useful references: [application setup](api/references/application.md), [CapsuleSegments](api/references/capsule.md), [SettingsList](api/references/settings-list.md), [Tree](api/references/tree.md), and [FilePicker](api/references/file-picker.md).
- [Icon packager](icon-packager/README.md): browse Phosphor Regular (v2.1.1), Lucide (v1.89.0), and Iconoir (v7.12.2), favorite icons, and export `icons.rs`, `icons.tsv`, and SVGs.

### Integrating with ChatSpeed GPUI

Start with buttons, switches or the settings list. `SettingsList` is a gpui-el extension, not an Element Plus or AppKit control; the host owns preference values, reorder results and trailing actions. A host with custom window chrome can use `Theme::current(cx)` to match its chrome to the component theme. `has_active_modal(window, cx)` lets it suppress background shortcuts and focus restoration while an in-window Dialog or Drawer is active, including its closing transition. It does not detect separate native modal windows.

At the time of comparison, ChatSpeed used `gpui-fast 0.1.17`. Match the GPUI and platform package versions before migrating, then verify IME, focus, scrolling and frameless windows in the host.

## Baseline and verification

See the [project constitution](CONSTITUTION.md) for design, tokens and acceptance rules, and the [desktop parity audit](ELEMENT_PLUS_DESKTOP_PARITY_AUDIT.md) for differences and open checks. Automated tests are not desktop acceptance on macOS, Windows, X11 or Wayland. Test platform accessibility, IME, high DPI, window decorations and release-mode large-data performance in the target environment.

The comparison baseline is a local `element-plus-dev` snapshot with no confirmed public commit or verified download. Do not substitute the `2.14.8` tag or the current development branch. The snapshot is not needed to build the library or gallery. For comparison work, obtain the original snapshot from a maintainer and check its [fingerprints](README.md#对照基线与验证边界).

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo test --doc
cargo check --examples
```

The development profile optimizes dependencies for the gallery while retaining incremental builds for gpui-el. Before changing rendering performance, record a baseline with `cargo test --release --example gallery perf_draw -- --ignored --nocapture`. Before a release, check the package in a clean environment with `cargo package --list` and `cargo publish --dry-run`.

[MIT license](LICENSE)

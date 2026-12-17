# gpui-el

[简体中文](https://github.com/aidyou/gpui-el/blob/main/README.zh.md) | English

**gpui-el is a native GPUI component library for Rust desktop applications.** Component capabilities and default visuals follow [Element Plus](https://element-plus.org/), while keyboard handling, focus, IME input, contained scrolling and popups are adapted to desktop conventions. The library is built directly on [gpui-fast](https://github.com/longbridge/gpui-fast): no Vue, DOM, WebView, or Element Plus runtime. It is not a one-to-one port of the Element Plus API.

> **Early development.** The components are used in internal projects, but not every component has been fully exercised or tested, and platform acceptance is incomplete. Public APIs, defaults, visual details and interaction behavior may still change. Stable behavior is not guaranteed on every platform, window environment or input method. Before production use, pin the version and verify critical flows in the target environment.

## Features

- **Element Plus visual baseline.** Colors, typography, spacing, borders, radii, shadows and motion follow the Element Plus default theme as a reference, then adapt keyboard operation, focus, disabled states, IME input, contained scrolling and popups for native windows. See the [desktop parity audit (Chinese)](https://github.com/aidyou/gpui-el/blob/main/ELEMENT_PLUS_DESKTOP_PARITY_AUDIT.md) for implemented behavior and open verification items.
- **Deliberate scope, not a page-for-page port.** Border, Color and Typography are design references, not standalone components; their values remain available through the theme or GPUI. Descriptions has been removed: compose `Card` + `Row`/`Col` + `Text` for read-only key/value details, or use `Table` for comparing, sorting or copying multiple records. See the [component exclusion list](https://github.com/aidyou/gpui-el/blob/main/COMPONENT_EXCLUSIONS.md).
- **Desktop-oriented extensions.** `CapsuleSegments` presents a small set of mutually exclusive options. `SettingsList` arranges titles, descriptions, trailing controls and expandable details into setting rows, with optional host-managed reordering. `Tree` can hide its caret and toggle branches on a whole-row click, for example in a file sidebar. `FilePicker` provides in-window native file and directory selection with an initial directory, extension filters and multi-select.

## Installation

```toml
[dependencies]
gpui-el = { version = "0.1", features = ["icons-element-plus"] }
gpui = { package = "gpui-fast", version = ">=0.1.22, <0.2" }
```

`gpui-fast` is API-compatible with upstream `gpui`, and this library uses it for rendering and layout optimizations. Visible motion on Linux also requires explicit frame advancement, which the library handles. Cargo still treats them as distinct packages, and the public types of `gpui-el` come from `gpui-fast`. The host must therefore depend on `gpui-fast` too (the library name remains `gpui`); do not mix upstream `gpui` and `gpui-fast` in one build, or `App`, `Window` and other types are incompatible. The requirement is `>=0.1.22, <0.2`, so Cargo selects one version in that range for both the library and the host; `0.1.22` is the tested baseline. Verify Linux animation, focus and scrolling again before moving to a newer 0.1.x or 0.2 release. The `icons-element-plus` feature enables the bundled Element Plus SVGs; remove it if you use a custom icon pack, and select that pack during initialization. For repository checkouts, a git or path dependency works as well, but the same package and version compatibility rules still apply.

## Quick start

Configure the locale, icon pack and theme before opening windows:

```rust
use gpui_el::{IconPack, Locale, Theme, el_init};

fn configure(cx: &mut gpui::App) -> gpui_el::Result<()> {
    el_init!(cx, locale: Locale::English, icons: IconPack::ElementPlus)?;
    Theme::light().set(cx);
    Ok(())
}
```

`Theme::light()` and `Theme::dark()` default to the current platform preset (macOS, Windows, Linux KDE, or Linux GNOME). Use `.preset(...)` to choose one explicitly and layer brand, spacing, radius, and component overrides on the same chain. Desktop spacing resolves from a 4 px grid. Run `cargo run --example gallery` and use the titlebar platform selector to preview all four presets live.

Use a component from a GPUI render method:

```rust
use gpui_el::el_button;

el_button()
    .label("Save")
    .primary()
    .onclick(|_, _, _| {
        // Perform the save in the host application.
    });
```

Event methods join `on` and the lowercase event name without an underscore: `.onclick(...)`, `.onchange(...)`, `.onclose(...)`. Controlled values are updated by the host in the callback and rendered again. Give repeated or stateful elements stable IDs that are unique among siblings, using `.id(...)` where the component supports it.

## Components and documentation

- [Component index](https://github.com/aidyou/gpui-el/blob/main/api/references/index.md): find a component by category and open its Markdown reference.
- [API documentation](https://docs.rs/gpui-el): Rustdoc signatures, defaults and type documentation.
- [Agent Skill entry point](https://github.com/aidyou/gpui-el/blob/main/api/SKILL.md): start from `SKILL.md` and load only the references needed for the task.
- [Icon packager](https://aidyou.github.io/el-icon-packager/) ([source](https://github.com/aidyou/el-icon-packager)): browse Phosphor Regular (v2.1.1), Lucide (v1.89.0) and Iconoir (v7.12.2), favorite icons, and export `icons.rs`, `icons.tsv` and SVGs.

### Install the Agent Skill

Install the `gpui-el` skill into an agent's skills directory from any project:

```sh
npx skills add aidyou/gpui-el --skill gpui-el
```

The CLI prompts for the agent. To choose non-interactively, pass a supported agent name:

```sh
npx skills add aidyou/gpui-el --skill gpui-el --agent codex
npx skills add aidyou/gpui-el --skill gpui-el --agent claude-code
npx skills add aidyou/gpui-el --skill gpui-el --agent universal
```

`--agent universal` installs to `.agents/skills/gpui-el`; add `-g` for a user-level install. From a local checkout, use `npx skills add ./api --skill gpui-el`.

The installed skill is named `gpui-el` and contains `SKILL.md` plus `references/`. `npx skills` has no arbitrary output-directory flag; if your agent expects a fixed `skills/gpui-el` path, install with `--agent universal --copy` and link or copy `.agents/skills/gpui-el` into that path.

## Custom icons

Use the [hosted Icon Packager](https://aidyou.github.io/el-icon-packager/) for the fastest path. To run your own copy, download or clone the [source repository](https://github.com/aidyou/el-icon-packager) and serve it over HTTP; the site has no build step but loads `data/icons.json` with `fetch`:

```sh
git clone https://github.com/aidyou/el-icon-packager.git
cd el-icon-packager
python3 -m http.server 4173 --bind 127.0.0.1
```

Favorite the icons you need and export a ZIP. Both the hosted and local paths produce the same ZIP: `icons.rs`, `icons.tsv`, `icons/`, a README and the upstream license. Keep `icons.rs` next to the `icons/` directory.

For example, place the exported files under `src/`:

```text
src/
  icons.rs
  icons/
    acorn.svg
    ...
```

Then register the generated pack before selecting it:

```rust
mod icons;

use gpui_el::{IconPack, Locale, el_icon, el_init, register_icon_pack};

fn configure(cx: &mut gpui::App) -> gpui_el::Result<()> {
    register_icon_pack(icons::ICONS)?;
    el_init!(cx, locale: Locale::English, icons: IconPack::Custom)?;
    Ok(())
}

// In a render method:
let acorn = el_icon("acorn");
```

The generated `icons.rs` uses `include_bytes!("icons/<name>.svg")`, so the directory must stay at the relative path shown. `IconPack::Custom` resolves names from the exported pack. If the `icons-element-plus` feature is enabled, an unknown custom name still falls back to Element Plus; use `Icon::from_pack(IconPack::Custom, "acorn")` to force the custom pack for one icon.

To use another Phosphor weight, a newer upstream release, or a different SVG library, generate the same `icons.rs` table from those SVGs; the hosted packager data is a pinned snapshot. The [packager data guide](https://github.com/aidyou/el-icon-packager#changing-weights-versions-or-icon-sets) includes a generator example.

## Host integration

The host owns application startup, windows and business state. `SettingsList` is a gpui-el extension rather than an Element Plus or AppKit control; preference values, reorder results and trailing controls remain with the host. A host with custom window chrome can use `Theme::current(cx)` to keep that chrome consistent with the component theme.

`has_active_modal(window, cx)` lets a host suppress background shortcuts and focus restoration while an in-window Dialog or Drawer is active, including its exit transition. It does not detect separate native modal windows. Windows and business state always stay on the host side.

## Run the gallery

From the repository root:

```bash
cargo run --example gallery
```

The gallery uses the matching `gpui-fast-platform` (`>=0.1.22, <0.2`; baseline `0.1.22`) and needs a graphical desktop session plus its native dependencies. The Linux example enables X11 and Wayland; install the relevant window-system, graphics and font libraries (such as FreeType and, for X11, `libxcb.so.1`).

The bilingual gallery includes interactive demos, copyable Rust snippets and API/event tables. See the [gallery entry point](https://github.com/aidyou/gpui-el/blob/main/examples/gallery.rs) and the [component demos](https://github.com/aidyou/gpui-el/tree/main/examples/gallery/pages).

## Platform and verification boundaries

Automated checks cover compilation, unit tests, documentation tests and static analysis. They are not desktop acceptance on macOS, Windows, X11 or Wayland. Native screen readers, IME input, high DPI, window decorations and release-mode large-data performance still need verification in the target environment. Known differences and pending checks are recorded in the [desktop parity audit (Chinese)](https://github.com/aidyou/gpui-el/blob/main/ELEMENT_PLUS_DESKTOP_PARITY_AUDIT.md); design, token and acceptance rules are in the [project constitution](https://github.com/aidyou/gpui-el/blob/main/CONSTITUTION.md).

## Contributing

Read [CONSTITUTION.md](https://github.com/aidyou/gpui-el/blob/main/CONSTITUTION.md) before contributing. It defines the project's design and acceptance rules; new components, changes to default visuals or interaction, and public API changes must follow it. Personal preference does not override its baseline, evidence or acceptance requirements.

Suggested workflow:

1. **Agree on scope first.** Use an issue or pull request to describe the target component, the user scenario and any public API change. Before adding a component, check the [component exclusion list](https://github.com/aidyou/gpui-el/blob/main/COMPONENT_EXCLUSIONS.md) and identify the corresponding upstream documentation, implementation and style paths.
2. **Record the comparison baseline.** Follow constitution §2 to list upstream properties, defaults, variants, states and events; follow §3 to check color, typography, size and spacing tokens; follow §4–§5 for motion, popups, keyboard, focus, IME, event ownership and failure handling.
3. **Implement and test.** Production code must not panic on widget input; report failures through `Result` or a documented fallback. Applicable pointer, keyboard, disabled, controlled-state, IME, scrolling and motion paths need repeatable tests.
4. **Update documentation and the gallery.** New or changed components require updates to `api/references/`, the bilingual gallery demos and `i18n/` messages. Public signatures and defaults are defined by [`src/lib.rs`](https://github.com/aidyou/gpui-el/blob/main/src/lib.rs). Record verified platforms, known deviations and unverified items in the parity audit.
5. **Run local checks.** Before submitting:

   ```bash
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test --all-targets
   cargo test --doc
   cargo check --examples
   ```

6. **Review against the acceptance checklist.** In the pull request, state the change scope, comparison evidence, platforms and commands actually exercised, and anything still unverified. Work through the component acceptance checklist in constitution §6. Compilation or unit tests alone do not justify a claim of platform acceptance.

Before a release, run `cargo package --list` and `cargo publish --dry-run` in a clean environment. Before changing rendering performance, record a baseline with `cargo test --release --example gallery perf_draw -- --ignored --nocapture`; the development profile optimizes dependencies to balance gallery smoothness with incremental builds for the library.

For larger changes, submit a design note or issue first so implementation starts from an agreed direction. Contributed code is licensed under the [MIT license](https://github.com/aidyou/gpui-el/blob/main/LICENSE).

### Upstream comparison baseline

Maintainers use a local `element-plus-dev` snapshot as the comparison baseline. It has no confirmed public commit or verified downloadable archive; do not substitute the `2.14.8` tag or the current development branch. The library and gallery do not need the snapshot to build. To reproduce a comparison, obtain the original snapshot from a maintainer and verify its theme files as described in constitution §2. The snapshot declares Node.js `22.13.0` and pnpm `12.18.0`; build it with its lockfile.

<details>
<summary>Upstream snapshot fingerprints</summary>

| Upstream file | `git hash-object` |
| --- | --- |
| `pnpm-lock.yaml` | `948aae0c532c0222cafa91381c8e126f325111d7` |
| `pnpm-workspace.yaml` | `f6421d9f659ddc49c1cb9b8fa6a38778e16f511e` |

The normalized tar stream of a clean snapshot has SHA-256 `085dd07e440b20aa722f3eb7231d0000df6d8fa15d61bf7d67ac307709b47edb`. Recompute it before installing dependencies (GNU tar 1.34; `UPSTREAM` points at the upstream root):

```sh
LC_ALL=C tar --format=gnu --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner -C "$UPSTREAM" -cf - . | sha256sum
```

</details>

## License

[MIT](https://github.com/aidyou/gpui-el/blob/main/LICENSE)

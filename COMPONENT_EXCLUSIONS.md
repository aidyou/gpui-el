# Element Plus component exclusions

[简体中文](COMPONENT_EXCLUSIONS.zh.md) | English

**An upstream navigation page does not mean `gpui-el` must implement a component.** Pages that only present design guidance, list components, or explain web integration do not add standalone `el_*` APIs, do not occupy a gallery component page, and are not counted toward component coverage. Their design guidance is still a comparison basis for the components that are included.

## Not ported as components

| Element Plus entry | Upstream path (relative to the source root) | How `gpui-el` handles it |
| --- | --- | --- |
| Border | `docs/en-US/component/border.md` | No `el_border`; borders, radii and shadows are design tokens or GPUI styles consumed by actual components. |
| Color | `docs/en-US/component/color.md` | No `el_color`; brand, semantic and neutral colors come from theme tokens. The palette is only a design reference. |
| Typography | `docs/en-US/component/typography.md` | No `el_typography`; fonts, sizes, weights and line heights come from the theme and component styles. |
| Overview | `docs/en-US/component/overview.md` | Documentation index, not a component; this library organizes components through its own gallery navigation. |
| Built-in Transition | `docs/en-US/guide/transitions.md` | Do not copy the generic Vue/CSS transition wrapper; fade, zoom and collapse remain native implementations driven by each component's required behavior. |

Theme customization, dark mode, internationalization and similar upstream guides also do not create components by page; the corresponding capabilities are handled by this library's theme and application configuration. Vue's CSS namespace, SSR and DOM Teleport are not ported directly; this does not exclude desktop capabilities such as GPUI popups and focus management.

## Implemented but removed

- **Descriptions · removed (2026-12-02)**: no longer aligned with upstream. The public API, gallery page/navigation/search/copy, and API tables were removed; there is no `el_descriptions` / `DescriptionsItem` export. For read-only key/value layouts, compose `Card` + `Row`/`Col` + `Text` (the gallery Card page keeps a "read-only details" migration example). Use `Table` when multiple records need sorting, comparison or copying. This is a breaking change: external hosts that reference the old export must migrate to the composition above. No usage was found in the host code we inspected, but that does not prove no external host uses it. The historical audit record remains, but this is no longer treated as a new component proposal.

## Do not exclude by mistake

- `ColorPicker` / `ColorPickerPanel` are color input controls, not the `Color` palette; `Divider` is a standalone content separator, not the `Border` style page; `Text` has component behavior such as truncation, and is not the `Typography` guidance page.
- `Layout` (Row/Col), `Container`, `Space`, `Icon` and similar entries already have independent uses; even when they need no interaction, they are not part of this exclusion list. `Config Provider` is a real configuration entry, not a guide page; whether native equivalent configuration needs a new API should be evaluated separately.

When screening a new entry, first check whether upstream defines an independent layout, content, interaction or configuration contract. Do not exclude a real component merely because its appearance is simple, it has no events, or GPUI already provides lower-level primitives.

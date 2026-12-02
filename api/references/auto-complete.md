# AutoComplete

## When to use

Use `el_auto_complete` for a text field with a suggestion popup. The
application owns the input text; static options are filtered locally unless a
`fetch_method` supplies remote suggestions.

```rust
use gpui_el::{AutoCompleteOption, el_auto_complete};

let search = el_auto_complete()
    .id("search")
    .value(self.query.clone())
    .placeholder("Search libraries")
    .options([
        AutoCompleteOption::new("rust", "Rust"),
        AutoCompleteOption::new("gpui", "GPUI"),
        AutoCompleteOption::new("element", "Element Plus"),
    ])
    .oninput({
        let view = cx.entity();
        move |value, _, cx| {
            view.update(cx, |this, cx| {
                this.query = value;
                cx.notify();
            });
        }
    })
    .onselect(move |_option, _, _| {
        // The accepted text has already been reported through `oninput`.
    });
```

## Builders

| Builder | Type / default | Behavior |
| --- | --- | --- |
| `el_auto_complete()`, `AutoComplete::new()` | — | Empty autocomplete. Both generate the same fixed element ID; set `.id()` when more than one renders in a view. |
| `id` | `ElementId` | Keys popup, active row, and query state. |
| `value` | `SharedString` · `""` | Controlled input text. |
| `options` | `IntoIterator<AutoCompleteOption>` | Suggestions. Without `fetch_method`, matching is case-insensitive over value and label when the query is non-empty; an empty query shows all. |
| `fetch_method` | `Fn(&str, &mut Window, &mut App)` | Caller-driven suggestions. Supplied options are shown without local filtering. |
| `fetch_debounce` | `Duration` · `0` | Delays `fetch_method`; newer input cancels a pending call. |
| `trigger_on_focus` | `bool` · `true` | Open the popup on focus. |
| `select_when_unmatched` | `bool` · `false` | Let Enter accept raw unmatched text. |
| `loop_navigation` | `bool` · `true` | Wrap arrow-key navigation at the list ends. |
| `highlight_first` | `bool` · `false` | Highlight the first suggestion when the popup opens. |
| `clearable`, `disabled`, `loading` | `bool` · `false` | Clear control, disabled field, or loading row. |
| `loading_text` | `SharedString` | Override the loading message. |
| `size`, `large`, `small` | `InputSize::Default` | 40/32/24 px field heights. |
| `placeholder`, `accessibility_label` | `SharedString` | Empty hint and accessible name. |
| `prefix`, `suffix`, `header`, `footer` | `IntoElement` | Field adornments and popup header/footer. |
| `option_render` | `Fn(&AutoCompleteOption) -> AnyElement` | Replace each suggestion's label content. |

## Events

| Event | Payload | When |
| --- | --- | --- |
| `oninput` | `SharedString, &mut Window, &mut App` | Every edit and every accepted suggestion reports the input text. |
| `onchange` | `SharedString, &mut Window, &mut App` | Every inner-field blur (even unchanged) and the clear button. |
| `onselect` | `AutoCompleteOption, &mut Window, &mut App` | A suggestion was accepted by pointer or keyboard. |
| `onclear` | `&mut Window, &mut App` | Clear control; the emptied text already arrived through `oninput` and `onchange`. |
| `onvisiblechange` | `bool, &mut Window, &mut App` | Suggestion popup opened or closed. |
| `onfocus`, `onblur` | `&mut Window, &mut App` | Inner field focus changes. |

## State and native behavior

- Store the input `SharedString` and feed it back through `.value()`.
- `oninput` reports typing and accepted suggestions; `onchange` reports the
  commit on blur or clear. Clearing reports the empty text through both
  `oninput` and `onchange`, while `onclear` itself carries no payload.
- `fetch_method` replaces local filtering; keep the current options in
  application state and update them when the callback runs. Options are also
  shown unfiltered when `fetch_method` is set.
- `onvisiblechange` tracks the requested open state; an empty suggestion list
  without a loading row paints no popup.
- The accepted suggestion text is reported through `oninput`. `onselect`
  receives an `AutoCompleteOption`, but its fields are private and it currently
  has no public accessors, so derive the selected text from
  `oninput`/`onchange` rather than inspecting that payload.
- Suggestions are typed `AutoCompleteOption` values instead of arbitrary
  records. Popper placement configuration and imperative exposes are not
  mapped.

[Source: src/auto_complete.rs](../../src/auto_complete.rs) · [Gallery page](../../examples/gallery/pages/auto_complete.rs)

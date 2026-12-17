# Menu

Vertical or horizontal navigation menu with typed items, submenus, groups,
collapsible sidebars, horizontal overflow, and optional external state. Source:
[`src/menu.rs`](../../src/menu.rs) · Gallery:
[`examples/gallery/pages/menu.rs`](../../examples/gallery/pages/menu.rs)

## When to use

Use Menu for persistent navigation (a sidebar or menu bar). Use
[Dropdown](dropdown.md) for transient command lists. Menu items navigate; they
do not run destructive actions by themselves.

## Basic usage

```rust
use gpui_el::{MenuMode, el_menu, el_menu_item, el_menu_item_group, el_sub_menu};

el_menu()
    .id("main-menu")
    .mode(MenuMode::Vertical)
    .default_active("overview")
    .entry(el_menu_item("overview", "Overview"))
    .entry(
        el_sub_menu("settings", "Settings")
            .entry(el_menu_item_group("Account").item(el_menu_item("profile", "Profile")))
            .entry(el_menu_item("theme", "Theme")),
    )
    .onselect(|event, _window, cx| {
        // event.index and event.index_path identify the leaf
        open_route(event.index.as_ref(), cx);
    });
```

`el_menu_item(index, label)` prefers an explicit logical index.
`MenuItem::new(id, label)` sets the index from the element id and is the
lower-level constructor.

## Controlled selection and external state

Two independent mechanisms exist:

| API | Kind | Behavior |
| --- | --- | --- |
| `.default_active(index)` | initial | Used once, before the menu has a selection. |
| `.active_index(index)` | controlled | Forces the highlighted leaf; handle `onselect` and pass the accepted index back. |
| `.default_openeds(iterable)` | initial | Branches open on first render. |

For programmatic submenu control, create a `MenuState` entity and pass it in:

```rust
use gpui_el::{MenuState, el_menu, el_menu_item, el_sub_menu};

let menu_state = cx.new(|_| MenuState::default());

let menu = el_menu()
    .id("docs-menu")
    .state(&menu_state)
    .entry(el_sub_menu("settings", "Settings").entry(el_menu_item("theme", "Theme")));

// Later, from the host:
menu_state.update(cx, |state, _| {
    state.open("settings", window);
    state.update_active_index("theme", window);
});
```

| `MenuState` method | Notes |
| --- | --- |
| `active_index() -> Option<&str>` | Current selection. |
| `is_open(index) -> bool` | Whether a branch is expanded. |
| `open(index, &mut Window)` | Opens a branch and its ancestors without user-intent events. |
| `close(index, &mut Window)` | Closes a branch. |
| `update_active_index(index, &mut Window)` | Selects and reveals a leaf. |

## Options

| Method | Type / default | Purpose |
| --- | --- | --- |
| `el_menu()`, `Menu::new()` | `Menu` | Create a menu; supply `.id(...)` when several menus share a parent. |
| `.id(impl Into<ElementId>)` | unset | Stable, sibling-unique id. |
| `.state(&Entity<MenuState>)` | internal state | Use host-owned state for programmatic control. |
| `.entry(impl Into<MenuEntry>)`, `.entries(iterable)` | empty | Add items, submenus, or groups. |
| `.mode(MenuMode)` | `Vertical` | `Vertical` or `Horizontal`. |
| `.collapse(bool)` | `false` | Collapsed sidebar; submenus move into popups. |
| `.ellipsis(bool)`, `.ellipsis_icon(Icon)` | `true`, `More` | Horizontal overflow indicator. |
| `.unique_opened(bool)` | `false` | Only one open branch at a time. |
| `.menu_trigger(MenuTrigger)` | `Click` | `Hover` or `Click` for horizontal popup submenus; collapsed sidebars always use hover flyouts. |
| `.close_on_click_outside(bool)` | `false` | Dismiss popups on outside press. |
| `.style(MenuStyle)` | OS preset | `Element`, `Mac`, `Windows`, `Kde`, or `Gnome` metrics. |
| `.item_height`, `.item_radius`, `.item_inset`, `.font_size`, `.popup_padding` | preset | Metric overrides; instance values win over `Theme` menu overrides. |
| `.border(bool)` | `true` | Menu divider. |
| `.background_color`, `.text_color`, `.active_color`, `.active_background`, `.hover_color`, `.hover_text_color` | theme | Color overrides. |
| `.popper_offset(f32)`, `.popper_effect(MenuPopupTheme)`, `.popup_style(Fn(Div) -> Div)` | 6 px / `Dark` | Popup geometry and surface. |
| `.show_timeout(Duration)`, `.hide_timeout(Duration)` | 300 ms | Hover delays. |
| `.speed(MotionSpeed)`, `.fast()`, `.normal()`, `.slow()` | `Fast` (0.6×) | Collapse, fade, and chevron speed. |

`MenuStyle::default()` follows the active platform preset (`Mac`, `Windows`,
`Kde`, or `Gnome`); use `MenuStyle::Element` for the 56 px web rows. Desktop
styles inset and round hover rows so their fill stays inside the rounded popup
surface; KDE uses 4 px inset, 4 px row radius, and 4 px popup padding. Shared
dropdown-like popups read the same menu geometry through
`Theme::menu(MenuOverrides)`.

### Entries

| Builder | Purpose |
| --- | --- |
| `el_menu_item(index, label)` / `MenuItem::new(id, label)` | Leaf. `.icon`, `.disabled`, `.selected`, `.title_slot`, `.onclick`. |
| `el_sub_menu(index, title)` | Branch. `.entry`, `.entries`, `.disabled`, `.icon`, `.title_slot`, `.expand_icons`, `.collapse_icons`, `.popper_offset`, `.show_timeout`, `.hide_timeout`, `.popup_style`. |
| `el_menu_item_group(title)` | Titled group. `.item`, `.items`, `.title_slot`. |

## Events

| Handler | Payload | Notes |
| --- | --- | --- |
| `.onselect(impl Fn(&MenuEvent, &mut Window, &mut App))` | `MenuEvent { index, index_path }` | Leaf activation; `index_path` includes the item. |
| `.onopen(...)`, `.onclose(...)` | `&MenuEvent` | A user-toggled submenu branch opened or closed; programmatic `MenuState::open`/`close` do not emit them. |
| `MenuItem::onclick(...)` | `&MenuEvent` | Per-item activation. |
| `MenuItem::onselect(...)` | `&ClickEvent` | Compatibility hook for the native activation event. |

## Native notes

- Menus are pre-laid-out native elements, not routed views. Keyboard
  navigation, typeahead, and focus return are handled internally.
- `collapse(true)` (vertical only) and `MenuMode::Horizontal` render submenus
  in popup layers. Horizontal popups follow `menu_trigger`; collapsed sidebars
  always open on hover, and branches are exclusive regardless of
  `unique_opened`. `default_openeds` is ignored in collapsed mode.
- Items whose indices repeat will collide; keep indices stable and unique, and
  give repeated menus distinct `.id(...)` values.

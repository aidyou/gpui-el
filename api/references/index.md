# gpui-el API index

`gpui-el` is in early development: not every component is fully tested or accepted on every platform, and public APIs may change. Check the version in `Cargo.lock` and verify the affected flow in the target environment.

Start with [the skill](../SKILL.md) or open a component directly. Examples are Rust fragments for a GPUI view or host, not standalone applications. Families group companion builders (for example `el_checkbox_group` is on the Checkbox page).

When reading this directory in the full repository, use each page's relative Source and Gallery links. A standalone Skill installation contains the Markdown only, not the Rust source or gallery; for exact signatures use [gpui-el on docs.rs](https://docs.rs/gpui-el), selecting the version in your `Cargo.lock`, or open the source of your locked dependency (including any Git or path override).

| Area | References |
| --- | --- |
| Application and windows | [Initialization, locale, theme, tokens and shared types](application.md), [TitleBar](titlebar.md), [WindowFrame](window-frame.md), [DialogWindow](dialog-window.md), [Transition](transition.md) |
| Basic controls and layout | [Button / ButtonGroup](button.md), [Icon](icon.md), [Text](text.md), [SelectableText](selectable-text.md), [Link](link.md), [Container / Header / Aside / Main / Footer](container.md), [Layout / Row / Col](layout.md), [Space](space.md), [Scrollbar](scrollbar.md), [Splitter / SplitterPanel](splitter.md) |
| Animation | [Loading](loading.md), [Skeleton](skeleton.md), [Progress](progress.md), [Carousel](carousel.md), [TextMarquee](marquee.md) |
| Inputs and validation | [Form / FormItem](form.md), [Input](input.md), [InputNumber](input-number.md), [Checkbox family](checkbox.md), [Radio family](radio.md), [Switch](switch.md), [Rate](rate.md), [Slider](slider.md), [CapsuleSegments](capsule.md) |
| Pickers and selection | [Select](select.md), [AutoComplete](auto-complete.md), [ColorPicker](color-picker.md), [DatePicker](date-picker.md), [TimePicker](time-picker.md), [Cascader](cascader.md), [TreeSelect](tree-select.md), [Transfer](transfer.md), [FilePicker](file-picker.md) |
| Data and collection views | [Table](table.md), [Tree](tree.md), [Pagination](pagination.md), [InfiniteScroll](infinite-scroll.md), [Calendar](calendar.md), [SettingsList](settings-list.md), [Charts](chart.md) |
| Content and status | [Avatar / AvatarGroup](avatar.md), [Badge](badge.md), [Card](card.md), [Collapse](collapse.md), [Empty](empty.md), [Image](image.md), [Tag / CheckTag](tag.md), [Result](result.md), [Statistic](statistic.md), [Timeline](timeline.md) |
| Navigation | [Menu and menu items](menu.md), [Breadcrumb](breadcrumb.md), [Dropdown](dropdown.md), [Steps](steps.md), [Tabs](tabs.md), [Tour](tour.md) |
| Feedback and overlays | [Alert](alert.md), [Dialog](dialog.md), [Drawer](drawer.md), [Message](message.md), [MessageBox](message-box.md), [Notification](notification.md), [Tooltip](tooltip.md), [Popover](popover.md), [Popconfirm](popconfirm.md) |

- For omitted components (including `Descriptions`) and substitutions, see the [exclusion list](../../COMPONENT_EXCLUSIONS.md) in the repository.
- For runnable examples, open the [gallery](../../examples/gallery.rs) with `cargo run --example gallery`. It includes an API/events table in each component page.

use super::{Locale, Page};
use gpui::{div, prelude::*};
use gpui_el::{Column, Space, el_table, el_text};

// Each row has a Rust name, type/default, and matching localized descriptions.
type Row = (&'static str, &'static str, &'static str, &'static str);

const INIT: &[Row] = &[
    (
        "el_init!, init",
        "App, Locale, IconPack, &[&[u8]] → Result",
        "Configure one GPUI application before opening windows.",
        "在创建窗口前配置当前 GPUI 应用。",
    ),
    (
        "locale",
        "Locale · English / SimplifiedChinese",
        "Choose built-in UI language; English if not configured.",
        "内置文案的语言；未设置时为英语。",
    ),
    (
        "icons",
        "IconPack · ElementPlus / Custom / CustomFont",
        "Choose the default icon pack; Element Plus (feature `icons-element-plus`), a registered SVG pack, or a registered icon-font pack.",
        "设置默认图标库；Element Plus（需 `icons-element-plus` feature）、已注册的 SVG 包或已注册的图标字体包。",
    ),
    (
        "fonts",
        "[&'static [u8]] · []",
        "Optional embedded font files. Uses the family name stored in the font and keeps outlines for transformed glyphs.",
        "可选的嵌入字体文件；使用字体文件内部的字族名，并为旋转字形保留真实轮廓。",
    ),
    (
        "Theme::colors",
        "→ SemanticColors",
        "Resolve brand, on_brand, focus, surface, text, disabled, border, and feedback roles. Components use these defaults before instance overrides.",
        "解析品牌、品牌前景、焦点、表面、文字、禁用、边框与反馈角色；组件先使用这些默认值，再应用实例覆盖。",
    ),
    (
        "Theme::light, dark, preset, spacing, card, dialog, menu",
        "Theme / PlatformPreset · current platform",
        "Pick macOS, Windows, Linux KDE, or Linux GNOME defaults, then layer brand, 4 px spacing, region padding, dialogs, and menu geometry overrides. Explicit component setters still win.",
        "选择 macOS、Windows、Linux KDE 或 Linux GNOME 默认规范，再叠加主色、4 px 间距、区域内边距、对话框和菜单几何覆盖；组件实例显式 setter 仍然优先。",
    ),
    (
        "Theme::high_contrast, brand_color, focus_color, surface_color, disabled_colors",
        "bool / Hsla · off / preset defaults",
        "Enable the WCAG-oriented text/border/focus path, or override brand/focus/surface and disabled text/fill roles.",
        "启用面向 WCAG 的文字/边框/焦点路径，或覆盖品牌、焦点、表面与禁用文字/填充角色。",
    ),
    (
        "Theme::spacing_tokens, radii, card_tokens, dialog_tokens",
        "Resolved token structs",
        "Read the active platform's spacing, corner roles, Card/Dialog region padding, and semantic colors without rebuilding components.",
        "读取当前平台的间距、圆角角色、Card/Dialog 区域内边距与语义颜色，无需重建组件。",
    ),
    (
        "Component active_color",
        "Hsla · theme brand/focus",
        "Controls share .active_color() for the active/checked accent, with .inactive_color(), .mark_color(), .handle_color(), and .focus_color() for separate roles.",
        "常用控件统一使用 .active_color() 设置激活/选中强调色，并用 .inactive_color()、.mark_color()、.handle_color()、.focus_color() 分离其余角色。",
    ),
];
const BUTTON: &[Row] = &[
    (
        "el_button_group(), direction, size, kind",
        "Direction / ButtonSize / ButtonType · Horizontal / inherited",
        "Create a connected group with optional size and type defaults for its buttons.",
        "创建相连的按钮组，可为组内按钮设置默认尺寸和类型。",
    ),
    (
        "ButtonGroup::button, buttons",
        "Button / IntoIterator<Item = Button> · []",
        "Add individual buttons. Each button retains its own events.",
        "添加按钮；事件仍由各按钮提供，按钮组无独立事件。",
    ),
    (
        "el_button(), Button::new(id), id",
        "ElementId · call site",
        "Create a button. Supply a stable sibling-unique ID when creating repeated buttons at the same call site.",
        "创建按钮。同一调用位置生成多个按钮时，提供稳定且同级唯一的 ID。",
    ),
    (
        "label, content",
        "SharedString / IntoElement · —",
        "Label or custom contents; custom contents take precedence.",
        "文字或自定义内容；自定义内容优先。",
    ),
    (
        "focus_handle",
        "FocusHandle · local",
        "Track a host-owned focus handle so a parent surface can focus this button on open, as message boxes do for their default action.",
        "跟踪宿主提供的焦点句柄，便于父级在打开时聚焦该按钮；消息框的默认操作即使用此能力。",
    ),
    (
        "icon, loading_icon",
        "IntoElement · — / Loading",
        "Leading icon, and an optional replacement for the loading spinner.",
        "前置图标；可替换加载时的默认指示器。",
    ),
    (
        "kind",
        "ButtonType · Default",
        "Primary, Success, Warning, Danger and Info also have shortcuts.",
        "Primary、Success、Warning、Danger、Info 均有同名便捷方法。",
    ),
    (
        "variant",
        "ButtonVariant · Solid",
        "plain, dashed, text, ghost, text_with_background and link select variants.",
        "用 plain、dashed、text、ghost、text_with_background、link 选择变体。",
    ),
    (
        "Styled refinement",
        "h, px, py, rounded, text_size, …",
        "Implement Styled on the host side. Frame and text properties are applied after the Element Plus palette, so custom control metrics keep the library colors, focus ring and click wiring.",
        "宿主可直接链式调用 h、px、py、rounded、text_size 等样式。样式在 Element Plus 配色之后应用，自定义尺寸仍保留库的配色、焦点环与点击处理。",
    ),
    (
        "size, small, large",
        "ButtonSize · Default (32 px)",
        "Small is 24 px; Large is 40 px.",
        "Small 为 24 px，Large 为 40 px。",
    ),
    (
        "shape, round, circle",
        "ButtonShape · Normal",
        "Set rectangular, capsule or circular shape.",
        "设置普通、胶囊或圆形外观。",
    ),
    (
        "font_size",
        "f32 · by size",
        "Set the label size in logical pixels.",
        "设置文字逻辑像素大小。",
    ),
    (
        "color, auto_insert_space",
        "Rgba / bool · theme / false",
        "Derive button states from a custom accent; optionally space labels containing exactly two Han characters.",
        "从自定义色派生按钮状态色；可为恰好两个汉字的标签添加间隔。",
    ),
    (
        "disabled, loading",
        "bool · false",
        "Block activation; loading also shows its indicator.",
        "禁止触发；加载态另外显示指示器。",
    ),
    (
        "tooltip, accessibility_label",
        "SharedString · — / label",
        "Set a hover hint and the accessible name. Label icon-only buttons.",
        "设置悬停提示和无障碍名称；纯图标按钮应提供名称。",
    ),
];
const ICON: &[Row] = &[
    (
        "el_icon(name), Icon::named",
        "SharedString",
        "Resolve a name in the application pack, falling back to Element Plus.",
        "按应用默认图库解析名称，找不到时回退到 Element Plus。",
    ),
    (
        "Icon::from_pack",
        "IconPack, SharedString",
        "Resolve in the supplied pack without fallback.",
        "仅使用指定的图库，不回退。",
    ),
    (
        "Icon::new, from_font, from_svg",
        "char / (family, char) / &'static [u8]",
        "Render an inherited glyph, a font glyph, or embedded SVG bytes.",
        "使用继承字体字形、指定字体字形或嵌入 SVG。",
    ),
    (
        "size, color",
        "f32 / Hsla · inherited",
        "Override the logical size and foreground color.",
        "覆盖继承的图标大小和前景色。",
    ),
    (
        "spin",
        "LoadingMotion · —",
        "Rotate an SVG or font glyph around its center. Respects reduced motion.",
        "围绕中心旋转 SVG 或字体字形。遵从减少动效设置。",
    ),
    (
        "IconPack::set, current, names",
        "() / IconPack / Iterator",
        "Set, read or enumerate the selected pack.",
        "设置、读取或枚举所选图库中的名称。",
    ),
    (
        "IconPack::category",
        "&str → Option<&'static str>",
        "Read embedded pack category metadata; bundled packs currently return None.",
        "读取包内置分类元数据；当前内置包返回 None。",
    ),
    (
        "register_icon_pack",
        "&'static [(name, svg)] → Result",
        "Register an application SVG bundle for IconPack::Custom once at startup.",
        "启动时注册供 IconPack::Custom 使用的自定义 SVG 包。",
    ),
    (
        "register_icon_font_pack",
        "(family, &'static [(name, char)]) → Result",
        "Register name → glyph pairs for IconPack::CustomFont after the font bytes.",
        "注册字体后，为 IconPack::CustomFont 注册名称到 glyph 的映射。",
    ),
    (
        "register_icon_font",
        "&App, &'static [u8] → Result",
        "Register custom font bytes at startup; pair with a font pack for el_icon.",
        "启动时注册自定义字体文件；配合字体包后可由 el_icon 按名称使用。",
    ),
];
const AVATAR: &[Row] = &[
    (
        "el_avatar(), Avatar::new, id",
        "ElementId · call site",
        "Create an avatar with a stable sibling-unique ID.",
        "创建头像；同一调用位置重复生成时需提供同级唯一 ID。",
    ),
    (
        "size, small, large, diameter",
        "AvatarSize / f32 · Default (40 px)",
        "Small is 24 px, Large is 56 px; diameter sets a numeric logical size.",
        "Small 为 24 px，Large 为 56 px；diameter 设置数字逻辑尺寸。",
    ),
    (
        "shape, circle, square",
        "AvatarShape · Circle",
        "Clip the avatar to a circle or the desktop base radius.",
        "将头像裁剪为圆形或桌面基础圆角。",
    ),
    (
        "src, fit, alt",
        "ImageSource / AvatarFit / SharedString · Cover",
        "Set one native image source, object-fit behavior, and its accessible name.",
        "设置单个原生图像源、适配方式与可访问名称。",
    ),
    (
        "icon, label, content, fallback",
        "Icon / SharedString / IntoElement · —",
        "Choose icon, character or custom content; fallback replaces image-error content.",
        "选择图标、字符或自定义内容；fallback 替换图像加载失败时的内容。",
    ),
    (
        "text",
        "SharedString · —",
        "Generate one CJK character or two uppercase ASCII letters and a stable automatic background color.",
        "生成一个 CJK 字符或两个大写 ASCII 字母，并自动计算稳定底色。",
    ),
    (
        "background_color, text_color",
        "Hsla · automatic",
        "Override the surface (including the image backdrop) and the fallback text/icon color.",
        "覆盖头像表面（含图片底色）以及文字/图标回退颜色。",
    ),
    (
        "el_avatar_group(), avatar, avatars",
        "Avatar / IntoIterator<Item = Avatar> · []",
        "Create an overlapping group; group size and shape fill only unspecified avatar values.",
        "创建重叠头像组；组尺寸和形状只填充头像未指定的值。",
    ),
    (
        "collapse, max_collapse, collapse_tooltip",
        "bool / usize / bool · false / 1 / false",
        "Collapse excess avatars into a +N indicator and optionally show them in a tooltip.",
        "将多余头像折叠为 +N 指示，并可选择在提示中显示。",
    ),
    (
        "tooltip_effect, tooltip_placement",
        "TooltipEffect / PopupPlacement · Light / Top",
        "Configure the collapse tooltip theme and placement.",
        "配置折叠提示的主题与位置。",
    ),
];
const AVATAR_EVENTS: &[Row] = &[(
    "onerror",
    "&mut Window, &mut App",
    "Reports an image load failure once for the current resource or custom source.",
    "当前资源或自定义图像源加载失败时上报一次。",
)];
const BADGE: &[Row] = &[
    (
        "el_badge(), Badge::new, id",
        "ElementId · call site",
        "Create a badge wrapper with a stable sibling-unique ID.",
        "创建徽标包装器；同一调用位置重复生成时需提供同级唯一 ID。",
    ),
    (
        "child",
        "IntoElement · —",
        "Wrap arbitrary content. With a child, the badge is absolutely positioned at its top-right.",
        "包装任意内容；有子元素时徽标绝对定位在右上角。",
    ),
    (
        "value, max, show_zero",
        "BadgeValue / f64 / bool · — / 99 / true",
        "Show a number or string, cap numeric values with max+, and optionally hide numeric zero.",
        "显示数字或文本，用 max+ 限制数字上限，并可选择隐藏数字零。",
    ),
    (
        "dot, hidden",
        "bool · false",
        "Show an 8 px dot or suppress the marker entirely.",
        "显示 8 px 圆点，或完全隐藏标记。",
    ),
    (
        "kind, primary, success, warning, info, danger",
        "BadgeType · Danger",
        "Select the shared semantic brand/feedback color role.",
        "选择共享的品牌或反馈语义颜色角色。",
    ),
    (
        "color, offset, inset",
        "Hsla / (f32, f32) / bool · theme / (0, 0) / false",
        "Override the marker color and position. Inset clamps the top and right edges for clipping containers.",
        "覆盖标记颜色与位置；inset 在裁切容器内约束徽标的顶边与右边。",
    ),
    (
        "content",
        "IntoElement · —",
        "Replace the formatted value with custom badge content.",
        "用自定义内容替换格式化后的值。",
    ),
];
const SETTINGS_LIST: &[Row] = &[
    (
        "el_settings_list(), SettingsList::new, id",
        "ElementId · call site",
        "Create a grouped settings list. Use a distinct stable ID for each list.",
        "创建分组设置列表。为每个列表传入不同的稳定 ID。",
    ),
    (
        "title, header_action, item, items",
        "SharedString / IntoElement / SettingsItem / iterable · optional",
        "Add a group title, a trailing header control, or one or more settings rows.",
        "添加分组标题、组头右侧控件以及一条或多条设置行。",
    ),
    (
        "SettingsItem::new, description, leading, action",
        "key + title / SharedString / IntoElement / IntoElement",
        "Give each row a stable unique key. Add secondary text, a leading icon or avatar, and trailing controls.",
        "为每行提供唯一稳定键，可添加说明、左侧图标或头像，以及右侧控件。",
    ),
    (
        "title_content",
        "IntoElement",
        "Replace the visible title with custom content while keeping the plain title for accessibility and reorder announcements.",
        "用自定义内容替换可见标题，同时保留纯文本标题用于可访问名称与排序播报。",
    ),
    (
        "background_color, hover_color, border_color, description_font_size, radius, reorder_icon",
        "Hsla / Hsla / Hsla / f32 / f32 / fn",
        "Override the grouped surface, row hover fill, hairlines, description size, and corner radius for host panes that sit on a custom background, and replace the reorder handle glyph.",
        "当宿主面板使用自定义背景时，覆盖分组底色、行悬停填充、细线、说明字号与圆角，并可替换排序手柄图标。",
    ),
    (
        "SettingsItem::details, expanded, disabled",
        "IntoElement / bool / bool · none / uncontrolled / false",
        "Add a disclosure region. Passing expanded controls its state. Disabled blocks disclosure and reordering; the host controls any embedded actions separately.",
        "添加可展开内容；传入 expanded 可受控。禁用会阻止展开与排序；嵌入控件由宿主单独控制。",
    ),
];
const SETTINGS_LIST_EVENTS: &[Row] = &[
    (
        "SettingsList::onreorder",
        "&SharedString, &SharedString, &mut Window, &mut App",
        "Enable drag handles and Up/Down reordering. The host moves the source to the target index and renders the new order.",
        "启用拖动手柄与上下方向键排序。宿主将源项移到目标索引并渲染新顺序。",
    ),
    (
        "SettingsItem::onexpand",
        "bool, &mut Window, &mut App",
        "Report a disclosure toggle. With controlled expanded state, the host decides whether to apply it.",
        "报告展开或收起。受控模式下，由宿主决定是否接受。",
    ),
];
const CARD: &[Row] = &[
    (
        "el_card(), Card::new, id",
        "ElementId · call site",
        "Create a card surface with a stable sibling-unique ID.",
        "创建卡片表面；同一调用位置重复生成时需提供同级唯一 ID。",
    ),
    (
        "header_label, header",
        "SharedString / IntoElement · —",
        "Set a text or custom header; custom content takes precedence.",
        "设置文字或自定义标题；自定义内容优先。",
    ),
    (
        "body",
        "IntoElement · —",
        "Set the body content. The body region is always rendered and consumes wheel events.",
        "设置正文内容；正文区域始终渲染，并消费滚轮事件。",
    ),
    (
        "footer_label, footer",
        "SharedString / IntoElement · —",
        "Set a text or custom footer; custom content takes precedence.",
        "设置文字或自定义页脚；自定义内容优先。",
    ),
    (
        "padding, body_max_height",
        "f32 / Option<f32> · 20 / —",
        "Set region padding in logical pixels and optionally cap the scrolling body height.",
        "设置区域逻辑像素内边距，并可选择限制可滚动正文高度。",
    ),
    (
        "background_color, border_color, radius",
        "Hsla / Hsla / f32 · theme",
        "Override the card surface, hairline, and corner radius for host panes that sit on a custom background.",
        "当宿主面板使用自定义背景时，覆盖卡片底色、细线与圆角。",
    ),
    (
        "shadow, always_shadow, hover_shadow, never_shadow",
        "CardShadow · Always",
        "Show a static Theme Chalk shadow or no shadow. Hover does not highlight a passive Card.",
        "显示静态 Theme Chalk 阴影或不显示；被动卡片不因悬停而变化。",
    ),
    (
        "accessibility_label",
        "SharedString · header / locale",
        "Override the card's accessible group name.",
        "覆盖卡片的可访问分组名称。",
    ),
];
const STATISTIC: &[Row] = &[
    (
        "el_statistic(value), Statistic::new, id",
        "f64 / ElementId · call site",
        "Create a statistic with a stable sibling-unique ID.",
        "创建统计值；同一调用位置重复生成时需提供同级唯一 ID。",
    ),
    (
        "value, precision",
        "f64 / usize · 0 / 0",
        "Set the numeric value and decimal precision (clamped to 15 digits).",
        "设置数值与小数精度（最多 15 位）。",
    ),
    (
        "group_separator, decimal_separator",
        "SharedString · , / .",
        "Set thousands and decimal separators.",
        "设置千分位与小数分隔符。",
    ),
    (
        "formatter",
        "Fn(f64) → SharedString · —",
        "Override all built-in numeric formatting.",
        "覆盖全部内置数值格式化。",
    ),
    (
        "title, title_content",
        "SharedString / IntoElement · —",
        "Set a text or custom title; custom content takes precedence.",
        "设置文字或自定义标题；自定义内容优先。",
    ),
    (
        "prefix, prefix_content, suffix, suffix_content",
        "SharedString / IntoElement · —",
        "Set text or custom content around the numeric value.",
        "在数值前后设置文字或自定义内容。",
    ),
    (
        "value_color, accessibility_label",
        "Hsla / SharedString · theme / title or locale",
        "Override only the value color or the accessible group name.",
        "只覆盖数值颜色或可访问分组名称。",
    ),
];
const SKELETON: &[Row] = &[
    (
        "el_skeleton(), Skeleton::new, id",
        "ElementId · call site",
        "Create a loading skeleton with a stable sibling-unique ID.",
        "创建骨架屏；同一调用位置重复生成时需提供同级唯一 ID。",
    ),
    (
        "loading, content",
        "bool / IntoElement · true / —",
        "Show the skeleton while loading, otherwise render the real content.",
        "加载时显示骨架屏，否则渲染真实内容。",
    ),
    (
        "animated",
        "bool · false",
        "Move a highlight across items; reduced motion and inactive windows stay static.",
        "在骨架项上移动高光；减少动效或窗口非活动时保持静态。",
    ),
    (
        "count, rows",
        "usize / usize · 1 / 3",
        "Set repeated template count and default paragraph rows, each clamped to 100.",
        "设置重复模板数与默认段落行数，均最多 100。",
    ),
    (
        "template",
        "Fn(usize) → AnyElement · —",
        "Build one custom template per count with a stable zero-based index.",
        "按稳定的零起始索引为每个模板生成自定义内容。",
    ),
    (
        "el_skeleton_item(), variant, margin_top",
        "SkeletonVariant / f32 · Text / —",
        "Create a circle, rect, heading, text, caption, paragraph, image, or button placeholder.",
        "创建圆形、矩形、标题、文本、说明、段落、图像或按钮占位。",
    ),
    (
        "SkeletonItem::width, max_width, height, radius, fill",
        "f32 / f32 / f32 / f32 / Hsla",
        "Size a host-defined placeholder: relative width, pixel cap, height and radius overrides, plus a custom fill. The pulse and reduced-motion behavior stay unchanged.",
        "为宿主定义的占位设置相对宽度、像素上限、高度、圆角覆盖与自定义填充；脉冲与减少动效行为不变。",
    ),
    (
        "accessibility_label",
        "SharedString · locale",
        "Override the loading group's accessible name.",
        "覆盖加载分组的可访问名称。",
    ),
];
const MARQUEE: &[Row] = &[
    (
        "el_text_marquee(), TextMarquee::new, id",
        "ElementId · call site",
        "Create a scrolling single-line title with a stable sibling-unique animation clock.",
        "创建横向滚动单行标题；同一调用位置重复生成时需提供同级唯一 ID。",
    ),
    (
        "label",
        "SharedString · —",
        "Set the title text. The marquee stays still when the text fits its width.",
        "设置标题文字；文字未超宽时保持静止。",
    ),
    (
        "fast, slow, normal",
        "TextMarquee · self",
        "Use the shared speed presets: fast scrolls at 60 px/s, slow at 22.5 px/s, and normal restores the 36 px/s default.",
        "使用共享速度预设：快速 60 px/s、慢速 22.5 px/s、normal 恢复 36 px/s 默认值。",
    ),
    (
        "speed, gap, hold",
        "f32 / f32 / Duration · 36 / 32 / 1.2 s",
        "Override the scroll speed, the blank space between copies, and the initial rest.",
        "覆盖滚动速度、两份文本之间的空白以及起始停留时间。",
    ),
    (
        "sweep",
        "Hsla · —",
        "Move a highlight across the glyphs, including when a short title rests in place.",
        "在字形上移动高光；短标题静止时也会运行。",
    ),
    (
        "ignore_reduced_motion",
        "bool · false",
        "Keep moving under reduced motion. A working-state title should enable it; decorative text should leave it off.",
        "减少动效下继续运行。表示工作状态的标题应开启；装饰性文字应保持关闭。",
    ),
    (
        "animate_when_inactive",
        "bool · false",
        "Keep moving when the window loses focus. A working-state title should enable it so a stopped marquee does not read as stopped work.",
        "窗口失去焦点后继续运行。表示工作状态的标题应开启，避免静止被理解为工作已停止。",
    ),
    (
        "accessibility_label",
        "SharedString · label",
        "Override the accessible name.",
        "覆盖可访问名称。",
    ),
];
const TIMELINE: &[Row] = &[
    (
        "el_timeline(), Timeline::new, id",
        "ElementId · call site",
        "Create a timeline with a stable sibling-unique ID.",
        "创建时间线；同一调用位置重复生成时需提供同级唯一 ID。",
    ),
    (
        "item, items",
        "TimelineItem / IntoIterator<Item = TimelineItem> · []",
        "Add ordered timeline entries.",
        "添加有序的时间线条目。",
    ),
    (
        "mode, reverse",
        "TimelineMode / bool · Start / false",
        "Choose start, end, alternate, or alternate-reverse layout and optionally reverse display order.",
        "选择起始、末端、交替或反向交替布局，并可选择逆序显示。",
    ),
    (
        "el_timeline_item(), timestamp, hide_timestamp",
        "SharedString / bool · — / false",
        "Create an entry and optionally show or suppress its timestamp.",
        "创建条目，并可选择显示或隐藏时间戳。",
    ),
    (
        "timestamp_placement, center",
        "TimelineTimestampPlacement / bool · Bottom / false",
        "Place the timestamp above or below content and center the node vertically.",
        "将时间戳放在内容上方或下方，并让节点垂直居中。",
    ),
    (
        "node_type, color, node_size, large",
        "TimelineNodeType / Hsla / TimelineNodeSize · Default / — / Normal",
        "Choose a semantic or custom node color and a 12 px or 14 px diameter.",
        "选择语义或自定义节点颜色，以及 12 px 或 14 px 直径。",
    ),
    (
        "icon, hollow, dot, content",
        "Icon / bool / IntoElement / IntoElement · —",
        "Add an icon, hollow node, custom dot, or custom entry content.",
        "添加图标、空心节点、自定义圆点或自定义条目内容。",
    ),
    (
        "accessibility_label",
        "SharedString · locale",
        "Override the timeline list's accessible name.",
        "覆盖时间线列表的可访问名称。",
    ),
];
const RESULT: &[Row] = &[
    (
        "el_result(), ResultView::new, id",
        "ElementId · call site",
        "Create a result feedback surface with a stable sibling-unique ID.",
        "创建结果反馈表面；同一调用位置重复生成时需提供同级唯一 ID。",
    ),
    (
        "kind, primary, success, warning, error, info",
        "ResultType · Info",
        "Choose the shared feedback color and default icon.",
        "选择共享反馈颜色与默认图标。",
    ),
    (
        "title, title_content",
        "SharedString / IntoElement · —",
        "Set a text or custom title; custom content takes precedence.",
        "设置文字或自定义标题；自定义内容优先。",
    ),
    (
        "subtitle, subtitle_content",
        "SharedString / IntoElement · —",
        "Set a text or custom subtitle; custom content takes precedence.",
        "设置文字或自定义副标题；自定义内容优先。",
    ),
    (
        "icon, extra",
        "IntoElement · —",
        "Replace the semantic icon and add actions or other content.",
        "替换语义图标，并添加操作或其他内容。",
    ),
    (
        "accessibility_label",
        "SharedString · title / subtitle / locale",
        "Override the status region's accessible name.",
        "覆盖状态区域的可访问名称。",
    ),
];
const COLLAPSE: &[Row] = &[
    (
        "el_collapse(), Collapse::new, id",
        "ElementId · call site",
        "Create a disclosure list with a stable sibling-unique ID.",
        "创建折叠面板列表；同一调用位置重复生成时需提供同级唯一 ID。",
    ),
    (
        "item, items",
        "CollapseItem / IntoIterator<Item = CollapseItem> · []",
        "Add panels in display order.",
        "按显示顺序添加面板。",
    ),
    (
        "active, default_active, accordion",
        "IntoIterator<Item = SharedString> / bool · — / [] / false",
        "Choose controlled or initial active names and optional accordion mode.",
        "选择受控或初始激活名称，并可选择手风琴模式。",
    ),
    (
        "icon_position",
        "CollapseIconPosition · Right",
        "Place the default expand icon on the left or right.",
        "将默认展开图标放在左侧或右侧。",
    ),
    (
        "before_collapse",
        "Fn(&SharedString) → bool · —",
        "Synchronously veto a panel toggle by returning false.",
        "返回 false 可同步阻止面板切换。",
    ),
    (
        "el_collapse_item(name), title, title_content",
        "SharedString / IntoElement · —",
        "Create a named panel with text or custom title content.",
        "创建带名称与文字或自定义标题内容的面板。",
    ),
    (
        "icon, disabled, content",
        "Icon / bool / IntoElement · —",
        "Set a custom icon, disable activation, and provide panel content.",
        "设置自定义图标、禁用激活并提供面板内容。",
    ),
    (
        "accessibility_label",
        "SharedString · locale",
        "Override the disclosure group's accessible name.",
        "覆盖折叠面板分组的可访问名称。",
    ),
];
const COLLAPSE_EVENTS: &[Row] = &[(
    "onchange",
    "Vec<SharedString>, &mut Window, &mut App",
    "Reports the complete active-name vector after a successful toggle.",
    "成功切换后上报完整的激活名称向量。",
)];
const IMAGE: &[Row] = &[
    (
        "el_image(source), Image::new, id",
        "ImageSource / ElementId · call site",
        "Create an image with a stable sibling-unique ID.",
        "创建图像；同一调用位置重复生成时需提供同级唯一 ID。",
    ),
    (
        "alt, accessibility_label, fit",
        "SharedString / ImageFit · — / Fill",
        "Set the accessible name and object-fit behavior.",
        "设置可访问名称与图像适配方式。",
    ),
    (
        "width, height",
        "f32 · intrinsic",
        "Set logical dimensions; omitted dimensions use the image's intrinsic size.",
        "设置逻辑尺寸；省略时使用图像固有尺寸。",
    ),
    (
        "lazy, placeholder, error",
        "bool / IntoElement · false / —",
        "Defer loading one frame and customize loading/error content.",
        "延迟一帧加载，并自定义加载与错误内容。",
    ),
    (
        "preview, preview_sources, initial_index, infinite",
        "bool / IntoIterator<Item = ImageSource> / usize / bool · false / [] / 0 / true",
        "Enable the preview viewer and configure its image list and navigation.",
        "启用预览查看器，并配置图像列表与导航。",
    ),
    (
        "close_on_press_escape, hide_on_click_modal",
        "bool · true / false",
        "Configure Escape and backdrop closing.",
        "配置 Esc 与遮罩关闭行为。",
    ),
    (
        "scale, zoom_rate, min_scale, max_scale",
        "f32 · 1 / 1.2 / 0.2 / 7",
        "Configure preview zoom bounds and step rate.",
        "配置预览缩放边界与步进倍率。",
    ),
];
const IMAGE_EVENTS: &[Row] = &[
    (
        "onload, onerror",
        "&mut Window, &mut App",
        "Report the first successful or failed load for the current source.",
        "当前图像源首次加载成功或失败时上报。",
    ),
    (
        "onshow, onclose",
        "&mut Window, &mut App",
        "Report preview viewer opening and an approved close request.",
        "预览查看器打开与获准关闭请求时上报。",
    ),
    (
        "onswitch",
        "usize, &mut Window, &mut App",
        "Report the new zero-based preview image index.",
        "上报新的从零开始的预览图像索引。",
    ),
];
const CAROUSEL: &[Row] = &[
    (
        "el_carousel(), Carousel::new, id",
        "ElementId · call site",
        "Create a carousel with a stable sibling-unique ID.",
        "创建轮播图；同一调用位置重复生成时需提供同级唯一 ID。",
    ),
    (
        "item, items",
        "CarouselItem / IntoIterator<Item = CarouselItem> · []",
        "Add named slides in display order.",
        "按显示顺序添加带名称的幻灯片。",
    ),
    (
        "active, initial_index, loop_",
        "usize / usize / bool · — / 0 / true",
        "Choose controlled or initial index and looping behavior.",
        "选择受控或初始索引，以及是否循环。",
    ),
    (
        "height, direction, vertical",
        "f32 / CarouselDirection · 300 / Horizontal",
        "Set the logical height and horizontal or vertical track.",
        "设置逻辑高度与横向或纵向轨道。",
    ),
    (
        "autoplay, interval, pause_on_hover",
        "bool / Duration / bool · true / 3000 ms / true",
        "Configure autoplay and hover pause; reduced motion disables autoplay.",
        "配置自动播放与悬停暂停；减少动效时禁用自动播放。",
    ),
    (
        "arrow, indicator_position, trigger",
        "CarouselArrow / CarouselIndicatorPosition / CarouselTrigger · Hover / Inside / Hover",
        "Configure arrow visibility, indicator placement, and hover/click activation.",
        "配置箭头显示、指示器位置与悬停/点击激活。",
    ),
    (
        "el_carousel_item(name), label, content",
        "SharedString / IntoElement · —",
        "Create a named slide with an optional indicator label and custom content.",
        "创建带名称的幻灯片，并可设置指示器标签与自定义内容。",
    ),
    (
        "accessibility_label",
        "SharedString · locale",
        "Override the carousel group's accessible name.",
        "覆盖轮播图分组的可访问名称。",
    ),
];
const CAROUSEL_EVENTS: &[Row] = &[(
    "onchange",
    "usize, usize, &mut Window, &mut App",
    "Reports the new and previous zero-based slide indices.",
    "上报新的与旧的从零开始的幻灯片索引。",
)];
const CALENDAR: &[Row] = &[
    (
        "el_calendar(), Calendar::new, id",
        "ElementId · call site",
        "Create a calendar with a stable sibling-unique ID.",
        "创建日历；同一调用位置重复生成时需提供同级唯一 ID。",
    ),
    (
        "value, default_value",
        "NaiveDate · — / current month",
        "Choose controlled or initial selected date.",
        "选择受控或初始选中日期。",
    ),
    (
        "range",
        "NaiveDate, NaiveDate · —",
        "Display up to two normalized months.",
        "显示最多两个规范化的月份。",
    ),
    (
        "disabled_date",
        "Fn(NaiveDate) → bool · —",
        "Disable pointer and keyboard selection for matching dates.",
        "禁用匹配日期的指针与键盘选择。",
    ),
    (
        "cell_render",
        "Fn(CalendarCell) → AnyElement · —",
        "Customize date-cell content with date, month kind, selected, and today state.",
        "用日期、月份归属、选中与今天状态自定义单元格内容。",
    ),
    (
        "header, accessibility_label",
        "IntoElement / SharedString · — / locale",
        "Replace the default header or override the grid's accessible name.",
        "替换默认标题，或覆盖网格的可访问名称。",
    ),
];
const CALENDAR_EVENTS: &[Row] = &[(
    "onchange",
    "NaiveDate, &mut Window, &mut App",
    "Reports a newly selected date; disabled or unchanged dates do not emit.",
    "上报新选中的日期；禁用或未变化的日期不触发。",
)];
const TOUR: &[Row] = &[
    (
        "el_tour(), Tour::new, id",
        "ElementId · call site",
        "Create a guided tour with a stable sibling-unique ID.",
        "创建引导；同一调用位置重复生成时需提供同级唯一 ID。",
    ),
    (
        "step, steps",
        "TourStep / IntoIterator<Item = TourStep> · []",
        "Add ordered guided steps.",
        "按顺序添加引导步骤。",
    ),
    (
        "open, default_open, current, default_current",
        "bool / usize · false / 0",
        "Choose controlled or initial open/current state.",
        "选择受控或初始打开/当前状态。",
    ),
    (
        "mask, target_area_clickable, gap",
        "bool / bool / f32 · true / true / 6",
        "Configure the mask, target hit area, and transparent gap.",
        "配置遮罩、目标命中区域与透明间距。",
    ),
    (
        "placement, show_arrow, show_close",
        "PopupPlacement / bool · Bottom / true / true",
        "Configure card placement, arrow, and close button.",
        "配置卡片位置、箭头与关闭按钮。",
    ),
    (
        "close_on_press_escape, kind, primary",
        "bool / TourType · true / Default",
        "Configure Escape closing and default/primary card colors.",
        "配置 Esc 关闭与默认/主色卡片。",
    ),
    (
        "el_tour_step(title), description, content, target",
        "SharedString / IntoElement / Fn(&Window) → Option<Bounds> · —",
        "Create a centered or target-aware step with custom content.",
        "创建居中或目标感知的步骤，并可自定义内容。",
    ),
    (
        "accessibility_label",
        "SharedString · step title",
        "Override the tour dialog's accessible name.",
        "覆盖引导对话框的可访问名称。",
    ),
];
const TOUR_EVENTS: &[Row] = &[
    (
        "onchange",
        "usize, &mut Window, &mut App",
        "Reports the new zero-based step index.",
        "上报新的从零开始的步骤索引。",
    ),
    (
        "onclose",
        "usize, &mut Window, &mut App",
        "Reports the current step when the tour is closed.",
        "引导关闭时上报当前步骤。",
    ),
    (
        "onfinish",
        "&mut Window, &mut App",
        "Reports completion from the final step.",
        "在最后一步完成时上报。",
    ),
];
const PAGINATION: &[Row] = &[
    (
        "el_pagination(total), Pagination::new, id",
        "usize / ElementId · call site",
        "Create a controlled pager for server-side rows.",
        "为服务端数据创建受控分页器。",
    ),
    (
        "current, page_size, pager_count, disabled",
        "usize / usize / usize / bool · 1 / 10 / 7 / false",
        "Set the 1-based page, rows per page, the bounded pager width, and the disabled state.",
        "设置从 1 开始的页码、每页行数、有界分页宽度与禁用状态。",
    ),
    (
        "layout, page_sizes, size, background",
        "str / iterable / PaginationSize / bool · full / [10,20,30,40,50,100] / Default / false",
        "Choose ordered modules, page-size options, control size, and button backgrounds.",
        "选择有序模块、每页条数选项、控件尺寸与按钮背景。",
    ),
    (
        "hide_on_single_page, extra",
        "bool / IntoElement · false / —",
        "Hide a one-page pager or provide custom slot content.",
        "单页时隐藏分页器，或提供自定义插槽内容。",
    ),
    (
        "onchange",
        "usize, &mut Window, &mut App",
        "Reports the requested page after a pointer or keyboard click; the host owns the page state.",
        "在指针或键盘点击后上报请求页码；页码状态由宿主持有。",
    ),
    (
        "onsizechange",
        "usize, &mut Window, &mut App",
        "Reports a new page-size selection; the host updates page_size and rows.",
        "上报新的每页条数；宿主更新 page_size 与数据。",
    ),
];
const EMPTY: &[Row] = &[
    (
        "el_empty(), Empty::new, id",
        "ElementId · call site",
        "Create a composable empty state.",
        "创建可组合的空状态。",
    ),
    (
        "description, image, image_size, action",
        "SharedString / IntoElement / f32 / IntoElement",
        "Replace the locale description, replace the native default illustration, size the image slot, and add an action row.",
        "替换本地化描述、替换原生默认插画、设置图片尺寸并添加操作行。",
    ),
];
const CONTAINER: &[Row] = &[
    (
        "el_container(), Container::new",
        "Container",
        "Create a flex container; nest containers or regions using child/children.",
        "创建弹性容器，用 child/children 嵌套容器或区域。",
    ),
    (
        "Container::direction, vertical",
        "Direction · automatic",
        "Vertical with a direct Header or Footer child; horizontal otherwise.",
        "有直接 Header 或 Footer 子元素时纵向，否则横向。",
    ),
    (
        "el_header(), el_footer(), new, height",
        "f32 · 60 px",
        "Header and Footer use 20 px horizontal padding.",
        "顶栏和底栏默认左右内边距为 20 px。",
    ),
    (
        "el_aside(), Aside::new, id, width",
        "ElementId / f32 · 300 px",
        "Fixed-width scrollable side region.",
        "固定宽度的可滚动侧栏。",
    ),
    (
        "el_main(), Main::new, id, padding",
        "ElementId / f32 · 20 px",
        "Flexible scrollable content region.",
        "分配剩余空间的可滚动主区域。",
    ),
    (
        "background, Aside::end_border",
        "Hsla · —",
        "Paint the region itself or draw a right divider over the whole side region.",
        "为区域本身填色，或为侧栏绘制通高的右分隔线。",
    ),
    (
        "child, children",
        "IntoElement · []",
        "Content for each region.",
        "各布局区域的内容。",
    ),
];
const LAYOUT: &[Row] = &[
    (
        "el_row(), el_col()",
        "Row / Col",
        "Create a row or a column in the 24-column grid.",
        "创建 24 列栅格中的行或列。",
    ),
    (
        "Row::gutter",
        "f32 · 0 px",
        "Horizontal gutter; half is applied at each column edge.",
        "水平间距；每列两边各分担一半。",
    ),
    (
        "Row::justify",
        "RowJustify · Start",
        "Start, End, Center, SpaceBetween, SpaceAround or SpaceEvenly.",
        "支持起点、终点、居中、两端、环绕和均分。",
    ),
    (
        "Row::align",
        "RowAlign · Stretch",
        "Stretch, Top, Middle or Bottom.",
        "支持拉伸、顶部、居中和底部。",
    ),
    (
        "Row::col, cols; Col::child, children",
        "Col / IntoElement · []",
        "Attach typed columns, then place contents in each column.",
        "为行添加类型化的列，再为列添加内容。",
    ),
    (
        "Col::span, offset, push, pull",
        "u8 · 24 / 0 / 0 / 0",
        "Width, blank space before the column, and visual shifts in grid units.",
        "以列为单位设置宽度、前置留白、右移和左移。",
    ),
    (
        "Col::xs, sm, md, lg, xl",
        "u8 / ColSpec · —",
        "Viewport breakpoints: <768, ≥768, ≥992, ≥1200, ≥1920 px. ColSpec can override span, offset, push and pull.",
        "窗口断点：<768、≥768、≥992、≥1200、≥1920 px；ColSpec 可覆盖宽度、偏移、右移和左移。",
    ),
];
const LINK: &[Row] = &[
    (
        "el_link(), Link::new, id",
        "ElementId · call site",
        "Create a link. Supply a stable sibling-unique ID when creating repeated links at the same call site.",
        "创建文字链接。同一调用位置生成多个链接时，提供稳定且同级唯一的 ID。",
    ),
    (
        "label, content, accessibility_label",
        "SharedString / IntoElement / SharedString · —",
        "Label, custom contents, or the accessible name.",
        "文字、自定义内容或无障碍名称。",
    ),
    (
        "kind, primary, success, info, warning, danger",
        "LinkType · Default",
        "Semantic color; default uses the regular text color and hovers to primary.",
        "语义颜色；default 使用常规文字色，悬停为 primary。",
    ),
    (
        "underline",
        "LinkUnderline · Hover",
        "Show the underline always, on hover, or never.",
        "下划线显示时机：总是、悬停或从不。",
    ),
    (
        "href",
        "SharedString · —",
        "Open the URL through the platform handler on activation; ignored while disabled.",
        "激活时由平台处理器打开 URL；禁用时忽略。",
    ),
    (
        "icon, trailing_icon",
        "IntoElement · —",
        "Leading or trailing icon, five pixels from the content.",
        "内容前后的图标，与内容相距 5 px。",
    ),
    (
        "disabled",
        "bool · false",
        "Block activation, the URL, and the hover color.",
        "禁止触发、打开 URL 和悬停变色。",
    ),
];
const SPLITTER: &[Row] = &[
    (
        "el_splitter(), Splitter::new, id",
        "ElementId · call site",
        "Create a splitter. Give each splitter a stable sibling-unique ID when several are made at one call site.",
        "创建分隔面板。同一调用位置创建多个时，提供稳定且同级唯一的 ID。",
    ),
    (
        "panel, panels",
        "SplitterPanel · []",
        "Add panels in order; at least two are needed for a divider.",
        "按顺序添加面板；至少需要两个才会出现分隔条。",
    ),
    (
        "layout, vertical, horizontal",
        "SplitterLayout · Horizontal",
        "Side by side or top to bottom.",
        "横向并排或纵向上下排列。",
    ),
    (
        "lazy",
        "bool · false",
        "Move only the divider line while dragging and apply the sizes at release.",
        "拖动时只移动分隔线，松开后才应用尺寸。",
    ),
    (
        "line_color, active_color, arrow_color",
        "Hsla · border / primary / secondary",
        "Override the divider hairline, its hover color, and the collapse-arrow color.",
        "覆盖分隔细线、悬停色与折叠箭头颜色。",
    ),
    (
        "onresize_start, onresize, onresize_end",
        "usize, SplitterSizes · —",
        "Divider drag lifecycle with the divider index and the sizes in logical pixels.",
        "分隔条拖动的开始、过程与结束事件，带分隔条索引与逻辑像素尺寸。",
    ),
    (
        "oncollapse",
        "usize, SplitterSide, SplitterSizes · —",
        "A panel collapsed or expanded through a divider arrow.",
        "通过分隔条箭头折叠或展开面板时触发。",
    ),
];
const SPLITTER_PANEL: &[Row] = &[
    (
        "el_splitter_panel(), SplitterPanel::new",
        "SplitterPanel",
        "Create a panel that shares the leftover space and can be resized.",
        "创建均分剩余空间且可调整大小的面板。",
    ),
    (
        "size",
        "f32 · shared",
        "Initial size in logical pixels; panels without one share the leftover space.",
        "初始尺寸（逻辑像素）；未设置的面板均分剩余空间。",
    ),
    (
        "min, max",
        "f32 · 0 / unlimited",
        "Drag limits in logical pixels.",
        "拖动的最小与最大尺寸限制（逻辑像素）。",
    ),
    (
        "resizable",
        "bool · true",
        "A divider is draggable when both panels it separates are resizable.",
        "相邻两个面板都可调整时，中间分隔条才能拖动。",
    ),
    (
        "collapsible",
        "bool · false",
        "Show collapse arrows on the divider and let them shrink the panel to zero.",
        "在分隔条上显示折叠箭头，并允许把面板折叠为零。",
    ),
    (
        "child, children",
        "IntoElement · []",
        "Panel contents.",
        "面板内容。",
    ),
];
const SPLITTER_EVENTS: &[Row] = &[
    (
        "onresize_start",
        "usize, SplitterSizes",
        "A divider drag started.",
        "分隔条拖动开始时触发。",
    ),
    (
        "onresize",
        "usize, SplitterSizes",
        "While a divider moves, including keyboard steps.",
        "分隔条移动时触发，键盘步进同样触发。",
    ),
    (
        "onresize_end",
        "usize, SplitterSizes",
        "A divider drag ended; lazy drags apply their sizes here.",
        "分隔条拖动结束时触发；懒更新在此时应用尺寸。",
    ),
    (
        "oncollapse",
        "usize, SplitterSide, SplitterSizes",
        "A divider arrow collapsed a panel or expanded it back.",
        "分隔条箭头折叠或恢复面板时触发。",
    ),
];
const SCROLLBAR: &[Row] = &[
    (
        "el_scrollbar(), Scrollbar::new, id",
        "ElementId · call site",
        "Create a scrollbar. Give each scrollbar a stable sibling-unique ID when several are made at one call site.",
        "创建滚动条。同一调用位置创建多个滚动条时，提供稳定且同级唯一的 ID。",
    ),
    (
        "child, children",
        "IntoElement · []",
        "The scrolled content.",
        "滚动的正文内容。",
    ),
    (
        "keyboard focus, keyboard",
        "Tab stop · — / bool · true",
        "The viewport is one tab stop. Arrow keys scroll 40 px, PageUp/PageDown scroll one viewport, Home/End jump to the start/end, and handled keys do not bubble to an outer scroller. Set keyboard(false) when the scrollbar is only visual chrome inside another keyboard target.",
        "视口本身是一个 Tab 停靠点。方向键滚动 40 px，PageUp/PageDown 滚动一屏，Home/End 跳到起点/终点；已处理的按键不会冒泡到外层滚动容器。当滚动条仅作为其他键盘目标的视觉装饰时，设置 keyboard(false)。",
    ),
    (
        "height, max_height",
        "f32 · 100% of parent / —",
        "Constrain the scroll box itself. Content wider than the viewport must state a width; GPUI has no inline-block wrapper.",
        "直接约束滚动盒。宽于视口的内容必须声明宽度；GPUI 没有 inline-block 包裹层。",
    ),
    (
        "follow_system_visibility",
        "bool · false",
        "Opt in to the platform auto-hide preference for custom thumbs. Call always() to return to explicit visibility.",
        "让自绘滑块遵循平台的自动隐藏偏好。调用 always() 可恢复显式可见性设置。",
    ),
    (
        "always, native, min_size",
        "bool / bool / f32 · false / false / 20",
        "Keep the thumbs visible, drop them for a plain overflow container, and set the minimum thumb length.",
        "常显滑块、退化为无滑块容器，以及滑块的最小长度。",
    ),
    (
        "inactive_color, active_color",
        "Hsla · secondary @30% / @50%",
        "Override the resting and hovered/dragged thumb colors; explicit colors are used at full opacity.",
        "覆盖静止与悬停/拖动时的滑块颜色；显式颜色按不透明使用。",
    ),
    (
        "handle",
        "ScrollHandle · internal",
        "Track this viewport: read offset and maximum, or set the offset for manual scrolling.",
        "跟踪该视口：读取偏移与最大值，或设置偏移实现手动滚动。",
    ),
    (
        "overlay",
        "ScrollHandle · —",
        "Attach to an existing sibling viewport. The host keeps layout and wheel/keyboard handling; overlay callbacks only report thumb drags and track clicks.",
        "挂接同级已有视口。布局和滚轮／键盘输入仍由宿主管理；浮层回调只报告拖动滑块和点击轨道。",
    ),
    (
        "onscroll",
        "ScrollbarEvent · —",
        "Reports scroll_left and scroll_top in logical pixels on every scroll.",
        "每次滚动时报告逻辑像素为单位的 scroll_left 与 scroll_top。",
    ),
    (
        "onreached",
        "ScrollbarDirection, f32 · — / 0",
        "Reports a newly reached edge; the distance argument widens it like the upstream attribute.",
        "报告新触到的视口边缘；distance 参数与上游属性一样放宽触边判定。",
    ),
];
const SCROLLBAR_EVENTS: &[Row] = &[
    (
        "onscroll",
        "ScrollbarEvent { scroll_left, scroll_top }",
        "The wheel, a drag, keyboard scrolling, or a manual set_offset moved the viewport.",
        "滚轮、拖拽滑块、键盘滚动或手动 set_offset 改变视口位置时触发。",
    ),
    (
        "onreached",
        "ScrollbarDirection",
        "The viewport newly reached the top, bottom, left or right edge.",
        "视口新触到上、下、左或右边缘时触发。",
    ),
];
const TEXT: &[Row] = &[
    (
        "el_text(), Text::new",
        "Text",
        "Create a text in the default type and size.",
        "创建默认类型与尺寸的文本。",
    ),
    (
        "label, content",
        "SharedString / IntoElement · —",
        "Label or custom contents; custom contents take precedence and allow a StyledText with mixed runs.",
        "文字或自定义内容；自定义内容优先，可传入分段的 StyledText。",
    ),
    (
        "kind, primary, success, info, warning, danger",
        "TextType · Default",
        "Semantic color; default uses the regular text color.",
        "语义颜色；default 使用常规文字色。",
    ),
    (
        "size, large, small",
        "TextSize · Default",
        "Large, default and small map to the 15 / 13 / 12 px token sizes.",
        "large、default、small 对应 15 / 13 / 12 px 的字号令牌。",
    ),
    (
        "truncated",
        "bool · false",
        "Render an ellipsis past the container width; needs a definite width to clip against.",
        "超出容器宽度时显示省略号；需要容器提供确定宽度。",
    ),
    (
        "line_clamp",
        "usize · —",
        "Render an ellipsis after the given number of lines; zero is unset.",
        "超过指定行数后显示省略号；0 视为未设置。",
    ),
    (
        "bold, italic, underline, strikethrough",
        "bool · false",
        "Native font weight and text decorations, applied independently.",
        "原生字重与文本修饰，可独立组合。",
    ),
];
const INFINITE_SCROLL: &[Row] = &[
    (
        "el_infinite_scroll(), InfiniteScroll::new, id",
        "ElementId · call site",
        "Create a native infinite-scroll container.",
        "创建原生无限滚动容器。",
    ),
    (
        "content, height",
        "IntoElement / f32 · — / 320",
        "Set scrollable content and logical viewport height.",
        "设置可滚动内容与逻辑视口高度。",
    ),
    (
        "distance, delay",
        "f32 / Duration · 0 / 200 ms",
        "Set the bottom trigger distance and request throttle.",
        "设置底部触发距离与请求节流。",
    ),
    (
        "disabled, loading, finished",
        "bool · false",
        "Block loading, show progress, or stop at the end.",
        "阻止加载、显示进度或结束加载。",
    ),
    (
        "immediate",
        "bool · true",
        "Request once when initial content does not fill the viewport.",
        "初始内容未填满视口时请求一次。",
    ),
    (
        "loading_indicator, finished_indicator",
        "IntoElement · locale",
        "Customize bottom status content.",
        "自定义底部状态内容。",
    ),
    (
        "accessibility_label",
        "SharedString · locale",
        "Override the scroll group's accessible name.",
        "覆盖滚动分组的可访问名称。",
    ),
];
const INFINITE_SCROLL_EVENTS: &[Row] = &[(
    "onload",
    "&mut Window, &mut App",
    "Requests more data; the host updates content and loading/finished state.",
    "请求更多数据；宿主更新内容与加载/结束状态。",
)];
const TABLE: &[Row] = &[
    (
        "Table::new(rows)",
        "IntoIterator<Item = T>",
        "Creates a table over typed rows; columns describe how each row renders.",
        "用类型化行数据创建表格；列决定每一行的渲染方式。",
    ),
    (
        "Table::column, Column::new",
        "Column<T> · []",
        "Adds a column. Columns share leftover space equally unless given a width or min_width. When fixed/minimum widths exceed the host, the shared header and body scroll horizontally inside the table.",
        "添加列。未设置宽度或最小宽度的列均分剩余空间。固定宽度或最小宽度超出宿主时，共享表头与表体在表格内部横向滚动。",
    ),
    (
        "Column::width, min_width",
        "f32 · —",
        "Fixes a column width, or sets a minimum so leftover space is distributed proportionally.",
        "固定列宽，或设置最小宽度并按其比例分配剩余空间。",
    ),
    (
        "Column::fixed, fixed_left, fixed_right",
        "TableFixed · —",
        "Pins a width-fixed column to the left or right edge while the center columns scroll horizontally. Fixed columns group at their edge; row selection stays in the left pane. Split tables use the minimum row height so panes align.",
        "把有明确宽度的列固定到左侧或右侧，中间列横向滚动。固定列按声明顺序分组，行选择留在左窗格；分栏表格使用最小行高以保证对齐。",
    ),
    (
        "Table::columns_resizable, columns_reorderable",
        "bool / bool · false / false",
        "Enable header grips for resizing and reordering. Drag the move grip for an outline preview; drop on a column in the same pane to reorder. Focus either grip and use Left/Right for keyboard control.",
        "启用调整列宽和移动列的表头手柄。拖动移动手柄可预览虚线列框，在同一分区的目标列松开以换序；也可聚焦手柄后使用左右方向键。",
    ),
    (
        "Column::text, render, header",
        "Fn(&T, usize) / Fn(&T, usize) → Element / Fn() → Element",
        "Cell text, custom cell content, and custom header content. Text wraps with the column alignment.",
        "单元格文字、自定义单元格内容和自定义表头内容；文字按列对齐方式换行。",
    ),
    (
        "Column::sortable, sortable_custom",
        "column key + Fn(&T, &T) → Ordering / column key · —",
        "Enable sorting with a stable, unique column key. Custom sorting leaves the provided order unchanged.",
        "用唯一、稳定的列键启用排序。自定义排序不改变传入的数据顺序。",
    ),
    (
        "Table::row_key, default_sort, sort",
        "Fn(&T) → ElementId / TableSort / Option<TableSort> · —",
        "Use unique row identities (also keeps selection stable across sorting and paging), set an initial local sort, or control the sorting state. Over 4,096 rows, local sorting requires from_shared_rows.",
        "为行指定唯一标识（排序与翻页后仍保持选中），设置初始排序或受控状态。超过 4,096 行时，本地排序需使用 from_shared_rows。",
    ),
    (
        "Column::align, header_align",
        "TableAlign · Left",
        "Aligns cells, and the header separately when given.",
        "设置单元格对齐；表头可单独设置。",
    ),
    (
        "Table::stripe, border, size, show_header",
        "bool / bool / TableSize / bool · false / false / Default / true",
        "Row stripes, vertical borders, cell density, and header visibility.",
        "行条纹、竖向边框、密度与表头显隐。",
    ),
    (
        "Table::height, max_height",
        "f32 · —",
        "Fixes or caps the table height; the header stays while the body scrolls. The body consumes wheel deltas, so the page or window never scrolls with it.",
        "固定或限制表格高度；表头保持可见，主体滚动。主体吞掉滚轮事件，页面与窗口不会随之滚动。",
    ),
    (
        "Table::id, selectable",
        "ElementId / bool · call site / true",
        "Separates per-table hover and selection state; give one when several tables share a call site. selectable allows dragging text and Ctrl+C/Cmd+C to copy it.",
        "隔离各表格的悬停与选中状态；同一调用点创建多个表格时需显式指定。selectable 允许拖动选择文字并用 Ctrl+C／Cmd+C 复制。",
    ),
    (
        "Table::empty_text, empty",
        "SharedString / IntoElement · No Data",
        "Sets the empty state shown when there are no rows.",
        "无数据时显示的空状态。",
    ),
    (
        "Table::row_background",
        "Fn(&T, usize) → Option<Hsla> · —",
        "Paints a status background for chosen rows, replacing upstream row-class-name.",
        "为指定行绘制状态底色，替代上游的 row-class-name。",
    ),
    (
        "Table::row_height, span_method",
        "Fn(&T, usize) → f32 / Fn(&T, usize, usize) → Option<CellSpan> · —",
        "Set variable row heights or merge body cells. Both disable fixed-row virtualization and fixed-column split panes for correct geometry.",
        "设置可变行高或合并正文单元格。两者都会关闭定高行虚拟化与固定列分栏以保证几何正确。",
    ),
    (
        "Table::copyable, copy_limit",
        "bool / usize · false / 4 MiB",
        "Hover or focus the Markdown action; Enter, Space, or a click activates it. It stays outside the table's horizontal scroll area at narrow widths. Oversized tables offer file export instead of overwriting the clipboard; zero always exports.",
        "悬停或聚焦显示 Markdown 操作；Enter、Space 或点击触发，窄窗中位于表格横向滚动区外。超限改为文件导出，不覆盖剪贴板；设为 0 总是导出。",
    ),
    (
        "Table::row_selection, selected_rows, row_disabled",
        "TableRowSelection / Iterator<ElementId> / Fn(&T) → bool · None",
        "Enable single or multiple row selection with checkboxes and stable row keys, control the selected keys, and exclude disabled rows from pointer and keyboard selection.",
        "启用单选或多选、复选框与稳定行键，受控选中集合，并让禁用行不参与指针与键盘选择。",
    ),
    (
        "Table::tree_parent, tree_has_children, default_expand_all, expanded_tree_rows",
        "Fn(&T) → Option<ElementId> / Fn(&T) → bool / bool / Iterator<ElementId> · —",
        "Builds a depth-first tree from stable parent keys. Rows with missing parents become roots; lazy rows can advertise children before loading. Local sorting is disabled in tree mode.",
        "用稳定的父键构建深度优先树。父节点缺失的行成为根；懒加载行可在子节点到达前声明有子节点。树模式禁用本地排序。",
    ),
    (
        "Table::expand_row, expanded_detail_rows",
        "Fn(&T, usize) → Element / Iterator<ElementId> · —",
        "Adds an independent detail row below each parent. Detail rows disable the fixed-height virtual list and fixed-column panes so heights can vary.",
        "在父行下方添加独立展开行。展开行会关闭固定高度虚拟列表与固定列分栏，以支持不同高度。",
    ),
    (
        "Table::summary",
        "Fn(usize, &[T]) → Element · —",
        "Adds a summary row below the body. It receives the complete source rows and is not combined with fixed-column panes.",
        "在表体下方添加汇总行。闭包接收完整源数据行，且不与固定列分栏组合。",
    ),
    (
        "Table::from_shared_rows, virtualized",
        "Rc<Vec<T>> / bool · false",
        "Reuse the data snapshot and render fixed-height visible rows. The body is capped at 320 logical pixels unless a height is set.",
        "共享数据快照，只构建视口附近的固定高度行。未设置高度时，表体最多 320 逻辑像素。",
    ),
];
const TABLE_EVENTS: &[Row] = &[
    (
        "Table::onselectionchange, oncurrentchange",
        "&[ElementId], &mut Window, &mut App / Option<&ElementId>",
        "Reports selected keys in selection order, or the current row after pointer/keyboard navigation. Ctrl/Cmd+A selects all enabled rows, Space toggles the current row.",
        "按选择顺序上报选中键，或在指针/键盘移动后上报当前行。Ctrl/Cmd+A 全选可用行，Space 切换当前行。",
    ),
    (
        "Table::onrowclick",
        "&T, usize, &ClickEvent, &mut Window, &mut App",
        "Activates a row; reports the row data and its display index.",
        "点击某行时触发；上报行数据及其显示索引。",
    ),
    (
        "Table::onsortchange",
        "Option<TableSort>, &mut Window, &mut App",
        "Header activation requests ascending, descending, or no sort. With sort(...), the host applies the requested state.",
        "激活表头时请求升序、降序或取消排序。使用 sort(...) 时由宿主应用请求的状态。",
    ),
    (
        "Table::on_tree_expand, on_row_expand",
        "&ElementId, bool, &mut Window, &mut App",
        "A tree or detail chevron reports the stable row key and requested state. The host can load lazy children or update a controlled expansion list.",
        "树形或展开行箭头上报稳定行键与请求状态。宿主可加载懒子节点或更新受控展开集合。",
    ),
];
const SPACE: &[Row] = &[
    (
        "el_space(), Space::new, child, children",
        "Space / IntoElement · []",
        "Create a spacing container and add contents.",
        "创建间距容器并添加内容。",
    ),
    (
        "size, tiny, small, large",
        "SpaceSize · Small",
        "A new Space uses the theme's small gap (8 px by default); tiny, small, and large select 4, 8, and 16 px. Use size(SpaceSize::Default) for 12 px.",
        "未指定时使用主题的 small 间距（默认 8 px）；tiny、small、large 分别为 4、8、16 px。12 px 使用 size(SpaceSize::Default)。",
    ),
    (
        "gap",
        "(f32, f32) · by preset",
        "Override the horizontal and vertical gaps in logical pixels.",
        "以逻辑像素覆盖横纵间距。",
    ),
    (
        "direction, vertical",
        "Direction · Horizontal",
        "Arrange items along a row or a column.",
        "横向或纵向排列子元素。",
    ),
    (
        "alignment",
        "SpaceAlignment · Center",
        "Cross-axis alignment: Start, Center, End, Stretch or Baseline.",
        "交叉轴对齐：起点、居中、终点、拉伸或基线。",
    ),
    (
        "wrap, fill, fill_ratio",
        "bool / bool / f32 · false / false / 100",
        "Wrap contents, or expand items using a minimum width percentage.",
        "允许换行，或按最小宽度百分比填充。",
    ),
    (
        "spacer",
        "Fn() → IntoElement · —",
        "Render a separator between neighbors.",
        "在相邻元素之间渲染分隔内容。",
    ),
];
const MENU: &[Row] = &[
    (
        "el_menu(), Menu::new, id, state",
        "ElementId / &Entity<MenuState>",
        "Create a menu; optional external state for programmatic control.",
        "创建菜单；可传入外部状态作程序控制。",
    ),
    (
        "mode, collapse, ellipsis, ellipsis_icon",
        "MenuMode / bool / bool / Icon · Vertical / false / true / More",
        "Control orientation, collapsed sidebar and horizontal overflow.",
        "控制方向、侧栏折叠和横向菜单溢出。",
    ),
    (
        "unique_opened, menu_trigger, close_on_click_outside",
        "bool / MenuTrigger / bool · false / Hover / false",
        "Control submenu exclusivity, horizontal trigger, and outside-click dismissal.",
        "设置子菜单互斥、横向菜单触发方式和外点关闭。",
    ),
    (
        "border, background_color, text_color, active_color",
        "bool / Hsla · true / theme",
        "Override the menu divider and theme colors.",
        "覆盖菜单分隔线和主题颜色。",
    ),
    (
        "default_active, active_index, default_openeds",
        "SharedString / iterable · — / — / []",
        "Initial or controlled selected index, and initially open branches.",
        "设置初始或受控选中索引，以及初次展开的子菜单。",
    ),
    (
        "popper_offset, show_timeout, hide_timeout",
        "f32 / Duration · 6 px / 300 ms / 300 ms",
        "Popup gap and hover delays. SubMenu can override each.",
        "浮层间距和悬停延时；SubMenu 可局部覆盖。",
    ),
    (
        "popper_effect, popup_style",
        "MenuPopupTheme / Fn(Div) → Div · Dark / —",
        "Set popup theme or style; popup_style also exists on SubMenu.",
        "设置浮层主题或样式；SubMenu 也可设置 popup_style。",
    ),
    (
        "entry, entries",
        "MenuEntry · []",
        "Add typed items, submenus or groups to Menu/SubMenu.",
        "向 Menu/SubMenu 添加类型化菜单项、子菜单和分组。",
    ),
    (
        "el_menu_item, MenuItem::new, index",
        "index / label · required",
        "Create a leaf with a stable index; new accepts an explicit GPUI ID.",
        "创建带稳定索引的叶子节点；new 接收显式 GPUI ID。",
    ),
    (
        "el_sub_menu, title_slot, disabled, icon",
        "index / title, Fn, bool, Icon · false / —",
        "Create a branch; customize item or branch content, availability or leading icon.",
        "创建子菜单；自定义菜单项或子菜单内容、禁用状态或前置图标。",
    ),
    (
        "expand_icons, collapse_icons",
        "(Icon, Icon) · built-in",
        "SubMenu icons for closed/open states in expanded/collapsed mode.",
        "分别设置展开模式和折叠模式下子菜单的关闭/打开图标。",
    ),
    (
        "el_menu_item_group, item, items, title_slot",
        "title, MenuItem, Fn · []",
        "Group leaves under a title or custom title content.",
        "使用文字或自定义标题对菜单项分组。",
    ),
    (
        "style, item_height, item_radius, item_inset",
        "MenuStyle / f32 · platform preset",
        "Desktop presets: Element keeps the web 56 px rows; Mac, Windows and Kde use compact rows. Overrides control row height, highlight radius and inset.",
        "桌面预设：Element 保留 Web 的 56 px 行高；Mac、Windows 与 Kde 使用紧凑行高。可覆盖行高、高亮圆角与边缘留白。",
    ),
    (
        "hover_color, hover_text_color, popup_padding, font_size",
        "Hsla / Hsla / f32 / f32 · by preset",
        "Hover fill and text colors, the vertical padding inside popups, and the menu font size.",
        "悬停底色与文字颜色、浮层纵向内边距与菜单字号。",
    ),
    (
        "speed",
        "MotionSpeed · Fast",
        "Scales the collapse, popup fade, and chevron rotation. Menus default to desktop-fast 0.6×; `normal()` restores the Element Plus 1× timings, `slow()` is 1.6×, and `speed(MotionSpeed::Custom(x))` multiplies the normal duration.",
        "缩放展开、浮层淡入淡出与箭头旋转。菜单默认使用桌面快速度 0.6 倍；`normal()` 恢复 Element Plus 的 1 倍时长，`slow()` 为 1.6 倍，`speed(MotionSpeed::Custom(x))` 为自定义倍数。",
    ),
    (
        "MenuState::active_index, is_open, open, close, update_active_index",
        "Option<&str> / bool / index, Window",
        "Inspect or update menu state from your view.",
        "在应用视图中读取或更新菜单状态。",
    ),
];
const LOADING: &[Row] = &[
    (
        "el_loading(), Loading::new, id",
        "ElementId · optional",
        "Create a scoped mask; use a stable ID for multiple named instances.",
        "创建局部遮罩；多个命名实例使用稳定 ID。",
    ),
    (
        "active, fullscreen",
        "bool · false",
        "Show the mask. Mount at the window root for fullscreen coverage.",
        "控制遮罩显示；挂在窗口根部才覆盖全窗。",
    ),
    (
        "text, v_text, h_text",
        "SharedString · —",
        "Set text; v_text is below the indicator, h_text is to its right.",
        "设置提示文字；v_text 在指示器下方，h_text 在指示器右侧。",
    ),
    (
        "color",
        "Hsla · primary",
        "Override the spinner and text foreground color; custom indicators inherit unless they set their own.",
        "覆盖指示器和文字前景色；自定义指示器未单独设色时继承该颜色。",
    ),
    (
        "spinner",
        "LoadingSpinner · Circle",
        "Circle is the default mask arc; Spokes uses the official SVG; Dots uses 14 graduated dots.",
        "Circle 是默认圆弧；Spokes 使用官方 SVG；Dots 为 14 个大小渐变的圆点。",
    ),
    (
        "motion",
        "LoadingMotion · Uniform",
        "Uniform and LinearAcceleration take two seconds per turn; EaseIn takes one. Respects reduced motion.",
        "匀速和线性加速每圈两秒；EaseIn 每圈一秒。遵从减少动效设置。",
    ),
    (
        "mask_opacity, background",
        "f32 / Hsla · 0.9 light / 0.8 dark",
        "Theme mask alpha 0–1; explicit background wins. Alpha 0 still blocks the pointer.",
        "遮罩透明度为 0–1；显式背景优先；0 仍拦截指针。",
    ),
    (
        "loading_icon, indicator",
        "Icon / IntoElement · built-in",
        "Rotate an SVG or font glyph using motion, or supply an element with its own behavior.",
        "按所选动效旋转 SVG 或字体字形，或传入自行控制动效的元素。",
    ),
    (
        "child, children",
        "IntoElement · []",
        "Add the content to cover.",
        "添加被遮罩的内容。",
    ),
];
const RATE: &[Row] = &[
    (
        "el_rate(), Rate::new, id",
        "ElementId · call site",
        "Create a rate. Supply a stable sibling-unique ID when creating repeated rates at the same call site.",
        "创建评分。同一调用位置生成多个评分时，提供稳定且同级唯一的 ID。",
    ),
    (
        "value",
        "f32 · 0",
        "The controlled rating; halves are kept with allow_half.",
        "受控分值；allow_half 时保留半星。",
    ),
    (
        "max",
        "u32 · 5",
        "The highest rating; at least one star.",
        "最高分值；至少为一星。",
    ),
    (
        "size, large, small",
        "RateSize · Default (32 px)",
        "Large is 40 px, Small is 24 px; the star is 18 px, 14 px when small.",
        "Large 为 40 px，Small 为 24 px；星形为 18 px，Small 为 14 px。",
    ),
    (
        "allow_half, clearable",
        "bool · false",
        "Pick half stars, or reset the value to zero by re-picking it.",
        "允许半星，或再次选择当前分值时清零。",
    ),
    (
        "disabled",
        "bool · false",
        "Make the rating read-only; fractional values still display clipped.",
        "只读模式；小数分值仍按比例裁剪显示。",
    ),
    (
        "show_text, show_score",
        "bool · false",
        "Show the matching text or the score; show_score wins, and nothing shows at zero.",
        "显示对应文案或分数；show_score 优先，零分时不显示。",
    ),
    (
        "texts, score_template",
        "Iterator<SharedString> / SharedString · upstream English / {value}",
        "The texts per whole star, and the score template.",
        "每个整星对应的文案，以及分数模板。",
    ),
    (
        "low_threshold, high_threshold",
        "f32 · 2 / 4",
        "The score levels for colors and icons; the low threshold belongs to the low level.",
        "颜色与图标的分数级别；低阈值本身属于低级别。",
    ),
    (
        "colors",
        "[Hsla; 3] · $rate-fill-color",
        "One active color per score level, low to high.",
        "三个级别的激活颜色，由低到高。",
    ),
    (
        "void_color, disabled_void_color, text_color",
        "Hsla · $rate-void-color / $fill-color / $text-color-primary",
        "Colors of the unselected stars, the read-only unselected stars, and the text.",
        "未选中星形、只读未选中星形与文案的颜色。",
    ),
    (
        "icon, icons, void_icon, disabled_void_icon",
        "Icon · StarFilled / Star / StarFilled",
        "The active icons (one for every level, or one per level), the unselected icon, and the read-only unselected icon.",
        "激活图标（全部级别统一或逐级别）、未选中图标与只读未选中图标。",
    ),
    (
        "accessibility_label",
        "SharedString · rating",
        "The accessible name of the slider.",
        "滑块的无障碍名称。",
    ),
];
const INPUT: &[Row] = &[
    (
        "text_suggestions",
        "Fn(&str, Locale) -> Vec<SharedString> · none",
        "Optionally supply spelling or replacement suggestions for the edit menu. The host supplies the results; accepting one is undoable.",
        "可为编辑菜单提供拼写或文本替换建议。建议由宿主提供，接受替换后可撤销。",
    ),
    (
        "el_input(), Input::new, id",
        "ElementId · call site",
        "Create a field. Supply a stable sibling-unique ID when creating repeated fields at the same call site.",
        "创建输入框。同一调用位置生成多个输入框时，提供稳定且同级唯一的 ID。",
    ),
    (
        "value, placeholder, accessibility_label",
        "SharedString · empty / empty / unset",
        "The controlled value, empty-field placeholder, and an accessible name for fields labeled by the host.",
        "设置受控值、空值占位文本，以及供宿主在外部绘制标签时使用的无障碍名称。",
    ),
    (
        "size, large, small",
        "InputSize · Default (32 px)",
        "Large is 40 px, Small is 24 px; font size is 14 px, 12 px when small, and horizontal padding 16/12/8 px.",
        "Large 为 40 px，Small 为 24 px；字号为 14 px，Small 为 12 px，水平内边距 16/12/8 px。",
    ),
    (
        "radius, radius_off, radius_small, radius_large, round",
        "InputRadius · Default (8 px)",
        "Native corner profiles: Off 0 px, Small 4 px, Default 8 px, Large 12 px, and Round capsule ends.",
        "原生圆角配置：Off 0 px、Small 4 px、Default 8 px、Large 12 px，Round 为胶囊两端。",
    ),
    (
        "active_color, outline, text_color",
        "Rgba / bool · primary / false / theme",
        "Customize the focused border, optional 2 px focus ring, and normal text/caret color. Disabled text keeps its theme token.",
        "自定义激活边框、可选 2 px 焦点环，以及正常文字与插入符号颜色；禁用文字仍使用主题令牌。",
    ),
    (
        "disabled, readonly",
        "bool · false",
        "disabled blocks all editing; readonly still moves the caret and selection and copies.",
        "disabled 禁止一切编辑；readonly 仍可移动插入符号与选择并可复制。",
    ),
    (
        "autofocus",
        "bool · false",
        "Focus the field on its first render.",
        "首次渲染时聚焦字段。",
    ),
    (
        "clearable",
        "bool · false",
        "Adds a clear button at the right edge, shown on focus or by hovering it. A readonly field keeps the button so the host can clear a picker value.",
        "在右缘添加清空按钮，聚焦或悬停该按钮时显示。只读字段仍保留该按钮，供宿主清空选择值。",
    ),
    (
        "password, show_password",
        "bool · false",
        "password masks the value with bullets; show_password adds a reveal toggle.",
        "password 以圆点掩码显示；show_password 添加显示切换按钮。",
    ),
    (
        "maxlength, show_word_limit",
        "usize / bool · unset / false",
        "Stops typing past the limit and optionally shows a length / limit count that turns red when exceeded.",
        "超过限制后停止输入，可选显示 字数/上限 计数，超限后变红。",
    ),
    (
        "prefix, suffix",
        "IntoElement · none",
        "The leading and trailing slots, sized and colored like the field icons.",
        "前缀与后缀插槽，尺寸与颜色与字段图标一致。",
    ),
    (
        "textarea, rows, autosize, autosize_rows",
        "bool / usize / () / (usize, usize) · false / 2 / off",
        "Switch to a multi-line textarea with a visible row count, soft wrapping, internal scrolling, and caret auto-scroll. autosize grows/shrinks with the content; autosize_rows(min, max) clamps it (max 0 = unbounded).",
        "切换为多行文本域，可设置可见行数，支持软换行、内部滚动与插入符号自动滚动。autosize 随内容增减高度；autosize_rows(min, max) 限制行数（max 为 0 表示不限）。",
    ),
];
const INPUT_EVENTS: &[Row] = &[
    (
        "oninput",
        "SharedString, &mut Window, &mut App",
        "Every committed keystroke reports the value. IME preedit stays silent and reports once when the composition commits, like the web input event.",
        "每次提交的按键报告当前值。输入法组合期间不触发，组合提交后只报告一次，对应 Web 的 input 事件。",
    ),
    (
        "onchange",
        "SharedString, &mut Window, &mut App",
        "A blur or a clear reports the committed value, like the web change event; Enter does not commit.",
        "失焦或清空时报告提交值，对应 Web 的 change 事件；Enter 不提交。",
    ),
    (
        "onkeydown",
        "&KeyDownEvent, &mut Window, &mut App -> bool",
        "Intercepts editing keys before the field handles them; return true to consume the key, such as Enter-to-submit.",
        "在内置编辑逻辑前拦截按键；返回 true 表示已消费该按键，例如回车提交。",
    ),
    (
        "onfocus, onblur",
        "&mut Window, &mut App",
        "The field gained or lost focus.",
        "字段获得或失去焦点。",
    ),
    (
        "onmousedown",
        "&MouseDownEvent, &mut Window, &mut App -> bool",
        "Intercepts a press before the field takes focus; return true to consume it, such as arming a shortcut recorder.",
        "在字段获得焦点前拦截按下事件；返回 true 表示已消费，例如开始录制快捷键。",
    ),
    (
        "onclear",
        "SharedString, &mut Window, &mut App",
        "The clear button emptied the field.",
        "清空按钮清空了字段。",
    ),
    (
        "oncompositionstart",
        "&mut Window, &mut App",
        "An IME composition started.",
        "输入法组合开始。",
    ),
    (
        "oncompositionupdate",
        "SharedString, &mut Window, &mut App",
        "An IME preedit update reports the composing text; oninput remains silent.",
        "输入法组合更新报告组合文本；oninput 保持静默。",
    ),
    (
        "oncompositionend",
        "SharedString, &mut Window, &mut App",
        "An IME composition ended with its final text; oninput follows with the committed field value.",
        "输入法组合结束并报告最终文本；随后 oninput 报告提交后的字段值。",
    ),
];
const INPUT_NUMBER: &[Row] = &[
    (
        "el_input_number(), InputNumber::new, id",
        "ElementId · call site",
        "Create a numeric field. Supply a stable sibling-unique ID when creating repeated fields at the same call site.",
        "创建数字输入框。同一调用位置生成多个时，提供稳定且同级唯一的 ID。",
    ),
    (
        "value",
        "Option<f64> · None",
        "The controlled value. Non-finite values are treated as empty; the application moves the value in oninput or onchange.",
        "受控值。非有限值按空值处理；应用在 oninput 或 onchange 中移动该值。",
    ),
    (
        "min, max, step, step_strictly",
        "f64 / f64 / f64 / bool · safe integer range / 1 / false",
        "Clamp to the range and step by the increment. Strict mode rounds input to a step multiple. Invalid steps restore 1; an inverted range collapses to min.",
        "钳制到范围并按增量步进。严格模式将输入取整到步长倍数；非法步长恢复为 1，反向范围收敛到 min。",
    ),
    (
        "precision",
        "u32 · unset",
        "Round and display with fixed decimal precision, capped at 15 useful f64 digits.",
        "按固定小数位舍入与显示，最多使用 f64 的 15 位有效小数。",
    ),
    (
        "value_on_clear",
        "InputNumberValueOnClear · None",
        "Choose Min, Max, or a concrete value when the edit is cleared; None commits null.",
        "选择清空时提交 Min、Max 或具体值；None 提交空值。",
    ),
    (
        "size, large, small",
        "InputSize · Default",
        "Widths are 180/150/120 px and outer heights 40/32/24 px, matching Theme Chalk.",
        "宽度为 180/150/120 px，外高为 40/32/24 px，与 Theme Chalk 一致。",
    ),
    (
        "controls, controls_right",
        "bool · true / false",
        "Show side controls, or stack increase/decrease at the right edge. Hidden controls use 15 px horizontal padding.",
        "显示侧边控件，或在右缘上下排列增加/减少按钮；隐藏控件时水平内边距为 15 px。",
    ),
    (
        "align",
        "InputNumberAlign · Center",
        "Align the numeric text left, center, or right.",
        "将数字文字左对齐、居中或右对齐。",
    ),
    (
        "disabled, readonly",
        "bool · false",
        "disabled blocks editing and stepping; readonly keeps caret, selection, and copying but blocks value changes.",
        "disabled 禁止编辑与步进；readonly 保留插入符号、选择与复制，但禁止改值。",
    ),
    (
        "disabled_scientific",
        "bool · false",
        "Remove e/E from typed text so scientific notation cannot be entered.",
        "移除键入文本中的 e/E，阻止科学计数法输入。",
    ),
    (
        "placeholder, accessibility_label",
        "SharedString · empty / unset",
        "Set the empty-state hint and the field's accessible name.",
        "设置空态提示与字段的无障碍名称。",
    ),
    (
        "prefix, suffix",
        "IntoElement · none",
        "Add leading and trailing content inside the field.",
        "在字段内部添加前置与后置内容。",
    ),
    (
        "decrease_icon, increase_icon",
        "Icon · Element Plus arrows or minus/plus",
        "Replace the control icons; they inherit the control color and size.",
        "替换控件图标；图标继承控件颜色与尺寸。",
    ),
    (
        "formatter, parser",
        "Fn(f64) -> String / Fn(&str) -> String · none",
        "Format committed values and extract numeric text from an edit. Draft text remains unformatted.",
        "格式化提交值并从编辑文本提取数字；草稿文本保持未格式化。",
    ),
    (
        "form_field",
        "FormHandle / prop / FormValidateTrigger · unbound",
        "Bind numeric changes, stepping, and blur to a form field; existing input/change/blur handlers still run.",
        "把输入、步进与失焦绑定到表单字段；已有的 input/change/blur 处理器仍会执行。",
    ),
];
const INPUT_NUMBER_EVENTS: &[Row] = &[
    (
        "oninput",
        "Option<f64>, &mut Window, &mut App",
        "Every parsed keystroke, control press, or keyboard step reports the value; invalid text reports None.",
        "每次解析后的按键、控件按下或键盘步进报告值；非法文本报告 None。",
    ),
    (
        "onchange",
        "Option<f64>, Option<f64>, &mut Window, &mut App",
        "A verified value changed on blur or by stepping; arguments are current and previous values.",
        "失焦或步进后，已验证的值发生变化；参数为当前值与先前值。",
    ),
    (
        "onfocus, onblur",
        "&mut Window, &mut App",
        "The inner text field gained or lost focus.",
        "内部文本字段获得或失去焦点。",
    ),
];
const CAPSULE: &[Row] = &[
    (
        "el_capsule_segments(), CapsuleSegments::new, id",
        "ElementId · call site",
        "Create a connected single-selection capsule with a stable sibling-unique ID.",
        "创建连通单选胶囊；同一调用位置生成多个时提供稳定且同级唯一的 ID。",
    ),
    (
        "options",
        "IntoIterator<CapsuleOption> · empty",
        "Set value/label pairs. Values should be unique because they also key the rendered options.",
        "设置值/标签对。值同时用作渲染选项的键，应保持唯一。",
    ),
    (
        "selected, clear_selection",
        "SharedString / — · none",
        "Control the selected value, or clear it. Unknown values select nothing.",
        "控制选中值，或清空选择。未知值不选中任何选项。",
    ),
    (
        "height, font_size",
        "f32 · 30 / follows height",
        "Set the shared option height and label size. The default label size follows height, clamped to 10–13 px.",
        "设置选项共用高度与标签字号。默认字号随高度变化，并钳制在 10–13 px。",
    ),
    (
        "width",
        "CapsuleWidth · Auto",
        "Stretch the track to the parent's width with Fill, or hug the options with the default Auto.",
        "用 Fill 将轨道拉伸到父元素宽度；默认 Auto 则按选项总宽度收缩。",
    ),
    (
        "active_color",
        "Hsla · primary",
        "Override the selected segment color.",
        "覆盖选中段的颜色。",
    ),
    (
        "track_color, border_color, text_color",
        "Hsla · theme fill / border / text",
        "Override the capsule well, its hairline, and the unselected label color for host palettes.",
        "为宿主配色覆盖胶囊底色、描边与未选中标签颜色。",
    ),
    (
        "disabled",
        "bool · false",
        "Block pointer and keyboard activation and remove options from the Tab order. A selected option keeps a muted 65% primary fill.",
        "阻止指针与键盘激活，并将选项移出 Tab 顺序。选中项保留 65% 主色填充。",
    ),
    (
        "accessibility_label",
        "SharedString · unset",
        "Name the capsule group for assistive technology; each option uses its label as its accessible name.",
        "为胶囊组提供无障碍名称；每个选项使用自身标签作为无障碍名称。",
    ),
];
const CAPSULE_EVENTS: &[Row] = &[(
    "onselect",
    "SharedString, &mut Window, &mut App",
    "Pointer or Enter/Space activation reports the option value, including an already selected option.",
    "指针或 Enter/Space 激活报告选项值；重复激活已选项也会报告。",
)];
const SELECT: &[Row] = &[
    (
        "el_select(), Select::new, id",
        "ElementId · call site",
        "Create a 100%-width select field with a stable sibling-unique ID.",
        "创建宽度为 100% 的选择器；同一调用位置生成多个时提供稳定且同级唯一的 ID。",
    ),
    (
        "value, selected, values",
        "Option<SharedString> / SharedString / Vec<SharedString> · none",
        "Control a single value or the multiple-selection vector. The application moves it in onchange.",
        "控制单选值或多选向量；应用在 onchange 中移动该值。",
    ),
    (
        "options",
        "IntoIterator<SelectOption> · empty",
        "Set value/label pairs; individual options may be disabled.",
        "设置值/标签对；单个选项可禁用。",
    ),
    (
        "option_groups",
        "IntoIterator<SelectOptionGroup> · empty",
        "Add labeled groups; grouped options participate in filtering, keyboard navigation, and selection.",
        "添加带标签的选项分组；分组选项参与过滤、键盘导航与选择。",
    ),
    (
        "active_color",
        "Hsla · primary",
        "Override the selected option text and check color.",
        "覆盖选中项文字与勾选颜色。",
    ),
    (
        "show_checkmark",
        "bool · defaults to multiple",
        "Show or hide the checkmark on the right of selected options, including in single-select mode.",
        "显示或隐藏选中项右侧的勾号；单选模式也可开启。",
    ),
    (
        "allow_create, default_first_option",
        "bool · false / false",
        "Create a new option from a non-empty filter query and optionally highlight the first match immediately.",
        "从非空过滤关键词创建新选项，并可立即高亮第一个匹配项。",
    ),
    (
        "multiple, multiple_limit",
        "bool / usize · false / 0",
        "Enable multiple selection and optionally cap it; zero means unlimited.",
        "启用多选并可限制数量；0 表示不限。",
    ),
    (
        "size, large, small",
        "InputSize · Default",
        "Use the Input field's 40/32/24 px heights and 14/14/12 px type sizes.",
        "使用 Input 字段的 40/32/24 px 外高与 14/14/12 px 字号。",
    ),
    (
        "filterable, filter_method, remote, debounce",
        "bool / Fn / bool / Duration · false / none / false / 0",
        "Enable native text filtering, caller-driven filtering, or remote option updates; debounce delays filter_method so stale requests are cancelled.",
        "启用原生文本过滤、调用方驱动过滤或远程选项更新；debounce 延迟 filter_method 并取消过期请求。",
    ),
    (
        "option_render",
        "Fn(&SelectOption) → AnyElement",
        "Replace the option label with custom content while keeping the option's semantics.",
        "用自定义内容替换选项标签，同时保留选项语义。",
    ),
    (
        "clearable, value_on_clear",
        "bool / Option<SharedString> · false / None",
        "Show a clear control on focus or hover and choose the single-select clear value.",
        "聚焦或悬停时显示清空控件，并选择单选清空值。",
    ),
    (
        "reserve_keyword",
        "bool · true",
        "Keep the filter query after a multiple selection, or clear it.",
        "多选后保留过滤关键词，或将其清空。",
    ),
    (
        "disabled, loading",
        "bool · false",
        "Disable all interaction, or show the localized loading row and spinner.",
        "禁用全部交互，或显示本地化加载行与旋转图标。",
    ),
    (
        "placeholder, accessibility_label",
        "SharedString · locale / unset",
        "Set the empty-state hint and accessible field name.",
        "设置空态提示与字段无障碍名称。",
    ),
    (
        "prefix, suffix, header, footer",
        "IntoElement · none",
        "Add field adornments and dropdown header/footer content.",
        "添加字段前后缀与下拉列表页眉/页脚。",
    ),
    (
        "max_height",
        "f32 · unset",
        "Cap the dropdown height in logical pixels and scroll overflowing options; unset uses the window height, and configured values are clamped to the window viewport.",
        "限制下拉列表最大高度（逻辑像素），超出时滚动选项；不设置时使用窗口高度，设置值同样受窗口可视区限制。",
    ),
    (
        "loading_text, no_data_text, no_match_text",
        "SharedString · locale",
        "Override the built-in loading, empty, and no-match messages.",
        "覆盖内置加载、空数据与无匹配文案。",
    ),
];
const SELECT_EVENTS: &[Row] = &[
    (
        "onchange",
        "SelectValue, &mut Window, &mut App",
        "A single option, multiple toggle, removal, or clear changed the controlled value.",
        "单选、多选切换、移除或清空导致受控值变化。",
    ),
    (
        "onvisiblechange",
        "bool, &mut Window, &mut App",
        "The dropdown opened or closed.",
        "下拉列表打开或关闭。",
    ),
    (
        "onremove",
        "SharedString, &mut Window, &mut App",
        "A multiple-selection value was removed.",
        "多选值被移除。",
    ),
    (
        "onclear",
        "&mut Window, &mut App",
        "The clear control was activated.",
        "清空控件被激活。",
    ),
    (
        "onfocus, onblur",
        "&mut Window, &mut App",
        "The inner text field gained or lost focus.",
        "内部文本字段获得或失去焦点。",
    ),
];
const AUTO_COMPLETE: &[Row] = &[
    (
        "el_auto_complete(), AutoComplete::new, id",
        "ElementId · call site",
        "Create an autocomplete input with a stable sibling-unique ID.",
        "创建自动补全输入框；同一调用位置生成多个时提供稳定且同级唯一的 ID。",
    ),
    (
        "value, options",
        "SharedString / IntoIterator<AutoCompleteOption> · empty",
        "Control the input text and suggestion list.",
        "控制输入文本与建议列表。",
    ),
    (
        "fetch_method",
        "Fn(&str, &mut Window, &mut App) · none",
        "Fetch caller-driven suggestions on input or focus; supplied options are shown without local filtering.",
        "输入或聚焦时获取调用方建议；提供的选项不经过本地过滤。",
    ),
    (
        "fetch_debounce",
        "Duration · 0",
        "Delay fetch_method so remote suggestions fire after a pause; a newer input cancels the pending call.",
        "延迟 fetch_method，使远程建议在暂停后触发；新的输入会取消待发请求。",
    ),
    (
        "option_render",
        "Fn(&AutoCompleteOption) → AnyElement",
        "Replace each suggestion label with custom content.",
        "用自定义内容替换每条建议的标签。",
    ),
    (
        "trigger_on_focus, highlight_first",
        "bool · true / false",
        "Open suggestions on focus and optionally highlight the first item.",
        "聚焦时打开建议，并可默认高亮第一项。",
    ),
    (
        "select_when_unmatched, loop_navigation",
        "bool · false / true",
        "Allow Enter to select raw unmatched text and control keyboard wrapping.",
        "允许 Enter 选择未匹配的原始文本，并控制键盘循环导航。",
    ),
    (
        "clearable, disabled, loading",
        "bool · false",
        "Show the Input clear control, block interaction, or show the loading row.",
        "显示 Input 清空控件、阻止交互，或显示加载行。",
    ),
    (
        "size, large, small",
        "InputSize · Default",
        "Use the Input field's 40/32/24 px heights and 14/14/12 px type sizes.",
        "使用 Input 字段的 40/32/24 px 外高与 14/14/12 px 字号。",
    ),
    (
        "placeholder, accessibility_label",
        "SharedString · empty / unset",
        "Set the empty-state hint and accessible field name.",
        "设置空态提示与字段无障碍名称。",
    ),
    (
        "prefix, suffix, header, footer",
        "IntoElement · none",
        "Add field adornments and suggestion header/footer content.",
        "添加字段前后缀与建议列表页眉/页脚。",
    ),
    (
        "loading_text",
        "SharedString · locale",
        "Override the built-in loading message.",
        "覆盖内置加载文案。",
    ),
];
const AUTO_COMPLETE_EVENTS: &[Row] = &[
    (
        "oninput",
        "SharedString, &mut Window, &mut App",
        "Every edit or accepted suggestion reports the input text.",
        "每次编辑或接受建议报告输入文本。",
    ),
    (
        "onchange",
        "SharedString, &mut Window, &mut App",
        "The Input commits a changed value on blur or clear.",
        "Input 在失焦或清空时报告提交值。",
    ),
    (
        "onselect",
        "AutoCompleteOption, &mut Window, &mut App",
        "A suggestion was accepted by pointer or keyboard.",
        "指针或键盘接受了建议。",
    ),
    (
        "onclear",
        "&mut Window, &mut App",
        "The Input clear control emptied the value.",
        "Input 清空控件清空了值。",
    ),
    (
        "onvisiblechange",
        "bool, &mut Window, &mut App",
        "The suggestion popup opened or closed.",
        "建议列表打开或关闭。",
    ),
    (
        "onfocus, onblur",
        "&mut Window, &mut App",
        "The inner text field gained or lost focus.",
        "内部文本字段获得或失去焦点。",
    ),
];
const COLOR_PICKER: &[Row] = &[
    (
        "color_source",
        "ColorPickerSource / async provider · none",
        "Show optional host actions for a system color panel or eyedropper. A panel acceptance commits; a sample only updates the draft.",
        "可选接入宿主的系统色板或吸管。色板确认直接提交；吸管取色仅更新草稿。",
    ),
    (
        "el_color_picker(), ColorPicker::new, id",
        "ElementId · call site",
        "Create a square color swatch with a stable sibling-unique ID.",
        "创建方形颜色色块；同一调用位置生成多个时提供稳定且同级唯一的 ID。",
    ),
    (
        "value",
        "Option<SharedString> · None",
        "Control the committed color string; invalid strings fall back to primary.",
        "控制提交的颜色字符串；非法字符串回退到主色。",
    ),
    (
        "format",
        "ColorFormat · Hex",
        "Choose Hex, Rgb, or Rgba output.",
        "选择 Hex、Rgb 或 Rgba 输出。",
    ),
    (
        "show_alpha",
        "bool · false",
        "Show the alpha slider, checkerboard, and alpha in Hex output.",
        "显示 Alpha 滑块、棋盘格，并在 Hex 输出中包含 Alpha。",
    ),
    (
        "size, large, small",
        "InputSize · Default",
        "Use 40/32/24 px square swatches.",
        "使用 40/32/24 px 方形色块。",
    ),
    (
        "disabled, clearable",
        "bool · false / true",
        "Block interaction and optionally show the panel's clear action.",
        "阻止交互，并可显示面板中的清空操作。",
    ),
    (
        "predefine",
        "IntoIterator<SharedString> · empty",
        "Set the preset color swatches; invalid entries are skipped.",
        "设置预设颜色色块；非法条目被跳过。",
    ),
    (
        "panel text input",
        "Input · current formatted color",
        "Edit Hex/RGB/RGBA text directly; valid input updates the draft color and active-change event.",
        "直接编辑 Hex/RGB/RGBA 文本；合法输入更新草稿颜色与 active-change 事件。",
    ),
    (
        "accessibility_label",
        "SharedString · locale",
        "Name the trigger for assistive technology.",
        "为触发器提供无障碍名称。",
    ),
];
const COLOR_PICKER_EVENTS: &[Row] = &[
    (
        "onchange",
        "Option<SharedString>, &mut Window, &mut App",
        "Confirm commits the draft color; clear commits None.",
        "确认提交草稿颜色；清空提交 None。",
    ),
    (
        "onactivechange",
        "Option<SharedString>, &mut Window, &mut App",
        "A panel drag or preset changes the draft color.",
        "面板拖动或预设改变草稿颜色。",
    ),
    (
        "onclear",
        "&mut Window, &mut App",
        "The panel's clear action was activated.",
        "面板中的清空操作被激活。",
    ),
    (
        "onfocus, onblur",
        "&mut Window, &mut App",
        "The trigger gained or lost focus.",
        "触发器获得或失去焦点。",
    ),
];
const TIME_PICKER: &[Row] = &[
    (
        "el_time_picker(), TimePicker::new, id",
        "ElementId · call site",
        "Create a time picker with a stable sibling-unique ID; enable range mode with range(true) or value_range.",
        "创建时间选择器；同一调用位置生成多个时提供稳定且同级唯一的 ID，可用 range(true) 或 value_range 启用范围模式。",
    ),
    (
        "value",
        "Option<SharedString> · None",
        "Control the bound time string; invalid strings display as empty.",
        "控制绑定时间字符串；非法字符串显示为空。",
    ),
    (
        "format",
        "TimeFormat · HourMinute",
        "Choose HH:mm or HH:mm:ss input, display, and output.",
        "选择 HH:mm 或 HH:mm:ss 输入、显示与输出。",
    ),
    (
        "range, value_range",
        "bool / (Option<SharedString>, Option<SharedString>) · false",
        "Enable a start/end range. The input shows `start - end`; the panel has two linked spinners and rejects inverted confirmation.",
        "启用开始/结束范围。输入显示 `开始 - 结束`，面板含两组联动时间列，并拒绝倒置范围确认。",
    ),
    (
        "size, large, small",
        "InputSize · Default",
        "Use the Input field's 40/32/24 px heights.",
        "使用 Input 字段的 40/32/24 px 外高。",
    ),
    (
        "active_color",
        "Hsla · primary",
        "Override the selected hour/minute/second color.",
        "覆盖选中小时/分钟/秒的颜色。",
    ),
    (
        "disabled, readonly, editable",
        "bool · false / false / true",
        "Disable all interaction, allow read-only selection, or disable text editing while keeping the panel.",
        "禁用全部交互、允许只读选择，或禁用文本编辑但保留面板。",
    ),
    (
        "disabled_hours, disabled_minutes, disabled_seconds",
        "Fn(u32) -> bool · none",
        "Disable individual time cells; keyboard stepping skips disabled values.",
        "禁用单个时间单元格；键盘步进会跳过禁用值。",
    ),
    (
        "clearable",
        "bool · true",
        "Show the Input clear control.",
        "显示 Input 清空控件。",
    ),
    (
        "placeholder, accessibility_label",
        "SharedString · locale / unset",
        "Set the empty-state hint and accessible field name.",
        "设置空态提示与字段无障碍名称。",
    ),
    (
        "prefix_icon",
        "Icon · Clock",
        "Replace the leading clock icon.",
        "替换前置时钟图标。",
    ),
];
const TIME_PICKER_EVENTS: &[Row] = &[
    (
        "onchange",
        "Option<SharedString>, &mut Window, &mut App",
        "A column, keyboard step, blur, clear, or confirm changes the time.",
        "列选择、键盘步进、失焦、清空或确认改变时间。",
    ),
    (
        "onrangechange",
        "Option<SharedString>, Option<SharedString>, &mut Window, &mut App",
        "A confirmed, edited, or cleared time range changes.",
        "确认、编辑或清空时间范围时触发。",
    ),
    (
        "onvisiblechange",
        "bool, &mut Window, &mut App",
        "The time panel opened or closed.",
        "时间面板打开或关闭。",
    ),
    (
        "onclear",
        "&mut Window, &mut App",
        "The Input clear control emptied the time.",
        "Input 清空控件清空了时间。",
    ),
    (
        "onfocus, onblur",
        "&mut Window, &mut App",
        "The inner text field gained or lost focus.",
        "内部文本字段获得或失去焦点。",
    ),
];
const DATE_PICKER: &[Row] = &[
    (
        "el_date_picker(), DatePicker::new, id",
        "ElementId · call site",
        "Create a date picker with a stable sibling-unique ID.",
        "创建日期选择器；同一调用位置生成多个时提供稳定且同级唯一的 ID。",
    ),
    (
        "picker_type",
        "DatePickerType · Date",
        "Choose date, date-time, date range, month, month range, year, year range, quarter, quarter range, week, or multiple dates/months/years/quarters.",
        "选择日期、日期时间、日期范围、月、月范围、年、年范围、季度、季度范围、周，或多选日期/月/年/季度。",
    ),
    (
        "DatePickerType::DateTime",
        "bottom-bar time picker",
        "Date panel plus a time picker at the bottom-left. Time precision and the displayed/bound format are configurable; the default is `YYYY-MM-DD HH:mm:ss`.",
        "日期面板左下带时间选择器；时间精度与显示/绑定格式可配置，默认 `YYYY-MM-DD HH:mm:ss`。",
    ),
    (
        "active_color",
        "Hsla · primary",
        "Override the selected day/period, today marker, header hover, and range fill accent.",
        "覆盖选中日期/周期、今天标记、头部悬停与范围填充强调色。",
    ),
    (
        "value, value_range, values",
        "Option<SharedString> / tuple / Vec · empty",
        "Control a single value, a two-ended range, or multiple values. Strings use the picker's ISO-style default unless value_format is set; datetime values default to YYYY-MM-DD HH:mm:ss.",
        "控制单值、两端范围或多选值。未设置 value_format 时使用各组件的 ISO 风格默认值；日期时间默认 YYYY-MM-DD HH:mm:ss。",
    ),
    (
        "size, large, small",
        "InputSize · Default",
        "Use the Input field's 40/32/24 px heights.",
        "使用 Input 字段的 40/32/24 px 外高。",
    ),
    (
        "active_color",
        "Hsla · primary",
        "Override the selected hour/minute/second color.",
        "覆盖选中小时/分钟/秒的颜色。",
    ),
    (
        "disabled, readonly, editable",
        "bool · false / false / true",
        "Disable all interaction, allow read-only selection, or disable text editing while keeping the calendar.",
        "禁用全部交互、允许只读选择，或禁用文本编辑但保留日历。",
    ),
    (
        "clearable",
        "bool · true",
        "Show the Input clear control.",
        "显示 Input 清空控件。",
    ),
    (
        "placeholder, start_placeholder, end_placeholder, range_separator",
        "SharedString · locale / locale / locale / -",
        "Set single/range hints and the range separator.",
        "设置单选/范围提示与范围分隔符。",
    ),
    (
        "accessibility_label, prefix_icon",
        "SharedString / Icon · unset / Calendar",
        "Set the accessible field name and leading icon.",
        "设置字段无障碍名称与前置图标。",
    ),
    (
        "format, value_format",
        "String · picker default / ISO",
        "Format displayed and bound strings with YYYY, YY, MM, DD, MMM, Q, WW, HH, mm, and ss tokens. DateTime accepts a combined date and time pattern.",
        "使用 YYYY、YY、MM、DD、MMM、Q、WW、HH、mm、ss 标记格式化显示值与绑定值；日期时间可传入日期与时间组合模式。",
    ),
    (
        "time_format",
        "TimeFormat · inferred",
        "Set datetime time precision to HH:mm or HH:mm:ss. It is inferred from HH/mm/ss tokens in format when omitted; an explicit call wins.",
        "将日期时间精度设为 HH:mm 或 HH:mm:ss；未设置时根据 format 中的 HH/mm/ss 推断，显式调用优先。",
    ),
    (
        "shortcut, shortcuts",
        "DatePickerShortcut · none",
        "Add keyboard-focusable quick dates or ranges to the panel sidebar; range shortcuts use the start date in single pickers.",
        "在面板侧栏添加快捷日期或范围，支持键盘焦点；范围快捷项在单选模式下取开始日期。",
    ),
    (
        "default_value",
        "SharedString · unset",
        "Set the calendar's initial date when no controlled value exists.",
        "没有受控值时设置日历初始日期。",
    ),
    (
        "unlink_panels, single_panel",
        "bool · false / false",
        "Unlink range panels or show only the left panel.",
        "取消范围面板联动，或仅显示左侧面板。",
    ),
    (
        "disabled_date",
        "Fn(NaiveDate) -> bool · unset",
        "Disable individual days; month/year/quarter cells disable when their whole unit is disabled.",
        "禁用单个日期；整个月/年/季度均禁用时对应单元格也禁用。",
    ),
    (
        "show_now, show_confirm, show_week_number",
        "bool · true / false / false",
        "Show the Now action, optional confirm action, and ISO week-number column.",
        "显示“现在”操作、可选确认操作与 ISO 周数列。",
    ),
];
const DATE_PICKER_EVENTS: &[Row] = &[
    (
        "onchange",
        "Option<SharedString>, &mut Window, &mut App",
        "A single date, keyboard move, blur, clear, or confirm changes the value.",
        "单选日期、键盘移动、失焦、清空或确认改变值。",
    ),
    (
        "onrangechange",
        "Option<SharedString>, Option<SharedString>, &mut Window, &mut App",
        "A range is completed, edited, or cleared.",
        "范围完成、编辑或清空时触发。",
    ),
    (
        "onmultiplechange",
        "Vec<SharedString>, &mut Window, &mut App",
        "A multiple-date/month/year/quarter selection changes.",
        "多选日期/月/年/季度选择变化时触发。",
    ),
    (
        "onvisiblechange",
        "bool, &mut Window, &mut App",
        "The calendar panel opened or closed.",
        "日历面板打开或关闭。",
    ),
    (
        "onclear",
        "&mut Window, &mut App",
        "The Input clear control emptied the value.",
        "Input 清空控件清空值时触发。",
    ),
    (
        "onfocus, onblur",
        "&mut Window, &mut App",
        "The inner text field gained or lost focus.",
        "内部文本字段获得或失去焦点。",
    ),
];
const CASCADER: &[Row] = &[
    (
        "el_cascader(), Cascader::new, id",
        "ElementId · call site",
        "Create a hierarchical selector with a stable sibling-unique ID.",
        "创建层级选择器；同一调用位置生成多个时提供稳定且同级唯一的 ID。",
    ),
    (
        "selection",
        "CascaderSelection · Single(empty)",
        "Control one value path or multiple leaf/parent paths.",
        "控制单个值路径或多个叶节点/父节点路径。",
    ),
    (
        "options",
        "IntoIterator<CascaderOption> · empty",
        "Set nested value/label nodes; individual nodes may be disabled.",
        "设置嵌套值/标签节点；单个节点可禁用。",
    ),
    (
        "lazy, onload",
        "bool / Fn(Vec<SharedString>, &mut Window, &mut App) · false",
        "Load children on demand for non-leaf empty nodes and report the node path to the host.",
        "对非叶空节点按需加载子项，并把节点路径上报宿主。",
    ),
    (
        "CascaderOption::leaf",
        "bool · false",
        "Marks an empty node as a true leaf so a lazy cascader does not request children.",
        "将空节点标记为真正叶节点，避免懒加载为其请求子项。",
    ),
    (
        "multiple, filterable, check_strictly, filter_method",
        "bool / bool / bool / Fn · false",
        "Enable multiple selection, path filtering, direct parent selection, or custom node filtering.",
        "启用多选、路径过滤、直接父节点选择或自定义节点过滤。",
    ),
    (
        "show_all_levels, separator",
        "bool / SharedString · true / \" / \"",
        "Display the full path or only its last label, with a custom separator.",
        "显示完整路径或仅最后一级标签，并可自定义分隔符。",
    ),
    (
        "size, large, small",
        "InputSize · Default",
        "Use the Input field's 40/32/24 px heights.",
        "使用 Input 字段的 40/32/24 px 外高。",
    ),
    (
        "disabled, clearable",
        "bool · false",
        "Disable interaction and optionally show the Input clear control.",
        "禁用交互，并可显示 Input 清空控件。",
    ),
    (
        "placeholder, accessibility_label",
        "SharedString · locale / unset",
        "Set the empty-state hint and accessible field name.",
        "设置空态提示与字段无障碍名称。",
    ),
    (
        "header, footer",
        "IntoElement · none",
        "Add content above and below the cascader columns.",
        "在级联列上方与下方添加内容。",
    ),
    (
        "max_height",
        "f32 · unset",
        "Cap the column and filter-result height in logical pixels and scroll overflow internally; unset uses the window height and configured values are clamped to the viewport.",
        "限制级联列与过滤结果最大高度（逻辑像素），超出时内部滚动；不设置时使用窗口高度，设置值同样受窗口可视区限制。",
    ),
];
const CASCADER_EVENTS: &[Row] = &[
    (
        "onchange",
        "CascaderSelection, &mut Window, &mut App",
        "A leaf path, multiple toggle, or clear changes the selection.",
        "叶节点路径、多选切换或清空改变选择。",
    ),
    (
        "onvisiblechange",
        "bool, &mut Window, &mut App",
        "The cascader panel opened or closed.",
        "级联面板打开或关闭。",
    ),
    (
        "onclear",
        "&mut Window, &mut App",
        "The Input clear control emptied the selection.",
        "Input 清空控件清空了选择。",
    ),
    (
        "onfocus, onblur",
        "&mut Window, &mut App",
        "The inner text field gained or lost focus.",
        "内部文本字段获得或失去焦点。",
    ),
];
const TREE_SELECT: &[Row] = &[
    (
        "el_tree_select(), TreeSelect::new, id",
        "ElementId · call site",
        "Create a tree selector with a stable sibling-unique ID.",
        "创建树选择器；同一调用位置生成多个时提供稳定且同级唯一的 ID。",
    ),
    (
        "value",
        "TreeSelectValue · Single(None)",
        "Control one node key or multiple node keys.",
        "控制单个节点键或多个节点键。",
    ),
    (
        "options",
        "IntoIterator<CascaderOption> · empty",
        "Set the static tree; node values, labels, children, and disabled flags are reused from CascaderOption.",
        "设置静态树；复用 CascaderOption 的节点值、标签、子节点与禁用标记。",
    ),
    (
        "lazy, onload",
        "bool / Fn(Vec<SharedString>, &mut Window, &mut App) · false",
        "Load children on demand for non-leaf empty nodes and report the node path.",
        "对非叶空节点按需加载子项，并上报节点路径。",
    ),
    (
        "multiple, check_strictly",
        "bool · false",
        "Enable multiple values and allow parent nodes to be selected directly.",
        "启用多选，并允许直接选择父节点。",
    ),
    (
        "filterable",
        "bool · false",
        "Filter visible nodes by label while typing.",
        "键入时按标签过滤可见节点。",
    ),
    (
        "size, large, small",
        "InputSize · Default",
        "Use the Input field's 40/32/24 px heights.",
        "使用 Input 字段的 40/32/24 px 外高。",
    ),
    (
        "disabled, clearable",
        "bool · false",
        "Disable interaction and optionally show the Input clear control.",
        "禁用交互，并可显示 Input 清空控件。",
    ),
    (
        "placeholder, accessibility_label",
        "SharedString · locale / unset",
        "Set the empty-state hint and accessible field name.",
        "设置空态提示与字段无障碍名称。",
    ),
    (
        "max_height",
        "f32 · unset",
        "Cap the popup height in logical pixels and scroll overflow internally; unset uses the window height and configured values are clamped to the viewport.",
        "限制弹出面板最大高度（逻辑像素），超出时内部滚动；不设置时使用窗口高度，设置值同样受窗口可视区限制。",
    ),
];
const TREE_SELECT_EVENTS: &[Row] = &[
    (
        "onchange",
        "TreeSelectValue, &mut Window, &mut App",
        "A node, multiple toggle, or clear changes the value.",
        "节点选择、多选切换或清空改变值。",
    ),
    (
        "onvisiblechange",
        "bool, &mut Window, &mut App",
        "The tree panel opened or closed.",
        "树面板打开或关闭。",
    ),
    (
        "onclear",
        "&mut Window, &mut App",
        "The Input clear control emptied the value.",
        "Input 清空控件清空了值。",
    ),
    (
        "onfocus, onblur",
        "&mut Window, &mut App",
        "The inner text field gained or lost focus.",
        "内部文本字段获得或失去焦点。",
    ),
];
const TRANSFER: &[Row] = &[
    (
        "el_transfer(), Transfer::new, id",
        "ElementId · call site",
        "Create a two-list transfer control with a stable sibling-unique ID.",
        "创建双列表穿梭控件；同一调用位置生成多个时提供稳定且同级唯一的 ID。",
    ),
    (
        "data",
        "IntoIterator<TransferItem> · empty",
        "Set static key/label items; individual items may be disabled.",
        "设置静态键/标签项目；单个项目可禁用。",
    ),
    (
        "value",
        "IntoIterator<SharedString> · empty",
        "Control the target-list keys.",
        "控制目标列表键。",
    ),
    (
        "filterable, filter_placeholder, filter_method",
        "bool / SharedString / Fn · false / locale / label match",
        "Filter each list by label or a caller-provided predicate.",
        "按标签或调用方提供的谓词过滤各列表。",
    ),
    (
        "item_render",
        "Fn(&TransferItem) → AnyElement",
        "Replace each panel row label with custom content.",
        "用自定义内容替换各面板行的标签。",
    ),
    (
        "target_order",
        "TransferTargetOrder · Original",
        "Keep source order, push new targets, or unshift them.",
        "保持源顺序、追加新目标或前插新目标。",
    ),
    (
        "titles, button_texts",
        "[SharedString; 2] · locale",
        "Customize left/right titles and move-button labels.",
        "自定义左右标题与移动按钮标签。",
    ),
    (
        "left_footer, right_footer, left_empty, right_empty",
        "IntoElement · none",
        "Customize each panel's footer and empty state.",
        "自定义各面板页脚与空态内容。",
    ),
];
const TRANSFER_EVENTS: &[Row] = &[
    (
        "onchange",
        "Vec<SharedString>, TransferDirection, Vec<SharedString>, &mut Window, &mut App",
        "A batch move updates the target keys and reports direction/moved keys.",
        "批量移动更新目标键并报告方向与被移动键。",
    ),
    (
        "onleftcheckchange, onrightcheckchange",
        "Vec<SharedString>, &mut Window, &mut App",
        "Item or select-all checks change in either list.",
        "任一列表的项目或全选勾选状态改变。",
    ),
];
const TREE: &[Row] = &[
    (
        "el_tree(), Tree::new, id, nodes",
        "ElementId / impl IntoIterator<Item = TreeNode> · call site",
        "Build a tree from the shared CascaderOption/TreeNode data model.",
        "使用共享的 CascaderOption/TreeNode 数据模型构建树。",
    ),
    (
        "selected, default_expanded, multiple, disabled, height",
        "iterable / bool / f32 · empty / empty / false / false / 320",
        "Control selection, initial expansion, multiple mode, disabled state, and the visible scroll height.",
        "控制选中、初始展开、多选、禁用状态与可见滚动高度。",
    ),
    (
        "show_checkbox, filterable, filter, default_filter",
        "bool / String · false / empty",
        "Enable cascading checkboxes and node filtering with controlled or initial query.",
        "启用级联勾选与节点筛选，并支持受控或初始查询。",
    ),
    (
        "show_lines",
        "bool · false",
        "Draw dashed directory-style connectors between visible levels without changing indentation or selection.",
        "绘制文件目录式的虚线层级连线，不改变缩进或选择行为。",
    ),
    (
        "show_expand_icon",
        "bool · true",
        "Hide the 16px triangle column; clicking a branch row or pressing Enter/Space then expands or collapses it while the row still selects. Leaves only select, and checkboxes stay independent.",
        "隐藏 16px 的三角列；此时点击分支行或按 Enter/Space 会展开/收起，同时保留行选择。叶子只选中，复选框仍独立。",
    ),
    (
        "filter_method, lazy, load",
        "Fn(&TreeNode, &str) → bool / bool / Fn(&TreeNode, &mut Window, &mut App) → Vec<TreeNode> · — / false / —",
        "Customize matching or load children on first expansion.",
        "自定义匹配，或在首次展开时加载子节点。",
    ),
    (
        "draggable, accessibility_label",
        "bool / SharedString · false / unset",
        "Enable native drag/drop reporting and override the list's accessible name.",
        "启用原生拖拽事件并覆盖列表可访问名称。",
    ),
    (
        "node_render",
        "Fn(&TreeNode) -> AnyElement · label",
        "Replace row text with custom native content while keeping row semantics. Shorthand for node_render_with_expansion ignoring expansion.",
        "用自定义原生内容替换行文字，同时保留行语义；等价于忽略展开状态的 node_render_with_expansion。",
    ),
    (
        "node_render_with_expansion",
        "Fn(&TreeNode, bool) -> AnyElement · label",
        "Replace row content with the projected expansion state (filtered branches included; leaves receive false) so glyphs and layout can reflect open/closed rows. The last node renderer set wins.",
        "用投影后的展开状态替换行内容（包含筛选展开的分支，叶子收到 false），以便图标和布局反映展开/收起。最后一次设置的节点渲染器生效。",
    ),
];
const TREE_EVENTS: &[Row] = &[
    (
        "onselectionchange",
        "&[SharedString], &mut Window, &mut App",
        "Reports the selected node keys after a pointer or keyboard selection.",
        "指针或键盘选择后报告选中的节点键。",
    ),
    (
        "onexpand",
        "&SharedString, bool, &mut Window, &mut App",
        "Reports an expand/collapse toggle and its new state.",
        "报告展开/收起切换及新状态。",
    ),
    (
        "onmove",
        "&SharedString, &SharedString, &mut Window, &mut App",
        "Reports a valid native drag/drop move; the host updates its data.",
        "上报有效的原生拖拽移动；宿主负责更新数据。",
    ),
];
const MESSAGE_BOX: &[Row] = &[
    (
        "el_message_box(), MessageBox::new, id, open",
        "ElementId / bool · call site / false",
        "Create a controlled confirmation surface built on Dialog.",
        "创建基于 Dialog 的受控确认界面。",
    ),
    (
        "title, message, kind",
        "SharedString / MessageBoxKind · unset / empty / Info",
        "Set the title, body text, and info/success/warning/error icon treatment.",
        "设置标题、正文与信息/成功/警告/错误图标。",
    ),
    (
        "confirm_text, cancel_text, show_cancel, footer",
        "SharedString / bool / IntoElement · localized / true / built-in",
        "Customize the action labels or replace the footer entirely.",
        "自定义操作文字或完全替换页脚。",
    ),
    (
        "inset, chrome_inset, backdrop_radius",
        "f32 · window shadow gutter / host chrome / 0",
        "Forward host-framed shadow gutter, titlebar height, and rounded backdrop settings to the composed Dialog.",
        "把宿主窗口框的阴影 gutter、标题栏高度与遮罩圆角设置传给内部 Dialog。",
    ),
    (
        "open_window",
        "&mut App, &Window",
        "Open the message box as a native DialogWindow (a sheet on macOS). Uses the built-in action row and reports Escape through onclose.",
        "将消息框作为原生 DialogWindow 打开（macOS 为 sheet）。使用内置操作栏，Escape 通过 onclose 报告。",
    ),
];
const MESSAGE_BOX_EVENTS: &[Row] = &[
    (
        "onconfirm, oncancel",
        "&mut Window, &mut App",
        "Run when the corresponding action button is activated; the host closes the message box.",
        "激活对应操作按钮时执行；由宿主关闭消息框。",
    ),
    (
        "onclose",
        "&mut Window, &mut App",
        "Reports backdrop or Escape dismissal so the host can synchronize its open flag.",
        "报告点击遮罩或 Esc 关闭，便于宿主同步 open 状态。",
    ),
];
const SCENARIOS: &[Row] = &[
    (
        "Nested modal + form",
        "el_dialog + el_form",
        "Open a tested form inside a modal, submit through validation, and preserve typed values.",
        "在模态中打开带校验的表单并提交，保留输入值。",
    ),
    (
        "Large table",
        "el_table + virtualized + selection + copyable",
        "Filter a 5,000-row dataset, virtualize visible rows, select with stable keys, and copy the result.",
        "筛选 5,000 行数据、虚拟化可见行、使用稳定键选择并复制结果。",
    ),
];
const SCENARIOS_EVENTS: &[Row] = &[(
    "onsubmit, onselectionchange",
    "form model / &[ElementId]",
    "Submit runs the shared form validation; selection reports stable row keys.",
    "提交执行共享表单校验；选择报告稳定行键。",
)];
const FILE_PICKER: &[Row] = &[
    (
        "el_file_picker(), FilePicker::new, id, label",
        "ElementId / SharedString · call site / localized",
        "Create a picker button that opens an in-window modal browser. `label` is the trigger text; `title` names the panel.",
        "创建选择器按钮，点击打开窗口内模态浏览器。`label` 是按钮文字，`title` 是面板标题。",
    ),
    (
        "files, directories, mode",
        "FilePickerMode · Files",
        "Choose file or directory selection; `files`/`directories` are shortcuts for `mode`.",
        "选择文件或目录模式；`files`/`directories` 是 `mode` 的快捷方式。",
    ),
    (
        "initial_directory",
        "Into<PathBuf> · current directory",
        "Set the directory opened on the first pick. A file path uses its parent.",
        "设置首次打开时的目录；传入文件路径时使用其父目录。",
    ),
    (
        "extensions, multiple",
        "IntoIterator<Item = impl Into<String>> / bool · [] / false",
        "Filter files by extension (case-insensitive, without dots) and allow multi-selection. Directory mode ignores extensions.",
        "按扩展名过滤文件（不区分大小写、无需点号），并允许复选。目录模式忽略扩展名。",
    ),
    (
        "width",
        "f32 · 760",
        "Request the browser width. The in-window modal is constrained to the parent viewport.",
        "请求浏览器宽度；内嵌弹窗限制在父窗口客户区内。",
    ),
    (
        "native_window",
        "bool · false",
        "Open the same browser in a separate native dialog window, with an in-window fallback.",
        "使用独立原生窗口打开同一浏览器；打开失败时退回内嵌弹窗。",
    ),
    (
        "browser",
        "automatic",
        "Places, clickable breadcrumb, recursive search, new-folder creation in the current directory, Shift/Ctrl/Cmd multi-select, double-click entry and keyboard navigation (Up/Down/Home/End/Enter/Space/Backspace/Alt+Up). Directory reads run on the background executor and stale results are discarded.",
        "位置侧栏、可点击面包屑、递归搜索、在当前目录新建目录、Shift/Ctrl/Cmd 多选、双击进入以及键盘导航（Up/Down/Home/End/Enter/Space/Backspace/Alt+Up）。目录读取在后台执行，过期结果会被丢弃。",
    ),
    (
        "onpick",
        "Fn(Vec<PathBuf>, &mut Window, &mut App)",
        "Runs with the selected paths after confirmation; the host stores them and closes its own flow.",
        "确认后以选中路径触发；由宿主保存结果并关闭自身流程。",
    ),
];
const FILE_PICKER_EVENTS: &[Row] = &[];
const FORM: &[Row] = &[
    (
        "FormState::new, el_form, Form::new",
        "FormHandle (Rc<RefCell<FormState>>)",
        "Create shared model/rule/error state and a form container.",
        "创建共享模型/规则/错误状态与表单容器。",
    ),
    (
        "set_model, set_initial_model, set_field, set_field_and_validate, set_number_field, field",
        "FormModel / SharedString / f64 / FormValidateTrigger",
        "Control string or numeric values, the reset baseline, and change/blur-triggered field validation.",
        "控制字符串或数值、重置基线，以及 change/blur 触发的字段校验。",
    ),
    (
        "set_rules, validate, validate_triggered, clear_validate, reset",
        "FormRule / Option<prop> / FormValidateTrigger",
        "Run synchronous required/length/custom validation manually or by trigger, clear errors, or restore initial values.",
        "手动或按触发器执行同步必填/长度/自定义校验、清除错误或恢复初始值。",
    ),
    (
        "begin_async_validation, finish_async_validation, focus_first_error",
        "u64 / Vec<FormError> / &mut Window",
        "Start an async cycle, apply results only for the current generation, and focus the first errored field.",
        "开始异步校验、仅应用当前代次结果，并聚焦第一个出错字段。",
    ),
    (
        "layout, inline, vertical, label_position, label_width",
        "FormLayout / FormLabelPosition / f32",
        "Choose horizontal, vertical, or inline rows and label geometry.",
        "选择横向、纵向或行内行与标签几何。",
    ),
    (
        "scroll_to_error",
        "ScrollHandle · —",
        "Reveal the first invalid field in the supplied scrolling ancestor, then focus its group.",
        "在指定的滚动祖先中显示第一个错误字段，并将焦点移到该字段组。",
    ),
    (
        "label_suffix, hide_required_asterisk, required_mark_left",
        "SharedString / bool",
        "Customize label suffix and required-mark visibility/position.",
        "自定义标签后缀与必填标记显示/位置。",
    ),
    (
        "show_message, inline_message, status_icon",
        "bool",
        "Control validation text and success/error icons.",
        "控制校验文本与成功/错误图标。",
    ),
    (
        "disabled, show_actions",
        "bool · false",
        "Disable built-in submit/reset actions and show them when requested.",
        "禁用内置提交/重置操作，并按需显示。",
    ),
    (
        "el_form_item, FormItem::new",
        "Entity<FormState>, prop",
        "Bind a label/content row to a model key and its validation error.",
        "将标签/内容行绑定到模型键与校验错误。",
    ),
];
const FORM_EVENTS: &[Row] = &[
    (
        "onvalidate",
        "&FormModel, bool, &[FormError], &mut Window, &mut App",
        "Submit validation finishes with the model, validity, and errors.",
        "提交校验完成，返回模型、有效性与错误。",
    ),
    (
        "onsubmit",
        "&FormModel, &mut Window, &mut App",
        "Validation succeeds and the form submits.",
        "校验成功并提交表单。",
    ),
    (
        "onreset",
        "&mut Window, &mut App",
        "The built-in reset action restores initial values.",
        "内置重置操作恢复初始值。",
    ),
];
const SLIDER: &[Row] = &[
    (
        "el_slider(), Slider::new, id",
        "ElementId · call site",
        "Create a slider. Supply a stable sibling-unique ID when creating repeated sliders at the same call site.",
        "创建滑块。同一调用位置生成多个滑块时，提供稳定且同级唯一的 ID。",
    ),
    (
        "value, range",
        "f32 · 0 / (f32, f32)",
        "The controlled value of a single slider, or the low and high ends of a range slider. Handles may cross; the reported pair stays ordered.",
        "单滑块的受控值，或范围滑块的两端。手柄可交叉；报告的一端保持有序。",
    ),
    (
        "min, max",
        "f32 · 0 / 100",
        "The value range; a degenerate range pins the value at the minimum.",
        "取值范围；退化的范围将值固定在最小值。",
    ),
    (
        "step",
        "f32 · 1",
        "The snap size. Steps round to the nearest step, the gap before the maximum rounds across it, and the result keeps the endpoints' precision.",
        "步长。按最近步长取整，最大值前的间隙向其取整，结果保留端点精度。",
    ),
    (
        "step_at_marks",
        "bool · false",
        "Restrict values to the configured marks, like upstream step: 'mark'.",
        "将取值限制在配置的标记上，对应上游 step: 'mark'。",
    ),
    (
        "show_input, show_input_controls, input_size",
        "bool / bool / InputSize · false / true / slider size",
        "Show an InputNumber beside a single horizontal slider and configure its controls and size.",
        "在单选横向滑块旁显示 InputNumber，并配置其控件与尺寸。",
    ),
    (
        "size, large, small",
        "SliderSize · Default (32 px)",
        "Large is 40 px, Small is 24 px; the runway is 6 px and the handle 20 px in every size.",
        "Large 为 40 px，Small 为 24 px；滑轨均为 6 px，手柄均为 20 px。",
    ),
    (
        "disabled",
        "bool · false",
        "Make the slider read-only; the bar and handles take the placeholder color.",
        "只读模式；进度条与手柄使用占位色。",
    ),
    (
        "vertical, height",
        "bool · false / f32 · 200",
        "Lay the runway out vertically with the given length; horizontal sliders fill their container's width.",
        "按给定长度竖直布局滑轨；水平滑块填满容器宽度。",
    ),
    (
        "show_stops",
        "bool · false",
        "Draw a stop at every step boundary.",
        "在每个步长边界绘制断点。",
    ),
    (
        "show_tooltip, format_tooltip",
        "bool · true / Fn(f32) -> SharedString",
        "Show the value in a tooltip on the handles, and format it; the raw number by default.",
        "在手柄上以提示显示值，并可格式化；默认为原始数字。",
    ),
    (
        "active_color, inactive_color, handle_color, focus_color",
        "Hsla · primary / border / active / active",
        "Native color overrides for the filled bar, the inactive runway, the handle outline, and the keyboard focus ring. Disabled sliders keep their neutral disabled colors.",
        "原生颜色覆盖：填充进度条、未填充滑轨、手柄轮廓与键盘焦点环。禁用态保持中性禁用色。",
    ),
    (
        "marks",
        "Iterator<SliderMark>",
        "The labeled breakpoints; points outside [min, max] are dropped and the rest are sorted.",
        "带标签的断点；超出 [min, max] 的点被丢弃，其余排序。",
    ),
    (
        "accessibility_label",
        "SharedString",
        "The accessible name for assistive technology; each handle also exposes its numeric value, minimum, maximum, and orientation.",
        "读屏使用的无障碍名称；每个手柄同时暴露数值、最小/最大值与方向。",
    ),
];
const SLIDER_EVENTS: &[Row] = &[
    (
        "oninput",
        "SliderValue, &mut Window, &mut App",
        "Dragging, a runway click, or a keyboard step reports the value while it changes, like the web input event.",
        "拖动、点击滑轨或键盘步进时持续报告当前值，对应 Web 的 input 事件。",
    ),
    (
        "onchange",
        "SliderValue, &mut Window, &mut App",
        "A drag end, a runway click, or a keyboard step reports the committed value, like the web change event. Arrows step by step, Page Up/Down by four steps, Home and End jump to the ends.",
        "拖动结束、点击滑轨或键盘步进时报告提交值，对应 Web 的 change 事件。方向键按步长递进，Page Up/Down 为四倍步长，Home 与 End 跳至两端。",
    ),
];
const RATE_EVENTS: &[Row] = &[(
    "onchange",
    "f32, &mut Window, &mut App",
    "Pointer or keyboard activation reports the selected value; not emitted while read-only. Arrow keys step by 1, or 0.5 with allow_half, and stop propagating.",
    "指针或键盘激活时报告所选分值；只读时不触发。方向键按 1 递进，allow_half 时为 0.5，并停止传播。",
)];
const CHECKBOX: &[Row] = &[
    (
        "el_checkbox(), Checkbox::new, id",
        "ElementId · call site",
        "Create a checkbox. Supply a stable sibling-unique ID when creating repeated checkboxes at the same call site.",
        "创建多选框。同一调用位置生成多个多选框时，提供稳定且同级唯一的 ID。",
    ),
    (
        "label, content",
        "SharedString / IntoElement · —",
        "Label or custom contents next to the box; custom contents take precedence.",
        "复选框旁的文字或自定义内容；自定义内容优先。",
    ),
    (
        "value, button",
        "SharedString / bool · label / false",
        "Set the group value and optionally use the filled checkbox-button presentation.",
        "设置分组值与可选填充式 CheckboxButton 外观。",
    ),
    (
        "checked, indeterminate",
        "bool · false",
        "The controlled state, and the partial state of a check-all parent. Activating an indeterminate checkbox checks it.",
        "受控状态与全选父级的半选状态。半选状态再次激活后变为选中。",
    ),
    (
        "size, large, small",
        "CheckboxSize · Default (32 px)",
        "Large is 40 px, Small is 24 px; the box is 14 px, or 12 px with a border.",
        "Large 为 40 px，Small 为 24 px；方框为 14 px，带边框时为 12 px。",
    ),
    (
        "font_size",
        "f32 · by size",
        "Override the label size without changing the box or row metrics.",
        "覆盖标签字号，不改变方框与行高。",
    ),
    (
        "border",
        "bool · false",
        "Draw the surrounding border with the size's paddings and radius.",
        "按尺寸的内边距与圆角绘制外边框。",
    ),
    (
        "disabled",
        "bool · false",
        "Block activation and show the not-allowed cursor.",
        "禁止触发并显示禁止光标。",
    ),
    (
        "active_color, inactive_color, mark_color",
        "Hsla · primary / border / white",
        "Native color overrides for the checked/indeterminate accent, the unchecked outline, and the check mark or dash separately. Disabled checkboxes keep their neutral disabled colors.",
        "原生颜色覆盖：选中与半选强调色、未选中轮廓，以及独立的勾号/半选横线颜色。禁用态保持中性禁用色。",
    ),
    (
        "accessibility_label",
        "SharedString · —",
        "The accessible name; label icon-only checkboxes. The checked and indeterminate states use the toggle attribute.",
        "无障碍名称；纯图标多选框应提供。选中与半选状态通过 toggle 属性表达。",
    ),
];
const CHECKBOX_GROUP: &[Row] = &[
    (
        "el_checkbox_group(), CheckboxGroup::id",
        "ElementId · call site",
        "Create a group. The ID carries the accessibility group role.",
        "创建分组；ID 承载无障碍 group 角色。",
    ),
    (
        "checkbox, checkboxes",
        "Checkbox / IntoIterator<Item = Checkbox> · []",
        "Add checkboxes. Each one keeps its own events.",
        "添加多选框；事件仍由各多选框提供。",
    ),
    (
        "values, limits, onchange",
        "Vec<SharedString> / (usize, usize) / Fn",
        "Control the checked value array, enforce min/max counts, and report the next array.",
        "控制选中值数组、限制最小/最大数量，并报告下一个数组。",
    ),
    (
        "options, button",
        "IntoIterator<CheckboxOption> / bool",
        "Build data-driven children and optionally render them as checkbox buttons.",
        "构建数据驱动子项，并可选择 CheckboxButton 外观。",
    ),
    (
        "direction, horizontal, vertical",
        "Direction · Horizontal",
        "Lay the children out in a row or a column.",
        "按行或列排列子项。",
    ),
    (
        "wrap",
        "bool · false",
        "Let a horizontal group wrap onto more lines when the host is narrow instead of overflowing it.",
        "横向分组在宿主过窄时自动换行，避免溢出。",
    ),
    (
        "gap",
        "f32 · 30",
        "The space between siblings, from upstream's margin-right.",
        "子项间距，取自上游的 margin-right。",
    ),
    (
        "size, disabled, border",
        "CheckboxSize / bool · unset",
        "Defaults for children that have not chosen their own.",
        "未显式设置的子项使用这些默认值。",
    ),
    (
        "active_color, inactive_color",
        "Hsla · unset",
        "Native color defaults for children that have not chosen their own.",
        "原生颜色默认值；未显式设置的子项继承。",
    ),
    (
        "accessibility_label",
        "SharedString · —",
        "Names the group for assistive technology.",
        "为辅助技术命名分组。",
    ),
];
const CHECKBOX_EVENTS: &[Row] = &[
    (
        "Checkbox::onchange",
        "bool, &mut Window, &mut App",
        "Pointer or keyboard activation reports the next checked state; not emitted while disabled.",
        "指针或键盘激活时报告下一个选中状态；禁用时不触发。",
    ),
    (
        "CheckboxGroup::onchange",
        "Vec<SharedString>, &mut Window, &mut App",
        "A child toggle changes the controlled group array after min/max checks.",
        "子项切换在 min/max 检查后改变受控分组数组。",
    ),
];
const RADIO: &[Row] = &[
    (
        "el_radio(), Radio::new, id",
        "ElementId · call site",
        "Create a radio. Supply a stable sibling-unique ID when creating repeated radios at the same call site.",
        "创建单选框。同一调用位置生成多个单选框时，提供稳定且同级唯一的 ID。",
    ),
    (
        "label, content",
        "SharedString / IntoElement · —",
        "Label or custom contents next to the input; custom contents take precedence.",
        "单选框旁的文字或自定义内容；自定义内容优先。",
    ),
    (
        "value, button",
        "SharedString / bool · label / false",
        "Set the group value and optionally use the filled radio-button presentation.",
        "设置分组值与可选填充式 RadioButton 外观。",
    ),
    (
        "checked",
        "bool · false",
        "Marks the current selection; the application moves it in onchange.",
        "标记当前选中项；由应用在 onchange 中移动选择。",
    ),
    (
        "size, large, small",
        "RadioSize · Default (32 px)",
        "Large is 40 px, Small is 24 px; the input is 14 px, or 12 px with a border.",
        "Large 为 40 px，Small 为 24 px；圆点框为 14 px，带边框时为 12 px。",
    ),
    (
        "border, disabled",
        "bool · false",
        "Draw the surrounding border, and block activation.",
        "绘制外边框与禁止触发。",
    ),
    (
        "active_color, inactive_color, mark_color",
        "Hsla · primary / border / white",
        "Native color overrides for the selected accent, the unchecked outline, and the selected dot independently. Disabled radios keep their neutral disabled colors.",
        "原生颜色覆盖：选中强调色、未选中轮廓，以及独立于填充的选中圆点。禁用态保持中性禁用色。",
    ),
    (
        "accessibility_label",
        "SharedString · —",
        "The accessible name; label icon-only radios. The selected state uses the toggle attribute.",
        "无障碍名称；纯图标单选框应提供。选中状态通过 toggle 属性表达。",
    ),
];
const RADIO_GROUP: &[Row] = &[
    (
        "el_radio_group(), RadioGroup::id",
        "ElementId · call site",
        "Create a group. The ID carries the accessibility radio-group role.",
        "创建分组；ID 承载无障碍 radio group 角色。",
    ),
    (
        "radio, radios",
        "Radio / IntoIterator<Item = Radio> · []",
        "Add radios. Each one keeps its own events.",
        "添加单选框；事件仍由各单选框提供。",
    ),
    (
        "value, onchange",
        "SharedString / Fn",
        "Control the selected value and report the next value.",
        "控制选中值并报告下一个值。",
    ),
    (
        "options, button",
        "IntoIterator<RadioOption> / bool",
        "Build data-driven children and optionally render them as radio buttons.",
        "构建数据驱动子项，并可选择 RadioButton 外观。",
    ),
    (
        "direction, horizontal, vertical, gap",
        "Direction / f32 · Horizontal / 30",
        "Lay the children out and space them.",
        "排列子项并设置间距。",
    ),
    (
        "size, disabled, border",
        "RadioSize / bool · unset",
        "Defaults for children that have not chosen their own.",
        "未显式设置的子项使用这些默认值。",
    ),
    (
        "active_color, inactive_color",
        "Hsla · unset",
        "Native color defaults for children that have not chosen their own.",
        "原生颜色默认值；未显式设置的子项继承。",
    ),
];
const RADIO_EVENTS: &[Row] = &[
    (
        "Radio::onchange",
        "bool, &mut Window, &mut App",
        "The radio was activated by pointer or keyboard; not emitted while disabled or when the radio is already selected.",
        "指针或键盘激活该单选框时触发；禁用或已选中时不触发。",
    ),
    (
        "RadioGroup::onchange",
        "SharedString, &mut Window, &mut App",
        "A child activation changes the controlled group value.",
        "子项激活改变受控分组值。",
    ),
];
const SWITCH: &[Row] = &[
    (
        "el_switch(), Switch::new, id",
        "ElementId · call site",
        "Create a switch. Supply a stable sibling-unique ID when creating repeated switches at the same call site.",
        "创建开关。同一调用位置生成多个开关时，提供稳定且同级唯一的 ID。",
    ),
    (
        "checked",
        "bool · false",
        "The controlled state; the application updates it in onchange.",
        "受控状态；由应用在 onchange 中更新。",
    ),
    (
        "size, large, small",
        "SwitchSize · Default (40 px core)",
        "Large is 50 px, Small is 30 px; the outer height is 40 / 32 / 24 px.",
        "Large 为 50 px，Small 为 30 px；外部高度为 40 / 32 / 24 px。",
    ),
    (
        "width",
        "f32 · by size",
        "Core width in logical pixels, clamped so the knob stays visible.",
        "轨道逻辑像素宽度；过窄时自动夹紧到滑块可见。",
    ),
    (
        "active_text, inactive_text",
        "SharedString · —",
        "Labels beside the core on the left (4 px gap); the current state's label is shown. With inline_prompt they move inside the core.",
        "轨道左侧的文字（距轨道 4 px）；只显示当前状态。inline_prompt 时改为显示在轨道内。",
    ),
    (
        "active_value, inactive_value",
        "SharedString · true / false",
        "Values reported by onvaluechange for the checked and unchecked states.",
        "onvaluechange 在选中与未选中状态下报告的值。",
    ),
    (
        "active_icon, inactive_icon",
        "IntoElement · —",
        "Content beside the core, replacing the matching text.",
        "轨道两侧的内容，替换对应的文字。",
    ),
    (
        "active_action_icon, inactive_action_icon",
        "IntoElement · —",
        "Content inside the knob for each state.",
        "滑块内部按状态显示的内容。",
    ),
    (
        "active_color, inactive_color, handle_color",
        "Hsla · primary / border / white",
        "Core colors for each state and the sliding handle independently.",
        "两个状态的轨道颜色，以及独立的滑块颜色。",
    ),
    (
        "inline_prompt",
        "bool · false",
        "Draw the text inside the core instead of beside it.",
        "把文字显示在轨道内部而不是两侧。",
    ),
    (
        "label_position",
        "SwitchLabelPosition · Left",
        "Place outside text/icon labels on the left or right of the core with a 4 px gap; ignored by inline prompts.",
        "将轨道外侧文字/图标放到开关左侧或右侧，间距 4 px；轨道内文案忽略此项。",
    ),
    (
        "show_on_off",
        "bool · false",
        "Show localized On/Off text inside the core. On uses the on-brand foreground; Off auto-contrasts with the inactive track in light and dark themes. Explicit active_text/inactive_text win.",
        "在轨道内显示本地化 On/Off 文案。On 使用品牌前景色；Off 在明暗主题下按未激活轨道自动取黑/白对比色。显式设置的 active_text/inactive_text 仍优先。",
    ),
    (
        "disabled, loading",
        "bool · false",
        "Block activation; loading also shows a spinner in the knob. Disabled dims the control to 0.6.",
        "禁止触发；加载态在滑块内显示指示器。禁用态整体透明度 0.6。",
    ),
    (
        "speed, fast, slow, normal",
        "MotionSpeed · theme",
        "Scale the knob slide, which is 0.2 s by default.",
        "缩放滑块滑动时长，默认 0.2 秒。",
    ),
    (
        "before_change",
        "Fn() -> bool · —",
        "Consulted before every activation; returning false keeps the state.",
        "每次触发前调用；返回 false 时状态不变。",
    ),
    (
        "accessibility_label",
        "SharedString · —",
        "The accessible name; label icon-only switches.",
        "无障碍名称；纯图标开关应提供。",
    ),
];
const SWITCH_EVENTS: &[Row] = &[
    (
        "onchange",
        "bool, &mut Window, &mut App",
        "Pointer or keyboard activation reports the next checked state; not emitted while disabled or loading, or when before_change returns false.",
        "指针或键盘激活时报告下一个选中状态；禁用、加载或 before_change 返回 false 时不触发。",
    ),
    (
        "onvaluechange",
        "SharedString, &mut Window, &mut App",
        "Reports the configured active_value or inactive_value after a successful activation.",
        "成功激活后报告配置的 active_value 或 inactive_value。",
    ),
];
const TAG: &[Row] = &[
    (
        "el_tag(), Tag::new, id",
        "ElementId · call site",
        "Create a tag. Supply a stable sibling-unique ID when creating repeated tags at the same call site.",
        "创建标签。同一调用位置生成多个标签时，提供稳定且同级唯一的 ID。",
    ),
    (
        "label, content",
        "SharedString / IntoElement · —",
        "Label or custom contents; custom contents take precedence.",
        "文字或自定义内容；自定义内容优先。",
    ),
    (
        "kind, primary, success, info, warning, danger",
        "TagType · Primary",
        "Semantic color. Tag has no neutral variant.",
        "语义颜色；标签没有默认（中性）变体。",
    ),
    (
        "effect, dark, plain",
        "TagEffect · Light",
        "Dark uses the solid type color; plain uses the blank fill with a light border.",
        "Dark 为类型色实底；plain 为留白底加浅色边框。",
    ),
    (
        "size, small, large",
        "TagSize · Default (24 px)",
        "Small is 20 px; Large is 32 px. Font size stays 12 px.",
        "Small 为 20 px，Large 为 32 px；字号均为 12 px。",
    ),
    (
        "round",
        "bool · false",
        "Capsule shape; the radius is derived from the outer height.",
        "胶囊形状；圆角按外框高度计算。",
    ),
    (
        "hit",
        "bool · false",
        "Replace the border with the full-strength type color.",
        "以完整类型色替换边框。",
    ),
    (
        "color",
        "Rgba · —",
        "Override only the background, like the upstream inline style; the alpha channel is preserved.",
        "仅覆盖背景色，与上游内联样式一致；保留透明度通道。",
    ),
    (
        "closable",
        "bool · false",
        "Show the close button. Its accessible name comes from the built-in locale.",
        "显示关闭按钮；其无障碍名称来自内置语言词条。",
    ),
    (
        "accessibility_label",
        "SharedString · label",
        "Name icon-only and custom-content tags for assistive technology.",
        "为纯图标或自定义内容的标签提供无障碍名称。",
    ),
];
const CHECK_TAG: &[Row] = &[
    (
        "el_check_tag(), CheckTag::new, id",
        "ElementId · call site",
        "Create a check tag with a stable sibling-unique ID.",
        "创建可选择标签；同一调用位置生成多个时提供稳定且同级唯一的 ID。",
    ),
    (
        "label, content, accessibility_label",
        "SharedString / IntoElement / SharedString · —",
        "Label, custom contents, or the accessible name.",
        "文字、自定义内容或无障碍名称。",
    ),
    (
        "checked",
        "bool · false",
        "Controlled checked state; the application updates it in onchange.",
        "受控选中状态；由应用在 onchange 中更新。",
    ),
    (
        "disabled",
        "bool · false",
        "Block activation and keep the hover fill unchanged.",
        "禁止切换，悬停底色保持不变。",
    ),
    (
        "kind, primary, success, info, warning, danger",
        "TagType · Primary",
        "Semantic color of the checked state.",
        "选中状态的语义颜色。",
    ),
    (
        "active_color, active_background",
        "Hsla · —",
        "Override the checked text and background independently of the semantic type.",
        "独立于语义类型覆盖选中文字与底色。",
    ),
];
const BUTTON_EVENTS: &[Row] = &[(
    "onclick",
    "&ClickEvent, &mut Window, &mut App",
    "Standard pointer or keyboard activation; not emitted while disabled or loading.",
    "标准指针或键盘激活时触发；禁用或加载时不触发。",
)];
const LINK_EVENTS: &[Row] = &[(
    "Link::onclick",
    "&ClickEvent, &mut Window, &mut App",
    "Standard pointer or keyboard activation; fires before the URL opens, and not while disabled.",
    "标准指针或键盘激活时触发；先于打开 URL，禁用时不触发。",
)];
const TAG_EVENTS: &[Row] = &[
    (
        "Tag::onclick",
        "&ClickEvent, &mut Window, &mut App",
        "Activation of the whole tag; the root becomes a keyboard-focusable button.",
        "点击整个标签时触发；根元素成为可键盘聚焦的按钮。",
    ),
    (
        "Tag::onclose",
        "&ClickEvent, &mut Window, &mut App",
        "Activation of the close button. The application removes the tag from its own state.",
        "点击关闭按钮时触发；由应用从自身状态中移除该标签。",
    ),
    (
        "CheckTag::onchange",
        "bool, &mut Window, &mut App",
        "Reports the next checked state on pointer or keyboard activation; not emitted while disabled.",
        "指针或键盘切换时上报下一个选中状态；禁用时不触发。",
    ),
];
const MENU_EVENTS: &[Row] = &[
    (
        "Menu::onselect",
        "&MenuEvent, &mut Window, &mut App",
        "Leaf selection; event has index and original index_path.",
        "选中菜单项；事件包含 index 和原始 index_path。",
    ),
    (
        "Menu::onopen, onclose",
        "&MenuEvent, &mut Window, &mut App",
        "A submenu opens or closes.",
        "子菜单展开或关闭时触发。",
    ),
    (
        "MenuItem::onclick",
        "&MenuEvent, &mut Window, &mut App",
        "Activate this item.",
        "激活当前菜单项。",
    ),
    (
        "MenuItem::onselect",
        "&ClickEvent, &mut Window, &mut App",
        "Compatibility hook for the native activation event.",
        "原生激活事件的兼容回调。",
    ),
];

const ALERT: &[Row] = &[
    (
        "el_alert(), Alert::new, id",
        "ElementId · call site",
        "Create an inline alert with a stable sibling-unique ID.",
        "创建行内提示；同一调用位置生成多个时提供稳定且同级唯一的 ID。",
    ),
    (
        "title, description, content",
        "SharedString / IntoElement",
        "Set the title and text or native description content.",
        "设置标题与文本或原生描述内容。",
    ),
    (
        "kind, effect",
        "FeedbackType / FeedbackEffect · Info / Light",
        "Choose primary/info/success/warning/error and light or dark treatment.",
        "选择 primary/info/success/warning/error 与浅色或深色外观。",
    ),
    (
        "closable, close_text, show_icon, center",
        "bool / SharedString · true / none / false / false",
        "Configure dismissal, custom close text, type icon, and centered content.",
        "配置关闭、自定义关闭文字、类型图标与居中内容。",
    ),
    (
        "accessibility_label",
        "SharedString · unset",
        "Name the alert for assistive technology.",
        "为辅助技术命名提示。",
    ),
];
const ALERT_EVENTS: &[Row] = &[(
    "onclose",
    "&mut Window, &mut App",
    "The close control hides the alert and reports the action.",
    "关闭控件隐藏提示并报告操作。",
)];
const TITLEBAR: &[Row] = &[
    (
        "el_titlebar(), TitleBar::new, id, left, center, right",
        "ElementId / IntoElement",
        "Build custom window chrome with draggable left/center slots and a protected right tool slot. The component follows light and dark themes.",
        "构建自绘窗口标题栏，提供可拖动的左/中插槽与受保护的右侧工具插槽；组件跟随明暗主题。",
    ),
    (
        "TitleBar::height, show_controls, native_controls, draggable, window_radius, glass, bottom_shadow",
        "f32 / bool / u32 · 32 (Windows) / 40 (other)",
        "Set the bar height, platform controls, drag behavior, integer top-corner radius (`0` keeps native square corners), translucent material, and an optional 3px downward shadow. `native_controls(false)` keeps app-drawn buttons on Windows so close can run a host handler such as hide-to-tray. Glass needs a blurred window background.",
        "设置高度、平台控件、拖动行为、整数顶部圆角（`0` 保留原生方角）、半透明材质与可选的 3px 向下阴影。`native_controls(false)` 在 Windows 保留自绘按钮，使关闭可以执行隐藏到托盘等宿主逻辑。玻璃效果需要模糊窗口背景。",
    ),
    (
        "background, border_color, content_inset, center_flex",
        "Hsla / f32 / bool · 16 px slot gap",
        "Override the bar surface and divider, set the gap between slots and the window edge or adjacent controls, and let the center slot consume the remaining width. The Linux KDE preset draws circular gray ∨ / ∧ / × controls in light mode.",
        "覆盖标题栏表面与分隔线，设置插槽到窗口边缘或相邻窗口按钮的间距，并让中间插槽占用剩余宽度。",
    ),
    (
        "macos_controls_inset, separator",
        "f32 / bool · auto / off on macOS",
        "Override the total left inset for native macOS controls, or let the bar measure them and add the slot gap. Configure the bottom divider.",
        "覆盖 macOS 左侧为原生窗口按钮预留的总宽度；默认测量按钮位置并加上插槽间距。也可配置底部分隔线。",
    ),
    (
        "show_maximize, double_click_zoom",
        "bool · true",
        "Hides the custom maximize/restore button and leaves the titlebar double-click inert. Use both for fixed-size windows.",
        "隐藏自绘最大化/还原按钮并让标题栏双击不执行操作；固定尺寸窗口同时使用两者。",
    ),
    (
        "TitleBar::window_options, onclose",
        "WindowOptions / Fn(&ClickEvent, &mut Window, &mut App)",
        "Get compatible transparent-titlebar options and replace the close action where the component draws its own close button.",
        "获取兼容的透明标题栏选项，并在组件自绘关闭按钮时替换关闭动作。",
    ),
    (
        "el_window_frame(), WindowFrame, child, radius, shadow_size",
        "IntoElement / u32 / f32 · 10 / 20 px",
        "Wrap a Linux client-decorated window root with a rounded border and CSD shadow gutter; passes through on macOS/Windows where the system owns the shadow.",
        "为 Linux 客户端装饰窗口根节点增加圆角边框与 CSD 阴影 gutter；macOS/Windows 由系统阴影接管，直接透传。",
    ),
];
const TITLEBAR_EVENTS: &[Row] = &[(
    "onclose",
    "&ClickEvent, &mut Window, &mut App",
    "Replaces the close action for the component-drawn close control; Windows and macOS keep their native window controls.",
    "替换组件自绘关闭控件的关闭动作；Windows 与 macOS 保留原生窗口控件。",
)];
const DIALOG: &[Row] = &[
    (
        "el_dialog(), Dialog::new, id, open",
        "ElementId / bool · call site / false",
        "Create a controlled dialog and mount it at the window root.",
        "创建受控对话框，并挂载到窗口根级。",
    ),
    (
        "presentation, sheet, floating",
        "DialogPresentation · Auto",
        "Auto presents modal tasks as a top-attached sheet; `sheet`/`floating` force either form. Explicit draggable, align_center, or top keeps the floating card.",
        "Auto 让模态任务使用顶部贴附 sheet；`sheet`/`floating` 强制指定形态。显式 draggable、align_center 或 top 仍使用浮动卡片。",
    ),
    (
        "el_dialog_window(state), DialogWindowState, DialogWindowResult",
        "Entity<DialogWindowState> / Pending, Confirmed, Cancelled",
        "Open a real WindowKind::Dialog owned by the platform and share its outcome through an entity. macOS uses a sheet; Windows and Linux use an owned modal window.",
        "打开由平台拥有的真正 WindowKind::Dialog，并通过 entity 共享结果。macOS 使用 sheet；Windows 与 Linux 使用 owned 模态窗口。",
    ),
    (
        "DialogWindow::title, message, confirm_text, cancel_text, show_cancel, size",
        "SharedString / f32 · localized / true / 460×220",
        "Set the native window content, localized action labels, and requested content size.",
        "设置原生窗口内容、本地化操作文字与请求的内容尺寸。",
    ),
    (
        "DialogWindow::body",
        "Fn(&mut Window, &mut App) -> IntoElement",
        "Render custom scrollable content in place of the text message while keeping the standard dialog actions.",
        "用自定义可滚动正文替换文字消息，保留标准对话框操作。",
    ),
    (
        "DialogWindow::footer, auto_close, dismissible",
        "Fn -> IntoElement / bool · true / bool · true",
        "Replace the standard action row with host buttons, keep the window open for async busy/error states, and optionally block Escape/close while work runs.",
        "用宿主按钮替换标准操作栏；异步 busy/error 状态下保持窗口打开；可阻止 Esc/关闭按钮。",
    ),
    (
        "DialogWindow::titlebar, modal, onconfirm, oncancel, ondismiss, open",
        "bool · true / Fn(&mut Window, &mut App) / &mut App, &Window",
        "Choose the custom TitleBar (default) or the platform titlebar, choose modal (`WindowKind::Dialog`) or modeless (`WindowKind::Floating`), register result callbacks, and open from an active parent.",
        "选择自绘 TitleBar（默认）或平台标题栏，选择模态（`WindowKind::Dialog`）或无模态（`WindowKind::Floating`），注册结果回调，并从活动父窗口打开。",
    ),
    (
        "resizable, onresize",
        "bool / Fn(f32, &mut Window, &mut App) · false",
        "Show an inner-edge resize handle; drag it or use Ctrl+Arrow (Shift for larger steps) while the panel is focused. `onresize` receives the clamped size.",
        "显示内边缘缩放手柄；拖拽它，或在面板聚焦时用 Ctrl+方向键（Shift 加速）缩放。`onresize` 接收夹取后的尺寸。",
    ),
    (
        "title, header, child, footer",
        "SharedString / IntoElement",
        "Set the title or custom header, body, and footer regions.",
        "设置标题或自定义页眉、正文与页脚。",
    ),
    (
        "width, top, fullscreen, align_center, center",
        "f32 / f32 / bool · sheet 560 px / 15% / false",
        "Control geometry and header/footer alignment. A sheet defaults to 560 px; a floating card keeps the Element Plus 50% width and top offset.",
        "控制几何与页眉/页脚对齐。sheet 默认 560 px；浮动卡片保留 Element Plus 的 50% 宽度与顶部偏移。",
    ),
    (
        "inset, reserved_right, chrome_inset, backdrop_radius",
        "f32 · window shadow gutter / 0 / host chrome / 0",
        "Tell Dialog about the host shadow gutter, reserve a docked surface on the right, set a custom titlebar height, and round the backdrop to match a rounded window surface.",
        "告知 Dialog 宿主阴影 gutter，在右侧为停靠页面留白，设置自定义标题栏高度，并让遮罩圆角匹配圆角窗口表面。",
    ),
    (
        "background, radius, border, title_divider",
        "Hsla / f32 / bool / bool",
        "Override the surface, floating-card radius, outer hairline, and title/body divider so a host can match its existing dialog chrome.",
        "覆盖底色、浮动卡片圆角、外边框和标题/正文分隔线，使宿主沿用既有对话框外观。",
    ),
    (
        "modal, show_backdrop, close_on_click_modal, close_on_press_escape, show_close",
        "bool · all true",
        "Set modality and backdrop visibility independently, and choose user dismissal paths.",
        "分别设置模态阻断与遮罩显隐，并配置用户关闭路径。",
    ),
    (
        "draggable, overflow",
        "bool · false",
        "Drag from the title bar, excluding the close button and custom header content. Optionally allow viewport overflow.",
        "从标题栏拖动对话框；关闭按钮和自定义页眉内容不触发拖动。可选择允许越出视口。",
    ),
    (
        "before_close, before_close_async",
        "Fn -> bool / Fn -> Future<Output = bool>",
        "Approve or reject user close requests; the last guard set takes precedence.",
        "同意或拒绝用户关闭请求；最后设置的守卫生效。",
    ),
    (
        "initial_focus, accessibility_label",
        "FocusHandle / SharedString",
        "Choose an initial control within the dialog and override the accessible name.",
        "指定对话框内的初始焦点，并可覆盖无障碍名称。",
    ),
];
const DIALOG_EVENTS: &[Row] = &[
    (
        "onopen, onopened",
        "&mut Window, &mut App",
        "Opening starts / settles.",
        "开始打开／打开完成。",
    ),
    (
        "onconfirm",
        "&mut Window, &mut App",
        "Cmd+Enter (macOS) or Ctrl+Enter (Windows/Linux) requests the primary action; the host closes the dialog.",
        "macOS 的 Cmd+Enter 或 Windows/Linux 的 Ctrl+Enter 请求主操作；由宿主关闭对话框。",
    ),
    (
        "onconfirm, oncancel (DialogWindow)",
        "&mut Window, &mut App",
        "Runs before the native window closes; the shared state entity already holds Confirmed or Cancelled.",
        "在原生窗口关闭前执行；共享状态 entity 已写入 Confirmed 或 Cancelled。",
    ),
    (
        "onclose (TitleBar), ondismiss (DialogWindow)",
        "&ClickEvent, &mut Window, &mut App / &mut Window, &mut App",
        "Replace the custom window close action, or report Escape/dismiss separately from the Cancel button.",
        "替换自绘窗口关闭动作，或将 Escape/关闭与取消按钮分开报告。",
    ),
    (
        "onclose",
        "&mut Window, &mut App",
        "A user close request is approved; the host sets open(false).",
        "用户关闭请求获准，由宿主设置 open(false)。",
    ),
    (
        "onclosing, onclosed",
        "&mut Window, &mut App",
        "Controlled closing starts / settles.",
        "受控关闭开始／关闭完成。",
    ),
];
const DRAWER: &[Row] = &[
    (
        "el_drawer(), Drawer::new, id, open",
        "ElementId / bool · call site / false",
        "Create a controlled edge-anchored drawer at the window root.",
        "在窗口根级创建受控贴边抽屉。",
    ),
    (
        "inspector",
        "bool · false",
        "Place the drawer inline beside a flexible sibling, without a backdrop or focus trap.",
        "在弹性兄弟元素旁内联显示抽屉，无背景遮罩和焦点陷阱。",
    ),
    (
        "direction, size, size_ratio, min_size, max_size, with_header",
        "DrawerDirection / DrawerSize / f32 · Right / 30% / none / none / true",
        "Choose left/right/top/bottom, a pixel or viewport-ratio size, optional min/max pixel bounds, and header visibility.",
        "选择左/右/上/下、像素或视口比例尺寸、可选最小/最大像素边界与标题栏可见性。",
    ),
    (
        "title, header, child, footer",
        "SharedString / IntoElement",
        "Set the title or custom header, scrollable body, and footer.",
        "设置标题或自定义页眉、可滚动正文与页脚。",
    ),
    (
        "modal, close_on_click_modal, close_on_press_escape, show_close",
        "bool · true / true / true / true",
        "Configure the scrim and user close paths.",
        "配置遮罩与用户关闭路径。",
    ),
    (
        "before_close, before_close_async",
        "Fn -> bool / Fn -> Future<bool>",
        "Gate close requests synchronously, or confirm them later; a stale confirmation is discarded.",
        "同步拦截关闭请求，或稍后异步确认；过期的确认会被丢弃。",
    ),
    (
        "onopen, onclosing, onclosed, onclose",
        "&mut Window, &mut App",
        "Opening starts / closing starts / closing settles / a user close request is approved.",
        "开始打开／开始关闭／关闭完成／用户关闭请求获准。",
    ),
    (
        "initial_focus, accessibility_label",
        "FocusHandle / SharedString",
        "Choose the first focused control and name the dialog.",
        "指定初始焦点控件并为抽屉命名。",
    ),
];
const DRAWER_EVENTS: &[Row] = &[
    (
        "onresize",
        "f32, &mut Window, &mut App",
        "A resize drag or Ctrl+Arrow step reports the clamped panel size.",
        "拖拽缩放或 Ctrl+方向键步进时报告夹取后的面板尺寸。",
    ),
    (
        "onopen, onclose, onopened, onclosing, onclosed",
        "&mut Window, &mut App",
        "Lifecycle: open starts, a user close request is accepted, opening settles, controlled closing starts, closing settles and focus returns.",
        "生命周期：开始打开、用户关闭请求获准、打开完成、受控关闭开始、关闭完成并恢复焦点。",
    ),
];
const MESSAGE: &[Row] = &[
    (
        "MessageState::new, push, close, close_all",
        "Entity<MessageState> / u64",
        "Create a queue, add a message, close one handle, or clear all messages.",
        "创建队列、添加消息、关闭单个句柄或清空全部消息。",
    ),
    (
        "el_message_stack, MessageStack::id",
        "Entity<MessageState> / ElementId",
        "Render the queue at the window root.",
        "在窗口根级渲染消息队列。",
    ),
    (
        "message, kind, plain, show_close",
        "SharedString / FeedbackType / bool · Info / false / false",
        "Set content, semantic color, plain surface, and manual close control.",
        "设置内容、语义颜色、朴素表面与手动关闭控件。",
    ),
    (
        "duration, placement, offset, pause_on_hover",
        "Duration / MessagePlacement / f32 / bool · 3000 ms / Top / 16 / true",
        "Control auto-close and viewport placement; zero duration stays open, and hovering pauses the remaining time.",
        "控制自动关闭与视口位置；零时长保持打开，悬停时暂停剩余时间。",
    ),
    (
        "grouping, repeat_num",
        "bool / u32 · false / 1",
        "Merge matching messages and show a repetition badge.",
        "合并匹配消息并显示重复次数徽标。",
    ),
];
const MESSAGE_EVENTS: &[Row] = &[(
    "MessageOptions::onclose",
    "&mut App",
    "A message closes manually or when its timer expires.",
    "消息手动关闭或计时到期时触发。",
)];
const NOTIFICATION: &[Row] = &[
    (
        "NotificationState::new, push, close, close_all",
        "Entity<NotificationState> / u64",
        "Create a queue, add a notification, close one handle, or clear all.",
        "创建队列、添加通知、关闭单个句柄或清空全部。",
    ),
    (
        "el_notification_stack, NotificationStack::id",
        "Entity<NotificationState> / ElementId",
        "Render the queue at the window root.",
        "在窗口根级渲染通知队列。",
    ),
    (
        "title, message, kind, show_close",
        "SharedString / Option<FeedbackType> / bool · none / true",
        "Set title/body, optional semantic icon, and close control.",
        "设置标题/正文、可选语义图标与关闭控件。",
    ),
    (
        "duration, position, offset",
        "Duration / NotificationPosition / f32 · 4500 ms / TopRight / 0",
        "Control auto-close and corner placement; zero duration stays open.",
        "控制自动关闭与角落位置；零时长保持打开。",
    ),
    (
        "persistent, persistent_records, NotificationRecord::into_options",
        "NotificationOptions / Vec<NotificationRecord>",
        "Keep critical notifications visible and snapshot them for host-owned storage and restoration.",
        "让关键通知持续显示，并生成可由宿主保存与恢复的快照。",
    ),
    (
        "progress, pause_on_hover",
        "bool · false / true",
        "Show a countdown bar and pause the timer while hovered.",
        "显示倒计时条，并在悬停时暂停计时。",
    ),
];
const NOTIFICATION_EVENTS: &[Row] = &[(
    "NotificationOptions::onclick, onclose",
    "&mut App",
    "The notification is activated or closes manually/on timer.",
    "通知被激活，或手动/计时关闭时触发。",
)];

const BREADCRUMB: &[Row] = &[
    (
        "el_breadcrumb(), Breadcrumb::new, id, item",
        "ElementId / BreadcrumbItem · call site",
        "Create a breadcrumb trail and append levels in order.",
        "创建面包屑并按顺序添加层级。",
    ),
    (
        "separator, separator_icon",
        "SharedString / Icon · /",
        "Choose a text separator or an icon that replaces it.",
        "选择文字分隔符或替换它的图标。",
    ),
    (
        "BreadcrumbItem::new, href, onclick, accessibility_label",
        "SharedString / handler · unset",
        "Set each label, optional URL/action, and the trail's accessible name.",
        "设置每级文字、可选 URL/操作与面包屑辅助技术名称。",
    ),
];
const DROPDOWN: &[Row] = &[
    (
        "el_dropdown(), Dropdown::new, id, child, item",
        "ElementId / IntoElement / DropdownItem · call site",
        "Wrap a trigger and append command items.",
        "包装触发器并添加命令项。",
    ),
    (
        "placement, effect, trigger, visible, disabled",
        "PopupPlacement / TooltipEffect / DropdownTrigger / bool · Bottom / Light / Hover",
        "Configure geometry, theme, activation, controlled visibility, and disabled state.",
        "配置几何、主题、触发、受控显隐与禁用状态。",
    ),
    (
        "hide_on_click, show_arrow, show_timeout, hide_timeout, max_height",
        "bool / Duration / f32 · true / true / 150 ms / 150 ms",
        "Configure closing, arrow, hover delays, and menu scroll height.",
        "配置关闭行为、箭头、悬停延迟与菜单滚动高度。",
    ),
    (
        "size, split_button, button_type, label",
        "ButtonSize / bool / ButtonType / SharedString · Default",
        "Configure menu sizing and the optional split-button trigger.",
        "配置菜单尺寸与可选分裂按钮触发器。",
    ),
    (
        "DropdownItem::new, icon, disabled, divided",
        "SharedString / Icon / bool · false / false",
        "Set command, label, optional icon, disabled state, and divider.",
        "设置命令、文字、可选图标、禁用状态与分隔线。",
    ),
];
const DROPDOWN_EVENTS: &[Row] = &[
    (
        "oncommand",
        "SharedString, &mut Window, &mut App",
        "An enabled item is activated.",
        "启用项被激活时触发。",
    ),
    (
        "onvisible_change, onclick",
        "bool, &mut App / &mut Window, &mut App",
        "The menu opens/closes, or the split button's main action is clicked.",
        "菜单打开/关闭，或分裂按钮主操作被点击时触发。",
    ),
];
const STEPS: &[Row] = &[
    (
        "el_steps(), Steps::new, id, step, active",
        "ElementId / StepItem / usize · call site / 0",
        "Create a step bar, append steps, and choose the active index.",
        "创建步骤条、添加步骤并选择当前索引。",
    ),
    (
        "direction, align_center, simple, space",
        "StepsDirection / bool / f32 · Horizontal",
        "Choose horizontal/vertical, centered content, simple style, or fixed spacing.",
        "选择水平/垂直、居中、简单样式或固定间距。",
    ),
    (
        "process_status, finish_status",
        "StepStatus · Process / Finish",
        "Choose automatic current and completed statuses.",
        "选择自动当前与完成状态。",
    ),
    (
        "Steps::status_color",
        "StepStatus, Hsla · theme",
        "Override wait/process/finish/error/success colors per instance; the theme color is the default.",
        "按实例覆盖等待、进行、完成、错误与成功颜色；默认为主题色。",
    ),
    (
        "StepItem::new, description, icon, status",
        "SharedString / Icon / StepStatus · unset",
        "Set title, description, custom icon, or explicit status.",
        "设置标题、描述、自定义图标或显式状态。",
    ),
];
const STEPS_EVENTS: &[Row] = &[(
    "onchange",
    "usize, usize, &mut App",
    "The controlled active index changes.",
    "受控 active 索引变化时触发。",
)];
const TABS: &[Row] = &[
    (
        "el_tabs(), Tabs::new, id, pane",
        "ElementId / TabPane · call site",
        "Create tabs and append panes in order.",
        "创建标签页并按顺序添加面板。",
    ),
    (
        "active, default_value, kind, position, stretch",
        "TabValue / TabsType / TabsPosition / bool · Top",
        "Choose controlled/default selection, line/card/border-card/pill, four positions, and stretch.",
        "选择受控/默认选中、线条/卡片/边框卡片/胶囊、四向与拉伸。",
    ),
    (
        "header_only",
        "bool · false",
        "Render only the animated tab strip and let the host place the body, useful for a shared configuration header.",
        "仅渲染带动画的标签条，由宿主放置正文；适合共享配置页眉。",
    ),
    (
        "active_color",
        "Hsla · primary",
        "Override the active tab text, indicator, and hover color.",
        "覆盖活动标签的文字、指示条与悬停颜色。",
    ),
    (
        "inactive_color, active_background, header_background, content_background, border_color",
        "Hsla · semantic roles",
        "Override tab text plus the card/pill strip, selected surface, pane/content, and borders for custom palettes.",
        "为自定义配色覆盖标签文字，以及卡片/胶囊标签条、选中表面、内容区域与边框颜色。",
    ),
    (
        "line indicator",
        "automatic · 0.3 s",
        "Line tabs draw a full-width 2 px track and slide a 2 px active bar from the previous tab to the selected one; card variants use borders and hide the bar.",
        "线条标签绘制整宽 2 px 轨道，活动条从上一个标签滑动到新标签；卡片变体使用边框并隐藏活动条。",
    ),
    (
        "horizontal overflow",
        "automatic · 0.25 s",
        "When the strip exceeds its width, previous/next buttons scroll by 80% of the viewport. Selecting a tab near an edge animates the strip to reveal the next tab in the direction of travel without fighting manual scrolling.",
        "标签条超出宽度时显示前后按钮，每次滚动视口 80%；在边缘选择标签时以 0.25 s 动画显露同方向的相邻标签，且不覆盖手动滚动。",
    ),
    (
        "closable, addable, editable, before_leave",
        "bool / handler · false",
        "Configure editing and synchronous switch interception.",
        "配置编辑与同步切换拦截。",
    ),
    (
        "TabPane::new, content, disabled, closable, lazy",
        "TabValue / IntoElement / bool · false",
        "Set string/number name, label, native content, disabled/close/lazy behavior.",
        "设置字符串/数字名称、标签、原生内容与禁用/关闭/懒加载行为。",
    ),
];
const TABS_EVENTS: &[Row] = &[
    (
        "ontabclick, onchange",
        "TabValue, &mut Window, &mut App / TabValue, &mut App",
        "A tab is clicked, or the active pane changes.",
        "标签被点击，或当前面板变化时触发。",
    ),
    (
        "onremove, onadd",
        "TabValue, &mut Window, &mut App / &mut Window, &mut App",
        "A close or add control is activated; the caller updates the pane list.",
        "关闭或添加控件被激活；调用方负责更新面板列表。",
    ),
];

const TOOLTIP: &[Row] = &[
    (
        "el_tooltip(), Tooltip::new, id, child, content",
        "ElementId / IntoElement · call site",
        "Wrap a trigger and supply text or native tooltip content.",
        "包装触发器并设置文本或原生提示内容。",
    ),
    (
        "placement, fallback_placements, offset",
        "PopupPlacement / f32 · Bottom / 12",
        "Choose one of twelve placements, fallback order, and trigger distance.",
        "选择十二向定位、回退顺序与触发器距离。",
    ),
    (
        "effect, trigger, visible, disabled",
        "TooltipEffect / TooltipTrigger / bool · Dark / Hover",
        "Choose dark/light, hover/click/focus/contextmenu, controlled visibility, or disabled state.",
        "选择深色/浅色、悬停/点击/聚焦/右键、受控显隐或禁用状态。",
    ),
    (
        "focus_handle",
        "FocusHandle · unset",
        "For focus triggering, bind the real trigger or an ancestor so entry and exit follow descendant focus.",
        "用于聚焦触发：绑定真实触发器或其祖先容器，让进入与离开跟随后代焦点。",
    ),
    (
        "show_arrow, enterable, width, padding",
        "bool / f32 · true / true / unset / 5×11",
        "Configure arrow, pointer-enterable content, width, and surface padding.",
        "配置箭头、指针可进入内容、宽度与表面内边距。",
    ),
    (
        "show_after, hide_after, auto_close",
        "Duration · 0 / 200 ms / 0",
        "Delay appearance, delay disappearance, or auto-close after a timeout.",
        "延迟出现、延迟消失或超时自动关闭。",
    ),
    (
        "accessibility_label",
        "SharedString · unset",
        "Name the popup for assistive technology.",
        "为辅助技术命名浮层。",
    ),
];
const TOOLTIP_EVENTS: &[Row] = &[(
    "onshow, onhide",
    "&mut App",
    "The tooltip becomes visible or closes.",
    "提示显示或关闭时触发。",
)];
const POPOVER: &[Row] = &[
    (
        "el_popover(), Popover::new, id, child",
        "ElementId / IntoElement · call site",
        "Create a popover around a native trigger.",
        "围绕原生触发器创建弹出框。",
    ),
    (
        "title, content, width",
        "SharedString / IntoElement / f32 · 150",
        "Set the title, rich body, and minimum width.",
        "设置标题、富正文与最小宽度。",
    ),
    (
        "max_height",
        "f32 · unset",
        "Cap the content height in logical pixels and scroll taller content inside an internal scrollbar; unset is bounded only by the window height.",
        "限制内容最大高度（逻辑像素），超出时通过内部滚动条滚动；不设置时仅受窗口高度约束。",
    ),
    (
        "placement, effect, trigger, visible, disabled",
        "PopupPlacement / TooltipEffect / TooltipTrigger / bool · Bottom / Light / Hover",
        "Configure geometry, theme, activation, controlled visibility, and disabled state.",
        "配置几何、主题、触发、受控显隐与禁用状态。",
    ),
    (
        "offset, show_arrow, enterable",
        "f32 / bool · 0 / true / true",
        "Configure distance, arrow, and pointer-enterable content.",
        "配置距离、箭头与指针可进入内容。",
    ),
    (
        "show_after, hide_after, auto_close, accessibility_label",
        "Duration / SharedString · 0 / 200 ms / 0",
        "Configure timing and the accessible popup name.",
        "配置计时与辅助技术名称。",
    ),
];
const POPOVER_EVENTS: &[Row] = &[(
    "onshow, onhide",
    "&mut App",
    "The popover becomes visible or closes.",
    "弹出框显示或关闭时触发。",
)];
const POPCONFIRM: &[Row] = &[
    (
        "el_popconfirm(), Popconfirm::new, id, child, title",
        "ElementId / IntoElement / SharedString · call site",
        "Create a click-triggered confirmation around a native action.",
        "围绕原生操作创建点击触发的确认气泡。",
    ),
    (
        "confirm_text, cancel_text, confirm_type, cancel_type",
        "SharedString / ButtonType · localized / Primary / text",
        "Customize action labels and semantic button types; Default renders text.",
        "自定义操作文字与语义按钮类型；Default 渲染文字按钮。",
    ),
    (
        "icon_color, hide_icon, width, placement, effect",
        "u32 / bool / f32 / PopupPlacement / TooltipEffect · #f90 / false / 150 / Bottom / Light",
        "Configure warning icon, geometry, and theme.",
        "配置警告图标、几何与主题。",
    ),
    (
        "visible, disabled, hide_after, accessibility_label",
        "bool / Duration / SharedString · unset / false / 200 ms",
        "Configure controlled visibility, disabled state, close delay, and accessible name.",
        "配置受控显隐、禁用、关闭延迟与辅助技术名称。",
    ),
];
const CHART: &[Row] = &[
    (
        "el_line_chart, el_bar_chart, el_pie_chart, id",
        "Chart / ElementId",
        "Create a plot. Assign unique IDs to plots sharing a parent.",
        "创建图表；同级图表应使用不同 ID。",
    ),
    (
        "labels, series, ChartSeries::new, ChartSeries::with_gaps, color",
        "labels / ChartSeries / Option<f64> / Hsla",
        "Align series samples to category labels; missing and non-finite values are gaps.",
        "将系列数值与分类标签对齐；缺失和非有限值视为空缺。",
    ),
    (
        "height, legend, empty_text, accessibility_label, format_value",
        "220 px / true / — / None / f64::to_string",
        "Control plot height, legend, empty text, accessible name and number formatting.",
        "设置绘图区高度、图例、空态、无障碍名称和数值格式。",
    ),
    (
        "smooth, horizontal, bar_layout, inner_radius",
        "false / false / Grouped / 0",
        "Smooth lines, orient or stack bars, or make a doughnut. Pie uses only the first series; hover for value/share and click to pop a slice outward.",
        "平滑折线、调整柱形方向或堆叠，或绘制环形图。饼图只使用首个系列，悬停查看数值和占比，点击扇区可弹出。",
    ),
    (
        "secondary_line",
        "None / ChartSeries + fn(f64) → String",
        "Vertical bars only: overlay a line on an independent right axis, with a shared category tooltip.",
        "仅用于竖向柱状图：在独立的右轴叠加折线，与柱形共用分类提示。",
    ),
    (
        "legend_position, legend_align, legend",
        "Bottom / Start / true",
        "Place the legend top/bottom/left/right and align it. Click a legend item to hide its series or pie slice; side legends page with ▲/▼.",
        "设置图例上下左右位置与对齐方式。点击图例可隐藏对应系列或饼图扇区；侧边图例使用 ▲/▼ 分页。",
    ),
    (
        "pie_sort, pie_max_slices, pie_other_label",
        "PieSort / usize / SharedString",
        "Sort pie slices by value and merge the tail into one aggregated slice without losing label/value pairing.",
        "按数值排序饼图扇区，并把尾部合并为一个聚合扇区，同时保证名称与数值对应。",
    ),
    (
        "data_zoom, smooth, horizontal, bar_layout, inner_radius",
        "Option<bool> / false / false / Grouped / 0",
        "Dense vertical bars keep at least 3 px at 1×, scroll horizontally, and expose a draggable data zoom with 1×–32× zoom controls.",
        "密集竖向柱状图在 1× 下保持至少 3px 柱宽，可横向滚动，并提供可拖动的 dataZoom 与 1×–32× 缩放按钮。",
    ),
];

const PROGRESS: &[Row] = &[
    (
        "el_progress(percentage), Progress::new, id",
        "f32 / ElementId · call site",
        "Create a progress bar; percentages outside 0-100 are clamped.",
        "创建进度条；超出 0-100 的百分比会被钳制。",
    ),
    (
        "percentage, progress_type, circle",
        "f32 / ProgressType / f32 · 0 / Line / 100",
        "Set the controlled value and choose a line bar or a circular ring with an outer diameter.",
        "设置受控值与线形条或指定外径的环形。",
    ),
    (
        "stroke_width, show_text, text, format",
        "f32 / bool / SharedString / Fn(f32) -> SharedString",
        "Set the bar/ring thickness, hide the label, or replace/format the percentage text.",
        "设置条/环厚度、隐藏标签，或替换/格式化百分比文本。",
    ),
    (
        "text_inside, indeterminate, duration",
        "bool / bool / f32 · false / false / 3 s",
        "Place text inside the line bar or enable bounded indeterminate motion.",
        "将文字放入线形条内，或启用有界的不确定进度动画。",
    ),
    (
        "striped, striped_flow",
        "bool · false",
        "Overlay static stripes or animate them; motion stops for reduced motion/inactive windows.",
        "叠加静态条纹或使其流动；减少动效或窗口非活动时停止。",
    ),
    (
        "status, color",
        "ProgressStatus / Hsla · Default / primary",
        "Apply success, warning, exception, or an explicit color; status wins over color.",
        "应用成功、警告、异常或显式颜色；状态色优先于自定义色。",
    ),
];
const PROGRESS_EVENTS: &[Row] = &[(
    "none",
    "-",
    "Progress is fully controlled; there are no events.",
    "进度条完全受控，没有事件。",
)];
const POPCONFIRM_EVENTS: &[Row] = &[(
    "onconfirm, oncancel",
    "&mut Window, &mut App",
    "The corresponding action is activated; the popup then closes.",
    "对应操作被激活；随后关闭气泡。",
)];

pub(super) fn render(page: Page, locale: Locale) -> Space {
    let zh = locale == Locale::SimplifiedChinese;
    let (api, events): (&[Row], &[Row]) = match page {
        Page::Init => (INIT, &[]),
        Page::Button => (BUTTON, BUTTON_EVENTS),
        Page::Icon => (ICON, &[]),
        Page::Container => (CONTAINER, &[]),
        Page::Empty => (EMPTY, &[]),
        Page::Pagination => (
            PAGINATION,
            &[(
                "onchange",
                "usize, &mut Window, &mut App",
                "The requested 1-based page.",
                "请求的从 1 开始的页码。",
            )],
        ),
        Page::Layout => (LAYOUT, &[]),
        Page::Link => (LINK, LINK_EVENTS),
        Page::Text => (TEXT, &[]),
        Page::Marquee => (MARQUEE, &[]),
        Page::Scrollbar => (SCROLLBAR, SCROLLBAR_EVENTS),
        Page::Splitter => (SPLITTER, SPLITTER_EVENTS),
        Page::Space => (SPACE, &[]),
        Page::Avatar => (AVATAR, AVATAR_EVENTS),
        Page::Badge => (BADGE, &[]),
        Page::Card => (CARD, &[]),
        Page::SettingsList => (SETTINGS_LIST, SETTINGS_LIST_EVENTS),
        Page::Statistic => (STATISTIC, &[]),
        Page::Chart => (CHART, &[]),
        Page::Skeleton => (SKELETON, &[]),
        Page::Timeline => (TIMELINE, &[]),
        Page::Result => (RESULT, &[]),
        Page::Collapse => (COLLAPSE, COLLAPSE_EVENTS),
        Page::Image => (IMAGE, IMAGE_EVENTS),
        Page::Carousel => (CAROUSEL, CAROUSEL_EVENTS),
        Page::Calendar => (CALENDAR, CALENDAR_EVENTS),
        Page::Tour => (TOUR, TOUR_EVENTS),
        Page::InfiniteScroll => (INFINITE_SCROLL, INFINITE_SCROLL_EVENTS),
        Page::Table => (TABLE, TABLE_EVENTS),
        Page::Tag => (TAG, TAG_EVENTS),
        Page::Menu => (MENU, MENU_EVENTS),
        Page::TitleBar => (TITLEBAR, TITLEBAR_EVENTS),
        Page::Breadcrumb => (BREADCRUMB, &[]),
        Page::Dropdown => (DROPDOWN, DROPDOWN_EVENTS),
        Page::Steps => (STEPS, STEPS_EVENTS),
        Page::Tabs => (TABS, TABS_EVENTS),
        Page::Loading => (LOADING, &[]),
        Page::Alert => (ALERT, ALERT_EVENTS),
        Page::Dialog => (DIALOG, DIALOG_EVENTS),
        Page::Drawer => (DRAWER, DRAWER_EVENTS),
        Page::Message => (MESSAGE, MESSAGE_EVENTS),
        Page::Notification => (NOTIFICATION, NOTIFICATION_EVENTS),
        Page::Tooltip => (TOOLTIP, TOOLTIP_EVENTS),
        Page::Popover => (POPOVER, POPOVER_EVENTS),
        Page::Popconfirm => (POPCONFIRM, POPCONFIRM_EVENTS),
        Page::Progress => (PROGRESS, PROGRESS_EVENTS),
        Page::Switch => (SWITCH, SWITCH_EVENTS),
        Page::Checkbox => (CHECKBOX, CHECKBOX_EVENTS),
        Page::Radio => (RADIO, RADIO_EVENTS),
        Page::Rate => (RATE, RATE_EVENTS),
        Page::Slider => (SLIDER, SLIDER_EVENTS),
        Page::Input => (INPUT, INPUT_EVENTS),
        Page::InputNumber => (INPUT_NUMBER, INPUT_NUMBER_EVENTS),
        Page::Capsule => (CAPSULE, CAPSULE_EVENTS),
        Page::Select => (SELECT, SELECT_EVENTS),
        Page::AutoComplete => (AUTO_COMPLETE, AUTO_COMPLETE_EVENTS),
        Page::ColorPicker => (COLOR_PICKER, COLOR_PICKER_EVENTS),
        Page::TimePicker => (TIME_PICKER, TIME_PICKER_EVENTS),
        Page::DatePicker => (DATE_PICKER, DATE_PICKER_EVENTS),
        Page::Cascader => (CASCADER, CASCADER_EVENTS),
        Page::Tree => (TREE, TREE_EVENTS),
        Page::TreeSelect => (TREE_SELECT, TREE_SELECT_EVENTS),
        Page::Transfer => (TRANSFER, TRANSFER_EVENTS),
        Page::MessageBox => (MESSAGE_BOX, MESSAGE_BOX_EVENTS),
        Page::Form => (FORM, FORM_EVENTS),
        Page::FilePicker => (FILE_PICKER, FILE_PICKER_EVENTS),
        Page::ScenarioForm | Page::ScenarioTable => (SCENARIOS, SCENARIOS_EVENTS),
    };
    let table = |key: &'static str, headers: [&'static str; 3], rows: &[Row]| {
        div().debug_selector(move || format!("{key}-table")).child(
            el_table(rows.iter().copied())
                .id(key)
                .border(true)
                // Each concrete API/event table copies its own Markdown, including
                // the header row, through the shared Table clipboard path.
                .copyable(true)
                .column(
                    Column::new(headers[0])
                        .min_width(180.)
                        // The monospace render is visual only; `text` keeps the
                        // name available to Markdown copy and export.
                        .text(|row: &Row, _| row.0.into())
                        .render(|row: &Row, _| {
                            div()
                                .font_family("monospace")
                                .child(row.0)
                                .into_any_element()
                        }),
                )
                .column(
                    Column::new(headers[1])
                        .min_width(170.)
                        .text(|row: &Row, _| row.1.into()),
                )
                .column(
                    Column::new(headers[2])
                        .min_width(200.)
                        .text(
                            move |row: &Row, _| {
                                if zh { row.3.into() } else { row.2.into() }
                            },
                        ),
                ),
        )
    };
    let heading = |label| el_text().large().bold(true).label(label);
    crate::demo::stack(12.)
        .child(heading("API"))
        .child(table("api", if zh { ["名称", "类型 · 默认值", "说明"] } else { ["Name", "Type · Default", "Description"] }, api))
        .when(page == Page::Tag, |el| {
            el.child(heading("CheckTag API"))
                .child(table("check-tag-api", if zh { ["名称", "类型 · 默认值", "说明"] } else { ["Name", "Type · Default", "Description"] }, CHECK_TAG))
        })
        .when(page == Page::Checkbox, |el| {
            el.child(heading("CheckboxGroup API"))
                .child(table("checkbox-group-api", if zh { ["名称", "类型 · 默认值", "说明"] } else { ["Name", "Type · Default", "Description"] }, CHECKBOX_GROUP))
        })
        .when(page == Page::Radio, |el| {
            el.child(heading("RadioGroup API"))
                .child(table("radio-group-api", if zh { ["名称", "类型 · 默认值", "说明"] } else { ["Name", "Type · Default", "Description"] }, RADIO_GROUP))
        })
        .when(page == Page::Splitter, |el| {
            el.child(heading("SplitterPanel API"))
                .child(table("splitter-panel-api", if zh { ["名称", "类型 · 默认值", "说明"] } else { ["Name", "Type · Default", "Description"] }, SPLITTER_PANEL))
        })
        .child(heading(if zh { "事件" } else { "Events" }))
        .when(events.is_empty(), |el| {
            el.child(
                div()
                    .debug_selector(|| "api-no-events".into())
                    .child(if zh { "无事件" } else { "No events." }),
            )
        })
        .when(!events.is_empty(), |el| el.child(table("api-events", if zh { ["事件", "参数", "触发条件"] } else { ["Event", "Parameters", "When it fires"] }, events)))
        .when(page == Page::Pagination, |el| el.child(if zh { "原生差异：layout 按逗号解析，sizes 使用原生 Select，jumper 支持失焦提交与 Go 按钮；page-count 直传、popper 配置与命令式 exposes 未映射。" } else { "Native differences: layout is comma-parsed, sizes uses the native Select, and jumper commits on blur or through Go. Direct page-count, popper configuration, and imperative exposes are not mapped." }))
        .when(page == Page::Form, |el| el.child(if zh { "原生差异：使用共享 FormState 句柄与字符串/数值模型，支持 change/blur 触发校验、可取消异步校验、首错聚焦与行内错误；未移植嵌套属性路径、自动字段注册与命令式 focus/blur。InputNumber 可用 form_field 直接绑定。" } else { "Native differences: a shared FormState handle and string/numeric model support change/blur validation, cancellable async checks, first-error focus, and inline errors; nested paths, automatic field registration, and imperative focus/blur are not mapped. InputNumber binds directly through form_field." }))
        .when(page == Page::FilePicker, |el| el.child(if zh { "这是窗口内原生选择器，直接读取宿主文件系统；确认后由 onpick 返回 Vec<PathBuf>，不打开系统文件对话框。" } else { "This is an in-window native picker that reads the host filesystem directly; confirmation returns Vec<PathBuf> through onpick without opening a system file dialog." }))
        .when(page == Page::Transfer, |el| el.child(if zh { "原生差异：支持静态数据、文本标签、自定义页脚与空态；未移植属性别名、自定义项目渲染、虚拟滚动与命令式 panel/query exposes。" } else { "Native differences: static data, text labels, custom footers, and empty states are supported; prop aliases, custom item rendering, virtual scrolling, and imperative panel/query exposes are not mapped." }))
        .when(page == Page::Tree, |el| el.child(if zh { "原生差异：勾选支持父子级联与半选；懒加载为同步 load 回调；拖拽只上报有效移动，由宿主更新数据；未移植异步节点加载、拖拽排序与命令式 exposes。" } else { "Native differences: checkboxes cascade with indeterminate parents; lazy loading uses a synchronous load callback; drag/drop reports valid moves for the host to apply. Async node loading, drag sorting, and imperative exposes are not mapped." }))
        .when(page == Page::TreeSelect, |el| el.child(if zh { "原生差异：支持静态/懒加载树、节点键值、option_render 与可见行虚拟化；未移植 cache-data、命令式 tree/select exposes 与自定义 popper 配置。" } else { "Native differences: static/lazy trees, node-key values, option_render, and viewport-only rows are supported; cache-data, imperative tree/select exposes, and custom popper configuration are not mapped." }))
        .when(page == Page::Cascader, |el| el.child(if zh { "原生差异：支持静态/懒加载选项、叶节点或严格父节点选择、自定义过滤、完整路径标签、option_render 与列虚拟化；未移植折叠标签提示、命令式 exposes 与自定义 popper 配置。" } else { "Native differences: static/lazy options, leaf or strict parent selection, custom filtering, full path labels, option_render, and column virtualization are supported; collapse-tag tooltips, imperative exposes, and custom popper configuration are not mapped." }))
        .when(page == Page::DatePicker, |el| el.child(if zh { "原生差异：使用字符串而非 Date 对象；支持日期/范围/月/年/季度/周与多选，但尚未提供 datetime 时间面板、shortcuts、DOM slots、popper 配置与命令式 exposes。" } else { "Native differences: values are strings rather than Date objects; date/range/month/year/quarter/week and multiple selection are supported, but datetime time panels, shortcuts, DOM slots, popper configuration, and imperative exposes are not mapped yet." }))
        .when(page == Page::TimePicker, |el| el.child(if zh { "原生差异：支持单选时间、HH:mm/HH:mm:ss、禁用时/分/秒与键盘跳过禁用值；未移植范围模式、自定义 popper 配置与命令式 exposes。" } else { "Native differences: single-time picking, HH:mm/HH:mm:ss, disabled hours/minutes/seconds, and keyboard skipping are supported; range mode, custom popper configuration, and imperative exposes are not mapped." }))
        .when(page == Page::ColorPicker, |el| el.child(if zh { "原生差异：支持 SV、连续色相渐变、Alpha、预设、文本颜色输入、Hex/RGB/RGBA、清空/确认；未移植自定义 popper 配置与命令式 exposes，拖动仅在指针停留于控件上时跟踪。" } else { "Native differences: SV, a continuous hue gradient, alpha, presets, text color input, Hex/RGB/RGBA, and clear/confirm are supported; custom popper configuration and imperative exposes are not mapped, and dragging is tracked only while the pointer remains over the control." }))
        .when(page == Page::AutoComplete, |el| el.child(if zh { "原生差异：建议使用 AutoCompleteOption 类型而非任意记录；未移植自定义建议渲染、debounce、placement/popper 配置与命令式 exposes。远程搜索由 fetch_method 驱动。" } else { "Native differences: suggestions use the AutoCompleteOption type instead of arbitrary records; custom suggestion rendering, debounce, placement/popper configuration, and imperative exposes are not mapped. Remote search is caller-driven through fetch_method." }))
        .when(page == Page::Select, |el| el.child(if zh { "原生差异：多选值在字段内显示为可移除标签（前三个，其余折叠为 +N 计数），过滤时临时显示查询；Backspace 移除最后一个可移除值并通过 onremove 报告。远程搜索由 filter_method/debounce 驱动，option_render 可自定义选项内容，+N 摘要带隐藏值提示与无障碍名称；命令式 focus/blur 未移植。" } else { "Native differences: multiple values render as removable tag chips inside the field (first three, remaining collapsed to +N with a hidden-value tooltip and accessible label); filtering temporarily shows the query. Backspace removes the last removable value and reports it through onremove. Remote search uses filter_method/debounce and option_render customizes option content; imperative focus/blur is not mapped." }))
        .when(page == Page::Capsule, |el| el.child(if zh { "这是独立组件，不是 RadioGroup 的圆形单选样式：它保留连通胶囊几何，颜色使用本库 Element Plus 主题。选项使用原生 Tab 顺序与 Enter/Space 激活，不提供方向键组导航。" } else { "This is an independent component rather than RadioGroup's circular radio style: it keeps the connected capsule geometry while resolving colors through this crate's Element Plus theme. Options use native Tab order and Enter/Space activation; arrow-key group navigation is not provided." }))
        .when(page == Page::InputNumber, |el| el.child(if zh { "原生差异：formatter 接收 f64，parser 返回待解析文本；name、inputmode、tabindex 与命令式 focus/blur 暂未映射；form_field 可把输入、步进与失焦接入 FormState 的 change/blur 校验。反向 min/max 收敛到 min，精度最多使用 f64 的 15 位有效小数。" } else { "Native differences: formatter receives an f64 and parser returns text to parse; name, inputmode, tabindex, and imperative focus/blur are not mapped yet; form_field connects input, stepping, and blur to FormState change/blur validation. An inverted min/max range collapses to min, and precision uses at most f64's 15 useful decimal places." }))
        .when(page == Page::Alert, |el| el.child(if zh { "原生差异：内容使用 GPUI 元素而非 HTML；关闭按钮使用桌面按钮命中区域，未移植 Vue transition 类与 CSS class。" } else { "Native differences: content uses GPUI elements instead of HTML; the close control uses a desktop button hit area, and Vue transition classes/CSS classes are not mapped." }))
        .when(page == Page::Dialog, |el| el.child(if zh { "原生差异：需挂载到窗口根级；提供拖动、模态内 Tab 循环与焦点恢复、受控关闭生命周期、异步关闭确认与自绘动画，未移植 open/close delay、自定义 transition 配置、DOM Teleport 与 z-index；浮层归属按窗口层级管理。" } else { "Native differences: mount at the window root; dragging, modal Tab looping and focus restoration, a controlled close lifecycle, async close confirmation, and native animation are provided, while open/close delays, custom transition configuration, DOM Teleport, and z-index are not mapped; popup layers are ordered per window instead." }))
        .when(page == Page::Drawer, |el| el.child(if zh { "原生差异：需挂载到窗口根级；支持四向、像素/百分比尺寸、焦点进入、Tab 焦点循环与恢复、受控关闭生命周期和内部滚动；未移植可调整大小、open/close delay、DOM Teleport 与 z-index，但浮层归属按窗口层级管理。" } else { "Native differences: mount at the window root; four directions, pixel/percentage sizing, focus entry, Tab focus looping/restoration, controlled close lifecycle, and internal scrolling are supported. Resizing, open/close delays, DOM Teleport, and z-index are not mapped; popup layers are ordered per window instead." }))
        .when(page == Page::Message, |el| el.child(if zh { "原生差异：使用 MessageState 句柄而非全局 Vue 服务；支持计时、分组、位置与关闭，未移植 HTML 字符串、自定义 class、appendTo 与全局 z-index。" } else { "Native differences: a MessageState handle replaces the global Vue service; timers, grouping, placement, and closing are supported, while HTML strings, custom classes, appendTo, and global z-index are not mapped." }))
        .when(page == Page::Notification, |el| el.child(if zh { "原生差异：使用 NotificationState 句柄而非全局 Vue 服务；支持计时、悬停暂停、进度与角落定位，未移植 HTML 字符串、自定义 class、appendTo 与全局 z-index。" } else { "Native differences: a NotificationState handle replaces the global Vue service; timers, hover pause, progress, and corner placement are supported, while HTML strings, custom classes, appendTo, and global z-index are not mapped." }))
        .when(page == Page::Tooltip, |el| el.child(if zh { "原生差异：使用 GPUI 锚点定位与路径箭头，不依赖 DOM Teleport；支持十二向、回退、延迟与四种触发，但未移植 HTML 字符串、popper.js 选项、虚拟触发器、singleton、自定义 class/style 与全局 z-index；进入淡入，关闭即时移除。" } else { "Native differences: positioning and arrows use GPUI anchors and paths instead of DOM Teleport; twelve placements, fallbacks, delays, and four triggers are supported, while HTML strings, popper.js options, virtual triggering, singleton mode, custom classes/styles, and global z-index are not mapped. Entry fades in; closing removes the popup immediately." }))
        .when(page == Page::Popover, |el| el.child(if zh { "原生差异：Popover 复用原生 Tooltip；支持标题、富内容、150 px 最小宽度与嵌套操作，未移植 HTML 字符串、虚拟引用、指令用法、popper.js 选项、自定义 class/style 与全局 z-index。" } else { "Native differences: Popover reuses native Tooltip; titles, rich content, a 150 px minimum width, and nested actions are supported, while HTML strings, virtual references, directive usage, popper.js options, custom classes/styles, and global z-index are not mapped." }))
        .when(page == Page::Popconfirm, |el| el.child(if zh { "原生差异：Popconfirm 复用原生 Tooltip 的 click 触发；支持警告图标、按钮类型、确认/取消与自动关闭，未移植虚拟引用、popper.js 选项、自定义 class/style 与全局 z-index。" } else { "Native differences: Popconfirm reuses native Tooltip's click trigger; warning icon, button types, confirm/cancel, and automatic closing are supported, while virtual references, popper.js options, custom classes/styles, and global z-index are not mapped." }))
        .when(page == Page::Breadcrumb, |el| el.child(if zh { "原生差异：href 通过平台处理器打开，onclick 用于应用内导航；未移植 Vue Router 的 replace 历史语义与任意路由对象。最后一级自动使用普通文字色。" } else { "Native differences: href opens through the platform handler and onclick serves in-app navigation; Vue Router replace history semantics and arbitrary route objects are not mapped. The last level automatically uses regular text color." }))
        .when(page == Page::Dropdown, |el| el.child(if zh { "原生差异：复用原生 Tooltip 与窗口键控状态；支持 hover/click/contextmenu、150 ms 延迟、三档尺寸、禁用/分隔项、command、hide-on-click、键盘与 split-button。未移植虚拟引用、popper.js 选项、自定义 class/style、全局 z-index 与命令式 handleOpen/handleClose；visible 提供受控显隐。" } else { "Native differences: native Tooltip and window-keyed state are reused; hover/click/contextmenu, 150 ms delays, three sizes, disabled/divided items, command, hide-on-click, keyboard navigation, and split-button are supported. Virtual references, popper.js options, custom classes/styles, global z-index, and imperative handleOpen/handleClose are not mapped; visible provides controlled visibility." }))
        .when(page == Page::Steps, |el| el.child(if zh { "原生差异：使用像素 space，不支持百分比字符串；连接线进度即时切换，不重放上游按步数延迟的 150 ms 动画。simple 模式固定为横向，忽略 description、direction、align-center 与 space。" } else { "Native differences: space is pixel-based rather than a percentage string; connector progress changes immediately instead of replaying upstream's per-step 150 ms delay. Simple mode is horizontal and ignores description, direction, align-center, and space." }))
        .when(page == Page::Tabs, |el| el.child(if zh { "原生差异：before-leave 为同步谓词，未移植 Promise；active bar 为滑动动画，横向溢出使用前后滚动按钮；未移植拖拽排序、自定义 add-icon 与命令式 tabNavRef。onremove/onadd 只报告事件，调用方负责更新 panes。" } else { "Native differences: before-leave is a synchronous predicate rather than a Promise; the active bar animates and horizontal overflow uses previous/next scroll buttons. Drag sorting, custom add-icon, and imperative tabNavRef are not mapped. onremove/onadd report events and the caller updates panes." }))
        .when(page == Page::Loading, |el| el.child(if zh { "这是声明式原生遮罩，不提供 Web Loading 服务的 beforeClose / closed 回调或 DOM 挂载选项。" } else { "This declarative mask does not expose the web Loading service's beforeClose / closed callbacks or DOM mounting options." }))
        .when(page == Page::Link, |el| el.child(if zh { "原生差异：href 由平台处理器打开，没有当前视图导航；target 未移植；布尔 underline 已废弃故未支持；上游 outline: none 改为可见聚焦环。" } else { "Native differences: href opens through the platform handler instead of navigating the current view; target is not reproduced; the deprecated boolean underline is not supported; the upstream outline: none is replaced by a visible focus ring." }))
        .when(page == Page::Text, |el| el.child(if zh { "原生差异：tag 属性没有 GPUI 对应物；isTruncated 是 truncated 在确定宽度下的排版结果而非可监听状态；修饰由 GPUI 的下划线与删除线实现，没有 CSS text-decoration 合并写法。" } else { "Native differences: tag has no GPUI equivalent; isTruncated is the layout effect of truncated under a definite width rather than a watched ref; decorations come from GPUI underline and strikethrough instead of a CSS text-decoration shorthand." }))
        .when(page == Page::Marquee, |el| el.child(if zh { "原生差异：使用自绘字形、单调时钟与显式续帧，GPUI Fast 的缓存 tile 才会持续重绘；普通文本在减少动效或窗口非活动时暂停，ignore_reduced_motion 与 animate_when_inactive 可让工作状态标题继续运行；文本样式继承自父元素，无事件。" } else { "Native differences: glyph painting uses a monotonic clock and explicit frame requests so GPUI Fast keeps cached tiles redrawing. Plain text pauses under reduced motion and while the window is inactive; ignore_reduced_motion and animate_when_inactive keep a working title moving. Text style is inherited from the parent; there are no events." }))
        .when(page == Page::InfiniteScroll, |el| el.child(if zh { "原生差异：上游 v-infinite-scroll 指令已废弃，这里提供声明式原生容器；immediate 在布局后检查一次，宿主负责数据与 loading/finished 状态，内部滚动不向外泄漏。" } else { "Native differences: the upstream v-infinite-scroll directive is deprecated, so this is a declarative native container. immediate checks once after layout; the host owns data and loading/finished state, and internal scrolling does not leak outward." }))
        .when(page == Page::Tour, |el| el.child(if zh { "原生差异：target 使用 Fn(&Window) → Option<Bounds> 提供原生几何；需挂载窗口根层。append-to、z-index、scroll-into-view 与按钮属性对象未映射；遮罩按四块命中区域保留目标孔洞。" } else { "Native differences: target uses Fn(&Window) → Option<Bounds> for native geometry and must be mounted at the window root. append-to, z-index, scroll-into-view, and button-prop objects are not mapped; the mask uses four hit regions to preserve the target hole." }))
        .when(page == Page::Calendar, |el| el.child(if zh { "原生差异：range 表示显示月份范围而非选择范围；controller-type select 与 formatter 未映射，默认使用按钮导航；日期网格支持方向键、Home/End、PageUp/PageDown 与 Enter/Space。" } else { "Native differences: range controls displayed months, not a selection range. Select controllers and formatter are not mapped; button navigation is used. The grid supports arrows, Home/End, PageUp/PageDown, and Enter/Space." }))
        .when(page == Page::Carousel, |el| el.child(if zh { "原生差异：使用轨道位移与显式续帧实现切换；card 类型与 motion-blur 滤镜未映射；减少动效或窗口非活动时停止自动播放。" } else { "Native differences: slide changes use track translation and explicit frame requests. Card type and motion-blur filters are not mapped. Autoplay stops for reduced motion or inactive windows." }))
        .when(page == Page::Image, |el| el.child(if zh { "原生差异：lazy 为延迟一帧的原生加载，不是 Web intersection observer；预览复用 Dialog 的焦点与层级，crossorigin、z-index 与 Web teleport 未映射。" } else { "Native differences: lazy is a native one-frame deferral, not a Web intersection observer. Preview reuses Dialog focus and layer handling; crossorigin, z-index, and Web teleport are not mapped." }))
        .when(page == Page::Collapse, |el| el.child(if zh { "原生差异：before_collapse 为同步谓词，异步 Promise 拦截由宿主自行调度；onchange 在手风琴模式下也返回名称向量；无独立 update 事件。" } else { "Native differences: before_collapse is a synchronous predicate; async Promise gating is scheduled by the host. onchange returns a name vector in accordion mode too; there is no separate update event." }))
        .when(page == Page::Result, |el| el.child(if zh { "原生差异：组件类型命名为 ResultView，避免与 gpui_el::Result 错误别名冲突；插槽映射为 title_content、subtitle_content、icon 与 extra；无事件。" } else { "Native differences: the component type is named ResultView to avoid colliding with the gpui_el::Result error alias. Slots map to title_content, subtitle_content, icon, and extra. There are no events." }))
        .when(page == Page::Timeline, |el| el.child(if zh { "原生差异：时间线使用显式 TimelineItem 列表而非 Vue 插槽注入；节点、连接线与时间戳按桌面逻辑像素绘制；无事件。" } else { "Native differences: timeline uses an explicit TimelineItem list instead of Vue slot injection. Nodes, connectors, and timestamps are drawn in desktop logical pixels. There are no events." }))
        .when(page == Page::Progress, |el| el.child(if zh { "原生差异：indeterminate 与 striped-flow 使用单调时钟和显式续帧；减少动效或窗口非活动时显示静态进度。dashboard 与 stroke-linecap 未映射；不确定进度不暴露 aria-valuenow。" } else { "Native differences: indeterminate and striped-flow use a monotonic clock and explicit frame requests; reduced motion or inactive windows show a static state. Dashboard and stroke-linecap are not mapped. Indeterminate progress omits aria-valuenow." }))
        .when(page == Page::Skeleton, |el| el.child(if zh { "原生差异：throttle 暂未映射，loading 立即切换；动画使用单调时钟与显式续帧，减少动效或窗口非活动时停止；无事件。" } else { "Native differences: throttle is not mapped yet, so loading switches immediately. Animation uses a monotonic clock and explicit frame requests, stopping for reduced motion or inactive windows. There are no events." }))
        .when(page == Page::Statistic, |el| el.child(if zh { "原生差异：value-style 映射为 value_color 与自定义内容；precision 上限 15 位；Countdown 是上游独立组件，本页不重复实现；无事件。" } else { "Native differences: value-style maps to value_color and custom content; precision is capped at 15 digits. Countdown is a separate upstream component and is not duplicated here. There are no events." }))
        .when(page == Page::Card, |el| el.child(if zh { "原生差异：body-style 与 CSS class 未映射，改用 padding、body_max_height 与自定义 GPUI 内容；hover 阴影只响应悬停，非交互卡片不新增 Tab 停靠点；无事件。" } else { "Native differences: body-style and CSS classes are mapped to padding, body_max_height, and custom GPUI content instead. Hover shadow responds to hover only; non-interactive cards do not add a Tab stop. There are no events." }))
        .when(page == Page::Badge, |el| el.child(if zh { "原生差异：徽标挂载与卸载立即完成，不重放上游 el-zoom-in-center；颜色只覆盖背景，文字与边框继续使用主题语义；无事件。" } else { "Native differences: badges mount and unmount immediately without el-zoom-in-center; color overrides only the background while text and border keep semantic theme roles. There are no events." }))
        .when(page == Page::Avatar, |el| el.child(if zh { "原生差异：srcset 未映射，GPUI 使用单个 ImageSource；图像失败时回退到图标、字符或自定义内容，onerror 对当前资源或自定义源只上报一次。text 模式按 CJK 1 字符/ASCII 2 字母生成缩写，并用缩写稳定哈希自动配色。" } else { "Native differences: srcset is not mapped; GPUI uses one ImageSource. Image failure falls back to icon, character, or custom content, and onerror reports once per current resource or custom source. text mode generates one CJK character or two ASCII letters and derives a stable automatic color from those initials." }))
        .when(page == Page::Tag, |el| el.child(if zh { "原生差异：标签挂载与卸载立即完成，不重放上游 el-zoom-in-center 过渡，因此也没有 disable-transitions 属性；color 仅覆盖背景；CheckTag 支持键盘聚焦与触发，上游 span 不支持。" } else { "Native differences: tags mount and unmount immediately without the upstream el-zoom-in-center transition, so there is no disable-transitions property; color overrides only the background; CheckTag is keyboard focusable and activatable, which the upstream span is not." }))
        .when(page == Page::Table, |el| el.child(if zh { "原生差异：表头使用粗体字面配正文文字色；排序、行选择、固定列、树形数据、详情行、合计行、合并单元格与可变行高已支持。列虚拟化未映射：当前固定/弹性列宽与共享表头滚动依赖完整列几何。合并或可变行高会关闭定高行虚拟化与固定列分栏。" } else { "Native differences: headers use the bold face with the body text color. Sorting, row selection, fixed columns, tree data, detail rows, summary rows, merged cells, and variable row heights are supported. Column virtualization is not mapped because fixed/flexible widths and shared header scrolling depend on complete column geometry. Merges or variable row heights disable fixed-row virtualization and fixed-column split panes." }))
        .when(page == Page::Rate, |el| el.child(if zh { "原生差异：图标为 Icon 值而非 Vue 组件，三个级别用数组传入，不支持任意内容；悬停星形没有 1.15 倍缩放（GPUI 无变换动画），但填充仍会预览选择；半星通过裁剪的激活图标叠加实现，而非上游的 decimal 伪元素；分数模板按 Rust f32 显示，3 而不是 3.0；悬停预览存在窗口键控状态中，应用不需要持有。" } else { "Native differences: the icons are Icon values instead of Vue components, so the three levels take an array and arbitrary content is not supported. The hovered star does not scale 1.15x (GPUI has no transform animation), but the fill still previews the selection. The half star is a clipped overlay of the active icon rather than upstream's decimal pseudo element. The score template renders with Rust's f32 display, 3 instead of 3.0. The hover preview lives in window-keyed state, so the application does not own it." }))
        .when(page == Page::Checkbox, |el| el.child(if zh { "原生差异：没有隐藏 checkbox，选中与半选状态用无障碍 toggle 属性（Mixed）与可见焦点环表达；勾选标记使用内置 Element Plus Check 轮廓而非 CSS 边框旋转技巧；分组现在收集受控值数组并支持 min/max、options 与 CheckboxButton，但 true-value/false-value 仍由应用映射；分组不提供上游的方向键导航，用原生 Tab 顺序。" } else { "Native differences: there is no hidden checkbox; checked and indeterminate states use the accessibility toggle attribute (Mixed) and a visible focus ring. The check mark is the bundled Element Plus Check outline rather than a rotated CSS border trick. Groups now collect the controlled value array and support min/max, options, and CheckboxButton, while true-value/false-value remain caller-mapped. Upstream arrow-key group navigation is not reproduced; native Tab order applies." }))
        .when(page == Page::Radio, |el| el.child(if zh { "原生差异：没有隐藏 radio，选中状态用无障碍 toggle 属性与可见聚焦环表达；选中圆点为 4 px 实心圆而非 CSS 伪元素缩放；分组现在收集受控值并支持 options 与 RadioButton；分组不提供上游的方向键导航，用原生 Tab 顺序；重复点击已选中的单选框不触发事件，与上游一致。" } else { "Native differences: there is no hidden radio; the selected state uses the accessibility toggle attribute and a visible focus ring. The selection dot is a 4 px filled circle rather than a scaled CSS pseudo element. Groups now collect the controlled value and support options and RadioButton. Upstream's arrow-key navigation between group items is not reproduced; native Tab order applies instead. Activating the already selected radio fires nothing, like upstream." }))
        .when(page == Page::Switch, |el| el.child(if zh { "原生差异：没有隐藏 checkbox，选中状态用无障碍 toggle 属性与可见聚焦环表达；滑块滑动为 0.2 秒桌面版上游 300 ms 过渡；inline-prompt 显示完整文字并按宽度省略，而不是仅首个字符；active-value/inactive-value 由 onvaluechange 直接报告；before-change 为同步谓词，异步拦截由应用自行调度。" } else { "Native differences: there is no hidden checkbox; the checked state is conveyed with the accessibility toggle attribute and a visible focus ring. The knob slides for 0.2 s, the desktop variant of the upstream 300 ms transition. inline-prompt renders the full text with ellipsis instead of the first character. active-value/inactive-value are reported directly by onvaluechange. before-change is a synchronous predicate; asynchronous gating is the caller's to schedule." }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        IntoElement, KeyDownEvent, KeyUpEvent, Modifiers, MouseButton, Render, ScrollDelta,
        ScrollEvent, ScrollSource, TestAppContext, TouchPhase, VisualTestContext, Window, point,
        px, size,
    };
    use gpui_el::Theme;

    struct ApiHarness {
        page: Page,
        locale: Locale,
    }

    impl Render for ApiHarness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div()
                .w(px(400.))
                .child(super::render(self.page, self.locale))
        }
    }

    fn frame(view: &mut VisualTestContext) {
        view.update(|window, cx| window.draw(cx).clear(cx));
    }

    fn open<'a>(
        cx: &'a mut TestAppContext,
        page: Page,
        locale: Locale,
    ) -> &'a mut VisualTestContext {
        let (_, view) = cx.add_window_view(move |_, cx| {
            locale.set(cx);
            Theme::light().set(cx);
            ApiHarness { page, locale }
        });
        view.simulate_resize(size(px(400.), px(8000.)));
        frame(view);
        view
    }

    fn hover(view: &mut VisualTestContext, position: gpui::Point<gpui::Pixels>) {
        view.simulate_mouse_move(position, None, Modifiers::default());
        frame(view);
    }

    fn clipboard(view: &mut VisualTestContext) -> Option<String> {
        view.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
    }

    fn press(view: &mut VisualTestContext, key: &str) {
        let keystroke = view
            .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
        view.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        view.simulate_event(KeyUpEvent { keystroke });
    }

    fn scroll_horizontally(view: &mut VisualTestContext, position: gpui::Point<gpui::Pixels>) {
        view.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(-120.), px(0.))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        frame(view);
    }

    #[gpui::test]
    fn api_and_event_tables_copy_independently_in_both_languages(cx: &mut TestAppContext) {
        for locale in [Locale::SimplifiedChinese, Locale::English] {
            let zh = locale == Locale::SimplifiedChinese;
            let view = open(cx, Page::Table, locale);
            let api_bounds = view.debug_bounds("api-table").expect("API table");
            let events_bounds = view.debug_bounds("api-events-table").expect("events table");

            hover(view, api_bounds.center());
            let copy = view
                .debug_bounds("table-copy-api")
                .expect("API copy action");
            assert!(
                copy.left() >= api_bounds.left() && copy.right() <= api_bounds.right(),
                "the copy action stays inside the visible table at 400 LP"
            );
            assert!(
                copy.left() >= api_bounds.left() + px(180.),
                "the copy action does not cover the first visible header"
            );
            view.simulate_click(copy.center(), Modifiers::default());
            frame(view);
            let api = clipboard(view).expect("API clipboard");
            assert!(
                api.starts_with(if zh {
                    "| 名称 | 类型 · 默认值 | 说明 |\n| --- | --- | --- |\n"
                } else {
                    "| Name | Type · Default | Description |\n| --- | --- | --- |\n"
                }),
                "API Markdown keeps its localized header: {api}"
            );
            assert!(
                api.contains("| Table::new(rows) |"),
                "the rendered name column is also part of the copied table: {api}"
            );
            assert!(
                api.contains(if zh {
                    "用类型化行数据创建表格"
                } else {
                    "Creates a table over typed rows"
                }),
                "the localized description is copied: {api}"
            );
            assert!(
                !api.contains("Table::onselectionchange"),
                "the API copy does not include event rows: {api}"
            );

            hover(view, events_bounds.center());
            let events_copy = view
                .debug_bounds("table-copy-api-events")
                .expect("event copy action");
            assert!(
                events_copy.left() >= events_bounds.left()
                    && events_copy.right() <= events_bounds.right(),
                "the event copy action stays inside its own table"
            );
            view.simulate_click(events_copy.center(), Modifiers::default());
            frame(view);
            let events = clipboard(view).expect("events clipboard");
            assert!(
                events.starts_with(if zh {
                    "| 事件 | 参数 | 触发条件 |\n| --- | --- | --- |\n"
                } else {
                    "| Event | Parameters | When it fires |\n| --- | --- | --- |\n"
                }),
                "event Markdown keeps its own header: {events}"
            );
            assert!(
                events.contains("Table::onselectionchange"),
                "the event table copies its event rows: {events}"
            );
            assert!(
                !events.contains("Table::new(rows)"),
                "the event copy does not include API rows: {events}"
            );
        }
    }

    #[gpui::test]
    fn narrow_api_table_scrolls_horizontally_while_copy_stays_fixed(cx: &mut TestAppContext) {
        let view = open(cx, Page::Init, Locale::SimplifiedChinese);
        let table = view.debug_bounds("api-table").expect("API table");
        let first_header = view.debug_bounds("table-header-0").expect("first header");
        hover(view, table.center());
        let copy = view.debug_bounds("table-copy-api").expect("copy action");
        assert!(
            copy.left() >= first_header.right(),
            "the copy action sits beside the visible first header"
        );
        // Copy first, then show that the scroll and selection paths still work.
        view.simulate_click(copy.center(), Modifiers::default());
        frame(view);
        assert!(
            clipboard(view).is_some_and(|text| text.starts_with("| 名称 | 类型 · 默认值 | 说明 |")),
            "the narrow table copies before scrolling"
        );
        // The confirmation label widens the badge, so compare the settled
        // bounds while the control stays in the same visible corner.
        let copy = view
            .debug_bounds("table-copy-api")
            .expect("settled copy action");
        let third = view.debug_bounds("table-header-2").expect("third header");
        scroll_horizontally(view, point(px(100.), px(80.)));
        let moved = view
            .debug_bounds("table-header-2")
            .expect("scrolled header");
        assert!(
            moved.left() < third.left(),
            "the shared header scrolls inside the table at 400 LP"
        );
        assert_eq!(
            view.debug_bounds("table-copy-api"),
            Some(copy),
            "the copy action stays outside the horizontal scroll area"
        );

        view.simulate_click(copy.center(), Modifiers::default());
        frame(view);
        let copied = clipboard(view).expect("copy after scrolling");
        assert!(
            copied.starts_with("| 名称 | 类型 · 默认值 | 说明 |"),
            "copy still works after the table scrolls: {copied}"
        );

        // Pointer text selection keeps working and writes plain text, not
        // Markdown, over the same clipboard.
        let cell = view.debug_bounds("table-cell-0-1").expect("type cell");
        let start = point(cell.left() + px(8.), cell.center().y);
        let end = point(cell.left() + px(90.), cell.center().y);
        view.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
        view.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::default());
        view.simulate_mouse_up(end, MouseButton::Left, Modifiers::default());
        frame(view);
        let copy_shortcut = if view.update(|_, cx| cx.platform_info().is_mac()) {
            "cmd-c"
        } else {
            "ctrl-c"
        };
        press(view, copy_shortcut);
        frame(view);
        let selected = clipboard(view).expect("selected text");
        assert!(
            selected.contains("IconPack"),
            "dragging selects cell text: {selected}"
        );
        assert!(
            !selected.starts_with('|'),
            "text selection copies plain text, not the Markdown table: {selected}"
        );
    }

    #[gpui::test]
    fn keyboard_tabs_copy_api_and_events_separately(cx: &mut TestAppContext) {
        let view = open(cx, Page::Table, Locale::English);
        let mut api = None;
        for _ in 0..8 {
            view.update(|window, cx| window.focus_next(cx));
            frame(view);
            press(view, "enter");
            frame(view);
            if let Some(text) = clipboard(view)
                && text.contains("| Name | Type · Default | Description |")
                && text.contains("| Table::new(rows) |")
            {
                api = Some(text);
                break;
            }
        }
        let api = api.expect("Tab and Enter copy the API table");
        assert!(
            !api.contains("Table::onselectionchange"),
            "keyboard copy keeps the API table separate: {api}"
        );

        let mut events = None;
        for _ in 0..8 {
            view.update(|window, cx| window.focus_next(cx));
            frame(view);
            press(view, "enter");
            frame(view);
            if let Some(text) = clipboard(view)
                && text.contains("| Event | Parameters | When it fires |")
                && text.contains("Table::onselectionchange")
            {
                events = Some(text);
                break;
            }
        }
        let events = events.expect("Tab and Enter copy the event table");
        assert!(
            !events.contains("Table::new(rows)"),
            "keyboard copy keeps the event table separate: {events}"
        );
    }

    #[gpui::test]
    fn space_activates_the_focused_copy_action(cx: &mut TestAppContext) {
        let view = open(cx, Page::Init, Locale::English);
        let mut copied = None;
        for _ in 0..6 {
            view.update(|window, cx| window.focus_next(cx));
            frame(view);
            press(view, "space");
            frame(view);
            if let Some(text) = clipboard(view)
                && text.starts_with("| Name | Type · Default | Description |")
            {
                copied = Some(text);
                break;
            }
        }
        let copied = copied.expect("Space activates the focused copy action");
        assert!(
            copied.contains("| el_init!, init |"),
            "the copied API table includes its rendered name column: {copied}"
        );
    }

    #[gpui::test]
    fn api_pages_without_events_have_no_event_table_or_copy_action(cx: &mut TestAppContext) {
        let view = open(cx, Page::Init, Locale::SimplifiedChinese);
        assert!(
            view.debug_bounds("api-table").is_some(),
            "the API table is still shown"
        );
        assert!(
            view.debug_bounds("api-events-table").is_none(),
            "no empty event table is rendered"
        );
        assert!(
            view.debug_bounds("api-no-events").is_some(),
            "the page states that there are no events"
        );
    }

    #[gpui::test]
    fn copy_escapes_pipes_and_flattens_newlines_in_chinese(cx: &mut TestAppContext) {
        struct PipeHarness;
        impl Render for PipeHarness {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(400.)).child(
                    el_table([("中|文\n续", "值")])
                        .id("pipe-copy")
                        .copyable(true)
                        .column(
                            Column::new("名称")
                                .width(120.)
                                .text(|row: &(&str, &str), _| row.0.into()),
                        )
                        .column(
                            Column::new("说明")
                                .width(80.)
                                .text(|row: &(&str, &str), _| row.1.into()),
                        ),
                )
            }
        }
        let (_, view) = cx.add_window_view(|_, cx| {
            Locale::SimplifiedChinese.set(cx);
            Theme::light().set(cx);
            PipeHarness
        });
        view.simulate_resize(size(px(400.), px(600.)));
        frame(view);
        hover(view, point(px(200.), px(60.)));
        let copy = view
            .debug_bounds("table-copy-pipe-copy")
            .expect("copy action");
        view.simulate_click(copy.center(), Modifiers::default());
        frame(view);
        assert_eq!(
            clipboard(view).as_deref(),
            Some("| 名称 | 说明 |\n| --- | --- |\n| 中\\|文 续 | 值 |\n")
        );
    }
}

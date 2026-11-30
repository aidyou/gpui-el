# gpui-el 桌面化审计与改造清单

审计基线：`4111fd1`（`gpui-fast =0.1.19`）。本文覆盖除 `Dialog`、`MessageBox` 外的公开组件，重点记录桌面环境下的交互、密度、系统集成与可访问性问题。它不是发布验收记录；标为“源码”的条目仍需在目标桌面复测。

相关文件：[宪法](CONSTITUTION.md)、[既有整改清单](DESKTOP_AUDIT_BACKLOG.md)、[组件排除清单](COMPONENT_EXCLUSIONS.md)。

## 0. 结论

组件库的架构方向正确：原生 GPUI 绘制，没有 WebView、CSS/JS 运行时，也没有把整页包进圆角卡片。主要问题集中在六类：

1. **指针语言仍是 Web 的。** 控件普遍使用手型指针，禁用态普遍使用禁止符号；原生桌面通常只对链接、文本、缩放和调整尺寸改变指针。
2. **控件密度、字号、圆角没有统一。** Button 28、Input 32、Menu 24、Collapse 48、Select 选项 34、Table 40；字号 13/14/16 混用；输入圆角 8、按钮圆角 5、浮层圆角 4。
3. **系统状态没有接入。** 非活动窗口仍显示品牌色选中；明暗、高对比、减少透明度、系统强调色和滚动条偏好没有统一入口。
4. **浮层默认值已经收敛。** Tooltip 100 ms、浅色、无箭头、宽度上限；Popover/Popconfirm/Dropdown/Menu 默认 Click 并支持键盘打开；Select 仍保留触发器宽度，需继续评估。
5. **复合控件键盘模型不完整。** RadioGroup、Capsule、Carousel、Tabs 关闭、Table/Tree/Menu 键盘滚动跟随、Select/Menu/Tree type-ahead、ContextMenu 键盘入口均有缺口。
6. **命中区过小。** Tag/Tabs 关闭、Carousel 指示器、Scrollbar 拇指、Input 清除、InputNumber 步进按钮等低于桌面可点击目标。

## 1. 共性问题与修复方向

### 1.1 指针策略

涉及 `button.rs`、`menu.rs`、`dropdown.rs`、`select.rs`、`tree.rs`、`tag.rs`、`pagination.rs`、`scrollbar.rs`、`slider.rs`、`collapse.rs`、`carousel.rs`、`calendar.rs`、`color_picker.rs`、`image.rs` 等。

建议：

- 链接、可点击 URL、文本选择、Splitter/Drawer 缩放保留专用指针。
- 按钮、菜单项、列表/Tree/Table 行、Select 选项、Tab、Tag、Pagination、Carousel 指示器、Slider 轨道、Collapse 标题、色板保持默认箭头。
- 删除控件上的手型指针和 `cursor_not_allowed()`；禁用态用现有 disabled 颜色表达。需要解释原因时用说明文字或 tooltip。
- **hover 底色不是同一问题。** macOS 标准 push button 通常没有 hover 填充，但工具栏图标按钮有；Windows 11/Fluent 与 GTK/KDE 按钮通常有 hover。不要为了 macOS 一刀切删除全平台 hover，应按平台和按钮角色区分。链接也不适合直接套按钮规则：macOS/Linux 常见的是保持文字色、用下划线或手型提示；Windows 的 Hyperlink 有独立 hover 语义。建议后续提供按 `InteractionRole`（push button / toolbar button / tag / row / link）解析的 hover 角色，而不是单一颜色函数。

### 1.2 语义度量层

当前尺寸来源分散：

| 角色 | 现状 |
| --- | --- |
| Button | 20 / 28 / 32，字号 11 / 13，圆角 5 |
| Input / Select / DatePicker / Slider / Switch / Pagination | 24 / 32 / 40，字号 12 / 14，输入默认圆角 8 |
| Tabs | 32，字号 14，Pill 圆角 14 |
| Menu（macOS 预设） | 24 行，字号 12 |
| Collapse 标题 | 最小 48 |
| Select 选项行 | 34 |
| Table 行 | 默认 40，Small 32 |
| Transfer 行 | 30 |
| 浮层圆角 | 4 |
| TitleBar | 40 |

建议在 `theme.rs` 增加按语义角色解析的度量层：`field`、`button`、`list_row`、`menu_row`、`section_header`、`popup`、`titlebar`，并提供平台档位。Element Web 尺寸保留为显式预设。字号统一为控制/正文/辅助/标题四档，圆角统一为控件/浮层/窗口三档。

### 1.3 窗口状态与系统设置

- 选中态只有品牌色，没有非活动窗口版本。Table 行选中、Menu 高亮、Tabs 活动项、Tree/Select 选中项在窗口失焦后仍为高亮蓝色。
- `Theme::current` 在没有全局主题时读取窗口外观，但宿主调用 `Theme::set(...)` 后不再跟随明暗变化；没有订阅 `observe_window_appearance`。
- 高对比、减少透明度、系统强调色、滚动条偏好没有统一入口。Menu 的 macOS 高亮写死 `#0a84ff`。
- 焦点环颜色不统一：Button 使用按钮类型 tint，Pagination/Table 使用 primary，部分组件使用 `colors.focus`。

建议：

- 增加 `SemanticColors::inactive_selection`、`inactive_text`，由 `window.is_window_active()` 驱动。
- 增加 `Theme::follow_system(cx)` 或 `Theme::sync_system(cx)`，同步明暗、高对比、减少透明度。
- 增加系统强调色角色；焦点环统一使用 `colors.focus`。
- 字体回退已优先使用 SF Pro / Segoe UI / Noto / Cantarell，方向正确；剩余问题是字号、字重和行高没有统一。

### 1.4 浮层默认值

- Tooltip：Hover、深色、带箭头、可进入，最大宽度接近整个窗口；显示延迟默认 100 ms，可通过 `show_after` 覆盖。macOS 系统 tooltip 的延迟体感很低，不建议使用 400 ms 以上的默认值。
- Popover：Hover，固定 150 px。
- Popconfirm：固定 150 px，按钮为 Small。
- Dropdown/Menu：默认 Click。
- 浮层圆角 4，没有材质和焦点进入/返回约定。
- `TooltipTrigger::Click` 接在 `on_mouse_down`，键盘 Enter/Space 无法打开 Popover/Popconfirm。

建议：

- Tooltip 默认显示延迟保持 50–100 ms（当前 100 ms），浅色、无箭头、最长 320–360 px、默认不可交互；调用方可用 `show_after` 自行覆盖，`Duration::ZERO` 表示立即显示。
- Popover/Popconfirm 默认 Click，宽度 `min 180 / max 360 / auto`，圆角与平台一致。
- 复用 Dropdown 的触发键机制；打开后焦点进入内容，关闭后返回触发器。
- Popconfirm 使用默认按钮尺寸，不使用 Small 承担破坏性确认。

### 1.5 复合控件键盘模型

| 问题 | 位置 |
| --- | --- |
| RadioGroup 每个 Radio 都是 Tab 停靠点，且没有方向键切换 | `radio.rs` |
| Capsule 每个 segment 都是 Tab 停靠点，没有方向键，也没有 Role | `capsule.rs` |
| Carousel 左右箭头只在 hover 时挂载；指示器 30×2 且全是 Tab 停靠点 | `carousel.rs` |
| Tabs 关闭按钮已改为 20×20，活动 Tab 支持 Delete/Backspace | `tabs.rs` |
| Table/Tree/Menu 键盘移动后不会滚动到当前项 | `table.rs`、`tree.rs`、`menu.rs` |
| Table 没有 PageUp/PageDown；Tree/Menu/Select 没有 type-ahead | 同上 |
| ContextMenu 只接鼠标右键，没有 Shift+F10/菜单键 | `tooltip.rs`、`dropdown.rs` |
| Popover/Popconfirm 无焦点进入；Image 预览根节点可聚焦但 click 在子层 | `popover.rs`、`popconfirm.rs`、`image.rs` |

建议采用统一的 roving tabindex 模式：组内一个 Tab 停靠点，方向键移动并选中，Home/End 到两端；列表类控件补 type-ahead 和 `scroll_to_item`；所有弹出层补触发键、焦点进入、Esc 和焦点返回。

### 1.6 命中区

- Tag 关闭 12/14/16 px。
- Tabs 关闭 20×20。
- Carousel 指示器 30×2。
- Scrollbar 拇指宽 6 px。
- Input 清除/密码按钮 14 px 图标，无内边距。
- InputNumber 步进按钮高约 15 px。
- Select 标签移除 10 px 图标。
- Popconfirm 按钮 20 px 高。

建议统一 `HitArea` helper：视觉字形保持小，外层透明内边距扩到 20–24 px；同一组内用 roving focus 避免每个小按钮都占一个 Tab。

## 2. 逐组件意见

### 2.1 窗口、导航与滚动

| 组件 | 问题 | 建议 | 优先级 |
| --- | --- | --- | --- |
| TitleBar | 40 px 全局高度；macOS 原生标题栏 28（带工具栏约 52）；traffic lights 固定 `(12,14)`；始终画底部分隔线；`glass` 只是半透明色，不是 material；Linux CSD 仍画 Windows 风格按钮 | 按平台取高度和按钮 frame；macOS 优先原生 toolbar/full-height sidebar；traffic lights 从 AppKit 读；glass 用 NSVisualEffectView 或窗口 blur，并尊重 Reduce Transparency；macOS 不无条件画分隔线；GNOME/KDE 使用各自按钮布局 | P1 |
| WindowFrame | 仅 Linux CSD 生效，radius 10 / gutter 20；主体逻辑合理 | 保留；补 Wayland 分数缩放、tiling、全屏和透明背景合成验证 | 保持 |
| Menu | 已接入前缀 type-ahead、键盘滚动跟随、macOS 非活动窗口中性和滚动句柄；默认 Click；Windows 沿用 Kde | Windows 预设 / 系统菜单栏仍是平台策略项 | P1 |
| Breadcrumb | 链接手型合理；最后一项用 `aria_selected` 语义不准确；长文本无截断 | 使用 current 语义；中间项截断并给 tooltip；保留链接手型 | P2 |
| Tabs | 已接入非活动窗口强调色；关闭按钮 20×20，活动 Tab 支持 Delete/Backspace 关闭；Pill 14 圆角仍是 iOS 语汇 | 补 Cmd+W/中键可选；Pill 平台化 | P1 |
| Pagination | 默认 7 个页码 + Jumper + Go；每页按钮都是 Tab 停靠点；Go 是 Web 表单习惯 | 增加桌面紧凑布局；跳页回车生效；页码组 roving | P2 |
| Scrollbar | 6 px 拇指常显；手型指针；不能点击轨道翻页；不遵循系统滚动条偏好 | overlay 自动隐藏；命中区 12–16 px；轨道点击翻页；读取系统偏好；去掉手型 | P1 |
| Splitter | 16 px 命中区、方向键、Resize 指针、折叠箭头均具备 | 补高对比分隔线和焦点环验证 | 保持 |
| Drawer | 焦点陷阱、恢复、可调尺寸已有；默认侧边盖住内容并带遮罩，更像 Web 抽屉 | 增加 Inspector（推开内容、无遮罩）与 Sheet（macOS 原生 sheet）；默认宽度按内容/平台；动效收敛到 200 ms | P2 |

### 2.2 输入与选择

| 组件 | 问题 | 建议 | 优先级 |
| --- | --- | --- | --- |
| Button | 手型/禁用禁止指针已移除；28 px 与 Input 32 不齐；焦点环使用按钮类型 tint；hover 底色尚未按平台/角色区分 | 与 Input 共用 field/control 高度；焦点环统一 `colors.focus`；增加平台/角色 hover 预设（macOS push button 默认无 hover，工具栏按钮保留） | P1 |
| Link | 手型、焦点环、下划线预留空间合理 | 保持；统一焦点色和高对比 | 保持 |
| Input | 编辑键、IME、双击/三击选词、拖选自动滚动已较完整；缺右键 Cut/Copy/Paste/Select All；缺系统拼写/自动更正/文本替换；清除与密码按钮不可聚焦、无 aria label、命中区 14 px；textarea 无用户调整高度 | 增加原生风格上下文菜单；清除/密码按钮补 role、label、命中区或键盘等价；textarea 增加可选 resize grip | P1 |
| InputNumber | 两个步进按钮各占 Tab 停靠点；按钮高约 15 px；缺 PageUp/PageDown 大步进；无 locale 千分位 | 步进按钮 `tab_stop(false)`；补 PageUp/PageDown；提供 grouping/decimal separator | P1 |
| Select | 已接入 ComboBox/ListBox/ListBoxOption 角色、关闭态前缀 type-ahead、非活动窗口选中色；弹层宽度仍等于触发器；清除按钮仍仅指针；多选标签 10 px 逐项 Tab | 弹层 content-fit；清除按钮键盘等价；标签移除命中区/roving | P1 |
| AutoComplete | 聚焦即显示列表；无 ListBox 语义；选项行 34 | 默认点击或输入后打开；补语义；统一选项行高 | P2 |
| Cascader | 面板固定 304；宽高不随窗口自适应；节点行 34 | 实测尺寸与最大宽高；窄窗回退单列/滚动；补语义 | P2 |
| TreeSelect | 与 Select 相同的弹层宽度、语义、标签移除问题 | 复用 Select 修复 | P2 |
| DatePicker | 单面板固定 280；双面板窄窗可溢出；月份箭头不可聚焦、无 label；单元格字号 12 | 按可用宽度切单/双面板；箭头补 role/label；12 → 13 | P2 |
| TimePicker | 面板固定 161；滚轮列是 Web 形态；没有步进/分段输入 | 保留可编辑输入，增加时间 stepper 或分段键盘操作；宽度自适应 | P2 |
| ColorPicker | SV/色相只能鼠标拖动；预定义色板 20×20 不可聚焦；固定 304×；无吸管/最近颜色/系统颜色 | 增加方向键调节；色板可聚焦；接入 NSColorPanel/吸管或提供最近颜色/系统色；面板自适应 | P1 |
| Calendar | 已接入非活动窗口选中/今日色；单元格高 85，整体高度 500+；最小宽 280；月份箭头不可聚焦；手型 | 增加 compact 模式（32–40 行高）；窄窗响应；箭头补可访问名称；移除手型 | P2 |
| Form | 标签固定 96 px；首错只聚焦不滚动；错误描述挂在 Group 上；错误字号 12 | 标签宽度 auto/min-content；首错滚动并公告；错误关联输入控件；考虑 13 px 错误文本 | P1 |

### 2.3 选择与数据展示

| 组件 | 问题 | 建议 | 优先级 |
| --- | --- | --- | --- |
| Checkbox | Role/Toggled、Mixed、焦点、点击目标（含 label）都较好 | 仅做指针清理 | 保持 |
| Radio | 已实现组内 roving、方向键移动并选中、Home/End；保留 Space 选择 | 保持；实机复核 | 保持 |
| Switch | Role/键盘/标签合理；已接入非活动窗口的中性强调色；手型和禁用指针需清理 | 移除手型/禁止指针；hover 仍待平台样式 | 保持 |
| Slider | 整条轨道可点、双 handle 键盘、Page/Home/End 都有；手型 | 去掉手型；tooltip 只在拖动/键盘调整时出现 | 保持 |
| Rate | Role Slider、半星、方向键、clearable 都有；手型 | 去掉手型；补禁用态说明 | 保持 |
| Capsule | 已实现 RadioGroup/RadioButton 角色、组内 roving、方向键切换和 Home/End；胶囊形态仍偏 iOS | 平台样式（默认圆角 6，pill 作为显式样式）待后续 | P1 |
| Transfer | 面板固定 200×246；行 30；无双击移动；长标签溢出；逐项 Tab | 面板弹性/可调；双击移动；标签截断 + tooltip；范围选择 | P2 |
| Table | 键盘移动已滚动跟随，PageUp/PageDown 已实现；仍无列宽拖拽/重排、Enter/双击行激活、右键菜单；排序头逐列 Tab | 列宽调整；行 Enter/双击；排序头 roving；上下文菜单 | P1 |
| Tree | 已实现 Tree/TreeItem 语义、键盘滚动跟随和前缀 type-ahead；默认高 320；截断标签无 tooltip | 默认填满父容器或 max_height；截断给 tooltip | P1 |

### 2.4 反馈与浮层

| 组件 | 问题 | 建议 | 优先级 |
| --- | --- | --- | --- |
| Alert | 已补 Role::Alert、closable 右侧留白；关闭按钮走 Button 默认命中 | 保持 | 保持 |
| Message | 顶部居中 + 3 s 自动消失；仅 hover 暂停，键盘焦点不暂停；无 live region | 增加桌面 placement 与 5–8 s 默认；hover 或 focus 暂停；关键消息可持久；读屏公告 | P1 |
| Notification | 4.5 s 仅 hover 暂停；关闭按钮 20；宽 330 固定；顶部 offset 0 可能贴住自定义标题栏 | focus/hover 都暂停；关键通知默认持久；顶部留出标题栏安全区；关闭按钮 24 命中 | P1 |
| Loading | 阻塞型遮罩现在接管焦点并在 Tab 时保持焦点，关闭后恢复原焦点；aria-busy 仍未加 | 补 aria-busy、真实后端焦点/快捷键验证 | P0 |
| Progress | 减少动效、窗口失活、aria 数值都处理了 | 保持 | 保持 |
| Skeleton | 减少动效与失活处理正确；对角 shimmer 是 Web 语汇 | 可改为轻微脉冲/淡入；尊重 Reduce Transparency | P2 |
| Tooltip | 默认浅色、无箭头、320 px 上限、不可进入、Role::Tooltip；显示延迟默认 100 ms 可配置 | 平台材质/阴影实机复核 | 保持 |
| Popover | 已支持键盘打开、焦点进入内容和 Esc 后返回触发器；默认宽度改为内容自适应；默认触发器仍是 Hover；圆角/材质仍待平台化 | 默认触发器改 Click；补材质、平台圆角和真实窗口验证 | P1 |
| Popconfirm | 键盘打开、焦点进入、Esc/确认/取消后返回已实现；auto width；按钮 28 | 保持；实机复核 | P0 |
| Dropdown | 默认 Click；ContextMenu 支持 Shift+F10/菜单键；菜单项 36/32/24；type-ahead 仍缺 | 统一 Menu 预设；补 type-ahead | P1 |
| Tour | 焦点陷阱、Esc、键盘操作和遮罩处理完整；高度上限 220 | 长内容滚动已有；可补材质与窄窗宽度 | 保持 |
| Image | 预览触发器键盘激活；查看器支持 ←/→、缩放、复位、拖拽平移；缩放锚点是视图中心 | 指针中心缩放可作为后续增强；保持 Esc 和焦点陷阱 | P0/P1 |
| InfiniteScroll | 固定 320 高；没有 Tab 停靠点/键盘滚动 | 默认填满父容器或 configurable max_height；自身可聚焦并支持 Page/Home/End；提供分页替代 | P1 |

### 2.5 展示类

| 组件 | 问题 | 建议 | 优先级 |
| --- | --- | --- | --- |
| Avatar | 图片/文字/回退和可访问名称完整；AvatarGroup 的 +N tooltip 仅 hover | 为折叠组 tooltip 提供可聚焦触发器或把隐藏名称放进组标签 | P2 |
| Badge | Role::Status 可能让读屏把每个数字角标当状态播报；负偏移在 overflow 容器边缘会被裁 | 徽标默认从可访问树隐藏或并入父项名称；边缘位置钳制 | P2 |
| Card | hover_shadow 在不可点击卡片上产生可点击假象；没有 click API；容易被当作页面分区容器 | 只有可交互卡片才启用 hover 阴影；产品层用 pane 分隔线而不是 Card 堆叠；避免 Card 套 Card | P2 |
| Carousel | 已支持容器方向键/Home/End，键盘焦点暂停自动播放；指示器命中区改为 30×24，默认点击切页；箭头仍 hover 显示 | 箭头可常驻或用 focus 显示；指示器可考虑 roving | P1 |
| Collapse | 标题最小高 48；手型指针 | 桌面 header 28–32；保留键盘与 aria-expanded；移除手型 | P2 |
| Descriptions | 标题 16、行高 35；标签最小 72，长标签会换行 | 标题 13–15；标签 auto/截断 + tooltip | P2 |
| Empty | 静态展示、可访问描述完整 | 保持 | 保持 |
| Result | Role Status、语义完整；错误结果也可用 Status | 错误结果考虑 Alert | 保持 |
| Statistic | 数值格式化、可访问名称完整 | 保持；可补数字等宽字体避免跳动 | 保持 |
| Steps | 标题 16 px；水平布局窄窗没有纵向回退 | 标题 13–14；窄窗自动纵向或横向滚动 | P2 |
| Tag | 关闭按钮命中区已至少 20px；手型已移除；CheckTag 的 pressed/disabled 语义受 GPUI 限制 | 保持；文档明确 CheckTag 读屏限制 | 保持 |
| Text | 纯文本展示 | 保持 | 保持 |
| Timeline | 列表语义、节点尺寸、时间戳完整 | 保持 | 保持 |
| Icon | 装饰性图标不建独立可访问节点；按钮 label 已在文档说明 | 保持 | 保持 |
| Grid | 断点使用 `window.viewport_size()`，不是容器宽度；桌面多栏布局里 md/lg 会误判 | 增加容器宽度查询作为显式能力，保留 viewport 默认 | P1 |
| Layout | Header/Footer 60、Main 20、Aside 300 符合基线 | Aside 产品层用 Splitter 包裹实现可调 | 保持 |
| Transition | 减少动效、时长、清理逻辑完整 | 保持 | 保持 |

## 3. 推进顺序

### P0：键盘/可访问性阻断

1. Popover/Popconfirm 键盘打开、焦点进入/返回；Popconfirm 确认按钮可聚焦。
2. Image 预览键盘触发；查看器方向键、缩放、拖拽。
3. Loading 阻塞型遮罩隔离键盘。
4. Table/Tree/Menu 键盘滚动跟随。

### P1：原生感与系统集成

5. 统一 CursorPolicy。
6. 统一语义度量层（field/button/list/menu/section/popup/titlebar）。
7. 统一焦点环；补 inactive window 选中色。
8. Theme 跟随系统明暗/高对比/减少透明度/强调色。
9. Tooltip/Popover/Popconfirm/Dropdown/Menu 默认值与几何统一。
10. Scrollbar overlay；ColorPicker 系统颜色；TitleBar 平台度量；Grid 容器查询。
11. RadioGroup/Capsule 方向键；Tabs 关闭键盘；Carousel 键盘与命中区；Select 语义/type-ahead。
12. Alert role/避让；Notification focus 暂停；Input 上下文菜单与清除/密码按钮可访问。

### P2：打磨与功能补齐

13. Table 列宽调整、行 Enter/双击、上下文菜单；Pagination 紧凑布局。
14. Transfer 弹性面板；Calendar compact；Steps 窄窗回退；Collapse 高度；Descriptions 字号。
15. Select 多选标签命中区；Tag 关闭命中区；InputNumber 大步进；Form 首错滚动。
16. Card hover 假象、Badge 裁切、AvatarGroup tooltip 等。

## 4. 首轮样板

首轮选择 **Popconfirm**：它是 Element Plus 的核心反馈组件，能一次验证触发键、焦点进入/返回、浮层宽度、按钮尺寸和键盘完成破坏性确认，且改动范围可控。

状态：见下方“改造记录”。

## 5. 改造记录

### Popconfirm（首轮样板）

状态：已实现，待真实桌面复核。

- 键盘打开：触发器子树内按 Enter/Space 打开，消费按键，避免同时触发触发器自身动作。
- 指针：确认/取消按钮走 `Button`，本轮已移除按钮手型指针；hover 底色仍沿用 Element 基线，macOS 原生 push button 的 hover 差异留到 Button 平台样式处理。
- 焦点进入：打开后聚焦确认按钮；Shift+Tab 可到取消。
- 焦点返回：关闭后焦点回到打开前的控件；确认、取消和 Esc 路径已由同一渲染过渡覆盖并测试，外点关闭待实机确认。
- 宽度：默认改为内容自适应，内容范围 180–320 px（弹层另有 12 px 内边距）；显式 `.width(px)` 仍可固定宽度，最低 150。
- 按钮：确认/取消从 Small 改为默认尺寸。
- 测试：`cargo test --offline popconfirm::tests` 通过（2 个）；覆盖点击打开/确认/取消、键盘打开、焦点进入确认、Esc 关闭、重开、确认和焦点返回触发器的路径。
- 待补：真实 macOS/Windows 键盘与读屏验证；外点关闭的焦点返回需实机确认。

### Tooltip/Popover 显示延迟

状态：已调整。

- Tooltip 默认 hover 延迟改为 100 ms；Popover hover 延迟同样为 100 ms。
- 延迟只作用于 Hover；Click、Focus、ContextMenu 立即打开，避免点击/右键/键盘焦点出现延迟感。
- `Tooltip::show_after(Duration)` 与 `Popover::show_after(Duration)` 保持公开，`Duration::ZERO` 表示立即显示。
- 测试：`cargo test --offline tooltip::tests`、`cargo test --offline popover::tests` 通过。

### 非活动窗口强调色

状态：Button/Switch/Tabs/Table/Tree/Select/Calendar/Capsule 已接入；Menu 待补。

- `SemanticColors` 新增 `inactive_accent` / `inactive_on_accent`：中性边框灰底 + 主文字色，浅色和暗色均通过 4.5:1 对比度测试。
- Button：macOS 非 key 窗口且使用品牌/语义色（或实例自定义色）时，切换为中性按钮外观；默认中性按钮保持原样。Windows/Linux 暂不改变，待实机确认。
- Switch：macOS 非 key 窗口时，选中轨道改用 `inactive_accent`，内嵌 ON 文案改用 `inactive_on_accent`；白色滑块保留。
- Tabs/Table/Tree/Select/Calendar/Capsule：选中背景改中性灰，选中文字改中性前景。
- Menu 高亮仍使用品牌色，待接入。

### Image 预览键盘

状态：已实现主要路径，拖拽平移未做。

- 预览触发器：click 监听移到可聚焦根节点，Enter/Space 可直接打开；新增 `Image::focus_handle` 支持宿主传入焦点句柄。
- 查看器：打开时焦点进入预览内容；←/→ 切换图片并触发 `onswitch`；`+`/`=` 放大、`-` 缩小、`0` 复位；底部按钮获得焦点时同样响应这些键。
- 仍保留 Dialog 的 Esc 关闭与焦点陷阱。
- 测试：`cargo test --offline image::tests` 通过（4 个）。
- 待补：拖拽平移、以指针位置为中心缩放、真实 macOS/Windows 键盘与读屏验证。

### Popover 键盘与焦点

状态：已实现。

- Click 触发器支持 Enter/Space 打开；打开后焦点进入内容容器，Tab 可到内容控件。
- Esc 关闭并把焦点交还触发器；点击外部关闭同样走焦点恢复。
- 默认宽度从固定 150 改为内容自适应 180–320 px；显式 `.width(px)` 仍可固定。
- 测试：`cargo test --offline popover::tests` 通过（3 个）。

### Loading 键盘隔离

状态：已实现。

- 阻塞型遮罩激活时保存当前焦点并移到遮罩；Tab/Shift+Tab 被拦截，焦点留在遮罩内。
- 遮罩关闭后恢复原焦点。
- 测试：`cargo test --offline loading::tests::active_mask_takes_and_restores_keyboard_focus` 通过。
- 待补：`aria-busy` 和真实后端全局快捷键验证。

### 键盘滚动跟随

状态：Table/Tree 已实现，Menu 待补。

- Table：静态/虚拟、分栏/非分栏共用滚动句柄，方向键/Home/End 移动当前行时滚动到可见。
- Tree：方向键移动 active 后按行高调整 scroll offset，只做最小滚动。
- Menu 仍缺少 scroll follow。

### 上下文菜单键盘

状态：已实现。

- `TooltipTrigger::ContextMenu` 支持 Shift+F10、菜单键和 `contextmenu` 键打开；Dropdown 的 ContextMenu 触发器继承该行为。

### 交互样式收尾

状态：已完成主要项。

- 控件高度统一为 24/32/40；Button 与 Input 同档。
- Button 焦点环改用 `colors.focus`。
- 除链接、文本、缩放、图片平移外，控件手型与禁用禁止指针已清理。
- macOS push button 悬停不再变色；工具栏/链接的 hover 角色仍保留给后续平台样式。
- Tooltip 默认浅色、无箭头、320 px 宽度上限、Role::Tooltip；Popover/Dropdown/Menu 默认 Click。
- Select 弹层改为内容宽 160–360 px，clearable 支持 Backspace 清空，标签移除命中区 20 px。
- InputNumber 步进按钮不再是独立 Tab 停靠点。
- TitleBar 窗口按钮使用显式图标资源，不再受 IconPack 切换影响。

### 非活动窗口强调色扩展

状态：Button/Switch/Tabs/Table/Tree/Select/Calendar/Capsule/Menu 已接入。

- 选中背景改用中性灰，选中文字改用中性前景；只在 macOS 非 key 窗口生效。
- Menu 的根项和弹出项都读取窗口 key 状态；高亮填充同步切到 surface_muted。

### 输入与数据增强

状态：已完成可编码项。

- Input 清除/密码按钮补 Role 和双语可访问名称，命中区 20 px；仍无右键菜单/拼写替换。
- ColorPicker 打开后支持方向键调色相/明度、PageUp/PageDown 调饱和度。
- Calendar 增加 `cell_height` compact 模式。
- Transfer 增加 `panel_width` / `panel_height`。
- Table 增加 Enter 激活当前行（调用 `onrowclick`）。
- Pagination 页码按钮补回缺失的数字文本；此前只有 aria label 和背景，没有可见内容。
- Scrollbar 增加 16 px 轨道命中区与点击翻页；thumb 仍保持 6 px 视觉宽度。
- Input 清除/密码按钮补 Role 与双语名称；ColorPicker 增加方向键调色；Calendar 增加 `cell_height`；Transfer 增加面板尺寸；Table 增加 Enter 行激活。
- Image 缩放支持以指针位置为锚点；Tree 截断标签补 tooltip；Scrollbar 增加 16 px 轨道命中区和点击翻页。
- InputNumber 步进按钮不再是独立 Tab 停靠点。

### TitleBar 图标稳定性

状态：已修复。

- 窗口按钮不再使用应用级 IconPack，也不再依赖图标字体：最小化使用 `−`，最大化 `□`，还原使用两个错位 `□`，关闭使用 `✕`。macOS 走原生 traffic lights，不绘制自定义按钮。
- 切换展厅图标库不会再改变标题栏窗口控制字形。

### 交互键盘收尾

状态：已完成。

- Radio group：组内 roving、方向键切换、Home/End，Space 选择保留。
- Capsule：RadioGroup/RadioButton 角色、组内 roving、方向键切换。
- Tabs：关闭按钮命中区 20 px，活动 Tab 支持 Delete/Backspace 关闭。
- Carousel：容器方向键/Home/End、键盘焦点暂停自动播放；指示器 30×24 命中、默认点击切页。
- Select：ComboBox/ListBox/ListBoxOption 角色、关闭态前缀 type-ahead。
- Tree/Menu：前缀 type-ahead；Menu 增加键盘滚动跟随。
- Alert：Role::Alert + closable 右侧避让；Tag 关闭按钮命中区至少 20 px。
- Image：查看器拖拽平移。

## 6. 当前阶段未完成项

以下不是实机测试缺口，而是尚未实现的代码/设计项：

- 输入：Input 右键菜单/拼写替换仍未实现；Form 首错仍不滚动。
- 窗口：TitleBar 平台高度、traffic lights 位置、真实材质、系统菜单栏未实机定案；WindowFrame 仅 Linux CSD。
- 数据与增强：Table 列宽调整/列重排/右键菜单/行双击；Tree 默认填满高度；Grid 容器宽度查询；Pagination 紧凑桌面布局；Transfer 双击移动与标签截断；DatePicker 窄窗单/双面板自适应；TimePicker stepper；Calendar 月份箭头可访问名称；AutoComplete/Cascader 完整组合框语义；ColorPicker 系统色板/吸管/最近颜色。
- 导航与窗口：Drawer 的 Inspector/Sheet 呈现；Breadcrumb current 语义与长标签截断；Tabs Cmd+W/中键关闭与平台 Pill 样式；TitleBar 平台高度、traffic lights、材质、系统菜单栏；Menu Windows 预设。
- 反馈：Message/Notification 的 focus 暂停、桌面 placement 与持久策略；Loading `aria-busy`；Skeleton 脉冲形态；Notification 关键消息持久化。
- 细节：Card hover 阴影的假可点击感；Badge 边缘裁切；AvatarGroup tooltip 可访问性；高对比主题下的选中/焦点复核。
- TitleBar 窗口按钮已改为文本几何字形，不随应用图标库切换；仍需在 Windows/Linux 实机确认字形。

## 7. 验证边界

- 本轮为源码级审计；未在 macOS、Windows、Linux X11/Wayland 实机验证，也未做 VoiceOver/Narrator/Orca 验收。
- 未提供 Figma 节点，未做 macOS 27 Figma kit 的逐节点对照。
- 后续每项改造应补对应单元/交互测试，并在目标桌面复核视觉、焦点和输入法行为。

### 本轮验证

- `cargo test --offline popconfirm::tests`：2 通过。
- `cargo test --offline image::tests`：4 通过；覆盖键盘打开、方向键切换、缩放和关闭后的重开。
- `cargo test --offline switch::tests`：5 通过；`cargo test --offline theme::tests`：2 通过。
- `cargo test --offline tooltip::tests`：4 通过；`cargo test --offline popover::tests`：3 通过。
- `cargo test --offline loading::tests`：通过，含遮罩焦点接管/恢复。
- `cargo test --offline table::tests`：31 通过；`tree::tests`：8 通过。
- `cargo test --offline tabs::tests`：15 通过；`select::tests`：18 通过；`calendar::tests`：5 通过；`capsule::tests`：4 通过。
- `cargo test --offline --lib -- --skip button::tests::pointer_and_keyboard_activation_skip_blocked_buttons`：397 通过、1 忽略、1 过滤。
- 额外：`radio::tests` 6 通过；`capsule::tests` 4 通过；`carousel::tests` 2 通过；`menu::tests` 11 通过；`tree::tests` 8 通过；`tabs::tests` 15 通过；`select::tests` 18 通过。
- `CARGO_BUILD_JOBS=1 cargo clippy --offline --lib --tests -- -D warnings`：通过。
- `CARGO_BUILD_JOBS=1 cargo check --examples --offline`：通过。
- `cargo test --doc --offline`：10 通过。
- Button 指针：已移除手型指针和禁用态的禁止符号；本轮未改 hover 底色。
- 非活动窗口强调色：已用 `SemanticColors::contrast_ratio` 测试浅色/暗色的 `inactive_on_accent` 对 `inactive_accent` 达到 4.5:1；尚无真实非活动窗口渲染测试。
- 已知无关失败：`button::tests::pointer_and_keyboard_activation_skip_blocked_buttons` 在当前分支失败；已暂存本轮修改后复跑，失败仍存在，确认不是本轮 Button 指针改动引起，需要单独定位。

# gpui-el 桌面组件审核：待整改清单

最新逐组件桌面化审计、推进顺序和首轮改造记录见 [DESKTOP_UI_AUDIT.md](DESKTOP_UI_AUDIT.md)。**下方 P0/P1 表保留初次审计的问题与验收条件，不表示当前仍未实现；当前状态以[未完成清单](#当前未完成清单2026-12-01)为准。**

审核基线：Rust `804e492`，`gpui-fast =0.1.19`；上游为本地 `element-plus-dev`；初次审计已核对宪章所列三份主题文件和 README 所列两份 pnpm 文件指纹，整套快照仍未绑定公开 commit 或可下载归档。本轮的浏览器抽查见[样式记录](DESKTOP_UI_AUDIT.md#上游快照与样式抽查)。范围为 [`src/lib.rs` 的公开组件](src/lib.rs#L264)、展厅及本地上游组件目录；先做全库基本功能、事件和样式入口筛查，再深查下列热点。未列出的组件或能力不代表通过三端验收；本文件只记录需要修改或补验的条目，不重复列已知可用能力。

**优先级**：P0 发布阻断（核心操作、隔离或无障碍）；P1 高频桌面缺口、性能或主题能力；P2 后续能力与交付。**证据**：「源码」表示可直接看到实现或缺失；「风险／待实测」表示实际表现尚无目标后端复现。以下验收均按 [宪章](CONSTITUTION.md) 执行。建议顺序：共享浮层与模态 → Table 大数据路径（可并行）→ 输入和键盘 → 状态色 → 功能扩展。不要把 Vue/CSS 机制当成整改项。

## P0 · 浮层、模态与基础键盘

| ID / 证据 | 待整改范围 | 验收条件 |
| --- | --- | --- |
| M01 · 源码 | **Drawer：补齐模态焦点与输入隔离。** [Drawer](src/drawer.rs#L215) 打开时将焦点给面板，关闭状态变化即尝试恢复；缺少模态内 Tab／Shift+Tab 回绕、初始焦点和有效后备。 | Tab 和反向 Tab 只在最上层模态内循环；背景按钮、滚轮和冲突快捷键在离场结束前不触发；焦点仅恢复一次，原触发器失效时落到后备。 |
| M02 · 源码 | **Drawer 与通用 Transition：补齐受控生命周期和动画中断。** [Drawer](src/drawer.rs#L198) 的 `onclose` 仅报告获准的用户请求，守卫只能同步判断，缺少阶段完成事件；[Transition](src/transition.rs#L156) 首次不可见及快速反转仍需核对。 | 区分请求、受控值切换与完成阶段；首次关闭无绘制、命中、焦点或续帧。覆盖异步确认与拒绝、过期请求、快速反转及清理。 |
| M03 · 待实测 | **Dialog 目标桌面交互验收。** | 测试窄窗、长中文、全屏客户区、缩放、窗口失焦和标题拖出释放；核对普通模式默认顶部位置，确认从面板内拖出不会误触遮罩关闭，并覆盖模态、隐藏遮罩和非模态三种输入行为。 |
| M04 · 源码 | **浮层层级缺少拥有者。** Picker/Select 用固定深度 0，Tooltip 系列用 10，Dialog/Drawer 用 20，消息用 30；同批延迟绘制按优先级排序，GPUI 又分轮处理嵌套层，不能只靠数字断言所有嵌套均遮挡或均正确。见 [`popup_priority`](src/theme.rs#L316)、[Select](src/select.rs#L1344)、[Tooltip](src/tooltip.rs#L628)、[Dialog](src/dialog.rs#L497)。 | 用「窗口 → 父层 → 子层」归属管绘制、命中、Esc 与外点。Dialog/Drawer 内打开 Select、DatePicker、Dropdown、Popconfirm；再开另一模态，旧子层不能盖住新模态。分别测试跨窗口独立、遮罩不误认子层点击、单次 Esc 只作用于当前层。 |
| P01 · 源码 | **选择器浮层用固定高度预判，而非面板实测。** [Select](src/select.rs#L1102)、[AutoComplete](src/auto_complete.rs#L746)、[ColorPicker](src/color_picker.rs#L834)、[TimePicker](src/time_picker.rs#L713)、[Cascader](src/cascader.rs#L860)、[TreeSelect](src/tree_select.rs#L682) 分别使用 278/284/364/244/304/304 px 阈值；短菜单可能不必要翻转，两侧均未达固定阈值时可能选择空间更小的一边。**DatePicker 不应算作完全不翻转**：它用 [`.attach`](src/date_picker.rs#L1383)，当前 GPUI 已按实测尺寸比较反向溢出；仍缺少统一回退契约与超尺寸兜底验证。**Tooltip／Popover／Popconfirm／Dropdown** 已共享部分四向计算，[`popup.rs`](src/popup.rs#L115) 的完全放不下分支仍只钳制、箭头是固定对齐；Tooltip 先用默认尺寸再重测，[Focus 触发](src/tooltip.rs#L476) 实际监听 Enter/Space，不是焦点进入。Menu 已有自身的边缘定位，不另列“未翻转”。上游参考 `select/src/select.ts`、`tooltip/src/content.ts` 的 placement/fallback 语义。 | 统一实测几何与允许方向，按规则回退、侧向平移及限高宽、内滚；短/长内容、可过滤结果异步变高、一侧可放/两侧都放不下、八个边角、双面板与多级菜单、嵌套滚动移锚、窗口变化、高 DPI、锚点离屏均验证；箭头仍指向锚点，不先闪现错误方向。Focus 模式 Tab 进入可打开、焦点离开可关闭，不能把需要的操作误放在不可获焦 Tooltip。 |
| K01 · 源码 | **Input 的编辑键与撤销。** [A/C/X/V 分支](src/input.rs#L1656) 仅判断 `modifiers.control`，没有 macOS Command 对应；方向键词边界也只看 Ctrl。输入已有 IME 通路，但内部 `onkeydown` 过滤先于本地 `marked` 检查，Select、AutoComplete、Picker 等包装层需验证不会抢 Enter/Esc。实现未提供撤销栈和离开输入框拖选自动滚动；不把展厅代码块已实现的 macOS 复制误列成缺项。 | macOS Cmd+A/C/X/V、Cmd+Z/Shift+Cmd+Z、Option 词移动；Windows/Linux Ctrl 编辑键及约定重做键。覆盖中文候选 Enter/Esc、一次组合只产生一次提交、粘贴换行、撤销组、只读仍可复制、选择 Unicode 文本和拖出字段自动滚动。 |
| K02 · 源码／待实测 | **原生可访问语义不完整。** 重点核对 [Dialog](src/dialog.rs#L493)、[Drawer](src/drawer.rs#L391) 的角色及模态属性、[Button](src/button.rs#L410) 的禁用/加载、Checkbox/Radio/Switch/Slider 的选中/混合/数值，Form 错误关联、Message/Notification 公告以及 Table 网格/表头。部分 `aria_label` 或角色不等同完整的原生桥接；尚未实测读屏。 | 以 VoiceOver、Narrator、Orca 验证角色、名字、值、状态、焦点、错误与必要公告；后端不支持必须明确列平台和缺失能力。重要动作均可键盘完成；不能仅靠颜色、hover 或拖拽。 |

## P1 · 性能、桌面功能与状态色

| ID / 证据 | 待整改范围 | 验收条件 |
| --- | --- | --- |
| T01 · 待实测 | **Table 大数据与原生导出验收。** | 按 §6.1 测 1 万／10 万／30 万行 × 10 列的 release 帧百分位与内存，验证滚动命中、跨视口选区与列虚拟化需求；可变行高与合并单元格已实现，但会关闭定高行虚拟化/固定列分栏。实机验证系统保存窗口、取消和失败反馈、写入吞吐；复核 4 MiB／10,000 单元格阈值。 |
| T02 · 源码 | **Table：当前行、多选、筛选、固定列与分页。** 左右固定列、树形、汇总与展开行均已实现；树形使用稳定父键扁平模型，汇总/展开行走独立绘制路径。 | 键盘与指针均能操作当前行和多选，禁用行跳过，以业务行键保持选中；排序后切页、翻页后固定列仍与表头对齐；支持宿主筛选和服务端分页。本地先对完整结果排序再切页。复制／导出明确区分当前页与完整结果。 |
| T03 · 源码 | **大选项集合。** Select、AutoComplete、Cascader、TreeSelect、Transfer 均有视口渲染路径；本轮补 1 万项/节点的构建窗口、滚动、过滤后滚动与远项构建回归。 | 1 万项/节点测试展开、滚动、过滤、异步刷新。只构建视口和有限预渲染，取消过期工作，活动项始终可见，稳定键维护选中；不滚动重做完整索引，提供分页或懒加载入口。 |
| F01 · 源码 | **Dropdown/Menu/Tabs 的长菜单和键盘。** [Dropdown](src/dropdown.rs#L315) 上下/Home/End 直接按数组索引处理，不跳禁用项，限高路径未显式吞滚轮；[Tabs](src/tabs.rs#L362) 不应把“可方向切换”视作溢出导航和组合焦点全部完成，缺滚动导航；[Menu](src/menu.rs#L2021) 的级联指针过渡、键盘与边界命中待补验。 | Tab 进出、方向键跳过禁用，菜单高亮滚动跟随、Enter/Space 只执行一次、Esc 恢复触发器、右键入口有键盘替代；菜单达边界滚轮不泄漏；窄窗口用键盘仍可到达所有标签。 |
| F02 · 源码 | **Drawer 可调整尺寸及方向动效。** Drawer [显式 `size(f32)` 只接受逻辑像素](src/drawer.rs#L125)，30% 只是内部默认，宽高直接传给边缘面板、缺 resizable 和按方向位移。上游 `drawer.md` 支持 px/百分比、可调尺寸及边界，默认关闭销毁策略亦与当前实现需核对。 | `Px/Ratio` 类型化设置；四向、最小/最大、窗口缩小、键盘调节；复用 Splitter 的可用交互机制；进出与减少动态效果可预测。与 M02 一并定义关闭后子树状态保留、延迟及销毁取舍，不添加 Vue transition class。 |
| F03 · 源码 | **选择器实用能力。** Select 多选仍为逗号摘要，缺逐项可访问移除、垂直空间允许时的标签和折叠提示，以及自定义选项内容；Select/AutoComplete 没有上游 `debounce` 等远程交互保障。Cascader/TreeSelect 缺懒加载与定制节点；Transfer 缺自定义项内容。参考 [库源码模块](src/lib.rs#L265) 和上游 `select.md`、`autocomplete.md`、`cascader.md`、`tree-select.md`、`transfer.md`。 | 用标签或折叠清单逐一移除、保留禁用值；异步过期响应不覆盖新结果，有加载/空态/失败处理；大列表和延迟加载不打断键盘选项导航，选项自定义不丢语义。 |
| F04 · 源码 | **时间与表单工作流。** [TimePicker](src/time_picker.rs#L405) 缺范围；[DatePicker](src/date_picker.rs#L886) 已有日期范围与多选，不重复实现，补 datetime 与常用快捷日期；Input 多行缺 `autosize`，先补自适应高度而非 Web resize 样式。Form [模型与规则](src/form.rs#L54) 仍以手工字符串模型/同步规则为主，缺可取消异步校验、提交后的错误滚动聚焦和常用控件统一校验事件（例如 InputNumber）。对照上游 `time-picker.md`、`datetime-picker.md`、`input.md`、`form.md`。 | 开始/结束值受控，范围不能倒置且禁用时段正确；确认、取消、清空和切换模式不产生重复事件。异步校验以最新值为准，失败聚焦首错（可配置）；用一个真实组合表单覆盖输入、选择、校验、提交和反馈。 |
| C01 · 源码 | **主题只有明暗/动效/字体配置，无调色板角色及高对比路径。** [Theme](src/theme.rs#L7) 多个组件仍直接引用 `PRIMARY`/`WHITE`。示例：`#ffffff` 对 `#409eff` 的 sRGB 对比约 2.78:1；这不等于全部控件实测失败，但意味着不能把该对直接用于满足 §3.2 的高对比前景。 | 公共语义覆盖支持品牌、焦点、表面、反馈与禁用；兼容现有默认色和局部覆盖。测试明/暗/高对比和宿主动态切换；先计算前后景（含遮罩合成）再验图，并记录基线偏离。 |
| C02 · 源码 | **实例色要分角色，不重复加 `active_color`。** [Slider](src/slider.rs#L305)、[Checkbox](src/checkbox.rs#L212)、[Radio](src/radio.rs#L199)、[Switch](src/switch.rs#L222) 已有 active/inactive；缺的是 Slider 轨道/手柄/焦点的细分、Checkbox 勾号或半选标记与填充分离（[当前取白色](src/checkbox.rs#L253)）、Radio 选中标记及 Switch 滑块/内文前景等独立能力。另查 [CapsuleSegments](src/capsule.rs#L160)、[Tabs](src/tabs.rs#L417)、[Select](src/select.rs#L922)、[DatePicker](src/date_picker.rs#L1864)、[TimePicker](src/time_picker.rs#L763)、[Splitter](src/splitter.rs#L639) 的活动色，它们缺相应实例覆盖。Scrollbar 拇指状态、CheckTag 选中状态、Steps 当前/完成、反馈表面与错误色优先纳入共享角色，再按场景决定是否需要局部 setter。 | 两个实例分别覆盖且互不影响，预设与显式覆盖的调用顺序无关；标记、手柄、焦点、滑过、禁用与高对比有独立断言。展厅 API 表写出具体覆盖哪一个绘制角色。 |
| S01 · 源码／待实测 | **内部滚动、层内反馈与可达性。** [Transfer 两面板](src/transfer.rs#L577) 缺显式滚轮停止；Dropdown 见 F01。Scrollbar／Splitter 在平台间的触控板、边界命中、键盘和焦点需补矩阵。Loading 和 Transition 的动画续帧、滚动缓存冻结、退出清理和减少动态效果未在真实后端验证。Alert／Message／Notification 补可访问反馈和计时策略：关键反馈不要仅靠定时消失，焦点/hover 持有时能读完，多个消息不遮挡关键控件。 | 含嵌套场景时内滚优先且边界不泄漏；动画可见时推进、离场/减少动效停止；计时消息有合适暂停/关闭和读屏提示。真机需覆盖长内容、高 DPI、不同输入设备及窗口失焦。 |

## P2 · 组件缺口取舍与发布验收

- [x] **Data 展示组件已补齐。** Avatar、Badge、Card、Statistic、Skeleton、Timeline、Result、Descriptions、Collapse、Image、Carousel、Calendar、Tour、InfiniteScroll 已实现并逐项严格测试；Tree/Progress/Pagination/Table/Empty/Tag 的桌面缺口已收敛。虚拟表格继续融入 Table，不另建 Table V2。
- [ ] **按场景评估，而非直接排除。** TimeSelect、独立 Date/ColorPickerPanel、InputTag、Mention、InputOTP、Divider、PageHeader、Anchor、Affix、Backtop、Watermark 等仍不安排为本轮发布阻断：出现明确桌面业务场景再评审是否用 GPUI 组合、复用现有控件或提供独立 API。Config Provider 的主题/语言能力并入宿主配置，是否需要局部配置由多窗口/同窗多主题场景驱动；Segmented 先评估扩展 CapsuleSegments，而非重复造一套；Table V2／Select V2／Tree V2 的性能契约按 T01/T03 落实，不要求同名组件。Table 列虚拟化当前未映射，原因与降级行为见展厅 API 差异说明。
- [x] **补齐展厅验收入口。** `ScenarioForm`（嵌套模态 + 表单）和 `ScenarioTable`（大表筛选、选择、滚动与复制）已拆为两个独立页面；展厅自动化通过。基础布局组的窄窗、大字体、分数缩放及实际 IME 仍归目标桌面验收。
- [ ] **目标桌面与发布包尚待验收。** 按 §5.5 记录 macOS、Windows、X11、Wayland，包含窗口装饰、标题栏、系统快捷键、跨屏缩放、剪贴板、IME、读屏与主题；锁定完整上游版本/归档、保留计算样式或截图。正式发布前再走 `cargo package --list`、`cargo publish --dry-run` 与干净环境启动；本次不发布。

## 窄窗长内容整改

- [x] **组件库回归。** Message 换行并最多呈现四行，保留关闭按钮和完整无障碍名称；长正文建议使用 `MessageBox` 或持久通知。Popconfirm 将正文限高并独立滚动，确认/取消按钮留在正文之外。测试以长中文和无空格连续字符串覆盖 Message、Popconfirm 和基于 Dialog 的 MessageBox。
- [ ] **宿主自定义 Confirm 实机验证。** 宿主定制的正文和底栏仍须以实际业务内容复测，尤其是大字体、分数缩放、触控板与键盘操作。

## 初次源码筛查的验证记录

- `cargo test --all-targets --offline`：236 通过、1 忽略（展厅性能探针）；`cargo test --doc --offline`：10 通过。`cargo fmt --check`、`cargo check --examples --offline`、`cargo clippy --offline --all-targets -- -D warnings` 均通过。
- `cargo test --offline --example gallery perf_draw -- --ignored --nocapture` 通过。无界面测试窗口为 1440×1000，减少动效，每页预热后取 30 次 `draw().clear()` 均值。Table 展厅页约 0.115 ms/draw（默认）、0.120 ms/draw（脚本指定的展开集）。[探针](examples/gallery/perf.rs#L16) 是小样例重复绘制，不是大表滚动测试，也不测端到端呈现、百分位或峰值内存。release 探针两次在时限内未完成，无 release 数据。
- 本轮环境无可用 `DISPLAY`／`WAYLAND_DISPLAY`，未实测 Linux 图形会话，也未运行 macOS、Windows 或读屏。上面标注的源码问题不等于已复现用户报告的每个交互异常。未修改运行时代码。

## 2026-11-29 本轮收敛记录

- 已完成：C01 剩余组件迁移到 `Theme::colors()`；C02 实例颜色角色；P01 Select 浮层实测翻转回归与 Tooltip FocusHandle；F03 Select 折叠标签提示、Cascader/TreeSelect `option_render`；F04 InputNumber `form_field` 与 Form 数值校验；P2 `Tree`、`MessageBox`、嵌套模态/表单与大数据表格组合展厅；T02 左右固定列（共享表头/表体横向滚动、固定行高对齐、行选择留在左窗格）。
- 颜色语义收尾：新增 `SemanticColors::inverse_surface` / `inverse_text`，Button/Slider/Table hint、Menu 折叠提示和焦点色、Popconfirm 默认警告色、Switch/Capsule 选中前景、Link 禁用色改用语义角色；`Menu::active_text_color` 改名为 `Menu::active_color`。
- Scrollbar：视口现在是一个可聚焦 Tab 停靠点，方向键、PageUp/PageDown、Home/End 滚动，已处理的按键不再向外层滚动容器冒泡，并补双语可访问名称与回归测试。
- 已完成：`Table` 树形/懒加载/汇总/展开行与 1 万项大选项回归矩阵；`Scenarios` 拆为“嵌套模态+表单”和“大数据表格”两个独立展厅页。
- 仍延期：文件上传仍取决于宿主需求，未提供通用实现；固定列要求显式宽度，分栏后行使用最小高度，较高自定义行内容会被裁剪。
- 仍待外部验收：M03、T01、K02、S01 的 macOS/Windows/X11/Wayland、读屏、高 DPI、性能与发布预演；当前环境无图形会话，自动化测试不能替代。

## 2026-11-30 Data 组件收敛记录

- 已逐项完成并严格测试 Avatar、Badge、Card、Statistic、Skeleton、Timeline、Result、Descriptions、Collapse、Image、Carousel、Calendar、Tour、InfiniteScroll；每个组件均补双语文案、稳定 ID/调试选择器、展厅页面、API/事件表与单元/交互回归。Avatar `text` 模式支持 CJK 单字/ASCII 双字母缩写与稳定自动底色。
- Tree 增加级联勾选/半选、同步懒加载、筛选、稳定键、原生拖拽事件与虚拟窗口回归；Progress 增加 indeterminate、静态/流动条纹、文字内嵌与减少动效/失活窗口静态行为；Pagination 增加 layout、page-size、jumper、total、尺寸/背景和单页隐藏。
- Table 增加 `CellSpan`/`span_method` 与 `row_height`，覆盖合并单元格和可变行高；两者会关闭定高行虚拟化与固定列分栏。列虚拟化经评估暂不映射，原因已写入 README 与展厅 API 差异。Empty 增加原生默认插画与可访问描述；Tag 的点击、关闭、CheckTag 键盘交互继续由严格回归覆盖。
- 全量离线验证通过：`cargo fmt --all -- --check`、`cargo test --all-targets --offline`（库 384 通过/1 忽略，展厅 56 通过/1 忽略，集成测试通过）、`cargo test --doc --offline`（10 通过）、`cargo clippy --all-targets --offline -- -D warnings`、`cargo check --examples --offline`；`cargo package --list --offline --allow-dirty` 通过。
- 发布预演未完成：`cargo publish --dry-run --offline --allow-dirty` 被当前 `rsproxy-sparse` 非远程 registry 替换阻断；环境 `DISPLAY` 与 `WAYLAND_DISPLAY` 均为空，未进行 Linux 图形会话、macOS/Windows、读屏、高 DPI 或 release 性能验收。
- 仍待外部验收：M03、T01、K02、S01 的 macOS/Windows/X11/Wayland、读屏、高 DPI、release 性能与发布预演；当前环境无图形会话，自动化测试不能替代。

## 当前未完成清单（2026-12-01）

本节覆盖旧表中已收敛条目的状态；本轮代码、兼容性边界与展厅入口见 [桌面化审计 §6](DESKTOP_UI_AUDIT.md#6-当前整改状态)。新增的功能差异、源码缺陷与展厅自用整改统一列在 [Element Plus 功能对照与桌面组件整改](ELEMENT_PLUS_DESKTOP_PARITY_AUDIT.md)，不在此重复开项。

### 宿主集成与上游依赖

- [x] **系统编辑与取色的组件库宿主接口。** `Input::text_suggestions` 和 `ColorPicker::color_source` 已实现；以假服务验证编辑、撤销、取消与过期响应，不绑定平台 SDK。
- [ ] **系统编辑与取色的原生适配和验收。** 由目标宿主接入系统拼写/替换、系统颜色面板或吸管，再验收 IME、密码隔离、面板焦点、权限和受控值。GPUI 0.1.19 无公开服务；无 provider 时不显示对应操作。
- [x] **滚动条偏好接入。** `Scrollbar::follow_system_visibility(true)` 读取 GPUI 平台的自动隐藏偏好，不改变默认行为；`always(...)` 可恢复显式设置。自动化已验证两种偏好和覆盖优先级，真实后端表现归 S01 验收。
- [ ] **窗口与偏好。** Sheet 归属与焦点交还、原生材质与减少透明度、系统菜单快捷键和平台装饰需要目标宿主与系统校验。系统强调色与高对比可由宿主注入，仍待实际系统联动验收。
- [x] **本地上游基线与首批计算样式。** 按用户指定的 `element-plus-dev` 快照核对五份既有文件指纹，并固定全目录规范化 SHA-256；以该源码编译 Theme Chalk，抽查 Button、Input、Select 的明暗计算样式。方法与差异见[上游快照与样式抽查](DESKTOP_UI_AUDIT.md#上游快照与样式抽查)。
- [ ] **上游对照的跨机复现与覆盖。** 本地 SHA-256 可以核对同一份快照，不提供获取途径；对外复现仍需可获取的原始归档或已核实的公开 commit。未抽查的组件、状态和目标桌面视觉对照仍待验证。

### 源码与测试

- [x] **T01 Table 虚拟窗口自动化回归。** 1 万/10 万/30 万行 × 10 列分别检验首屏和远距离滚动；每次构建的行数均小于 100，且滚动后确实构建远端行。此检查不测帧耗时、峰值内存或原生呈现。
- [x] **T02 Table 树形、懒加载、汇总行、展开行。** 稳定父键扁平模型、懒加载箭头、受控/非受控展开、独立展开行与汇总行已实现；树形模式禁用本地排序，展开行/汇总行不与固定列分栏组合。
- [x] **T03 大选项集合的 1 万项回归矩阵。** AutoComplete、Cascader、TreeSelect、Transfer 已补只构建可见窗口、滚动到远项、过滤后滚动与双语/键稳定回归；Select 既有 1 万项测试保留。
- [x] **P2 两个独立组合展厅页。** `ScenarioForm`（嵌套模态 + 表单）与 `ScenarioTable`（筛选、选择、复制与虚拟滚动）。表格页保留 5,000 行默认示例，并提供 T01 三档十列数据集；规模切换和筛选在后台构建数据，不在绘制时扫描全表。
- [ ] **文件上传集成契约。** 仍按 backlog 约定等待宿主需求；确定需要后先做原生文件对话框/拖放、进度、取消与重试契约，网络传输交给宿主。

### 目标桌面与发布验收

- [ ] **M03 Dialog**：窄窗、长中文、全屏客户区、缩放、窗口失焦、标题拖出释放，以及模态/隐藏遮罩/非模态输入。
- [ ] **T01 Table**：运行 `cargo run --release --example gallery`，进入「大数据表格」，清空筛选后逐档选择 1 万/10 万/30 万行 × 10 列。按宪章 §6.1 记录冷打开、持续滚动、拖动滚动条、更新数据、内存峰值和关闭后回收；验证跨视口选区、原生保存窗口与 4 MiB/10,000 单元格阈值。可变行高与合并单元格已有源码回归；列虚拟化需求和实际帧百分位仍待实测。
- [ ] **K02 读屏**：VoiceOver、Narrator、Orca 验证角色、名字、值、状态、焦点、错误与公告；当前 GPUI 版本缺少 accesskit 的 modal/disabled/read-only 状态，需按平台记录限制。
- [ ] **S01 与 M01/M02/F02**：Scrollbar/Splitter 触控板、边界命中、键盘与焦点矩阵；Loading/Transition 在真实后端的续帧、滚动缓存、离场清理与减少动态效果；Drawer 四向、比例尺寸、窗口收缩与键盘调尺寸。
- [ ] **发布预演**：在干净且依赖可解析的环境运行 `cargo package --list` 与 `cargo publish --dry-run`；离线 registry 替换环境下的结果不得当作发布验证。

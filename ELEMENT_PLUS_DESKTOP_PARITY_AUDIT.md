# Element Plus 桌面对照与组件状态

> 2026-12-14 整理 · 上游 `element-plus-dev` 本地快照 · 仅保留当前差异、延期项和未验证项。

本文记录当前仍未关闭的对照差异、延期能力和平台验收边界。已经完成并回归的整改不再逐条保留，历史见 Git 提交；安装与使用说明见 [README](README.zh.md)，组件签名和默认值以 [`src/lib.rs`](src/lib.rs) 及 [`api/references/`](api/references/index.md) 为准。

## 1. 范围和证据

- 上游为 `element-plus-dev` 本地固定快照，以 `docs/en-US/component/` 对公开契约、`packages/components/<name>/src/` 对行为、`packages/theme-chalk/src/` 对样式参数；快照指纹与限制见 [README 的「上游对照基线」](README.zh.md#上游对照基线)。它不是已经确认的 Element Plus 正式 tag。本文的 Rust 路径均相对仓库根。
- **缺陷**指有可追溯代码路径和可复现条件的实现问题；**缺口**是用户能力缺失或合并实现的限制，不等于缺陷；**建议**是本项目的桌面设计取舍；**待实测**不提前定性。
- 优先级：P0 = 主要流程、输入或数据正确性阻断；P1 = 明确缺陷、常用功能差异或明确的桌面可用性问题；P2 = 低频、自定义、高成本组合等按触发条件排期。矩阵内没有独立编号的差异随对应组件批次评估，不默认扩张公共 API。
- **设计基线。** 功能和易用性沿 Element Plus，交互、密度和窗口适配按桌面优先；遵循[宪章](CONSTITUTION.zh.md#6-组件合入检查)记录默认值偏离。采用桌面设计参考 *Data-Dense Interfaces / Data Table Deep Dive* 的层级、固定表头、键盘和工作区密度原则，以及原生桌面参考 *T3 — Adopt the platform; don’t compete with it* 的输入、剪贴板和系统服务分工；不引入 WebView 或改变直接 GPUI 架构。平台参照入口：[Apple HIG](https://developer.apple.com/design/human-interface-guidelines/)、[Windows Navigation design basics](https://learn.microsoft.com/en-us/windows/apps/design/basics/navigation-basics)、[KDE HIG](https://develop.kde.org/hig/)。这里采用行为原则，不把 Web 分页或下述设计建议冒称平台标准。跨平台一致性用共享契约，不强行复制同一 OS 的材质、系统服务或像素。

## 2. 当前重点项

| ID | 范围 | 当前状态 | 剩余验收 |
| --- | --- | --- | --- |
| D03 | 展厅自用与逐页交互 | 64 条路由（含两个组合场景）均使用公开组件搭建正文；双语 480/800/1200 LP 绘制和重点操作回归已补。 | 未逐个实机操作每个示例；窄窗/缩放、原生滚轮与焦点、复制结果和组合场景仍需按页验收。 |
| F01 | 字体字重与字形回退 | 初始化页提供 400/500/600/700 中英同文案样本；Card 500、Breadcrumb 链接 700、Text bold 700 已按语义请求。 | 实际字体脸、CJK 回退、伪粗体和目标平台截图仍未验收；不能用源码 `.font_weight` 断言像素已正确。 |
| V03 | 密度、空态与分区样本 | Empty 页保留 64 LP 紧凑空态并增加 160 LP 整页插画；Card/Calendar 页保留标题与有/无分区对照。 | 明暗、缩放、长中文换行和视觉层级仍需目标平台截图确认。 |
| PLATFORM | 原生平台边界 | 自动化测试覆盖编译、布局、键盘、受控状态、绘制顺序和部分指针策略。 | macOS/Windows/X11/Wayland 的 IME、读屏、高 DPI、窗口装饰、触控板、系统剪贴板和 release 大数据性能仍需实机验收。 |

## 3. 组件差异矩阵

### 分页、表格、树

| 对照 | Rust 已有 | 当前差异与取舍 |
| --- | --- | --- |
| Pagination（`pagination.md` / `pagination.scss` → `src/pagination.rs`） | 受控 current/page_size、布局、总数、跳页、页尺寸、背景/尺寸/禁用/单页隐藏、显式 compact。 | `page-count` 独立输入、prev/next 自定义文本和图标、交互式快跳、受控组合事务仍有缺口；优先 `page-count`（服务端只返回总页）。页面大小变更只报 `onsizechange` 是 Rust 受控约定；文档需说明当前页码由宿主更新，不重复发中间状态。 |
| Table（`table.md`, `table-v2.md` → `src/table.rs`） | 稳定键、正文可复制、固定表头、固定列、列宽与拖动、行选择/排序、宿主筛选/分页示例、可变高度与 span、详情/树/汇总、定高虚拟行。 | 筛选表头可宿主组合，不等于内置条件 UI；文字截断不等于 `show-overflow-tooltip` 的可访问完整值。固定列与树/详情/汇总及可变行高、span 有组合限制，树模式禁用本地排序。P2 再评估表头分组、固定数据行、聚焦行/列的命令式滚动、保留选择策略/列完整值和异高虚拟化；列虚拟化仍延期。 |
| Tree（`tree.md`, `tree-v2.md` → `src/tree.rs`） | 展开/选择、级联半选、懒加载、过滤、自定义行、拖放上报、键盘和虚拟窗口合一。 | 上游 `check-strictly`、同级 accordion、自定义缩进、受控拖放 before/inside/after 和拒绝谓词仍需要映射。拖放继续由宿主更新数据，不隐式修改树。P2 再扩位置、手风琴和程序式滚动。 |

### 基础、配置与布局

| 组件 / Rust 定位 | 已有能力 | 当前差异与建议 |
| --- | --- | --- |
| Container / `src/layout.rs` | Header/Aside/Main/Footer、方向、尺寸、背景。 | 保留布局用途，不做 HTML 标签 API。组成页面的逐页实机交互见 D03；密集工具栏不要强用默认 60 LP Header。 |
| Layout / `src/grid.rs` | 24 栅格、gutter/span/offset、对齐、响应式。 | 既有 Web 源断点用于上游型栅格，不用它替代嵌套窄容器的实际宽度；Splitter 内布局和窄窗行为仍需实机验收（D03）。 |
| Icon / `src/icon.rs` | 两个 SVG 图库、名称映射、模板回退、自带 SVG/字体、大小和旋转。 | 与 Vue 包逐个组件导入方式不同，功能等效。未知图名为空；展厅搜索、翻页、键盘与复制仍需逐项实机验收（D03）。 |
| Text / `src/text.rs` | 语义色、字号、截断/多行、省略、粗体及富内容。 | 无 HTML `tag` 等价；`isTruncated` 尚不是可用测量结果，若详情表需要再提供实际溢出判定。`bold(true)` 已请求 700，实际字形见 F01。 |
| Scrollbar / `src/scrollbar.rs` | 自绘/原生、偏好、不隐藏、视口限制、滚动/边缘事件、键盘。 | 上游四态可见性未完整映射；容器样式不照抄 CSS 参数，真实触控板与边缘滚动仍未验收。 |
| Space / `src/layout.rs` | 横纵、对齐、wrap、尺寸、fill/ratio、自定义 `spacer`。 | `separator` 可用 spacer 实现；实际页面分别验收填充、折行、对齐和插槽的计划归入 D03。 |
| Splitter / `src/splitter.rs` | 横纵分栏、尺寸、折叠、lazy、键盘、事件。 | 百分比和混合长度的尺寸约束、拖动时仅移动预览线的档位仍需按真实布局验收；留意嵌套浮层和最小面板宽。 |
| Config Provider / `src/lib.rs::init`, `src/theme.rs` | 应用级 Theme/Locale/IconPack。 | 子树级配置和窗口隔离未实现；同窗不同组件主题/语言需求出现时再评估。 |
| Divider / 无独立 `el_divider` | 可用布局和边框令牌画线，不等于组件。 | 暂不新增公共组件；若实际分区分隔能力被阻断，再评估标准横竖分隔、带文字位置和语义。 |

### 表单与输入

| 上游组件 | Rust 已有 / 定位 | 当前差异及桌面取舍 |
| --- | --- | --- |
| Autocomplete | `auto_complete.rs`：本地/远程、debounce、首项高亮、自定义项、虚拟列表。 | 空态内容与位置缺少同等控制。 |
| Cascader | `cascader.rs`：层级、多选、strict、懒加载、过滤、自定义列、虚拟化。 | 多选目前是摘要，不等于可逐项删除的标签；缺独立展开/移除事件和过滤防抖。10k 键入延迟仍待实测。 |
| ColorPicker / ColorPickerPanel | `color_picker.rs`：HSV/alpha、预设/最近用色、提交/清空、宿主服务接口。 | 无公开内嵌 Panel；HSL/常用命名色不是当前输入契约。真实窗口视觉仍待验收。 |
| DatePicker / DatePickerPanel / DateTimePicker | `date_picker.rs`：单值/多选/范围、日期时间、快捷项、禁用、格式、单双面板。 | 无独立内嵌 Panel；默认时间、周起点需要 typed 配置。P2 再统一周起点和日期首末边界。 |
| Form / FormItem | `form.rs`：受控数据、规则、触发器、异步世代、提交/重置、首错焦点。 | 正则/类型以及多 trigger 缺直接表达；`set_rules` 不自动重验。数值字段绑定与数值校验仍需在组合表单中验收。 |
| Input / Textarea | `input.rs`：编辑/撤销/IME、长度、密码、行数、自适应、宿主文本建议。 | 不移植 HTML type/属性；实机输入法和系统建议仍待目标平台验收。 |
| InputNumber | `input_number.rs`：步进、长按、键盘、精度、解析/格式化、表单接入。 | 宿主 formatter/parser 可组合而非内置本地数字分组；维持最终值钳制，不照抄上游可能越界的精度次序。 |
| InputTag / InputOTP / Mention | 无独立 API；Select 标签、Input 选区与 AutoComplete 列表是可复用部件。 | 标签自由输入、验证码整码粘贴、聊天 `@` 触发各有真实需求，不把组合部件算作等价组件。 |
| Select / Select V2 | `select.rs`：分组、单/多选、远程、防抖、创建、虚拟列表、已选项居中/可选勾号。 | V2 按原决定合并，分组/自定义布局有窗口化边界。打开后的浮层位置、标签折叠数量与外观仍缺细粒度选项；大量选项与标签移除的实机交互待验收。 |
| Switch | `switch.rs`：自定义值、图标/文字、内置 On/Off 文案、loading、同步守卫、开关语义。 | 异步确认可由宿主先驱动 Dialog；不是同等异步 `before-change`，文档需保持这一区别。On/Off 文案的未激活前景在明暗主题下自动取黑白对比色；外侧标签可用 `SwitchLabelPosition` 统一放左侧（默认）或右侧，并按桌面 4 px 网格取 4 px 间距（上游左右分布且为 10 px）。 |
| TimePicker / TimeSelect | `time_picker.rs`：范围、分段、禁用时分秒、滚列、确认。 | TimeSelect 尚是业务可组合方案，不等价内置起止/步长；真实视觉与 IME 表现待验收。 |
| Transfer | `transfer.rs`：双面板、过滤、移动/勾选、顺序、插槽、虚拟窗口。 | 缺默认勾选列表、Shift 批选；过滤继续由宿主谓词决定。 |
| TreeSelect | `tree_select.rs`：层级选择、strict、懒加载、可过滤、窗口化。 | 缺上游 `cache-data` 契约及默认展开控制等；大量节点和禁用值组合仍需实测。 |
| Upload | 暂无独立 API。 | 沿既有宿主触发门槛：原生选文件/拖放、进度、取消重试；不在库中做网络上传服务。 |

### 数据展示

| 上游组件 | Rust 已有 / 定位 | 当前差异及桌面取舍 |
| --- | --- | --- |
| Avatar | `avatar.rs`：图片、形状、尺寸、文字/首字母、组与溢出。 | 保留 CJK/ASCII 首字母的本地增强；超限组的读屏与布局仍未验收。 |
| Calendar | `calendar.rs`：受控日期、范围、单元格渲染、月/日键盘导航。 | 月标题默认 15/500，上游继承正文；与 Card 共同比较显示层级，不把明显标题强制归为正文。P2 统一 DatePicker 的周起点和日期首末边界。 |
| Card | `card.rs`：内容区、标题、底部、阴影、内滚。 | 字符串 header 使用 15/500，footer 继承正文；与上游都继承正文不同。实际字形见 F01，密度样本见 V03。 |
| Carousel | `carousel.rs`：横纵、方向键、箭头/指示器、自动轮播、卡片模式。 | 不全面复制 Web 过渡；焦点/悬停、窗口非活动、减少动效下只允许有用的视觉更新。按业务决定是否需要单张懒挂与更细时长控制。 |
| Collapse | `collapse.rs`：多个/手风琴、标题/正文、禁用/键盘、同步拦截。 | Promise 不直接移植；宿主异步决策后更新受控值。500 字重是正确基线，32 LP 是桌面密度取舍。 |
| Empty | `empty.rs`：插画尺寸、自定义内容、描述。 | 当前原生插画 64 LP、间隔 8 LP，上游为 160/20；紧凑工作区是合理候选，但需按 V03 记录默认偏离并验收可选大空态。 |
| Image | `image.rs`：fit、占位/失败态、预览序列、键盘、缩放和平移。 | 缺预览工具栏旋转及明确的 1:1 模式（重置不等于 1:1）。保留桌面键盘与拖动，不移植 Web referrerpolicy 等。 |
| Infinite Scroll | `infinite_scroll.rs`：限距、节流、高度、禁用、键盘与加载回调。 | 现默认固定 320 LP，不是父面板填满；工作区中的活动列表应可按分栏剩余空间使用。宿主仍负责请求合并、失败和结束状态。 |
| Progress | `progress.rs`：线/圆、语义状态、striped/indeterminate、文字和颜色。 | Dashboard 缺口；颜色 stops/函数不等价单一覆盖。至少保留可读进度和无障碍状态。 |
| Skeleton | `skeleton.rs`：loading、变体、自定义形状、脉冲/减少动效。 | 占位用来保布局，不用于极短等待；需检查和实际内容高度对齐。是否需上游 throttle 组合以真实闪烁场景为准。 |
| Statistic / Countdown | `statistic.rs`：标题、数值、精度/分隔符、前后缀/自定义格式。 | 无独立 Countdown。用单调计时和可测试时间源做显示，恢复窗口后重新计算剩余时间，finish 一次；场景触发再排期，不用后台按秒累减。 |
| Timeline | `timeline.rs`：竖向、反转、时间戳、节点颜色/大小/内容。 | 上游 slot 以自定义内容表达；窄窗下长时间戳/文本折行仍需验收。 |
| Watermark | 无独立 API。 | 确有审计/机密展示需求才评估，且只做视觉标记，不宣称阻止截屏。 |

### 导航、反馈与其他

| 上游组件 | Rust 已有 / 定位 | 当前差异及桌面取舍 |
| --- | --- | --- |
| Affix / Anchor / Backtop / PageHeader | 无一对一独立 API。 | 用 ScrollHandle、Menu、Breadcrumb、Button 等可组合实现钉住/锚点/回顶/返回，但不算原生等效 API。按真实导航场景再决定公共入口。 |
| Alert | `alert.rs`：严重性、效果、图标、描述、关闭与播报。 | 长内容与关闭区仍需按窄窗/缩放矩阵验收，非阻断提示不抢焦点。 |
| Dialog | `dialog.rs`、`dialog_window.rs`：sheet / floating、before_close、焦点和可选平台窗口。 | 桌面默认 sheet 是有意偏离，不抄 Web 居中；真实窗口归属、拖出释放、失焦和退出动画仍待实机验收。 |
| Drawer | `drawer.rs`：方向、px/比例、尺寸限制、生命周期、边拖和键盘调尺寸。 | 保留现有 inspector 语义；与 DOM append 无同名接口，真实后端验收未完成。 |
| Loading | `loading.rs`：局部遮罩、忙状态和窗口焦点隔离、减少动效。 | 作用域由显式区域/宿主控制，无 Web 全局指令或全局 body lock 的一对一入口；目标平台动画推进仍未验收。 |
| Message | `message.rs`：类型、分组、关闭、计时/暂停、长内容。 | 默认 Info 图标与上游无显式类型的裸消息不同；应用内消息不冒称系统通知。 |
| MessageBox | `message_box.rs`：确认/关闭、非阻塞路径、可打开宿主窗口。 | 缺 `prompt`（草稿、校验、提交/取消）与部分 Dialog 选项透传；有输入确认场景先做 Input/Form＋Dialog 的受控组合，不新增全局字符串服务。 |
| Tour | `tour.rs`：定位步骤、遮罩、上一/下一、关闭与局部样式。 | 定位时目标被滚动隐藏、切换窗口等边界仍需实机验证。保留减少动效并让 Escape 可退出，不把所有首启做成多步遮罩。 |
| Segmented | `capsule.rs` 已有 CapsuleSegments，单选、值、键盘/RadioGroup、主题覆盖。 | 基础用户任务可迁移，不是完全对齐；上游方向、block、尺寸、逐项禁用/插槽差异按真实使用补进入现有组件，优先避免平行 `el_segmented`。 |

**无上游一对一组件的原生能力。** TitleBar、WindowFrame、DialogWindow、Transition、Popup/Layers、Locale/Theme 与平台回调归宿主/原生架构：可复用，不反向要求 Element Plus 有对应 API；Transition 保留组件级动画，不复刻已排除的 Vue 包装器。

## 4. 展厅复核

`Page::ALL` 包含 64 条路由（含两条组合场景）。所有页面的节布局复用 `Space`，通用示例复用 `Card`、`Text`、`Button`、`Transition`，文档复用 `Table`。工作区使用 `WindowFrame`、`TitleBar`、`Menu`、`Splitter`、`Scrollbar`；窄窗用 `Container` 纵排。保留的共用 GPUI 原语负责窗口挂载／原生调整大小、内容最大宽度、源码文字选择与语法着色、可定位的测试夹具。各页另保留的主要原语如下（同组内各页使用名称对应的组件）：

| 页面 | 自用组件与原语用途 |
| --- | --- |
| Init、Button、Link、Space | 初始化页展示 `el_init`；字重夹具直接请求 GPUI 500/600；Button 使用 ButtonGroup；Link 无独立夹具；Space 保留限定宽度的折行夹具。 |
| Icon、Container、Layout、Text | Icon 用 Tabs/Select/Pagination、图标测量格和焦点锚点；Container 使用 Header/Aside/Main/Footer，保留可横滚的尺寸夹具；Layout 使用 Row/Col，保留着色单元格；Text 保留截断测量盒和着色文本 runs。 |
| Scrollbar、Splitter | 使用各自组件，滚动条示例保留固定宽度色条以制造溢出；分栏示例保留限定高度及着色的面板槽。 |
| Avatar、Badge、Calendar、Card | 分别使用 AvatarGroup、Badge/Button、Calendar、Card/Row/Col/Text；保留头像定位、徽章自定义插槽、日期绘制与卡片滚动/宽度夹具。 |
| Empty、Carousel、Statistic、Skeleton、Timeline | Empty 用 Button/Result 执行刷新并反馈；Carousel 保留自定义幻灯片；Statistic 用 Card 分组；Skeleton 保留按比例宽度的聊天骨架；Timeline 保留自定义节点与内容插槽。 |
| Tour、Result、Collapse、Image、Infinite Scroll | Tour/Image 保留原生定位锚点；Result 用 Button/Icon 和状态外框夹具；Collapse 保留内容插槽；Infinite Scroll 用 Button/Space 组织控制与列表。 |
| Table、Tree、Tag | Table 保留固定列尺寸及自定义单元格；Tree 保留可测量的宽度和拖放区域；Tag/CheckTag 保留卸载占位。 |
| Menu、TitleBar、Breadcrumb、Dropdown、Pagination、Steps、Tabs | Menu 使用 MenuItem/SubMenu 及限宽；TitleBar 保留独立原生窗口示例；Dropdown 保留定位夹具；Tabs 保留强制制造溢出的限宽；Breadcrumb、Pagination、Steps 不需要为交互重做原语。 |
| Loading、Alert、Dialog、Drawer、Message、Message Box、Notification | Loading 保留遮罩尺寸夹具；Alert/Drawer 直接使用组件；Dialog/Message Box 保留模态挂载、原生窗口状态和内容插槽；Message、Notification 的空挂载使用占位原语。 |
| Tooltip、Popover、Popconfirm、Progress | 保留三个浮层的锚点与自定义内容、反馈结果；Progress 的列宽夹具保证进度条有可测量的宽度。 |
| Switch、Checkbox、Radio、Rate、Slider | Button/Space 组织操作；Radio 保留定位夹具；Slider 保留轨道尺寸夹具。 |
| Input、Input Number、Capsule、Select、AutoComplete | 保留输入框宽度、前后缀与建议项插槽；Select 多选示例展示已选数量与上限。 |
| Color Picker、Time Picker、Date Picker、Cascader、Tree Select、Transfer、Form | 保留字段宽度、颜色面板锚点、Transfer 页脚和空态插槽；Form 用 FormItem 与输入组件。 |
| 嵌套模态＋表单、大数据表格 | 使用 Form/Dialog 和 Table/Pagination/Select；保留受控示例的字段宽度、自定义单元格和浮层挂载。 |

- **已验证：** GPUI 测试后端遍历全部路由，覆盖英语/简中、480/800/1200 LP、明暗与普通／高对比外观；另有 400 LP 的表格复制/横滚测试及既有组件交互回归。库测试、集成测试、展厅测试、文档测试、格式检查和严格 Clippy 通过；绘制遍历不等于每页的所有操作已覆盖。
- **仍未关闭：** D03 逐页实机交互（窄窗/缩放、原生滚轮与焦点）；F01/V03 字体脸、CJK 回退和视觉密度截图；PLATFORM 的 macOS/Windows/X11/Wayland IME、读屏、高 DPI、窗口装饰、触控板、剪贴板和 release 大数据性能。固定列与汇总不完全组合、汇总表在极窄窗口仍依赖外层横滚；按场景延期的项目不标为已实现。

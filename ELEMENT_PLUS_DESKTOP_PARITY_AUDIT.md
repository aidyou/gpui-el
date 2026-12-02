# Element Plus 功能对照与桌面组件整改清单

> 2026-12-02 复核 · 历史对照基线 `5c2615b` · 以下区分源码、自动化回归与目标桌面实机验收。

## 1. 范围和证据

- 上游为 `element-plus-dev` 本地固定快照，以 `docs/en-US/component/` 对公开契约、`packages/components/<name>/src/` 对行为、`packages/theme-chalk/src/` 对样式参数；快照指纹与限制见 [README](README.md#上游参考快照)。它不是已经确认的 Element Plus 正式 tag。本文的 Rust 路径均相对仓库根，行号对应 `5c2615b`。
- 本轮对照一次：按上游组件页分组，并检查 Rust 独有能力与展厅；已定的排除项、已结案整改不重新立项。遵从[排除清单](COMPONENT_EXCLUSIONS.md)，不移植 Vue 响应式指令、HTML 标签/DOM ID、CSS class、传送节点、路由和 Web 传输实现。**Descriptions 沿用本轮新决定：退出对齐，制定移除方案。** Table V2 等已合并的能力看实现限制，不算一款缺失组件再重做。
- 旧桌面审计与整改清单可从历史提交 `e0b057a` 中的 `DESKTOP_UI_AUDIT.md`、`DESKTOP_AUDIT_BACKLOG.md` 查阅。本轮不把宿主接入点或 GPUI 测试后端当成原生适配验收。
- **缺陷**指有可追溯的代码路径和可复现条件（除非注明，不代表已运行复现）；**缺口**是用户能力缺失或合并实现的限制，不等于缺陷；**建议**是本项目的桌面设计取舍；**待实测**不提前定性。矩阵记录影响任务的契约，不机械逐个复制 Vue 属性名。
- 优先级：P0 = 主要流程、输入或数据正确性阻断；P1 = 明确缺陷、用户指定改造或常用功能差异；P2 = 低频、自定义、高成本组合等按触发条件排期。矩阵内没有独立编号的差异随对应组件批次评估，不默认扩张公共 API。

**设计基线。** 功能和易用性沿 Element Plus，交互、密度和窗口适配按桌面优先；遵循[宪章](CONSTITUTION.md#6-组件合入检查)记录默认值偏离。采用桌面设计参考 *Data-Dense Interfaces / Data Table Deep Dive* 的层级、固定表头、键盘和工作区密度原则，以及原生桌面参考 *T3 — Adopt the platform; don’t compete with it* 的输入、剪贴板和系统服务分工；不引入 WebView 或改变直接 GPUI 架构。平台参照入口：[Apple HIG](https://developer.apple.com/design/human-interface-guidelines/)、[Windows Navigation design basics](https://learn.microsoft.com/en-us/windows/apps/design/basics/navigation-basics)、[KDE HIG](https://develop.kde.org/hig/)。这里采用行为原则，不把 Web 分页或下述设计建议冒称平台标准。跨平台一致性用共享契约，不强行复制同一 OS 的材质、系统服务或像素。

## 2. 用户指定的整改

| ID | 结论、证据与改法 | 验收 |
| --- | --- | --- |
| ~~D01 · Descriptions · P1~~ · **已完成（2026-12-02）** | **移除，不修旧实现。** `src/lib.rs` 移除模块和公开导出；清理 `src/descriptions.rs`、展厅页面/导航/搜索/文案/API 与事件表和特有测试，补 `COMPONENT_EXCLUSIONS.md` 及迁移说明；保留历史审计事实，不重写历史。只读布局用 `Row/Col`、`Space` 或普通 GPUI label/value 两列，需要排序/对比/复制的多记录继续用 Table；不是让只读标签伪装成可编辑表单。此次未在已授权 ChatSpeed 的 `src` 中找到 `el_descriptions` 或 `DescriptionsItem`，不能据此断言所有外部宿主都没用；公共删除属破坏性变更，发布说明列清楚。 | 全仓无有效旧导出、路由、文案键；双语展厅渲染；保留一个紧凑的只读详细信息迁移范例。。**移除完成：** `src/descriptions.rs`、模块声明、公开导出、展厅页面/导航/搜索/文案/API 行与相关测试全部删除；`COMPONENT_EXCLUSIONS.md` 记录移除原因与迁移方式，README 不再宣称该组件，展厅 Card 页保留 `Card + Row/Col + Text` 的只读详细信息范例（两语）。全仓无 `el_descriptions` / `DescriptionsItem` 引用；外部宿主迁移属破坏性变更说明。474 单测、62 展厅测试全过，clippy 0 警告，gallery 编译通过。 |
| ~~D02 · Pagination 宽度与桌面布局 · P1~~ · **已完成（2026-12-02）** | **源码缺陷。** `src/pagination.rs:435–475` 页码用固定 `w(button_size)` 无内边距；24/32/40 是方块规格，不是数字宽度。上游 `pagination.scss:7–16` 本身采用 `min-width` + 左右 4px。改为 `flex_none` + 内容宽度、最小命中宽度和固定左右 padding（建议每侧 6–8 LP），字号固定不压缩，优先用等宽数字特性而非整控件等宽字体。高度沿现有密度；仅图标按钮仍可方形。 | 9/99/100/999/1000/9999/100000 与宿主最大值、三种尺寸、125%/200% 缩放、长中文与大字号，数字完整且左右留白，不遮挡相邻按钮；首/末页、当前页和禁用语义可辨。。**修复：** 页码改为 `flex_none` + `min_w(button_size)` + 左右 8 LP，数字随位数增长而不压缩（`pagination-page-100000` 宽于 32 LP 的回归测试），图标按钮仍为方块。三种尺寸、125%/200% 缩放与长中文留实机截图验收。 |
| D03 · Gallery 全部页面用自己的组件及复制 · P1 | **自用验收是要求，不是可选的重构。** 从 `examples/gallery.rs` 的框架、`demo.rs` 的共用样例外壳和 `api.rs` 的表区开始，覆盖 `pages/` 中全部组件页及组合场景。用公开 `gpui-el` API 搭导航、分栏、滚动、分组、栅格、文字、提示及操作；每页同时是示例和集成验收。不用手写容器、按钮、表格绕过已有组件：组合不出来就记录公共 API、尺寸、样式或交互缺口，按缺口整改。GPUI 原语只允许负责挂载/测量/画布/自定义插槽的示例内容或演示本身必需的底层夹具，逐处说明原因。API 表和事件表之间各自提供复制入口，复用 `Table::copyable(true)` 的 Markdown/剪贴板，原代码块复制保留。 | 为每页记录所用组件与必要原语、阻断项；遍历所有路由，两语 480/800/1200 LP，不丢示例、状态或交互。键盘分别复制 API 与事件表，内容互不串且带列头，中文、管道、换行正确；无事件不放空复制按钮。**本轮进度（2026-12-02）：** 64 条路由（含两个组合场景）均使用公共组件搭建正文；见 §6 逐页复核和验证边界。双语 480/800/1200 LP 绘制及重点操作回归已补，未逐个实机操作每个示例。 |
| ~~D04 · Card 分区与真实字重 · P1~~ · **已完成（2026-12-02）** | 上游 `card.scss` 用分区 padding 与分隔线，不规定固定标题/动作行高。`src/card.rs::render` 区分 header/footer/body 填充，纯字符串标题请求 `FONT_WEIGHT_PRIMARY`（500），不是 700；自定义 header 不必自动变粗。建议普通卡片水平 12–16 LP、标题/动作垂直 6–10 LP，正文按内容，按钮高 24/32 LP 时动作行约 36–52 LP（边框另计）；用 padding/最小高度，不截断、多行扩展，底部无内容不画空栏。先按卡片/展厅/表头/对话标题测编码字重、继承以及实际字体脸；解决“写 600/700 但显示常规”需查字体选择与 CJK fallback，不能全局把常规 400 改粗。 | 短/长中文、插入按钮、无头/尾、单/双动作三种密度，浅/深色分隔线与对齐一致；比对 GPUI 拉丁/CJK 400/500/600/700 同屏样张和选用字体，记录 macOS/Windows/Linux 各地区回退实际结果。。**修复：** 默认 padding 20→16，header/footer 使用 8 LP 垂直内边距 + 40 LP 最小高度并垂直居中，正文保留分区 padding；字符串标题继续请求 500 字重（不强制 700），自定义 header 不加粗。新增 header 紧凑度与正文 padding 回归测试；实际字体脸归 F01 实测。 |
| ~~D05 · Table 三个独立示例 · P1~~ · **已完成（2026-12-02）** | `examples/gallery/pages/table.rs:134–166,247–270` 同时开启 `.tree_parent/.default_expand_all/.expand_row/.summary`；`src/table.rs:3016–3117` 两个同形 caret 只靠位置猜用途。将「层级／子行」用默认关闭的树箭头放名称列，「详情」用有明确名称的专用列/图标，展开内容缩进或轻底区分；「汇总」用始终可见的底部横带与右对齐数值，标明全表/当前筛选/当前页口径。最后可有命名清楚的组合示例，但不能靠它讲三个概念。英文、中文和代码示例同步。 | 每个示例只切换一种状态。组合中左右/上下或明确按钮键能独立操作，点击详情不改树状态；关闭父级再开按语义保留子状态，汇总数不随视觉展开丢失。 |。**修复：** 展厅拆为 tree（默认折叠、树箭头随名称列）、detail（仅展开行，带本地化“行详情”名称）、summary（仅底部横带，合计右对齐并标注“全部行”）与清晰命名的组合示例四个独立 section；组合中树展开、详情、汇总互不干扰，汇总随源行变化。代码片段同步中英文案。 |
| ~~D06 · Tree 虚线 · P1~~ · **已完成（2026-12-02）** | `src/tree.rs::VisibleRow` 已有 `depth/path/parent`，行用 `8 + depth × INDENT`。添加**默认关闭**的连接线选项（例如 `.show_lines(true)`），展平时记录每层是否有后续可见兄弟以及当前末兄弟状态，按 `│ / ├ / └` 画细虚线几何，不插入字符或额外交互节点。祖先坐标在虚拟首行之前仍连贯；按过滤后投影而非原始兄弟数确定收尾。用语义边框色和像素对齐，不改变文字/折叠/复选位置与命中。 | 同级末尾止线、懒加载插入、折叠、过滤、虚拟首尾、深层窄窗、不同缩放与主题；连线不参与选中、剪贴板或读屏。。**修复：** 新增默认关闭的 `.show_lines(true)`；展平时为每行记录可见兄弟投影的 last 标记（过滤后同样成立），在行首按 `│ / ├ / └` 绘制 2 LP 实/2 LP 空的细虚线，末项只画上半段与横臂，祖先按是否有后续可见兄弟延伸；不插入字符、不参与命中/选中/剪贴板/读屏。新增投影标记与过滤后收尾测试。 |

### D02 的分页方案与边界

没有足够依据把某一种数字分页外观称为 macOS、Windows、Linux 通用标准。建议沿用 Element Plus `prev / pager / next / sizes / jumper / total / slot` 能力，在现有控件上做两种适应宽度的组合：

- **空间足够：** 首尾和当前附近的少量页码，使用低装饰、可见焦点、清晰当前态；页大小与总数放二级位置。页码数字自然增宽，不为大数字把所有小页码也统一拉宽。快跳省略号作为可选功能时提供真实按钮与「向前/后 N 页」名字；静态省略号则不可聚焦。
- **窄工具栏：** 「上一页 · 第 X / Y 页 · 下一页」，跳转/页大小移入有标签的次级行或菜单，优先保留翻页和位置反馈。现有 `compact(bool)` 是显式开关，不把它误称已按容器自动缩减；自动降级需根据实际可用宽度（含缩放与本地化）决定，而非仅看窗口宽度。避免在 0 结果时显示误导性的条目范围。
- 保留受控回调：焦点到稳定的控制项、禁用有平台语义、操作只发一次，现有较密集 Tab 流可改善为页码组单停靠点和箭头/Home/End。显式提交的跳页草稿与实时展示分离。若做结果范围，必须区分已知总行数与只有 `page-count`；不编造总数。采用紧凑式会少几个直接页码，保留跳页/键盘补偿；不把业务页数和样式绑定到某系统 SDK。

## 3. 分页、表格、树：功能矩阵与可追溯缺陷

| 对照 | Rust 已有 | 差异及取舍 |
| --- | --- | --- |
| Pagination（`pagination.md` / `pagination.scss` → `src/pagination.rs`） | 受控 current/page_size、布局、总数、跳页、页尺寸、背景/尺寸/禁用/单页隐藏、显式 compact。 | `page-count` 独立输入、prev/next 自定义文本和图标、交互式快跳、受控组合事务缺口；优先前者（服务端只返回总页）和 D02。页面大小变更只报 `onsizechange` 是 Rust 受控约定；文档说清当前页码交由宿主更新，勿重复发中间状态。 |
| Table（`table.md`, `table-v2.md` → `src/table.rs`） | 稳定键、正文可复制、固定表头、固定列、列宽与拖动、行选择/排序、宿主筛选/分页示例、可变高度与 span、详情/树/汇总、定高虚拟行。 | 筛选表头可宿主组合，不等于内置条件 UI；文字截断≠`show-overflow-tooltip` 可访问完整值。固定列与树/详情/汇总及可变行高和 span 有组合限制，树模式禁用本地排序；明确矩阵，不另立 TableV2。P1 补 disclosure 语义；P2 按需求评估表头分组/固定数据行、聚焦行/列的命令式滚动、保留选择策略/列完整值，和异高虚拟化（不能当作已实现）。列虚拟化仍沿既有延期。 |
| Tree（`tree.md`, `tree-v2.md` → `src/tree.rs`） | 展开/选择、级联半选、懒加载、过滤、自定义行、拖放上报、键盘和虚拟窗口合一。 | 上游 `check-strictly`、同级 accordion、自定义缩进、受控拖放 before/inside/after 和拒绝谓词需要映射；优先严格复选、独立展开语义及 D06。保留拖放由宿主更新数据，别隐式修改树。P2 再扩位置、手风琴和程序式滚动。 |

| ID | 优先级与证据 | 修法与回归 |
| --- | --- | --- |
| ~~B01~~ · P1 · **已完成（2026-12-02）** | P1 缺陷：`Pagination::render` 的 keyed `jumper` 只在初始化/输入/提交修改（`src/pagination.rs:306–310,361–375,550–573`）；Prev/Next 或宿主更新 `.current()` 之后，未编辑的跳页框残留旧数字。`onchange` 提交和 Go 并存，须测试失焦+点击是否重复。 | 状态拆分已应用 current 与带焦点的草稿，外部更新时非编辑态同步；空/非数字不跳；明确 Enter/Go 与 blur 提交策略，同一用户操作最多一个 `onchange`，受控宿主拒绝更新不假提交。测试从 1 点击到 2、草稿期间切页、总数缩小、0、极大数。。**修复：** 跳页框拆分「已应用页 / 编辑中草稿 / 已提交草稿」；非编辑且未改动时跟随宿主 current，编辑中不被覆盖；Enter、Go 与失焦共用一次提交守卫（blur 后点击 Go 不再重复上报）；空/非数字草稿不跳并回填当前页；越界值钳制且最多上报一次。新增跟随/非法/钳制/去重回归测试。 |
| ~~B02~~ · P1 · **已完成（2026-12-02）** | P1 缺陷：`pager_items` 接受任意 `usize`，仅 `.max(5)`（`src/pagination.rs:141–144,242–272`）；即使输入大到能导致 `Vec` 容量溢出也会尝试分配或构造整个序列。上游合法奇数 5–21。 | 入参和公共 `pager_items` 同一边界策略，归一到有限合法奇数或返回有文档的错误；性质测试保证页有序去重、包含当前/首末、间隙位置一致、条目数受限、极值不 panic。。**修复：** `pager_items` 将 `pager_count` 钳制到 5–21 的合法奇数，容量按 `page_count.saturating_add(2)` 计算；极值输入不再尝试无界分配。新增条目数受限、首末/当前可见、严格递增与 `usize::MAX` 不 panic 的性质测试。 |
| ~~B03~~ · P1 · **已完成（2026-12-02）** | P1 缺陷：`src/table.rs:3016–3117` 两个 disclosure 都是只有 `on_click` 的 `Div`，缺独立操作名称/展开语义；`on_key_down` 路径主要处理行位置和选中，不能代替两个独立展开控件。 | 使用可访问按钮或树列行键模型；孩子区与详情区用独立命名、稳定 ID、`aria_expanded` 和可见焦点，统一调用同一受控/非受控处理，阻止冒泡引发行选中。测试鼠标/键盘、树和详情同时开、滚动再回到同一键。。**修复：** 详情与树两个展开控件分别命名（本地化「行详情 / 子行」）、`Role::Button`、`aria_expanded`、可聚焦与可见焦点环；指针与 Enter/Space 走同一动作，阻止冒泡避免触发行选中。新增键盘展开/收起回归测试。 |
| ~~B04~~ · P1 · **已完成（2026-12-02）** | P1 缺陷：`flatten_filtered::matches` 在宿主谓词返回 false 时再用默认标签/值 OR，导致业务明确拒绝的节点仍命中（`src/tree.rs:388–405`）；走到折叠祖先时不展开，后代即使匹配也不可见（`:414–444`）。 | 谓词显式存在才全权决定；单次后序构建匹配投影和祖先临时展开，不污染用户原 expanded，清空还原。树深 O(n) 扫描，避免每祖先重复扫后代。测试自定义 false 否决默认命中、后代展开路径、清空和 keyboard reveal。。**修复：** 显式宿主谓词独占判定，默认标签/值不再兜底命中；过滤改为单次后序构建，折叠祖先下的匹配路径临时展示、不修改 expanded 集合，清空后恢复。新增自定义 false 否决、深层匹配路径与空 expanded 测试。 |
| ~~B05~~ · P1 · **已完成（2026-12-02）** | P1 风险：`visible_window` 直接以旧滚动偏移算首项，未与新 `rows.len()/height` 限幅（`src/tree.rs:449–452,764–807`）；在底部过滤到仍走虚拟化的 51+ 项或轮滚超界，首个画面可能只剩占位。 | 对真实 viewport 和总行数钳制再算窗口/占位，必要时过滤时重置或锚定保留选中项；测试 10k 滚到尾→过滤剩 60、巨大滚轮跳跃后第一帧可见最后一项。沿用 Select 已建立的测试思路，不另重审其已提交的居中功能。。**修复：** `visible_window` 先按真实内容高度与视口钳制滚动偏移，再把首行限制到最后一行内；过滤缩小列表或巨大偏移时首帧仍有可见行。新增 0 行、超大偏移与常规窗口测试。 |

## 4. 其余组件的一次对照矩阵

### 基础、配置与布局

上游证据为同名组件文档（Layout 对 `layout.md`、配置对 `config-provider.md`），Rust 证据见各行。没有本次新缺陷的历史事项仅作索引。

| 组件 / Rust 定位 | 已有能力 | 差异与建议 |
| --- | --- | --- |
| Button / `src/button.rs` | 类型/变体、尺寸/形状、图标、组、禁用/加载、点击、颜色覆盖。 | 上游 500 已正确请求；不要为中间权重实际回退而把按钮全部写成 700。即时指针态与既有禁用/加载读屏边界沿旧记录。 |
| Container / `src/layout.rs` | Header/Aside/Main/Footer、方向、尺寸、背景。 | 保留布局用途，不做 HTML 标签 API。展厅主架构已使用；组件页内部仍须落实 D03。密集工具栏不要强用默认 60 LP Header。 |
| Layout / `src/grid.rs` | 24 栅格、gutter/span/offset、对齐、响应式。 | 既有 Web 源断点用于上游型栅格，不用它替代嵌套窄容器的实际宽度；自用验收重点是 Splitter 内布局而非仅窗口宽度。 |
| Link / `src/link.rs` | 下划线策略、图标、禁用、平台打开 URL/回调、焦点。 | 原生 URL 打开替代 anchor 跳转；保持链接与命令按钮的可操作语义区别，不移植 Router。 |
| Icon / `src/icon.rs` | 两个 SVG 图库、名称映射、模板回退、自带 SVG/字体、大小和旋转。 | 与 Vue 包逐个组件导入方式不同，功能等效。未知图名为空；展厅应验收搜索、翻页、键盘与复制，不把缺图回退当成功加载。 |
| Text / `src/text.rs` | 语义色、字号、截断/多行、省略、粗体及富内容。 | 无 HTML `tag` 等价；`isTruncated` 尚不是可用测量结果，若详情表需要再提供实际溢出判定；`bold(true)` 已请求 700，实际字体见 F01。 |
| Scrollbar / `src/scrollbar.rs` | 自绘/原生、偏好、不隐藏、视口限制、滚动/边缘事件、键盘。 | 上游四态可见性未完整映射，不在本轮重开偏好；容器样式不抄 CSS 参数，真实触控板验收见旧 S01。 |
| Space / `src/layout.rs` | 横纵、对齐、wrap、尺寸、fill/ratio、自定义 `spacer`。 | `separator` 可用 spacer 实现；D03 在实际页面分别验收填充、折行、对齐和插槽，不只展示预设间距。 |
| Splitter / `src/splitter.rs` | 横纵分栏、尺寸、折叠、lazy、键盘、事件。 | 百分比和混合长度、拖动时仅移动预览线的档位按旧差异处理；展厅应在真实导航/内容布局用现有控件，留意嵌套浮层和最小面板宽。 |
| Config Provider / `src/lib.rs::init`, `src/theme.rs` | 应用级 Theme/Locale/IconPack。 | 子树级配置和窗口隔离并非同等，沿旧延期：同窗不同组件主题/语言需求发生再证实。 |
| Divider / 无独立 `el_divider` | 可用布局和边框令牌画线，不等于组件。 | 旧 P2 延期不重新立项；D03 若被分区分隔能力阻断，再评估标准横竖分隔、带文字位置和语义。 |

### 展厅具体迁移与全局字重

| ID | 范围及证据 | 方案与验收 |
| --- | --- | --- |
| G01 | `examples/gallery.rs` 已使用 WindowFrame/Container/Aside/Main/Menu；`demo.rs::section`、页级容器、侧栏窄窗和 `api.rs::render` 仍有原语组装。 | 用 `Space` 统一页节间距与操作行、`Text` 提供文案/字重、`Card` 提供需要外框的示例区、`Row/Col` 表达多列、`Scrollbar` 承担实际滚动、`Collapse/Transition` 处理代码区折叠；避免每节都堆卡片。代码编辑/选择可先保留专门响应器，但包装层复用组件。D03 对每页包括组合场景验收裁剪、焦点环、滚轮归属、弹出菜单按键和可复制结果；既有全路由绘制测试只验证基本布局，不等于操作可达。**实现与回归（2026-12-02）：** 页面和 API 区用 `Space/Text`，示例外壳用 `Card/Transition/Button`；宽窗侧栏与内容可通过 `Splitter` 调整，使用独立 `Scrollbar`，窄窗保留可操作菜单。Card 仅在声明 `body_max_height` 时截获正文滚轮，常规卡片不阻断页面滚动。逐页清单和剩余限制见 §6。 |
| G02 | `api.rs::render` 已给 API、事件、子组件表独立 ID，三列最小宽度合计约 550 LP；`Table::copyable` 已涵盖 Markdown 与超限导出。 | 共用构造函数启用复制，把动作固定在可见表头或水平滚动区外；每个具体表都独立。400 LP 在现有冒烟矩阵另外验证按钮命中及复制后仍能横滚/选择，不覆盖表头；双语 clipboard 校验表身份及表头，保留原代码复制。**源码与自动化已完成（2026-12-02）：** API、事件和子组件表各自使用 `Table::copyable(true)`，名称列同时提供可复制文本和等宽视觉渲染。400 LP 测试验证点击、Tab 后 Enter/Space、独立中英表头和数据、管道转义、换行压平、按钮不跟随横滚，以及横滚后仍可选择文字；无事件页无空表或复制按钮。 |
| F01 | `theme.rs::resolved_font`、`tokens::FONT_WEIGHT_PRIMARY`（500）、`src/text.rs` 的 BOLD（700）、`Table` 表头 BOLD 与既有 600 回退注记；`lib.rs::init` 仅注册宿主传入字体。 | 区分「源码使用错误权重」「语义层级不够」（D04）与「系统实际选错字体脸」；通过 400/500/600/700 同屏样本以及真实中英字体选择定位。若固定字体只有 Regular，就补相同 family 正确 weight 元数据或退回有字重的系统族，避免伪粗体和中英文全部加粗。记录 CJK fallback/font face，不能用源码 `.font_weight` 断言宣称像素已经正确。**样本已交付，实机未验收（2026-12-02）：** 初始化页提供同文案的 400/500/600/700 中英对照；Card 500、Breadcrumb 链接 700、Text bold 700 不变。实际字体脸、CJK 回退和截图仍需分别在目标平台记录。 |
| ~~B06~~ · P1 · **已完成（2026-12-02）** | P1 源码样式差异：`src/breadcrumb.rs:154,188` 非末项和分隔符一律 MID 500，上游 `breadcrumb-item.scss` 给可点击项和文字分隔符 bold、末项普通；非链接非末项不应因位置加重。 | 可点击非末项使用主文字色与 700，文字分隔符也用 700；静态非末项和当前项用常规文字色及 400，图标分隔不伪加粗。当前项默认不触发重复导航，确需可点击则显式配置并记录为扩展。回归覆盖「可点击／静态非末项／当前」、文字/图标分隔和末项回调；目标字形显示归 F01。。**修复：** 仅可点击非末项使用 700 字重与主文字色；静态非末项和当前项保持 400 常规色；文字分隔符 700、图标分隔不伪加粗。以 `item_weight` 辅助函数固定判定并新增单元测试；实际字形仍归 F01 实测。 |

### 表单与输入

| 上游组件 | Rust 已有 / 定位 | 功能差异及桌面取舍 |
| --- | --- | --- |
| Autocomplete | `auto_complete.rs`：本地/远程、debounce、首项高亮、自定义项、虚拟列表。 | 空态内容/位置缺少同等控制；Tab 焦点缺陷见 I01。 |
| Cascader | `cascader.rs`：层级、多选、strict、懒加载、过滤、自定义列、虚拟化。 | 多选目前是摘要，不等于可逐项删除的标签；缺独立展开/移除事件和过滤防抖。禁用、加载、过滤及打开事件见 I02。 |
| Checkbox / Group / Button | `checkbox.rs`：半选、受控组、上下限、样式和三色。 | 满额状态不反馈；和 Radio 的按钮组都不是连体。共用首/中/末边界；视觉间距允许显式覆盖，不影响焦点命中（I06）。 |
| Radio / Group / Button | `radio.rs`：受控组、方向键 roving、Home/End、按钮态。 | 连体几何同 I06，不用 Web 隐藏 input 还原键盘行为。 |
| ColorPicker / ColorPickerPanel | `color_picker.rs`：HSV/alpha、预设/最近用色、提交/清空、宿主服务接口。 | 无公开内嵌 Panel（沿既有延期）；HSL/常用命名色不是当前输入契约，非法值不应静默变主色（I07）。 |
| DatePicker / DatePickerPanel / DateTimePicker | `date_picker.rs`：单值/多选/范围、日期时间、快捷项、禁用、格式、单双面板。 | 无独立内嵌 Panel；默认时间、周起点需要 typed 配置，周数和日期导航见 I03。 |
| Form / FormItem | `form.rs`：受控数据、规则、触发器、异步世代、提交/重置、首错焦点。 | 正则/类型以及多 trigger 缺直接表达；`set_rules` 不自动重验。数值字段已接入不等于数值规则（I04）。 |
| Input / Textarea | `input.rs`：编辑/撤销/IME、长度、密码、行数、自适应、宿主文本建议。 | 不移植 HTML type/属性；长度截断行为差异（I05）；实机输入法和系统建议沿旧验收。 |
| InputNumber | `input_number.rs`：步进、长按、键盘、精度、解析/格式化、表单接入。 | 宿主 formatter/parser 可组合而非内置本地数字分组；维持最终值钳制，不照抄上游可能越界的精度次序。 |
| InputTag / InputOTP / Mention | 无独立 API；Select 标签、Input 选区与 AutoComplete 列表是可复用部件。 | 沿旧延期：标签自由输入、验证码整码粘贴、聊天 `@` 触发各有真实需求，不把组合部件算作等价。 |
| Rate | `rate.rs`：半星、评分文本、键盘与 Slider 语义。 | 简中默认读屏名仍为英语（I09）；保留 Rust 数值显示规则。 |
| Select / Select V2 | `select.rs`：分组、单/多选、远程、防抖、创建、虚拟列表、已选项居中/可选勾号。 | V2 按原决定合并，分组/自定义布局有窗口化边界。打开后的浮层位置、标签折叠数量与外观缺细粒度选项；数据行为见 I08。 |
| Slider | `slider.rs`：连续/范围、纵向、marks、步进与输入组合。 | 键盘绕过 mark 约束（I05），提示按拖动/聚焦的实际需要展示。 |
| Switch | `switch.rs`：自定义值、图标/文字、loading、同步守卫、开关语义。 | 异步确认可由宿主先驱动 Dialog；不是同等异步 `before-change`，修正含混文档。 |
| TimePicker / TimeSelect | `time_picker.rs`：范围、分段、禁用时分秒、滚列、确认。 | TimeSelect 尚是业务可组合方案，不等价内置起止/步长。编辑键归属及步进 Tab 压缩见 I03。 |
| Transfer | `transfer.rs`：双面板、过滤、移动/勾选、顺序、插槽、虚拟窗口。 | 缺默认勾选列表、Shift 批选；现有过滤谓词修正同 I02。 |
| TreeSelect | `tree_select.rs`：层级选择、strict、懒加载、可过滤、窗口化。 | 缺上游 `cache-data` 契约及默认展开控制等；方向键停在禁用项，清空禁用值的语义也与 Select 不同（I09）。 |
| Upload | 暂无独立 API。 | 沿既有宿主触发门槛：原生选文件/拖放、进度、取消重试；不在库中做网络上传服务。 |

| ID | 触发、证据与影响 | 修法及验收 |
| --- | --- | --- |
| ~~I01~~ · P1 · **已完成（2026-12-02）** | `auto_complete.rs::key` 把 Tab/Escape 同时消费，`input.rs` 的自定义按键回调据布尔结果阻断传播；列表开时 Tab 只关不移动。 | Escape 仍消费，Tab 关闭后放行或显式前进，Shift+Tab 同理；测试当前/下一个/前一个焦点及事件一次。。**修复：** AutoComplete 列表打开时 Tab 关闭并显式前进（Shift+Tab 反向），Escape 仍消费；Input 自定义按键回调按布尔结果决定是否阻断。新增当前/下一个/前一个焦点与一次事件测试。 |
| ~~I02~~ · P0/P1 · **已完成（2026-12-01）** | `cascader.rs::filtered_paths/select_path` 可走到禁用搜索项；`click_node/key` 与指针懒加载闭包不共用逻辑，未加载父项可能被 Enter 当叶子；`accept_input` 直改 `open` 漏显隐事件。Cascader 与 `transfer.rs::visible` 的自定义过滤同 B04：返回 false 后默认标签仍命中。 | 用唯一 `can_select` 守卫覆盖指针/快捷键/搜索，统一展开加载入口和回调，搜索明确 host predicate 优先；测试禁用叶子、未加载父项 Enter/Right、显隐顺序、自定义 false，10k 键入延迟另测。**修复：** `activate_node` 统一入口（禁用拒绝、懒加载父项触发 onload、已加载父项展开/选择）；`select_path` 与 `filtered_paths` 经 `path_selectable` 拒绝整条禁用路径；自定义谓词存在时唯一决定过滤（Cascader 与 Transfer）；`accept_input` 走 `set_open` 补发 `onvisiblechange`。新增 4 个回归测试（cascader 3 + transfer 1），425 单测全过、clippy 0 警告；10k 键入延迟留实测。 |
| ~~I03~~ · P0/P1 · **已完成（2026-12-01）** | `date_picker.rs::move_selection` 可直接报告被 `disabled_date` 禁止的日期；DatePicker/TimePicker 的 `key` 可先于输入吞 Left/Right；周日起始网格用首日 `%V`，跨年出现不符本行主体的周号；TimePicker 各步进箭头独立 Tab（范围最多 12）。 | 分离预览/提交，所有入口共用禁用规则、闭合后的 IME/光标优先；周起点与周编号采用明确一致规则。步进按钮改组内导航；测周跨年、不可选日、左右移动光标、HM/HMS 范围导航及一次提交。**修复：** `move_selection` 沿移动方向跳过禁用日（有界扫描，全禁日历不动不报）；DateTime `confirm` 拒绝禁用草稿；两组件 `key` 在面板关闭时放行 left/right/up/down/page-up/page-down 给输入框光标/IME；周号改用行首 +4 天（星期四）的 ISO 周并对 Sun/Mon 起始网格都一致（抽为 `row_week_label`）；TimePicker 步进改为每（侧×单位）一个 focus group，仅活动单位为 tab stop，组内 Up/Down 步进、Left/Right 跨单位/跨侧、Enter/Escape 复用 `state.key`。新增 5 个回归测试（周跨年、禁用日跳过与全禁、闭合光标放行、DateTime 禁用草稿拒绝、步进组 Tab 离开组），431 单测全过、clippy 0 警告；IME 平台表现留实测。 |
| ~~I04~~ · P1 · **已完成（2026-12-02）** | `form.rs::validate_with_locale` 的 `min/max` 明确比较字符长度；`set_number_field` 仅转为文本。年龄 25 遇 `.min(18)` 会按 2 字符失败；同字段多错 UI 保留后条。不是回归已实现的数值绑定，而是数值范围规则缺口。 | 添加显式数值规则（保留既有长度语义），定义有限性及空值，UI 错误稳定使用首条、结果可保留全部。测试 5/25/200、空值、非数值、异步过期与首错聚焦。。**修复：** 规则新增 `numeric(true)`，min/max 比较解析后的数值（非长度）；空值或非数值跳过范围检查，UI 固定显示首条错误、结果保留全部错误。新增 5/25/200、空值、非数值与异步过期测试。 |
| ~~I05~~ · P1 · **已完成（2026-12-02）** | `input.rs::clamped_edit` 超长度整段拒绝：只余 1 字时粘贴两字不进入；IME 的具体事件表现待平台复现。`slider.rs` 键盘增减走普通 step，指针才走 `quantize_marks`。 | 粘贴/IME 提交只接收容量内的有效文本边界，预编辑不被截作已提交；作为一次撤销。Slider 键盘走相邻合法 mark（不是每次量化回同一值），覆盖稀疏/范围/Home/End 及无标记回退。。**修复：** 粘贴/IME 提交只接收容量内的有效字符边界并作为一次撤销；Slider 键盘按相邻合法 mark 移动，PageUp/Down 跳 mark、Home/End 保留边界、无 mark 回退 step。新增截断与稀疏/范围 mark 测试。 |
| ~~I06~~ · P1 · **已完成（2026-12-01）** | `checkbox.rs::apply_defaults` 满限仅抑制事件，Select `select_option` 类似；`.limits()`/`.multiple_limit()` 后选项仍像可执行。Checkbox/Radio button 分组整边框、逐项圆角和默认间距不构成分段。。**修复：** Checkbox 组到 `.limits()` 上限时把未选子项置为 disabled（绘制与键盘共用），已选项保留撤销路径，显式 `disabled(false)` 仍由宿主决定；Checkbox 与 Radio 的 button 组改为共用一个外框 + 首/中/末内接缝（末项不画接缝，单项即两端），连体组默认间距 0、普通组仍 30 LP 且可显式覆盖。新增 3 个回归测试（满限仅禁用未选项、Checkbox 分段、Radio 分段）；Select 遗留项已补：满额时未选项与创建项不可点击，方向键、Home/End、Enter 和按键查找跳过不可用项；保留已选项的移除路径，释放名额后可继续选择。当前 GPUI 后端不提供原生禁用状态桥接，读屏仍待验证。本批（I06/I07/I09/I10/N01/N02/N03）464 单测、2 个指针策略集成测试全过，clippy 0 警告，gallery 编译通过；实机缩放、读屏与指针表现留实测。 |
| ~~I07~~ · P1 · **已完成（2026-12-01）** | `color_picker.rs::Color::format` 关闭 alpha 仍可能出 Hex8；解析失败 `sync_value` 回退主色；饱和/色相/透明度指示使用硬编码 280 LP，窄窗拖动映射来自实际 bounds；alpha 无完整键盘语义。。**修复：** alpha 关闭时颜色在解析/预览/提交各入口统一置为不透明，`Color::format` 严格按 `show_alpha` 输出（六位 Hex、rgba 的 alpha 记 1.000）；非法或空草稿置 `invalid_value`，面板在输入框下显示本地化错误且拒绝确认旧色，宿主值无法解析时保留可见色但不静默提交。指示器改用实测轨道宽度/高度，窄窗不再按 280 LP 越界。饱和亮度、色相、透明度三条轨道各自可聚焦（`Role::Slider`、通道名与数值、可见焦点环），方向键/Shift/PageUp/PageDown/Home/End 按通道步进，无 alpha 时透明度通道不响应。新增 2 个回归测试（隐藏 alpha 输出、逐通道步进）与 4 条双语词条。 |
| ~~I08~~ · P0/P1 · **已完成（2026-12-02）** | `select.rs::key` 优先执行 closed+clearable 的整组清空，导致多选 Backspace 清全组而不是最后可删除标签；typeahead 缓冲无时间边界。单选原有清空键是有意桌面等价，不能无替代直接删除。 | 多选单步移除优先，保留显式 Clear 操作；单选定义防误触且可达的清空键。typeahead 添加超时/关闭重置，查找无匹配可重开单字符；回归受控/禁用标签及输入间隔。。**修复：** 多选 Backspace 优先移除最后一个可删除标签（显式 Clear 保留整组清空）；单选清空键保持有意桌面等价；typeahead 缓冲 500 ms 超时、关闭重置、无匹配后可重开单字符。新增受控/禁用标签与输入间隔测试。 |
| ~~I09~~ · P1 · **已完成（2026-12-01）** | `rate.rs` 默认读屏名硬编码 `rating`；`tree_select.rs::key` 遍历禁用行，`click_row` 才拒绝，清空路径是否保留禁用值也需统一契约。。**修复：** Rate 默认读屏名改用 Locale（`Rating`/`评分`），显式 `accessibility_label` 仍优先；TreeSelect 上下键跳过禁用行并环绕、全禁用时高亮停在原处且 Enter 不提交，清空与 Select 对齐——禁用值保留（多选过滤、单选置空仅当值可用），仅实际变更时上报 `onchange`，`onclear` 保持一次。新增 3 个回归测试（导航跳过/清空保留、全禁用、词条断言）。 |
| ~~I10~~ · P2 · **已完成（2026-12-01）** | Form 家族仍有 `cursor_not_allowed/cursor_pointer`（如 `input.rs`、`checkbox.rs`、`select.rs`、`date_picker.rs`），不能引用旧交互样式结案作为全库已清。。**修复：** 按桌面指针策略逐类清理：Checkbox/Radio/Switch/Tag/Input/InputNumber/Select/DatePicker/TimePicker/ColorPicker/Menu/Pagination/Tabs/Table 行/Tree/TreeSelect/Cascader/Dialog 关闭按钮移除手型与禁止指针，禁用态只由绘制和辅助状态表达；Input 保留 I-beam，Link/Breadcrumb 链接保留手型，表格列宽、Splitter/Drawer 缩放与 Image 平移保留专用指针。新增 `tests/pointer_policy.rs` 固定「控件只有箭头」与「链接/文本/拖拽保留语义指针」两条守卫。键盘与目标桌面（macOS/Windows/X11/Wayland）实机指针表现仍留实测。 |

### 数据展示

| 上游组件 | Rust 已有 / 定位 | 差异与桌面取舍 |
| --- | --- | --- |
| Avatar | `avatar.rs`：图片、形状、尺寸、文字/首字母、组与溢出。 | 保留 CJK/ASCII 首字母的本地增强；超限组的读屏与布局沿旧验收。 |
| Badge | `badge.rs`：数值、上限、dot、隐藏、偏移、自定义色。 | 描边使用徽章自身填充色，未形成与下层内容的分隔（V01）。 |
| Calendar | `calendar.rs`：受控日期、范围、单元格渲染、月/日键盘导航。 | 月标题默认 15/500，上游继承正文；与 Card 共同比较显示层级，不把明显标题强制归为正文。P2 统一 DatePicker 的周起点和日期首末边界。 |
| Card | `card.rs`：内容区、标题、底部、阴影、内滚。 | 上游分区水平 20/垂直 18，与 Rust 默认 `padding` / `padding-2` 对应；按钮行单 36 LP 垂直留白偏松是桌面密度问题。字符串 header 用 15/500，footer 继承，和上游都继承正文不同；默认和定制决定见 D04/F01。 |
| Carousel | `carousel.rs`：横纵、方向键、箭头/指示器、自动轮播、卡片模式。 | 不全面复制 Web 过渡；焦点/悬停、窗口非活动、减少动效下只允许有用的视觉更新。按业务决定是否需要单张懒挂与更细时长控制。 |
| Collapse | `collapse.rs`：多个/手风琴、标题/正文、禁用/键盘、同步拦截。 | Promise 不直接移植；宿主异步决策后更新受控值。500 是正确基线，32 LP 是旧桌面密度取舍。 |
| Empty | `empty.rs`：插画尺寸、自定义内容、描述。 | 当前原生插画 64 LP、间隔 8 LP vs 上游 160/20，紧凑工作区是合理候选，但应记录默认偏离并验收可选大空态（V03）。 |
| Image | `image.rs`：fit、占位/失败态、预览序列、键盘、缩放和平移。 | 缺预览工具栏旋转及明确的 1:1 模式（重置≠1:1）。保留桌面键盘与拖动，不移植 Web referrerpolicy 等。 |
| Infinite Scroll | `infinite_scroll.rs`：限距、节流、高度、禁用、键盘与加载回调。 | 现默认固定 320 LP，不是父面板填满；工作区中的活动列表应可按分栏剩余空间使用。宿主仍负责请求合并、失败和结束状态。 |
| Progress | `progress.rs`：线/圆、语义状态、striped/indeterminate、文字和颜色。 | Dashboard 缺口；颜色 stops/函数不等价单一覆盖；状态图标与圆形尺寸/色差见 V02。至少保留可读进度和无障碍状态。 |
| Result | `result.rs`：语义图标、自定义标题/说明/额外操作。 | 组件基线结构齐；40 LP 级视觉留白适合整区结果，不应做成每个小面板默认占位；D03 分场景验证。 |
| Skeleton | `skeleton.rs`：loading、变体、自定义形状、脉冲/减少动效。 | 占位用来保布局，不用于极短等待；检查和实际内容高度对齐。是否需上游 throttle 组合以真实闪烁场景为准。 |
| Statistic / Countdown | `statistic.rs`：标题、数值、精度/分隔符、前后缀/自定义格式。 | 无独立 Countdown。用单调计时和可测试时间源做显示，恢复窗口后重新计算剩余时间，finish 一次；场景触发再排期，不用后台按秒累减。 |
| Tag / CheckTag | `tag.rs`：类型、effect、尺寸、关闭、多种键盘与选择语义。 | 保留立即挂卸载/圆角偏离，不为复制 CSS 加过渡副作用；验收可关闭与行选择独立。 |
| Timeline | `timeline.rs`：竖向、反转、时间戳、节点颜色/大小/内容。 | 上游 slot 以自定义内容表达；窄窗验证长时间戳/文本的折行不遮住节点。 |
| Watermark | 无独立 API。 | 旧 P2：确有审计/机密展示需求才评估，明确只做视觉标记，不宣称阻止截屏。 |

| ID | 触发及证据 | 修法与验收 |
| --- | --- | --- |
| ~~V01~~ · P1 · **已完成（2026-12-02）** | `badge.rs:292–293` 描边颜色等于填充；上游 `badge.scss` 分隔环取表面色。叠在头像/角标时失去轮廓。 | 使用实际宿主表面令牌，允许局部覆盖以配异色底，dot/count 两态在明暗主题测像素和高对比。。**修复：** 描边改为宿主表面色 `theme.background()`，新增 `.ring_color()` 供异色底覆盖，dot/count 共用；不再与填充同色。新增 ring 与 fill 独立性的单元测试。 |
| ~~V02~~ · P2 · **已完成（2026-12-02）** | `progress.rs::render` 始终显示数值，上游 `progress.vue` 结束/警告态以状态图标替换；圆默认 100 vs 126、字号 16 不随直径、状态色采用主题角色而不是上游圆形常量。 | 描述型状态引入可选图标及读屏值；小条形仍可按场景保留数字。圆形字号跟直径有界变化；默认直径和状态色按宪章登记原生偏离而非默认新增任意魔数。状态×形状×尺寸回归。。**修复：** 非默认状态默认以 success/warning/exception 图标替换描述文字（`.show_status_icon(false)` 可保留数字），读屏仍播报百分比；圆形中心字号随直径在 12–28 LP 有界变化，图标随直径 16–40 LP。新增图标替换/关闭/默认三态回归测试。 |
| V03 · P2 | `empty.rs` 的 64/8、`calendar.rs` 的标题权重和 `card.rs` 的分区都应纳入密度样本；它们是可核对的差异，不等于样式缺陷。 | 将紧凑工作区、整页空态、卡片/日历标题组成样本；检查视觉层级、无内容时分区不占位、缩放和 CJK 换行。**样本已交付，实机未验收：** Empty 页保留默认 64 LP 紧凑空态，增加 160 LP 整页插画及可执行的刷新示例；Card/Calendar 页保留标题与有／无分区对照。明暗、缩放以及长中文的视觉层级仍需实机截图。 |

### 导航、反馈与其他

| 上游组件 | Rust 已有 / 定位 | 差异与桌面取舍 |
| --- | --- | --- |
| Affix / Anchor / Backtop / PageHeader | 无一对一独立 API。 | 沿旧延期：用 ScrollHandle、Menu、Breadcrumb、Button 等可组合实现钉住/锚点/回顶/返回，但不算原生等效 API。按真实导航场景再决定公共入口。 |
| Breadcrumb | `breadcrumb.rs`：分隔、链接、当前项说明、超长裁切。 | 链接地位/末项行为和权重见 B06；当前项默认不要重复触发导航，显式允许需记录为扩展。 |
| Dropdown | `dropdown.rs`：三种触发、分割按钮、点击后关闭、动态内容、滚动和按键。 | 真实指针打开后键盘接管有缺口，split 默认文案未本地化（N01）。 |
| Menu | `menu.rs`：层级、横纵、分组、展开、快捷键、typeahead；宿主处理路由。 | 不复刻 Vue Router，常规动作/禁用的指针残留归 I10；真实系统菜单仍按宿主接口与旧验收。 |
| Steps | `steps.rs`：状态、方向、简洁、图标、进度与多槽位。 | 只读进度与可操作导航保持语义分离；不要为移动端样式改桌面焦点顺序。 |
| Tabs | `tabs.rs`：多外观、四向、增删、溢出滚动、可见焦点。 | 方向键尚不区分轴（N04）；保留键盘关闭与选项溢出能力，不将焦点和选中混为一谈。 |
| Alert | `alert.rs`：严重性、效果、图标、描述、关闭与播报。 | 长内容与关闭区按窄窗/缩放矩阵验收，非阻断提示不抢焦点。 |
| Dialog | `dialog.rs`、`dialog_window.rs`：sheet / floating、before_close、焦点和可选平台窗口。 | 桌面默认 sheet 是有意偏离，不抄 Web 居中；真实归属、拖出释放、失焦沿老 M03 等。 |
| Drawer | `drawer.rs`：方向、px/比例、尺寸限制、生命周期、边拖和键盘调尺寸。 | 保留现有 inspector 语义；与 DOM append 无同名接口，真实后端验收沿旧项。 |
| Loading | `loading.rs`：局部遮罩、忙状态和窗口焦点隔离、减少动效。 | 作用域由显式区域/宿主控制，无 Web 全局指令或全局 body lock 的一对一入口；K02/S01 未验收。 |
| Message | `message.rs`：类型、分组、关闭、计时/暂停、长内容。 | 默认 Info 图标与上游无显式类型的裸消息不同；分组徽章遮挡已在基线之后由 `3e456af` 修复：徽章与边框所在元素分开绘制；`grouped_badge_paints_above_message_border` 验证绘制顺序和关闭操作。 |
| MessageBox | `message_box.rs`：确认/关闭、非阻塞路径、可打开宿主窗口。 | 缺 `prompt`（草稿、校验、提交/取消）与部分 Dialog 选项透传；有输入确认场景先做 Input/Form＋Dialog 的受控组合，不新增全局字符串服务。 |
| Notification | `notification.rs`：位置、动作、计时、暂停、持久记录。 | 窄窗进度条问题见 N02；应用内通知不冒称系统通知。 |
| Popconfirm / Popover | `popconfirm.rs`, `popover.rs`：内容与可操作按钮、焦点归属、自动放置。 | 上游专用字号被 Tooltip 共用路径覆盖（N03）；有限宽度应保持可探索和动作可达。 |
| Tooltip | `tooltip.rs`：鼠标/焦点触发、位置、颜色、延迟、角色。 | 纯提示保留短文本和 12 LP；精细位置/宽度可按宿主场景提供，交互内容归 Popover。 |
| Tour | `tour.rs`：定位步骤、遮罩、上一/下一、关闭与局部样式。 | 定位时目标被滚动隐藏、切窗口等走已有浮层边界实机验证。保留减少动效并让 Escape 可退出，不把所有首启做成多步遮罩。 |
| Segmented | `capsule.rs` 已有 CapsuleSegments，单选、值、键盘/RadioGroup、主题覆盖。 | 基础用户任务可迁移，不是完全对齐；上游方向、block、尺寸、逐项禁用/插槽差异按真实使用补进入现有组件，优先避免平行 `el_segmented`。 |

| ID | 触发、证据与影响 | 修法及验收 |
| --- | --- | --- |
| ~~N01~~ · P1 · **已完成（2026-12-01）** | `dropdown.rs:408–421,485,700` 仅键盘打开转移焦点；指针点击/右键开后菜单不获键盘焦点，而触发器 open 分支退出，方向键/Esc 不一定能用；默认 split 文案 `"Actions"`（`:728`）。。**修复：** Click/ContextMenu 打开（含指针）时菜单接焦点并记录原焦点，关闭后还原；Hover 打开不抢焦点。默认 split 主按钮文案改用 Locale（`Actions`/`操作`），显式 label 不变。新增 1 个回归测试（指针打开 → Enter 执行首项 → 再开 Escape 后 Enter 不再触达）。 |
| ~~N02~~ · P1 · **已完成（2026-12-01）** | `notification.rs:435–436,531–532` 外框按窗口缩小，进度仍按 330 LP 计算，窄窗且进度足够大时可能超右缘；底角裁剪待实际绘制确认。。**修复：** 进度改为贴框整宽轨道 + 相对比例填充，填充按框架底角裁剪，不再按 330 LP 计算；焦点与关闭按钮不受裁剪。新增 1 个回归测试（200 LP 窄窗下填充不超过轨道、轨道不越窗）。 |
| ~~N03~~ · P1 · **已完成（2026-12-01）** | `tooltip.rs:766` 共用 12 LP，Popover 正文与 Popconfirm 问句未覆盖；上游 `popover.scss` 用 14，后者复用 Popover。。**修复：** Tooltip 新增 `content_text_size`（默认仍 12 LP），Popover 正文与 Popconfirm 问句使用 14 LP、20 LP 行高；纯提示不变。新增 1 个回归测试（Popover 正文大于纯 Tooltip）。320 LP 以下长中文与操作可达性留实测。 |
| ~~N04~~ · P2 · **已完成（2026-12-02）** | `tabs.rs:721–722` 两轴同时接受；`menu.rs`/`tabs.rs` 有商业应用控件不宜使用的禁用指针，另见 I10。 | 横向优先 Left/Right、纵向 Up/Down，其他键是否进入面板按使用场景定义；验收四方向及删除后重定位。。**修复：** 横向标签条只响应 Left/Right，纵向只响应 Up/Down（Home/End 共用），其他轴键不再切换。新增横/纵四方向回归测试；活动项被删除时，非受控模式重定位到相邻可用项，受控模式沿宿主选择迁移焦点，拒绝删除不改变当前项。新增三条实际键盘关闭路径回归；禁用指针已在 I10 清理。 |
| ~~N05~~ · P0/P1 · **已完成（2026-12-01）** | `time_picker.rs` 滚列方向键与步进按钮方向相反（列表升序、按钮增在上）；`stepper`/`list_height` 未随 RenderOnce 同步；列间无间距、范围面板偏窄；键盘步进后不回滚列、滚轮停在半行。`date_picker.rs` 年/季/月面板方向键只翻页不落选，换页后无任何高亮，Enter 仍提交旧草稿；page-up/down 在年视图只移一个月。范围选择器单输入框显示 `start - end`，与上游双输入框不符。。**修复：** TimePicker 列表态 ArrowDown=下一值、ArrowUp=上一值，步进态跟随按钮（Up 增 Down 减）；`stepper`/`list_height` 每次渲染写入 state；列容器加 4px 间距与内边距、范围面板加宽至 384；`step` 后按单位居中回滚（`scroll_active_unit`）；滚列 `on_scroll` 按行（32px）吸附并钳制到末行。DatePicker 年/季/月面板新增 `unit_cursor` 键盘光标：方向键按 ±1/±4 个单位移动并跳过禁用单位，跨页翻页且光标随页可见，Enter 与点击等价（日期类型钻取、月/年/季类型提交），page-up/down 按视图单位翻页（十年/一年/一月）并重锚光标；`picker_cell` 增 `cursor` 高亮。范围模式改为共享外框的双输入（`render_range_control`/`render_range_field`，`input.rs` 增 `borderless`）：各自占位符、逐侧缓冲/提交（保留另一侧）、点击起始/结束字段分别以对应侧打开面板、容器统一清空与箭头。新增 8 个回归测试（列表方向、步进回滚、行吸附、年光标翻页、Enter 钻取、翻页重锚、日期/时间范围逐侧编辑），439 单测全过、clippy 0 警告、gallery 编译通过；实机视觉与 IME 表现留实测。 |
| ~~N06~~ · P0/P1 · **已完成（2026-12-01）** | `time_picker.rs` 滚列容器缺 `w_full`，时/分/秒列被压到内容宽（约 15px）而非均分；列表高度 192px=6 行，居中公式 `selected*32-(192-32)/2` 落在半行（如 9→208px=6.5 行），首尾行被切半且各列因选中值不同而上下错位（时列 9 在分列两行中间）。`date_picker.rs` DateTime 面板打开时 Enter 只改草稿不 confirm，confirm 按钮无法用键盘到达/激活；DateTime 的月/年单元格走 `select_date`（无钻取、无提交、无关闭，死路）；月/年/周类型的绑定值 `"2026-04"`/`"2026"`/`"2026-W48"` 用 `NaiveDate::parse_from_str` 按无天格式解析必然失败，选择后输入框回显为空。。**修复：** 滚列容器加 `w_full`，时/分/秒列（及步进段）按 flex 均分，列加 `debug_selector` 供测试；列表高度改为整奇数行（`unit_list_height`：5–7 行 × 32px，默认 224px=7 行），`scroll_active_unit` 改为 `(selected - (可见行-1)/2) * 行高` 并钳制到整行边界，任何列的偏移都是整行，首尾刻度完整、各列对齐。DateTime 面板打开时 Enter 调 `confirm`（等价确认按钮，实测 Tab 从输入框进入弹窗、末个 stop 即 confirm 按钮、Enter 激活并提交关闭）；DateTime 的月/年单元格与 Date/DateRange 一样钻取（抽 `drill_view`/`unit_cell_drills`，年→月→日，键盘 Enter 同路径）。`parse_bound_date_with` 为月/年/周族增加无天解析（月 `YYYY-MM`→月初、年 `YYYY`→年初、周 `YYYY-Www`→该周周一，新增 `iso_week_to_date`），`parse_date_pattern_value` 对无 `%d` 的自定义 `value_format` 补 `-01` 重试，月/年选择后输入框正常回显。新增 5 个回归测试（列均分与整行、DateTime Enter+Tab 到 confirm、DateTime 月钻取、月/年回填），444 单测全过、clippy 0 警告、gallery 编译通过；实机视觉留实测。 |

**无上游一对一组件的原生能力。** TitleBar、WindowFrame、DialogWindow、Transition、Popup/Layers、Locale/Theme 与平台回调归宿主/原生架构：可复用，不反向要求 Element Plus 有对应 API；Transition 保留组件级动画，不复刻已排除的 Vue 包装器。已有桌面阻断沿旧清单。

## 5. 实施顺序与验收门槛

1. **先修数据/焦点路径：** I02、I03、I08 的错误提交和破坏性清空优先，紧接 I01/I04/I05/I06/I07/I09、B01–B05、N01。每项先写最小失败用例，再合并重复守卫。虚拟行以第一帧及正确键为准，不以多次重绘后出现作为通过。
2. **再改用户直接看到的控件：** D02/B02 内容宽分页、D04/F01 卡片与字重、D05/B03 三种表格操作、D06/B04 过滤后树线、B06/V01/N02/N03/N04 等样式或话语反馈。记录上游值、旧 Rust 值、新值和桌面理由，不做全库随意放缩。
3. **展厅自用与迁移：** D03/G01/G02 分共用外壳、通用样例区域、每页和组合场景交付。组件能力阻断前置修复，禁止降低自用要求。按 D01 移除 Descriptions 后，路由/搜索/API/文案不能留空壳。低频差异按明确宿主场景排期，而非以组件数量凑齐。
4. **验收边界：** 源码修复阶段为受控状态、禁用、键盘、一次回调、剪贴板与虚拟范围加 GPUI 定向回归。真实 macOS/Windows/X11/Wayland 仍需补输入法、字体、触控板、缩放、读屏、原生窗口与系统剪贴板；大数据另按 release 指标检查，发布仍按旧清单。

## 6. 本轮展厅逐页复核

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

- **已验证：** GPUI 测试后端遍历全部路由，覆盖英语/简中、480/800/1200 LP、明暗与普通／高对比外观；另有 400 LP 的表格复制/横滚测试及既有组件交互回归。绘制遍历不等于每页的所有操作已覆盖。全目标测试 482 个库测试、5 个集成测试、68 个展厅测试通过，2 个既有忽略项未执行；10 个文档测试与严格 Clippy、格式检查通过。
- **仍未关闭：** F01/V03 字体脸、CJK 回退和视觉密度截图；D03 逐页实机交互，包括窄窗/缩放、原生滚轮与焦点；其他平台及发布检查同 §5。固定列与汇总不完全组合、汇总表在极窄窗口仍依赖外层横滚；审计中按场景延期的项目不标为已实现。


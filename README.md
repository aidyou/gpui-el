# gpui-el

以 Element Plus 为设计基准的 Rust 原生 GPUI 组件库。组件直接构建在 GPUI 上，不需要 Vue、WebView 或本地 Element Plus 源码。长期设计与验收规则见 [CONSTITUTION.md](CONSTITUTION.md)。

## 使用与展厅

如果 `0.1.0` 尚未发布，可先从本仓库使用：将其克隆到宿主项目同级目录，然后在宿主的 `Cargo.toml` 写入：

```toml
[dependencies]
gpui-el = { path = "../gpui-el" }
gpui = { package = "gpui-fast", version = "=0.1.19" }
```

宿主应使用相同来源和版本的 GPUI，避免 `App`、`Window` 等类型不兼容。展厅使用匹配的 `gpui-fast-platform`，在 Linux 构建中启用了 X11 和 Wayland。展厅需要可用的图形桌面会话和 GPUI 原生依赖；Linux 需要对应的图形、字体（如 FreeType）及窗口系统库（X11 路径包括 `libxcb.so.1`）。下面的命令在本仓库根目录执行：

```bash
cargo run --example gallery
```

展厅按 dev 构建运行，`Cargo.toml` 中 `[profile.dev.package."*"] opt-level = 2` 只优化依赖（GPUI 的布局、排版和绘制），本仓库自身的增量编译仍然很快。未优化依赖时同一页面的每帧耗时约为优化后的 9 倍，hover 高亮会明显落后于指针；调整渲染性能前先用 `cargo test --release --example gallery perf_draw -- --ignored --nocapture` 记录基线，不要凭未经测量的猜测改结构。

展厅入口是 [`examples/gallery.rs`](examples/gallery.rs)，组件页面位于 [`examples/gallery/pages/`](examples/gallery/pages/)；库入口是 [`src/lib.rs`](src/lib.rs)。例如 `el_button().label("确定")` 即可构造默认按钮，`.onclick(...)` 注册点击回调。组件事件统一使用 `on` 加事件名（如 `onselect`、`onclose`），旧的下划线方法名不再保留；GPUI 原生方法名不变。共用尺寸、间距和圆角见 `gpui_el::tokens`。

循环中从同一调用位置创建多个 Button、Aside、Main、Loading 或 Table 时，应显式提供稳定且在同级唯一的 `.id(...)`。

组件代码不会因控件输入触发 panic：未知图标名绘制为空，非法尺寸回落到默认值，内置语言资源解析失败时使用英语词条。需要调用方决策的初始化失败（例如字体信息被文本系统拒绝）返回 `gpui_el::Result`，错误类型为 `gpui_el::Error`，是否视为致命由宿主决定。库源码在测试之外编译时禁止 `unwrap`、`expect`、`panic!`、`todo!`、`unreachable!` 和可能越界的索引切片（见 `src/lib.rs` 的 lint 门禁）。

## 上游参考快照

参考项目：[element-plus/element-plus](https://github.com/element-plus/element-plus)。当前基线 `element-plus-dev` 与公开 commit 的对应关系未确认，也没有可下载的已校验归档；不能用 `2.14.8` 标签或当前开发分支直接替代。同一工作流若已挂载该快照，可直接使用；换机器请向维护者索取原始源码快照。拿不到快照时可继续做不依赖上游的工作，但不要把视觉和行为对照标为已验证。

拿到快照后，核对[宪法第 2 节](CONSTITUTION.md#2-上游基线与取证规则)的主题文件指纹和下列文件，再按快照自带的锁文件搭建对照环境。`.nvmrc` 指定 Node.js `22.13.0`，`package.json` 指定 pnpm `12.18.0`；这是快照声明的版本，不是浏览器验收记录。

| 上游文件 | `git hash-object` |
| --- | --- |
| `pnpm-lock.yaml` | `948aae0c532c0222cafa91381c8e126f325111d7` |
| `pnpm-workspace.yaml` | `f6421d9f659ddc49c1cb9b8fa6a38778e16f511e` |

本轮已用用户指定的 `element-plus-dev` 目录复核上述两份锁定文件及宪法所列三份主题文件。完整目录的规范化 tar 流 SHA-256 为 `085dd07e440b20aa722f3eb7231d0000df6d8fa15d61bf7d67ac307709b47edb`。取得同一份原始源码后，在安装依赖前复算（GNU tar 1.34，`UPSTREAM` 指向源码根目录）：

```sh
LC_ALL=C tar --format=gnu --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner -C "$UPSTREAM" -cf - . | sha256sum
```

此指纹用于识别本轮整份本地快照，不冒充公开 commit 或可下载归档。抽样计算样式见[桌面化审计](DESKTOP_UI_AUDIT.md#上游快照与样式抽查)。跨机器分发仍需提供同一原始快照或确认公开 commit；若要换基线，须先对照组件实现、样式及文档差异，再评审切换。

## 开发交接：首提交 `e9cd627`

| 证据级别 | 已知状态 |
| --- | --- |
| 自动化检查 | 统一令牌与事件命名、拆分展厅后，重新执行了全目标测试（含展厅页面与图标等宽网格）和文档测试。Table 的文字选择、拖动不触发行点击、滚轮不带动外层容器均有回归用例；Switch 的指针/键盘单次触发、禁用与 `before_change` 拦截、Checkbox/Radio 的单次触发、半选与分组默认传播、Rate 的整星/半星/方向键步进与只读拦截、Slider 的整行命中、手柄外围抓取不跳值、横向/纵向拖动（含拖出滑道仍跟踪）/键盘步进与范围排序，Input 的键入/Ctrl+A 替换/退格/清空/失焦提交、IME preedit 替换标记区与 end→input 单次提交、多行 Enter/视觉行移动也有回归用例；InputNumber 的数值解析、范围/精度/严格步长、清空值、草稿提交、边界步进、只读拦截、渲染控件点击与上下键步进也有回归用例；Select 的过滤、单选事件与显隐、多选切换/上限/移除、清空保留禁用值、键盘导航与浮层指针选择也有回归用例；AutoComplete 的静态过滤、远程过滤、键盘选择与浮层指针选择也有回归用例；ColorPicker 的颜色解析/格式化、HSV 往返、确认/清空与预设浮层交互也有回归用例；TimePicker 的时间解析/格式化、键盘步进、列选择/确认与浮层指针选择也有回归用例；DatePicker 的日期解析/格式化、六周月历、月份切换与日期选择/关闭也有回归用例；Cascader 的逐级列、父标签过滤、叶节点完整路径选择也有回归用例；TreeSelect 的树展开、节点查找与叶节点选择/关闭也有回归用例；Transfer 的目标排序与禁用项过滤后的批量穿梭/事件也有回归用例；Form 的必填/长度/自定义校验、change/blur 触发校验、按字段错误保留与初始值重置也有回归用例；Alert 的关闭隐藏/单次事件、Dialog/Drawer 的遮罩/Esc/方向锚定、Message 的分组/计时/零时长、Notification 的计时/悬停暂停/零时长，以及展厅根级浮层与消息队列显隐也有回归用例；共享浮层的十二向定位/边界回退、Tooltip 的悬停/外点关闭/延迟隐藏、Popover 标题浮层、Popconfirm 确认/取消单次关闭，以及展厅三组件的打开/关闭也有回归用例；Breadcrumb 链接单次触发、Dropdown 悬停延迟/禁用项/command 关闭/hide-on-click、Steps 状态推导与垂直渲染、Tabs 切换/禁用/before-leave/关闭添加/2 px 轨道与滑动活动条/lazy/溢出滚动按钮/边缘相邻标签显露，以及展厅导航四组件的渲染与下拉交互也有回归用例；本轮新增 Table 树形展开/懒加载箭头/展开行/汇总行，以及 AutoComplete/Cascader/TreeSelect/Transfer 的 1 万项构建窗口、滚动与过滤后滚动回归；这里不把测试视为桌面实测。 |
| 源码对照 | Button 参考 Theme Chalk 的 `button.scss`、`mixins/_button.scss` 与明暗变量；Menu 参考上游 `packages/components/menu/src/`、`menu.scss` 和 `menu.md`；Breadcrumb 参考 `breadcrumb.md`、`breadcrumb.vue`、`breadcrumb-item.vue` 与 `breadcrumb.scss`/`breadcrumb-item.scss`（14 px、9 px 分隔间距、链接粗体、当前项普通文字）；Dropdown 参考 `dropdown.md`、`dropdown.vue`、`dropdown.ts` 与 `dropdown.scss`（150 ms 延迟、32/36/24 px 菜单项、command、hide-on-click、split-button）；Steps 参考 `steps.md`、`steps.vue`、`item.vue` 与 `steps.scss`/`step.scss`（24 px 图标、2 px 连接线、状态色、垂直/简单模式）；Tabs 参考 `tabs.md`、`tabs.tsx`、`tab-pane.ts`、`tab-nav.tsx`、`tab-bar.vue` 与 `tabs.scss`（32 px 页眉、2 px 轨道与活动条、line/card/border-card/pill、四向、stretch、editable、lazy）。Tag/CheckTag 参考 `tag.scss`、`check-tag.scss`、`common/var.scss` 的 `$tag-*` 令牌与 `tag.md`；Switch 参考 `switch.scss`、`switch.vue`、`switch.md` 与 `common/var.scss` 的 `$switch-*` 令牌（core 宽 50/40/30 px、高 24/20/16 px，滑块 20/16/12 px，外高 40/32/24 px）；Checkbox/Radio 参考 `checkbox.scss`、`radio.scss`、对应 `.vue`/`.md` 与 `$checkbox-*`/`$radio-*` 令牌（外高 40/32/24 px，输入框 14 px，带边框 12 px，标签左间距 8 px，同组间距 30 px）；Rate 参考 `rate.scss`、`rate.vue`、`rate.md` 与 `$rate-*` 令牌（外高 40/32/24 px，星形 18 px、Small 14 px，间距 6 px，填充色 #f7ba2a）；Slider 参考 `slider.scss`、`slider.vue`、`slider.md`、`composables/use-marks.ts`、`use-slide.ts` 与 `$slider-*` 令牌（外高 40/32/24 px，滑轨 6 px、圆角 3 px，手柄 20 px、包裹 36 px、偏移 15 px）；Input 参考 `input.scss`、`input.vue`、`input.md`、`hooks/use-composition/index.ts` 与 `$input-*` 令牌（外高 40/32/24 px，字号 14/14/12 px，水平内边距 16/12/8 px；圆角按需求扩展为原生 0/4/8/12 px 与胶囊，默认 8 px），并核对 Linux X11/Wayland 的 preedit→commit→unmark 调用顺序。InputNumber 参考 `input-number.scss`、`input-number.vue`、`input-number.ts` 与 `input-number.md`（宽 180/150/120 px，外高 40/32/24 px，默认左右控件、右侧堆叠控件、15 px 无控件内边距）。CapsuleSegments 参考 ChatSpeed GPUI 客户端 `src-tauri/crates/gpui/src/ui/tabs.rs` 的执行频率胶囊（30 px 默认高度、2 px 间隔、换行、边缘相连选项），颜色改用本库 Element Plus 主题。Select 参考 `select.scss`、`option.scss`、`select.vue`、`option.vue`、`useSelect.ts` 与 `select.md`（100% 宽、32/40/24 px 外高、34 px 选项、274 px 下拉列表、6 px 内边距）。AutoComplete 参考 `autocomplete.scss`、`autocomplete.vue`、`autocomplete.ts` 与 `autocomplete.md`（34 px 建议行、280 px 最大高度、10 px 列表内边距、100 px 加载行）。ColorPicker 参考 `color-picker.scss`、`color-picker-panel.scss`、`color-picker.vue`、`color-picker.ts`（32/40/24 px 色块、280×180 SV 面板、280×12 色相/Alpha 条、20 px 预设、清空/确认）。TimePicker 参考 `time-picker.md`、`time-picker.tsx`、`date-picker/time-picker.scss` 与 `time-spinner.scss`（180 px 面板、192 px 滚动列、32 px 时间项、确定/取消）。DatePicker 参考 `date-picker.md`、`date-picker.tsx`、`date-picker/date-picker.scss` 与 `picker-panel.scss`（280 px 月历、七列日期格、月份导航、键盘移动）。Cascader 参考 `cascader.md`、`cascader.vue`、`cascader.ts` 与 `cascader.scss`（逐级列、叶节点路径、多选、过滤、清空）。TreeSelect 参考 `tree-select.md`、`tree-select.vue`、`tree-select/src` 与 `tree-select.scss`（树展开、节点键、多选、严格父节点、过滤、清空）。Transfer 参考 `transfer.md`、`transfer.vue`、`transfer.ts` 与 `transfer.scss`（双栏勾选、批量穿梭、过滤、禁用、计数、目标排序）。Form/FormItem 参考 `form.md`、`form.vue`、`form.ts`、`form-item.vue` 与 `form.scss`/`form-item.scss`（共享模型、规则、标签布局、必填标记、校验、重置、提交）。Alert 参考 `alert.md`、`alert.vue`、`alert.ts` 与 `alert.scss`（语义类型、明暗效果、图标、描述、居中、关闭）；Dialog 参考 `dialog.md`、`dialog.vue`、`dialog.ts`、`dialog-content.ts` 与 `dialog.scss`（受控模态、标题/正文/页脚、遮罩/Esc、焦点进入恢复、顶部贴附 sheet 默认与基础拖动）；Drawer 参考 `drawer.md`、`drawer.vue`、`drawer.ts` 与 `drawer.scss`（四向贴边、30% 默认尺寸、标题/正文/页脚、内部滚动）；Message 参考 `message.md`、`message.vue`、`message.ts` 与 `message.scss`（3000 ms 计时、位置/偏移、分组、plain、关闭）；Notification 参考 `notification.md`、`notification.vue`、`notification.ts` 与 `notification.scss`（4500 ms 计时、角落定位、悬停暂停、进度条、点击/关闭）。Tooltip 参考 `tooltip.md`、`tooltip.vue`、`tooltip.ts`、`content.ts`、`trigger.ts` 与 `popper.scss`（十二向、dark/light、四种触发、延迟、enterable、箭头）；Popover 参考 `popover.md`、`popover.vue`、`popover.ts` 与 `popover.scss`（150 px、标题/富内容、light、嵌套操作）；Popconfirm 参考 `popconfirm.md`、`popconfirm.vue`、`popconfirm.ts` 与 `popconfirm.scss`（click、警告图标、确认/取消、按钮类型、自动关闭）。图标目录参考上游 `docs/.vitepress/vitepress/components/globals/icons.vue`：等宽 `7 / 6 / 4 / 3 / 2` 列，普通格高 90 px，窄窗口 80 px；这是展厅布局，不是 `Icon` 的默认尺寸。 |
| 已知差异或缺项 | Button 的指针状态颜色即时切换，未复刻上游 100 ms 过渡，禁用／加载的原生无障碍状态待补；Menu 的展开收起走 `Transition::Collapse`，默认桌面快速度（0.6 倍 ⇒ 120 ms），浮层淡入淡出与箭头旋转同步缩放，`normal()` 可恢复 Element Plus 的 1 倍时长；Table 多出原生文字选择与滚轮拦截，支持单/多行选择、当前行、排序、宿主筛选、服务端分页、左右固定列与固定高度虚拟行；树形以稳定父键扁平模型构建深度优先行，支持懒加载箭头与受控/非受控展开，详情行与汇总行使用独立绘制路径；合并单元格与可变行高已支持，并会关闭定高行虚拟化或固定列分栏。列虚拟化未映射，因为共享表头与固定/弹性列宽依赖完整列几何；Loading 是局部遮罩，不是全局模态服务；Tag/CheckTag 挂载与卸载立即完成，不重放上游 `el-zoom-in-center`（故无 `disable-transitions`），CheckTag 额外支持键盘聚焦、可见焦点环与选中语义（当前 GPUI 无 `aria_pressed`／`aria_disabled`，选中态用 selection 属性传达，禁用态仅靠拦截与光标）；Splitter 以逻辑像素保存面板尺寸，不支持上流 px/百分比混写，lazy 只移动分隔线，折叠箭头常显（低透明度），分隔条可键盘聚焦；Scrollbar 自绘 6 px 滑块，视口可聚焦并用方向键/PageUp/PageDown/Home/End 滚动，高度/最大高度直接约束滚动盒，宽内容需显式宽度（GPUI 没有 inline-block 内容包裹层）并以 DOM 式正值报告滚动位置，mask 渐变与 wrap/view 样式钩子未移植，setScrollTop/setScrollLeft/scrollTo 改为传入 ScrollHandle；Text 的 tag 属性无 GPUI 对应物，isTruncated 是 truncated 在定宽容器下的排版结果而非可监听状态，修饰由原生下划线与删除线实现；Slider 已支持 `show-input`（内嵌 InputNumber）与 `step_at_marks`（对应上游 `step: 'mark'`），手柄 1.2× 悬停/拖动放大改为 20→24 px 尺寸变化，拖动中提示气泡保留生成时的文本；整个滑块行/竖直条均可按下，手柄抓取保留指针偏移；Input 已提供单行与 `textarea(true).rows(n)` 多行文本，并支持 `autosize`/`autosize_rows`；未移植 CSS `resize` 与原生系统撤销管理器（库内撤销/重做已提供），`change` 仅在失焦与清空时触发（与上游一致，Enter 不提交），插入符号不闪烁，拖动选择越过字段边缘时会自动滚动，清空按钮在聚焦或悬停按钮自身时显示；InputNumber 已支持范围、精度、严格步长、清空值、侧边/右侧控件、对齐、格式化与解析，`form_field` 可把输入/步进/失焦接入 Form 校验；`name`/`inputmode`/`tabindex` 与命令式 focus/blur 尚未映射，反向范围收敛到 min，精度上限为 15 位；CapsuleSegments 作为独立单选组件提供，未并入 RadioGroup 的圆形单选样式，保留原生 Tab 顺序与 Enter/Space 激活，不提供方向键组导航；Select 已支持单选/多选、选项分组、创建项、过滤、清空、禁用选项、加载、键盘与浮层，多选以可移除 Tag 展示（前三个，其余折叠为 +N 摘要），Backspace 移除最后一个可移除值；远程搜索由 filter_method 驱动，debounce、自定义选项渲染与折叠标签提示已支持，命令式 focus/blur 尚未映射；AutoComplete 已支持本地/调用方建议、加载、清空、键盘高亮、未匹配选择与浮层，但建议使用 AutoCompleteOption 类型，debounce 已支持；自定义建议渲染与 debounce 已支持，placement/popper 配置与命令式 exposes 未移植；ColorPicker 已支持 SV、连续色相渐变、Alpha、预设、文本颜色输入、Hex/RGB/RGBA、清空/确认与键盘触发，但未移植自定义 popper 配置与命令式 exposes，拖动仅在指针停留于控件上时跟踪；TimePicker 已支持单选与开始/结束范围、HH:mm/HH:mm:ss、双列滚动、禁用时/分/秒、键盘步进、清空与确定/取消；范围倒置时禁用确认，但未移植自定义 popper 配置与命令式 exposes；DatePicker 已支持日期/范围/月/年/季度/周与多选、datetime 时间面板、可配置日期/时间格式、快捷日期、年月下拉、年份切换、联动双面板、禁用日期、键盘移动、清空与日期校验，但未移植 DOM slots、自定义 popper 配置与命令式 exposes；Cascader 已支持静态与懒加载树、逐级展开、叶节点或严格父节点路径、多选、自定义过滤、完整路径标签、清空、键盘导航、列虚拟化与 option_render，但折叠标签提示、命令式 exposes 与自定义 popper 配置未移植；TreeSelect 已支持静态与懒加载树、展开/收起、节点键、多选、严格父节点、过滤、清空、键盘导航、行虚拟化与 option_render，但未移植 cache-data、命令式 tree/select exposes 与自定义 popper 配置；Transfer 已支持静态数据、受控目标键、单项/批量穿梭、过滤、禁用、计数、目标排序、自定义页脚/空态、自定义项目渲染、行虚拟化与变更事件，但未移植属性别名与命令式 panel/query exposes；Form/FormItem 已支持共享字符串模型、必填/长度/自定义同步规则、change/blur 触发校验、行内错误消息、横向/纵向/行内布局、重置与提交，异步校验与首错聚焦已支持；未移植嵌套属性路径、自动字段注册与命令式 focus/blur；Alert 已支持语义类型、light/dark、图标、描述、居中与关闭，但关闭按钮使用桌面按钮命中区域，未移植 Vue transition 类与 CSS class；Dialog/Drawer 已支持受控显隐、遮罩/Esc/外点关闭、焦点陷阱/初始焦点/关闭恢复、标题/正文/页脚与基础淡入淡出，Dialog 默认模态呈现为顶部贴附 sheet（`floating()` 或显式拖动/居中/顶部偏移回到浮动卡片），支持 Cmd/Ctrl+Enter 确认，另支持基础拖动；新增 `DialogWindow` 原型，用 `WindowKind::Dialog` 打开平台模态窗口（macOS sheet、Windows owned modal、X11/Wayland transient modal），`modal(false)` 切换为 `WindowKind::Floating` 的非模态浮窗，通过 `Entity<DialogWindowState>` 共享结果，尚未替换现有 overlay Dialog；新增 `TitleBar` 自绘标题栏，支持左/中/右插槽、平台控件、拖动/双击/窗口菜单、圆角配置、明暗主题与窗口模糊玻璃近似，`DialogWindow` 默认使用它并可切换回平台标题栏，`MessageBox::open_window` 复用 DialogWindow，Drawer 支持四向、像素/百分比尺寸及内边缘拖拽或 Ctrl+方向键缩放；两者需挂载到窗口根级，未移植 open/close delay、自定义 transition、DOM Teleport 与 z-index。Message/Notification 使用原生 `MessageState`/`NotificationState` 句柄替代全局 Vue 服务，支持计时、位置/偏移、关闭回调与 `duration=0`；Message 支持分组与 plain，Notification 支持悬停暂停和倒计时进度；未移植 HTML 字符串、自定义 class、appendTo 与全局 z-index。Tooltip/Popover/Popconfirm 共享原生十二向定位、边界回退、路径箭头、延迟与外点/Esc 关闭；进入时淡入，关闭时即时移除。Tooltip 支持 dark/light、hover/click/focus/contextmenu、受控显隐与 enterable，Popover 支持标题/富内容/150 px 最小宽度，Popconfirm 支持警告图标、按钮类型与确认/取消后关闭。未移植 HTML 字符串、popper.js 选项、虚拟触发器/引用、singleton、指令用法、自定义 class/style、全局 z-index；焦点触发当前通过聚焦后代元素的 Enter/Space 路径验证。Breadcrumb 支持文字/图标分隔符、URL/应用内点击与当前项样式，但未移植 Vue Router replace 历史语义与任意路由对象；Dropdown 复用 Tooltip，支持三种触发、150 ms 延迟、三档尺寸、禁用/分隔项、command、hide-on-click、键盘与 split-button，未移植虚拟引用、popper.js 选项、自定义 class/style、全局 z-index 与命令式 handleOpen/handleClose；Steps 支持水平/垂直、居中、简单模式、像素间距、状态/图标/描述与即时连接线，未移植百分比 space 与按步数延迟动画；Tabs 支持 line/card/border-card/pill、四向、stretch、可覆盖的文字/表面/边框颜色、受控/默认值、同步 before-leave、键盘、关闭/添加、2 px 底部轨道、0.3 s 滑动 active bar、横向溢出前后滚动按钮、0.25 s 边缘相邻标签显露与 lazy，未移植 Promise before-leave、拖拽排序、自定义 add-icon 与命令式 tabNavRef。组合展厅已拆为独立“嵌套模态+表单”和“大数据表格”两页。 |
| 尚未验收 | 首提交准备环境缺少 `libxcb.so.1`，未完成干净桌面上的人工验收：自绘标题栏的双击缩放、八向拖拽改尺寸、右键窗口菜单、表格内滚轮归属与文字选择手感，都需在真实 X11/Wayland 会话复核；已切换到 `gpui-fast =0.1.19`（编译与测试通过），但尚未在真实图形会话验收动效推进、滚动缓存与窗口装饰手感，也没有在干净环境完成发布包验收。 |

## Data 展示组件收敛（2026-11-30）

上游 Data 分类的独立展示能力已逐项补齐，虚拟表格继续融入 `Table`，不另建 Table V2。Avatar、Badge、Card、Statistic、Skeleton、Timeline、Result、Collapse、Image、Carousel、Calendar、Tour、InfiniteScroll 均提供稳定 ID、双语文案、展厅页面、API/事件表与单元/交互回归；Avatar 的 `text` 模式支持 CJK 单字/ASCII 双字母缩写与稳定自动底色。Tree 增加级联勾选、懒加载、筛选和拖拽事件，Progress 增加 indeterminate/striped，Pagination 增加 layout/page-size/jumper/单页隐藏，Table 增加合并单元格与可变行高，Empty 增加原生默认插画。列虚拟化因当前共享表头和固定/弹性列几何依赖完整列集合，暂不映射，已在 Table API 差异中说明。Descriptions 已按审计决定移除，只读键值布局请用 `Card` + `Row/Col` + `Text`，迁移说明见[组件排除清单](COMPONENT_EXCLUSIONS.md#已实现但决定移除)。

各组件严格验证使用 `cargo fmt`、`cargo clippy --lib --tests --offline -- -D warnings`、对应库测试、展厅测试与 `cargo check --examples --offline`。动画组件在减少动效或窗口非活动时停止续帧。上述结果不等于 macOS/Windows/X11/Wayland、读屏、高 DPI、release 性能或发布包验收。

## 当前未完成（2026-12-01）

完整清单与验收条件见 [DESKTOP_AUDIT_BACKLOG.md](DESKTOP_AUDIT_BACKLOG.md#当前未完成清单2026-12-01)。新一轮的 [Element Plus 功能对照与桌面组件整改](ELEMENT_PLUS_DESKTOP_PARITY_AUDIT.md) 单独记录：按组件列出已支持能力、功能差异、源码缺陷与修法，并把所有展厅页面使用本库组件列为验收要求。

- **源码/测试仍开放：** 文件上传按宿主需求提供集成契约（当前无具体宿主需求，未虚构通用传输 API）。
- **必须实机验收：** M03 Dialog、T01 Table 大数据 release 性能与导出、K02 VoiceOver/Narrator/Orca 读屏、S01 滚动/动效、M01/M02/F02 模态与 Drawer；以及 macOS、Windows、X11、Wayland、高 DPI 和减少动态效果。
- **发布前：** 在依赖可解析的干净环境运行 `cargo package --list` 与 `cargo publish --dry-run`，不要把离线 registry 替换环境的结果当作发布验证。

建议按以下顺序接手，可分批提交：

1. **先建立回归基线。** 在具备原生依赖的环境运行下列开发检查。对 Button 核对鼠标／键盘状态和无障碍语义；Menu 已有关闭后清理焦点请求及横向溢出变化的回归用例，从现有用例出发补层间 hover、键盘进入与隐藏计时器竞争、浮层遮挡等边界，不重复实现现有行为。
2. **补桌面对照。** 记录操作系统、后端、缩放、字体和语言；检查标题栏、剪贴板、高 DPI、长中文、减少动态效果，以及图标搜索的输入法、键盘、拖动选区和复制。对照上游时保存相同主题、内容和逻辑视口的结果。本库现在默认使用 `gpui-fast =0.1.19`，仍须在实际 Linux 宿主确认滚动缓存中的 Loading 动效推进、离场动画和减少动态效果的停止续帧，不以无界面测试的结果代替。
3. **发布前补齐发布验收。** 核对两个独立组合演示页（嵌套模态+表单、大数据表格）的双语表格和可复制源码；文件上传在宿主提出具体需求后再补原生选择/拖放、进度、取消与重试契约。在干净的支持环境运行 `cargo package --list` 核对展厅源码、双语资源、文档和许可证，再运行 `cargo publish --dry-run`。不要把发布预演当成正式发布。

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo test --doc
cargo check --examples
```

后续更新此节时，分别记录自动化检查、目标桌面实测、源码对照和仍未验证的项目；不要凭已实现或已编译就将组件标记为完全对齐。

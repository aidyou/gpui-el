# gpui-el

简体中文 | [English](README.en.md)

**gpui-el 是面向 Rust 原生桌面应用的 GPUI 组件库。功能参考 [Element Plus](https://element-plus.org/)，交互体验按桌面端优化。** 它直接构建在 GPUI 上，不依赖 Vue、DOM、WebView 或 Element Plus 运行时，也不是 Element Plus API 的一对一移植。

- **先保证可用，再优化体验。** 以 Element Plus 的组件能力与默认主题为参考；根据原生窗口的需要，处理键盘操作、焦点、禁用、输入法、内部滚动和浮层。对应能力与平台验收状态见[对照审计](ELEMENT_PLUS_DESKTOP_PARITY_AUDIT.md)。
- **不为凑齐上游目录而移植。** Border、Color、Typography 等是样式规范，不是独立组件；样式值仍可通过主题或 GPUI 使用。已移除 **Descriptions（描述列表）**：只读键值信息用 `Card` + `Row/Col` + `Text`，多条记录的比较、排序或复制用 `Table`。完整取舍见[组件排除清单](COMPONENT_EXCLUSIONS.md)。
- **补充常用的桌面组件。** `CapsuleSegments` 适合少量互斥选项（如视图或执行频率）；`SettingsList` 适合将标题、说明、右侧控件和可展开详情排成设置行，并可接入宿主排序。`Tree` 可隐藏三角形并改为整行展开/收起，适合文件侧栏；`FilePicker` 提供窗口内原生文件与目录选择，支持初始目录、扩展名过滤和多选。

## 接入 Rust 应用

将仓库克隆到宿主项目同级目录，在宿主 `Cargo.toml` 中加入：

```toml
[dependencies]
gpui-el = { path = "../gpui-el" }
gpui = { package = "gpui-fast", version = "=0.1.22" }
```

宿主与本库须使用同一来源和版本的 GPUI，否则 `App`、`Window` 等类型不兼容。宿主自行启动应用、创建窗口和管理业务状态；如需设置全局语言、图标库或注册字体，在打开窗口前调用 [`gpui_el::init`](api/references/application.md)，并处理返回的 `Result`。

在 GPUI 的渲染代码里使用组件，例如：

```rust
use gpui_el::el_button;

let button = el_button()
    .label("保存")
    .onclick(|_, _, _| {
        // 由宿主执行保存操作。
    });
```

事件方法用 `on` 紧接事件名，例如 `.onclick(...)`、`.onchange(...)`、`.onclose(...)`。受控值由宿主在事件回调中更新并重新渲染。对循环生成或需要跨渲染保留状态的组件，提供稳定且同级唯一的 `.id(...)`（组件支持时）。

## 运行组件展厅

在本仓库根目录运行：

```bash
cargo run --example gallery
```

展厅使用匹配的 `gpui-fast-platform =0.1.22`。需要可用的图形桌面和相应原生依赖；Linux 示例启用了 X11 和 Wayland，需安装对应窗口系统、图形与字体库（如 FreeType；X11 路径包括 `libxcb.so.1`）。

展厅提供中英文、交互演示、可复制的源码及 API/事件表。**设置列表**在「数据展示 → 设置列表」；**无三角的文件目录**在 `Tree 树` 页的「文件目录」示例。入口是 [`examples/gallery.rs`](examples/gallery.rs)，各演示位于 [`examples/gallery/pages/`](examples/gallery/pages/)。

## API 文档与 Agent Skill

- [组件索引](api/references/index.md)：按类别寻找组件，并直接进入对应的 Markdown 参考页。
- [Skill 入口](api/SKILL.md)：让 AI 从 `SKILL.md` 开始，仅加载当前任务所需的 `references/` 文件。支持本地 Agent Skills 的客户端可按其规则安装整个目录（如要求目录名与 `name` 相同，将 `api/` 复制为 `gpui-el/`，保留目录结构）；不支持 Skill 的工具也能直接读这些 Markdown。
- [公开 Rust 导出](src/lib.rs) 是签名和默认值的最终依据。常用入口：[应用初始化](api/references/application.md)、[胶囊选项](api/references/capsule.md)、[设置列表](api/references/settings-list.md)、[树](api/references/tree.md)、[文件选择](api/references/file-picker.md)。
- [图标打包站](icon-packager/README.md)：浏览 Phosphor Regular（v2.1.1）/ Lucide（v1.89.0）/ Iconoir（v7.12.2），收藏并导出 `icons.rs`、`icons.tsv` 和 SVG。

### ChatSpeed GPUI 接入

可先从按钮、开关和设置列表替换。`SettingsList` 是本库的原生扩展，不是 Element Plus 或 macOS AppKit 的同名组件；配置值、排序和尾部控件仍由宿主管理。ChatSpeed 原生窗口曾使用 `gpui-kit`、`gpui-component` 与定制外框；宿主可用 `Theme::current(cx)` 把组件主题应用到自绘窗口装饰。`has_active_modal(window, cx)` 可防止本窗口的 Dialog/Drawer（含退出动画）打开时误触发宿主背景快捷键或焦点恢复；它不检测独立原生模态窗口。窗口和业务状态保持在宿主侧。

本轮对照时 ChatSpeed 使用 `gpui-fast 0.1.17`，接入前应先对齐其 GPUI 和对应平台包，再实测输入法、焦点、滚动和无边框窗口。

## 对照基线与验证边界

设计、令牌和验收规则见[项目宪法](CONSTITUTION.md)，实现差异和待验收项见 [Element Plus 桌面对照审计](ELEMENT_PLUS_DESKTOP_PARITY_AUDIT.md)。自动化检查不等于 macOS、Windows、X11 或 Wayland 的实机验收；原生读屏、IME、高 DPI、窗口装饰和 release 大数据性能应按宿主环境验证。

维护者使用的 Element Plus 基线是本地 `element-plus-dev` 快照。尚未确认其公开 commit，也没有可下载的校验归档；不要用 `2.14.8` 标签或当前开发分支替代。库和展厅不需要该快照。需要复现对照时向维护者获取原始源码，并按[项目宪法 §2](CONSTITUTION.md#2-上游基线与取证规则)校验主题文件；快照声明 Node.js `22.13.0`、pnpm `12.18.0`，用其锁文件搭建环境。

<details>
<summary>上游快照指纹</summary>

| 上游文件 | `git hash-object` |
| --- | --- |
| `pnpm-lock.yaml` | `948aae0c532c0222cafa91381c8e126f325111d7` |
| `pnpm-workspace.yaml` | `f6421d9f659ddc49c1cb9b8fa6a38778e16f511e` |

干净快照的规范化 tar 流 SHA-256 为 `085dd07e440b20aa722f3eb7231d0000df6d8fa15d61bf7d67ac307709b47edb`。在安装依赖之前复算（GNU tar 1.34；`UPSTREAM` 指向上游根目录）：

```sh
LC_ALL=C tar --format=gnu --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner -C "$UPSTREAM" -cf - . | sha256sum
```

</details>

### 开发检查

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo test --doc
cargo check --examples
```

开发配置只优化依赖，兼顾展厅流畅度和本库增量编译。调整绘制性能前可先记录 `cargo test --release --example gallery perf_draw -- --ignored --nocapture` 的基线；发布前在干净环境另行运行 `cargo package --list` 和 `cargo publish --dry-run`。

[MIT 许可证](LICENSE)

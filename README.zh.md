# gpui-el

简体中文 | [English](https://github.com/aidyou/gpui-el/blob/main/README.md)

**gpui-el 是面向 Rust 原生桌面应用的 GPUI 组件库。** 组件能力与默认视觉参考 [Element Plus](https://element-plus.org/)，键盘、焦点、输入法、内部滚动和浮层等交互按桌面端习惯调整。库直接构建在 [gpui-fast](https://github.com/longbridge/gpui-fast) 上，不依赖 Vue、DOM、WebView 或 Element Plus 运行时，也不是 Element Plus API 的一对一移植。

> **项目处于早期开发阶段。** 组件已在内部项目中使用，但并非所有组件都经过完整使用与测试，也未在全部目标平台完成验收。公开 API、默认值、视觉细节和交互行为仍可能调整；不保证所有组件在所有平台、窗口环境或输入法下都能稳定运行。用于生产前请锁定版本，并在目标环境验证关键流程。

## 特性

- **Element Plus 视觉基线。** 颜色、字体、字号、间距、边框、圆角、阴影和动效以 Element Plus 默认主题为参考，再按原生窗口的需要处理键盘操作、焦点、禁用、输入法、内部滚动和浮层。已实现能力与待验收项见[桌面对照审计](https://github.com/aidyou/gpui-el/blob/main/ELEMENT_PLUS_DESKTOP_PARITY_AUDIT.md)。
- **按原生桌面需要取舍。** Border、Color、Typography 等是样式规范，不是独立组件；样式值仍可通过主题或 GPUI 使用。Descriptions（描述列表）已移除：只读键值信息用 `Card` + `Row/Col` + `Text`，多条记录的比较、排序或复制用 `Table`。完整取舍见[组件排除清单](https://github.com/aidyou/gpui-el/blob/main/COMPONENT_EXCLUSIONS.zh.md)。
- **面向桌面的扩展组件。** `CapsuleSegments` 适合少量互斥选项；`SettingsList` 将标题、说明、右侧控件和可展开详情排成设置行，并可由宿主管理排序；`Tree` 可隐藏三角形并改为整行展开/收起，适合文件侧栏；`FilePicker` 提供窗口内原生文件与目录选择，支持初始目录、扩展名过滤和多选。

## 安装

```toml
[dependencies]
gpui-el = { version = "0.1", features = ["icons-element-plus"] }
gpui = { package = "gpui-fast", version = ">=0.1.22, <0.2" }
```

`gpui-fast` 在 API 层可替代上游 `gpui`，本库用它获得渲染与布局优化；Linux 上的可见动效还需要显式推进动画帧，相关处理在库内完成。但 Cargo 把它们视为不同的包，`gpui-el` 的公开类型来自 `gpui-fast`；宿主也必须依赖 `gpui-fast`（库名仍为 `gpui`），不能在同一个构建中混用上游 `gpui` 和 `gpui-fast`，否则 `App`、`Window` 等类型不兼容。版本要求为 `>=0.1.22, <0.2`，Cargo 会在该范围内为库和宿主选择一个共同版本；`0.1.22` 是当前验证基线。升级到新的 0.1.x 或 0.2 前，应重新验证 Linux 动画、焦点和滚动行为。`icons-element-plus` 启用内置 Element Plus SVG 图标；不需要时可去掉该 feature，并在初始化时改用自定义图标库。从仓库试用时可改用 git 或 path 依赖，但仍须保持上述包和版本兼容关系。

## 快速开始

在打开窗口之前配置语言、图标库和主题：

```rust
use gpui_el::{IconPack, Locale, Theme, el_init};

fn configure(cx: &mut gpui::App) -> gpui_el::Result<()> {
    el_init!(cx, locale: Locale::SimplifiedChinese, icons: IconPack::ElementPlus)?;
    Theme::light().set(cx);
    Ok(())
}
```

`Theme::light()` / `Theme::dark()` 默认采用当前平台的预设规范（macOS、Windows、Linux KDE、Linux GNOME）；也可以用 `.preset(...)` 显式指定平台，并在同一条链上叠加主色、间距、圆角等覆盖。桌面间距采用 4 px 网格。运行 `cargo run --example gallery` 后，可用标题栏的平台选择下拉实时预览四种预设。

在 GPUI 的 render 方法中使用组件：

```rust
use gpui_el::el_button;

el_button()
    .label("保存")
    .primary()
    .onclick(|_, _, _| {
        // 由宿主执行保存操作。
    });
```

事件方法由 `on` 加小写事件名组成，例如 `.onclick(...)`、`.onchange(...)`、`.onclose(...)`。受控值由宿主在事件回调中更新并重新渲染。对循环生成或需要跨渲染保留状态的组件，提供稳定且同级唯一的 `.id(...)`（组件支持时）。

## 组件与文档

- [组件索引](https://github.com/aidyou/gpui-el/blob/main/api/references/index.md)：按类别查找组件，并进入对应的 Markdown 参考页。
- [API 文档](https://docs.rs/gpui-el)：Rustdoc 签名、默认值和类型说明。
- [Agent Skill 入口](https://github.com/aidyou/gpui-el/blob/main/api/SKILL.md)：让 AI 从 `SKILL.md` 开始，仅加载当前任务所需的参考页。
- [图标打包站](https://aidyou.github.io/el-icon-packager/)（[源码](https://github.com/aidyou/el-icon-packager)）：浏览 Phosphor Regular（v2.1.1）/ Lucide（v1.89.0）/ Iconoir（v7.12.2），收藏并导出 `icons.rs`、`icons.tsv` 和 SVG。

### 安装 Agent Skill

在任意项目中把 `gpui-el` skill 安装到 agent 的 skills 目录：

```sh
npx skills add aidyou/gpui-el --skill gpui-el
```

CLI 会提示选择 agent；如果不想交互，可以指定受支持的 agent：

```sh
npx skills add aidyou/gpui-el --skill gpui-el --agent codex
npx skills add aidyou/gpui-el --skill gpui-el --agent claude-code
npx skills add aidyou/gpui-el --skill gpui-el --agent universal
```

`--agent universal` 会安装到 `.agents/skills/gpui-el`；加 `-g` 可安装到用户级目录。在本仓库中试用时，可用 `npx skills add ./api --skill gpui-el`。

安装后的 skill 名为 `gpui-el`，包含 `SKILL.md` 和 `references/`。`npx skills` 没有任意输出目录参数；如果目标工具固定要求 `skills/gpui-el`，可用 `--agent universal --copy` 安装后，把 `.agents/skills/gpui-el` 软链或复制到该路径。

## 自定义图标

直接用[在线图标打包站](https://aidyou.github.io/el-icon-packager/)最快。如果想使用自己的副本，可以下载或克隆[源码仓库](https://github.com/aidyou/el-icon-packager)，并通过 HTTP 启动；站点没有构建步骤，但会用 `fetch` 读取 `data/icons.json`：

```sh
git clone https://github.com/aidyou/el-icon-packager.git
cd el-icon-packager
python3 -m http.server 4173 --bind 127.0.0.1
```

收藏需要的图标并导出 ZIP。在线版和本地版导出的 ZIP 内容一致：包含 `icons.rs`、`icons.tsv`、`icons/`、README 和上游许可证；`icons.rs` 必须与 `icons/` 目录保持相对位置。

例如把导出文件都放在 `src/` 下：

```text
src/
  icons.rs
  icons/
    acorn.svg
    ...
```

然后先注册生成的图标包，再选择它：

```rust
mod icons;

use gpui_el::{IconPack, Locale, el_icon, el_init, register_icon_pack};

fn configure(cx: &mut gpui::App) -> gpui_el::Result<()> {
    register_icon_pack(icons::ICONS)?;
    el_init!(cx, locale: Locale::SimplifiedChinese, icons: IconPack::Custom)?;
    Ok(())
}

// 在 render 方法中：
let acorn = el_icon("acorn");
```

生成的 `icons.rs` 使用 `include_bytes!("icons/<name>.svg")`，因此目录必须保持上述相对路径。`IconPack::Custom` 会从导出的图标包解析名称；如果启用了 `icons-element-plus` feature，自定义包中不存在的名称仍会回退到 Element Plus；若只想为单个图标强制使用自定义包，可用 `Icon::from_pack(IconPack::Custom, "acorn")`。

如果要使用其他 Phosphor 字重、更新的上游版本或其他 SVG 图标库，请用这些 SVG 生成同样结构的 `icons.rs`；在线打包站的数据是固定快照。[打包站数据指南](https://github.com/aidyou/el-icon-packager/blob/main/README.zh.md#更换字重版本或图标库)提供了生成示例。

## 宿主集成

宿主自行启动应用、创建窗口和管理业务状态。`SettingsList` 是 gpui-el 的扩展组件，不是 Element Plus 或 AppKit 的同名控件；配置值、排序结果和尾部控件仍由宿主管理。使用自绘窗口装饰时，可用 `Theme::current(cx)` 让装饰与组件主题保持一致。

`has_active_modal(window, cx)` 可在当前窗口的 Dialog/Drawer（含退出动画）打开时，帮助宿主避免触发背景快捷键或恢复焦点；它不检测独立的原生模态窗口。窗口和业务状态始终由宿主持有。

## 运行组件展厅

在本仓库根目录运行：

```bash
cargo run --example gallery
```

展厅使用匹配的 `gpui-fast-platform`（`>=0.1.22, <0.2`，当前基线 `0.1.22`），需要可用的图形桌面和相应原生依赖。Linux 示例启用了 X11 和 Wayland，需安装对应的窗口系统、图形与字体库（如 FreeType；X11 路径包括 `libxcb.so.1`）。

展厅提供中英文、交互演示、可复制的源码及 API/事件表。入口是 [`examples/gallery.rs`](https://github.com/aidyou/gpui-el/blob/main/examples/gallery.rs)，各演示位于 [`examples/gallery/pages/`](https://github.com/aidyou/gpui-el/tree/main/examples/gallery/pages)。

## 平台与验证边界

自动化检查覆盖编译、单元测试、文档测试和静态检查，但不等于 macOS、Windows、X11 或 Wayland 的实机验收。原生读屏、输入法、高 DPI、窗口装饰、release 大数据性能等仍需在目标环境验证。已记录的实现差异和待验收项见[桌面对照审计](https://github.com/aidyou/gpui-el/blob/main/ELEMENT_PLUS_DESKTOP_PARITY_AUDIT.md)，设计、令牌和验收规则见[项目宪法](https://github.com/aidyou/gpui-el/blob/main/CONSTITUTION.zh.md)。

## 参与开发

参与开发前请先阅读 [CONSTITUTION.zh.md](https://github.com/aidyou/gpui-el/blob/main/CONSTITUTION.zh.md)。它是本项目的设计与验收规则；新增组件、修改默认视觉或交互、调整公开 API 时都必须遵循，个人偏好不能替代其中的基线、证据和验收要求。

推荐流程：

1. **先确认范围。** 通过 issue 或 PR 说明目标组件、用户场景和是否涉及公开 API 变更。新增组件前先查[组件排除清单](https://github.com/aidyou/gpui-el/blob/main/COMPONENT_EXCLUSIONS.zh.md)，并确认对应的上游文档、实现和样式路径。
2. **记录对照基线。** 按宪法 §2 列出上游属性、默认值、变体、状态和事件；按 §3 核对颜色、字体、尺寸和间距令牌；按 §4–§5 实现动效、浮层、键盘、焦点、输入法、事件归属和失败处理。
3. **实现并测试。** 生产代码不得主动触发 panic；失败通过 `Result` 或文档化回退处理。适用的指针、键盘、禁用、受控状态、IME、滚动和动效需要可重复测试。
4. **同步文档与展厅。** 新增或变更组件要更新 `api/references/`、双语展厅示例和 `i18n/` 词条；公开 API 的签名和默认值以 [`src/lib.rs`](https://github.com/aidyou/gpui-el/blob/main/src/lib.rs) 为准。对照审计中写明已验证平台、已知偏离和未验证项。
5. **运行本地检查。** 提交前执行：

   ```bash
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test --all-targets
   cargo test --doc
   cargo check --examples
   ```

6. **按验收清单评审。** PR 中说明改动范围、对照证据、实际运行过的平台和命令，以及仍未验证的部分。按宪法 §6 的组件合入检查逐项确认；只通过编译或单元测试的项目，不得写成已完成平台验收。

发布前另在干净环境运行 `cargo package --list` 和 `cargo publish --dry-run`。调整绘制性能前可先记录 `cargo test --release --example gallery perf_draw -- --ignored --nocapture` 的基线；开发配置只优化依赖，以兼顾展厅流畅度和本库增量编译。

大型改动建议先提交设计说明或 issue，确认方向后再展开实现。提交的代码按 [MIT 许可证](https://github.com/aidyou/gpui-el/blob/main/LICENSE) 授权。

### 上游对照基线

维护者使用本地 `element-plus-dev` 快照作为对照基线。它没有确认的公开 commit，也没有可下载的校验归档；不要用 `2.14.8` 标签或当前开发分支替代。库和展厅的构建不需要该快照。需要复现对照时向维护者获取原始源码，并按宪法 §2 校验主题文件；快照声明 Node.js `22.13.0`、pnpm `12.18.0`，使用其锁文件搭建环境。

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

## 许可证

[MIT](https://github.com/aidyou/gpui-el/blob/main/LICENSE)

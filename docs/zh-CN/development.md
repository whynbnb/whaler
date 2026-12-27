# 开发指南

[English](../en/development.md) | **简体中文**

本文档面向构建、测试、调试和扩展 Whaler 的贡献者，基于仓库的 v0.1.0 版本。

**目录**

1. [开始之前](#1-开始之前)
2. [工具链与平台依赖](#2-工具链与平台依赖)
3. [构建、运行与编译配置](#3-构建运行与编译配置)
4. [测试](#4-测试)
5. [手动验收清单](#5-手动验收清单)
6. [调试与日志](#6-调试与日志)
7. [资源与构建脚本](#7-资源与构建脚本)
8. [代码约定与模式](#8-代码约定与模式)
9. [故障排查](#9-故障排查)
10. [跨平台注意事项与发布清单](#10-跨平台注意事项与发布清单)
11. [文档工作流](#11-文档工作流)

---

## 1. 开始之前

- 如果计划修改状态管理、异步任务或后端命令，请先阅读[架构说明](architecture.md)。
- 浏览[用户指南](user-guide.md)，了解代码与文档中引用的界面标签（以“简体中文 + 英文释义”书写）。
- 修改前后都应确保 `cargo test --lib` 通过。
- 界面文案通过 `t()`/`tf!()` 本地化，以简体中文源字符串作为查找键。新的用户可见字符串必须包装并添加到 `src/i18n_en.rs`；不要在 `theme.rs` 之外硬编码颜色（见[架构说明：国际化](architecture.md#57-国际化i18nrsi18n_enrs)与[主题](architecture.md#53-主题与设计-token)）。

## 2. 工具链与平台依赖

### Rust

- edition 2024（需要较新的工具链；开发验证版本为 `rustc 1.103.0-nightly`）。
- `cargo`、`rustfmt`（用于 `cargo fmt`）。
- 语言/主题不需要额外系统依赖：`Cargo.toml` 中的 `sys-locale` 读取操作系统 locale，外观跟随 GPUI 窗口外观。

### Linux

GPUI 在 Linux 上使用 X11 和/或 Wayland 构建，并通过 GPU 后端渲染。典型的 Arch/Ubuntu 环境需要：

- 正在运行的 X11 或 Wayland 会话（应用会打开原生窗口）。
- 适用于你的 GPU 的 Vulkan 和/或 EGL/OpenGL 驱动（Mesa/RADV、NVIDIA 专有驱动、Intel 等）。
- GPUI 及其文本/字体栈常用的开发包，例如 `libxcb`、`libxkbcommon`、`fontconfig`、`freetype`、`wayland`、`libglvnd`/Vulkan loader，以及构建脚本所需的 `pkg-config`/C/C++ 工具链。
- 支持 CJK 的系统字体（例如 Noto Sans CJK），用于显示中文。

各发行版的完整包列表见 [GPUI Get Started](https://gpui.rs/get-started)。如果 `cargo build` 在某个 `-sys` crate（xcb、fontconfig、freetype、wayland 等）失败，通常是缺少对应的开发包。

### macOS 与 Windows

GPUI 0.3 支持这两个平台，后端代码也避免了仅限 Unix 的假设（例如 Windows 上为子进程设置 `CREATE_NO_WINDOW`）。v0.1.0 尚未在这两个平台的真机上验证。在这些平台构建时，需要对应工具链（macOS 的 Xcode 命令行工具；Windows 的 MSVC 构建工具），并需要验证字体、窗口装饰与 CLI 发现逻辑。欢迎提交这些平台的验证与改进。

### 用于手动测试的容器引擎

- Docker：一个可达的引擎（`docker info` 成功；通常是 `docker.service` 或 Docker Desktop）。
- Podman：可用的 `podman` CLI（`podman info` 成功）。界面中的 Pod 功能需要 Podman 配置。
- 部分引擎版本需要先启动 `podman machine`（macOS/Windows）或配置远程连接参数。

## 3. 构建、运行与编译配置

```bash
cargo build                         # debug 二进制：target/debug/whaler
cargo run                           # 构建并启动 debug
cargo run --release                 # 构建并启动优化后的 release
cargo fmt                           # 格式化工作区
cargo check                         # 快速类型/警告检查
```

`Cargo.toml` 中的编译配置：

- `[profile.dev]`：Whaler 自身 `opt-level = 1`；`[profile.dev.package."*"]` 将依赖设为 `opt-level = 3`，使 GPUI、渲染器与 HTTP 在 debug 构建中仍然流畅。
- `[profile.release]`：`opt-level = 3`、`lto = "thin"`、`strip = true`。

首次构建依赖较多（GPUI、渲染器、wgpu、ureq/rustls），可能耗时较长；之后的增量构建很快。

**窗口默认值：** 1520×960 逻辑像素，最小 1320×800，原生窗口装饰，app id 为 `whaler`，初始标题为 “Whaler”。渲染时原生标题会更新为 `Whaler · <页面或“设置”> — <配置>`。

**环境变量：**

- `RUST_LOG` 控制 `env_logger` 输出，默认过滤级别为 `warn`。
- 引擎相关环境变量会被子进程继承（`DOCKER_HOST`、`HTTP_PROXY` 等，具体取决于引擎 CLI）。

## 4. 测试

### 4.1 命令

```bash
# 纯逻辑测试（不需要引擎或网络；有一个网络测试默认被忽略）
cargo test --lib

# 真实引擎集成冒烟测试（需要运行中的 Docker 与 Podman；会创建临时资源）
cargo test --test live_engines -- --ignored --nocapture

# 可选：真实 GHCR manifest 查询（需要访问 ghcr.io）
cargo test --lib registry::tests::live_registry_lookup -- --ignored
```

### 4.2 单元测试覆盖范围

共 **26 个通过的测试**，另有 1 个默认忽略的网络测试。测试位于对应模块旁的 `#[cfg(test)]` 中（多数在 `src/backend/`，i18n/主题测试位于 crate 根）：

| 模块 | 测试内容 |
| --- | --- |
| `models.rs` | 人类可读大小的解析与格式化；`RunSpec::args()`/`preview()` 构造（含带引号的命令）；多种时间戳格式解析 |
| `engine.rs` | Docker 端口字符串解析与基线端口合并；Docker 容器行解析（含 Compose 标签）；Podman 统计 JSON 形态；两种引擎的事件行解析；ANSI 清理 |
| `audit.rs` | 干净容器得 100 分/A 级；危险容器累计高危发现且得分很低，凭据值不出现在发现中；敏感路径边界匹配 |
| `config.rs` | `new_profile` 参数解析与默认二进制；`sanitize` 修复缺失的当前配置、空二进制、非法刷新间隔；旧配置的 `theme`/`language` 默认为 `system` 且显式值可正确解析 |
| `registry.rs` | Docker 官方镜像引用归一化；Podman 完全限定引用；GHCR 与 Quay 解析；悬空引用；Bearer 质询解析；本地摘要选择；默认忽略的真实 GHCR 查询 |
| `theme.rs` | 在系统深色/浅色条件下 `ThemeMode`（System/Dark/Light）的解析 |
| `i18n.rs` | `LanguageMode` 解析；位置 `{}` 模板替换边界情况 |
| `i18n_en.rs` | 英文表有序且非空、每条 `{}` 占位符数量一致、已知翻译验证 |

默认情况下测试不访问网络或引擎，便于在任何 CI 环境运行。被忽略的真实 Registry 测试使用 `ghcr.io/dockur/windows:5.07`，在阻断 GHCR 的网络中可能失败。

### 4.3 真实引擎测试（`tests/live_engines.rs`）

这些测试默认被忽略，需要显式运行：

- `docker_live_snapshot` 与 `podman_live_snapshot` 会为本地配置调用 `fetch_snapshot`，断言引擎可达且镜像/网络非空，最多 inspect 三个容器、运行安全巡检、读取最多三个容器的日志，并打印数据卷/网络/Pod 信息。
- `podman_pod_create_and_remove` 创建带发布端口的临时 Pod（`whaler-pod-test-<时间戳>`），断言其出现在列表中，然后删除。

这些测试不会删除或修改已有容器与镜像。如果测试中途失败，请检查 `podman pod ls` 并手动删除残留的 `whaler-pod-test-*` Pod。

### 4.4 添加测试

- **解析器变更：** 用真实样例行/对象添加测试（适用时同时覆盖 Docker 与 Podman 分支）。
- **巡检规则：** 通过基础辅助函数构造 `ContainerDetail`，修改风险字段后断言发现/得分，并确认凭据值不出现在详情字符串中。
- **Registry 逻辑：** 针对新的主机/端口形态测试引用解析与质询解析；网络测试保持 `#[ignore]`。
- **配置修正：** 为新增字段的默认值/迁移补充用例。
- **i18n/主题：** 翻译添加到排序表（占位符一致性测试会校验 `{}` 数量）；主题解析保持纯函数并补充测试。

### 4.5 已知测试缺口

- 没有自动化 UI/组件测试，渲染与交互靠人工验证（两套主题与两种语言都应抽查）。
- 没有 `LineStream` 进程生命周期的专项测试（仅通过真实使用与手动验证间接覆盖）。
- 没有针对 Docker/Podman 远程连接的测试。
- 没有自动检查源码中每个中文字面量是否都被 `t()`/`tf!()` 包装；依赖代码评审与英文模式下的手动检查。

### 4.6 翻译与主题规则

- **源字符串作键：** 用 `t("简体中文")` 或 `tf!("… {} …", args)` 包装 UI/后端消息；持久化/动态字符串（如内置模板名称）使用 `tr(...)`。占位符只用位置 `{}`，`:?`/`: .1` 等格式在调用处预先格式化。
- **翻译表：** 将英文文本加入 `src/i18n_en.rs`，保持 key 排序且 `{}` 数量一致。语境冲突时使用不同的中文源字符串（如字段标签与页面标题）。
- **禁止硬编码颜色：** 渲染时通过 `theme::*` 访问函数读取颜色。不要把主题函数返回的 `Rgba` 跨帧缓存或存入状态，否则切换主题不会更新。新增 token 时同时添加到 `DARK` 与 `LIGHT`。
- **预生成字符串：** 存入状态的预生成文本（巡检发现、更新结果、快照错误、活动日志）使用生成时的语言；`set_language_mode` 会刷新快照、重新巡检并重新扫描更新。历史活动/Toast 有意保留原始语言。

## 5. 手动验收清单

请使用可丢弃的容器/Pod 集合，或在结束后自行清理。用真实 Docker 或 Podman 引擎运行 debug 或 release 二进制，并在发布前检查以下项目。

### 启动与引擎
- [ ] 全新配置（没有 `~/.config/whaler/config.json`）：应用打开后位于工作台与 Local Docker；Docker 不可用时显示带可读错误的离线卡片。缺少 `theme`/`language` 时跟随系统外观与 locale（`zh*` → 中文，其余英文）。
- [ ] 引擎切换器在切换器卡片下方正确打开；切换到 Local Podman 后数据重置、侧边栏出现 Pods，标题栏更新。
- [ ] 用空字段添加连接（默认 Docker）；添加或切换到 Podman 连接；删除非当前配置可用；删除最后一个配置被拒绝。
- [ ] 停止引擎（或切换到错误连接）：出现离线卡片；修复/重试后数据恢复，事件流自动恢复。

### 工作台与容器
- [ ] 指标卡能进入对应页面；引擎信息与 `docker info`/`podman info` 一致。
- [ ] 至少有一个运行中容器时，资源曲线在多次刷新后绘制出两条序列；没有时显示空状态覆盖。
- [ ] 容器筛选/搜索匹配预期行；全选复选框只影响当前可见行；批量启动/停止/重启/删除会更新状态并报告失败。
- [ ] 行内启动/停止/重启/日志/终端/删除图标不会误触打开详情（已阻止冒泡）。
- [ ] 显式 id 唯一，无重复 id 导致的异常。
- [ ] 使用本地镜像从弹窗运行容器：预览与等价 CLI 命令一致；成功后详情页打开，运行状态、统计、端口、环境变量正确。
- [ ] 镜像为空提交时出现校验 Toast，焦点回到镜像输入框。
- [ ] Enter 提交弹窗表单；Esc 取消/关闭浮层；输入框内 Ctrl/⌘+A/C/V/X 正常工作。
- [ ] 概览中类似凭据的环境变量被隐藏；“配置”标签展示原始 JSON；复制按钮可用。
- [ ] 日志：有输出的容器可加载静态日志；跟随开关正常，不残留重复流进程（可选 `ps` 检查）。
- [ ] 终端：运行中容器快捷命令可用；无输出命令显示提示；错误输出为红色；已停止容器显示启动提示条；复制的 exec 命令包含当前配置的二进制与全局参数。

### 镜像、数据卷、网络、应用栈、Pods
- [ ] 镜像抽屉能加载详情，过长摘要徽章被截断，能复制引用，点击“用此镜像运行容器”可预填运行表单。
- [ ] 拉取快捷选项可填入输入框；拉取失败产生错误 Toast 与活动记录。
- [ ] 标记与删除确认框正常；数据卷/网络可创建与删除；内置网络没有删除操作。
- [ ] 带 Compose 标签的容器出现在应用栈；全部启动/停止/重启与服务行点击跳转正常。
- [ ] Podman 下：用默认共享命名空间与发布端口创建 Pod；启动/停止/重启并删除它。Docker 下：Pods 页说明仅 Podman 可用。

### 清理、巡检、更新、事件
- [ ] 清理估算随勾选实时变化；执行清理需要确认；清理后摘要刷新；谨慎选项默认关闭。
- [ ] 首次进入安全巡检自动开始；增删容器后出现过期横幅；问题筛选正常；容器标签可跳转详情。
- [ ] 更新雷达能优雅处理“已是最新 / 仅本地 / 检查失败”（网络允许时用 GHCR 镜像验证“已是最新”或“有可用更新”）；私有/不可达镜像显示错误且界面不卡顿。
- [ ] 事件流预填历史事件；暂停/恢复/重新加载/清空符合文档；筛选与计数更新；容器事件行可跳转详情。

### 设置、命令面板与浮层
- [ ] 设置作为独立弹窗（不是页面）可从侧边栏“偏好 → 设置”、底部连接卡、引擎菜单、离线卡片与命令面板打开；标题栏含添加连接与关闭按钮，底栏含完成；Esc、点击背景与 X 均可关闭；添加连接/新建模板弹窗叠在其上，关闭后回到设置界面。
- [ ] 外观与语言选项：主题（跟随系统 / 深色 / 浅色）立即生效、重启后保持，并更新所有界面元素（侧边栏、卡片、代码块、按钮、曲线、图标）且无残留仅深色颜色；语言（跟随系统 / 简体中文 / English）立即作用于页面、弹窗、Toast 与引擎消息，更新搜索框/终端占位符，重新运行已有巡检与更新扫描，翻译内置模板名称，并把 `theme`/`language` 写入 `config.json`。
- [ ] 设置底栏左侧显示可点击的 `Whaler v0.1`；点击后在设置之上弹出独立的关于弹窗，`Esc` / 点击外部 / 关闭按钮返回设置；上游地址 `https://github.com/whynbnb/whaler` 可在浏览器打开与复制；命令面板“关于 Whaler”也能打开。
- [ ] 自动刷新选项会持久化并改变工作台底部节奏；手动模式停止定时刷新。
- [ ] 模板的使用、删除及通过“保存为启动模板”创建均正常；工作台显示前四个；内置模板名称/描述随语言切换，自定义模板保持输入内容。
- [ ] 命令面板可用 Ctrl/⌘+K 与顶栏搜索打开；跳转与操作命令正常（设置会打开弹窗）；空查询显示 8 条；↑/↓/Enter/Esc 可用。
- [ ] 活动抽屉列出已完成的变更任务且可清空；Toast 会过期并可手动关闭；切换语言后已有活动记录保持记录时语言。
- [ ] 配置文件位于文档所述路径；破坏配置后会生成备份并以默认配置启动；不含 `theme`/`language` 的旧配置以 System/System 启动。

## 6. 调试与日志

- 日志使用 `log` + `env_logger`，默认过滤级别为 `warn`：

  ```bash
  RUST_LOG=info cargo run
  RUST_LOG=gpui=debug,whaler=debug cargo run
  ```

- GPUI 平台、渲染器与适配器选择日志来自 `gpui_platform_linux` 与 `gpui_renderer_wgpu`（`info`/`debug` 级别）。
- Whaler 自身只有两处直接 `eprintln!`：配置文件解析失败（`backend/config.rs`，同时备份原文件）与字体注册失败（`assets.rs`）。大多数用户可见错误改为通过 Toast 与活动记录呈现。
- 应用没有绑定内置 inspector 或调试浮层。如确需使用，可启用 GPUI 的 `inspector` feature 并使用 GPUI 自带能力，但 Whaler 尚未接入。
- 调试 UI 状态时可在监听器/任务中临时加入 `eprintln!`，提交前务必移除；避免在渲染路径留下大量日志。

## 7. 资源与构建脚本

### 图标

- 源目录：`assets/icons/*.svg`。
- `build.rs` 在构建时运行，列出并排序 `.svg` 文件，规范化路径，然后把以下形式的代码写入 `$OUT_DIR/embedded_icons.rs`：

  ```rust
  fn embedded_asset(path: &str) -> Option<&'static [u8]> {
      match path {
          "icons/container.svg" => Some(include_bytes!("/abs/path/assets/icons/container.svg")),
          // …
          _ => None,
      }
  }
  ```

- 脚本输出 `cargo:rerun-if-changed=assets/icons`，新增或删除图标会触发生成代码更新。
- `assets.rs` 引入生成的代码，实现 `AssetSource`，并提供 `icon(name) -> Svg`。`icon()` 找到字节时使用 `svg().data(bytes)`，否则回退到 `svg().path(path)`；同时设置 `.flex_none().text_color(theme::text())`。
- **着色规则：** 必须直接在 `Svg` 上链式 `.text_color(color)`（或接受默认中性色），不要依赖父级 `text_color` 为图标着色。这是 GPUI `Svg` 的行为，而不是设计选择。
- **SVG 形态：** 图标作为 alpha 蒙版渲染后着色，请使用单色轮廓；Lucide 图标为黑色描边、无填充。鲸鱼标志是一个多色 Twemoji 剪影，渲染为蒙版。
- **应用图标与标识：** `assets/app-icon.png`（1024 px 母版）、`assets/app-icon-256.png`（在 `assets.rs` 中通过 `include_bytes!` 内嵌）、`assets/app-icon.ico`、`assets/app-icon.icns`，以及 `assets/linux/icons/hicolor/<size>x<size>/apps/me.whynbnb.whaler.png`。`brand_mark` 用 `img()` 显示内嵌 PNG；X11 下 `WindowOptions.icon` 接收 `assets::window_icon()` 解码的 RGBA。Wayland、X11 `WM_CLASS`、桌面启动器、软件包、Windows AUMID 与 macOS bundle 统一使用 `src/lib.rs` 中的 `APP_ID`（`me.whynbnb.whaler`）。Linux 元数据位于 `assets/linux/me.whynbnb.whaler.desktop`（已通过 `desktop-file-validate`）与 `assets/linux/me.whynbnb.whaler.metainfo.xml`（已通过 `appstreamcli validate --no-net`）。
- 现有图标名以字符串字面量出现在视图中，编译期不会检查名称是否存在。缺失名称会回退到 `svg().path(...)`，而 `Assets` 对其返回空字节，因此图标会静默不显示。新增图标时请仔细核对名称。

### 字体

- `assets/fonts/` 包含 IBM Plex Sans Regular/SemiBold/Italic 与 JetBrains Mono Regular/Bold。
- `assets.rs` 通过 `include_bytes!` 内嵌，并在 `load_fonts(cx)` 中调用 `cx.text_system().add_fonts(...)` 注册；失败时打印警告，应用继续使用回退字体。
- 样式中使用的字体族名：`IBM Plex Sans` 与 `JetBrains Mono`（`theme::FONT_SANS`、`theme::FONT_MONO`）。
- 中文使用操作系统字体，但 `theme::sans_font()` 固定了一条无衬线 `FontFallbacks` 回退链（`theme::CJK_SANS_FALLBACKS`：Noto Sans CJK、思源黑体、文泉驿微米黑、PingFang SC、Microsoft YaHei 等），避免中文回退到衬线字体。`app.rs` 根视图调用 `.font(theme::sans_font())`，子元素的 `.font_family(...)` 覆盖会继承该回退链。若需在完全没有 CJK 字体的系统上显示，内嵌 CJK 字体会增加数 MB 体积，请权衡。

## 8. 代码约定与模式

### 通用

- 使用 `cargo fmt` 格式化；保持 `cargo check` 零警告。
- 后端函数保持同步，用户可见错误返回 `Result<T, String>`，提示文本通过 `t()`/`tf!()` 本地化（简体中文源键 + 英文表查找）。引擎 stderr 保留在错误字符串中，Toast 通过 `first_line`/`ellipsize` 取首行并截断。
- 前端字符串同样本地化（除翻译表的 key 与 `Preset::defaults()` 中的内置规范数据外，不保留裸中文字面量）；代码标识符、注释与文档为英文；提交信息为英文（例如 `feat: …`、`docs: …`、`fix: …`）。
- 主题：只通过 `theme::*` 语义函数读取颜色；不要在 `theme.rs` 之外硬编码 `rgb(...)`，也不要把主题颜色存入状态。
- 没有明确需要时避免新增依赖；GPUI 与 rustls 已使依赖图较大。

### GPUI 交互规则

- 任何带 `.on_click`、`.on_mouse_down`、`.hover` 交互、`.track_scroll` 或 `.track_focus` 的元素都需要显式 `.id(...)`。静态控件使用稳定 id（“modal-close”、“tb-run”），列表行使用带下标的格式化 id（`format!("container-row-{i}")`）。
- 点击监听器使用 `cx.listener(|this, event, window, cx| { … })`。可点击控件位于可点击行内时，先调用 `cx.stop_propagation()`。
- 浮层面板必须阻止点击冒泡，避免点击面板内部时触发浮层级的关闭处理。
- 普通文本颜色会由子 `div` 继承，但 **SVG 图标必须显式 `.text_color(...)`**。`widgets.rs` 中的按钮/辅助函数已应用语义色；手写图标请传入主题颜色。
- 复用共享组件（`btn_*`、`pill*`、`state_pill`、`kv_row`、`code_block` 等），不要引入新的一次性按钮样式。圆角、字号与间距大多在 8–16 px / 10–22 px 范围内，请与相邻视图保持一致。
- 长列表使用滚动容器（`overflow_y_scroll` + `.id`），而不是 GPUI 的 `uniform_list`，以保持变高内容的简单性。超长事件/日志列表在渲染前已做数量限制。

### 状态与异步规则

- 不要把 CLI 或 HTTP 工作放在前台线程；使用 `cx.background_spawn` 或 `run_task`。
- 任何更新实体的后台流程都必须使用 `WeakEntity::update` 并忽略错误。await 之前捕获的状态必须重新校验（快照比较 `generation`，配置范围的工作比较 `epoch`，焦点/抽屉载荷比较 id）。
- 新的弹窗输入框必须通过 `track_modal_inputs`（或等价订阅）注册，保证 `Change`/`Submit`/`Cancel` 行为一致，并在关闭时释放订阅。
- 不要在 `cx.spawn` 闭包之间持有 `self` 的借用；先克隆输入、配置、id 等。
- 新增变更任务时必须增加 `pending_tasks`（或直接使用 `run_task`），并确保 `finish_task`/自定义完成路径在成功与失败时都恰好递减一次。
- 不再需要时必须停止流（`stop_events`、`close_focus`、`load_focus_logs`、离开日志标签的 `switch_focus_tab`、弹窗/配置切换）。`LineStream` 的 `Drop` 也会兜底停止。

### 后端规则

- Docker 与 Podman 输出差异应放在 `backend/engine.rs`，UI 代码不包含引擎特定解析。
- 防御式解析 JSON：不同引擎版本中字段可能缺失、为 null 或类型不同。使用 `vstr`/`vi64`/`vbool`/`parse_json_stream` 等辅助与回退逻辑。
- 凭据类环境变量的值不得出现在错误、巡检发现或活动日志中。
- 新增操作时，将 argv 与展示用引号分离；只有 `RunSpec::preview`/`shell_quote` 用于面向人类的命令格式化。
- 后端变更应同时补充单元测试与 CLI 命令矩阵文档。

### 文档规则

- 界面语言：应用支持简体中文、English 与跟随系统；两种语言需同步更新（新文案用 `t()`/`tf!()` 包装并加入 `i18n_en.rs`）。文档维护中英双语。
- 任何用户可见或架构层面的变更，都必须在同一次提交中同步更新 `docs/en/*` 与 `docs/zh-CN/*`。根 README 只做摘要并链接到详细文档。
- 保持跨文档锚点与相对链接可用。文档入口（`docs/README.md`、`docs/en/README.md`、`docs/zh-CN/README.md`）需要链接到所有指南。

## 9. 故障排查

### 构建失败

- **缺少系统库 / pkg-config 错误：** 安装对应发行版所需的 GPUI 开发包（X11/Wayland、xkbcommon、fontconfig、freetype、Vulkan loader 等）。
- **`aws-lc-sys` / `ring` / TLS crate 链接错误：** 确认 C 编译器以及 crate 构建脚本需要的 `cmake`/`perl` 可用；这些来自 `ureq` 的 rustls 依赖栈。
- **edition 2024 相关错误：** 升级 Rust。本 crate 使用 2024 edition 与较新的 GPUI API（例如 `let` 链；`gen` 是保留字，因此变量使用 `generation` 等名称）。
- **新增 SVG 后图标未更新：** `build.rs` 监听 `assets/icons`；若怀疑构建缓存过期，运行 `cargo clean -p whaler` 或 touch `build.rs` 后重新构建。

### 运行时问题

- **切换语言或主题后界面看起来没更新：** 所有颜色都必须在渲染时从 `theme::*` 读取；存入状态的预生成字符串只有重新执行生成流程（刷新快照、巡检、更新扫描）才会更新。已有活动/Toast 按设计保留原语言。
- **英文模式下仍显示中文：** 源字面量未用 `t()`/`tf!()` 包装，或 `src/i18n_en.rs` 缺少该条目（查找失败会回退中文）。补充翻译表并重新构建。
- **跟随系统选到了错误主题/语言：** 主题读取 `window.appearance()`（Linux 通过 XDG 桌面门户 / X11；macOS 为 NSAppearance）；语言在启动和选择跟随系统时通过 `sys_locale::get_locale()` 读取。可显式选择深色/浅色或简体中文/English，或检查系统 locale。
- **Linux 上无法打开窗口：** 确认进程环境中设置了 `WAYLAND_DISPLAY` 或 `DISPLAY`，并具备可用 GPU 驱动。使用 `RUST_LOG=info` 查看 GPUI 的合成器/GPU 日志。仅 X11 的会话需确保 `Cargo.toml` 启用了 `x11` feature（当前通过 `gpui_platform` 默认启用）；Wayland 同理。
- **中文显示为方块、衬线体或风格不一致：** 安装无衬线 CJK 系统字体（例如 Noto Sans CJK SC）。内置字体只覆盖拉丁文字；`theme::CJK_SANS_FALLBACKS` 列出了在 cosmic-text 默认回退之前尝试的无衬线 CJK 字体。
- **新增/修改后图标不可见：** 检查名称拼写、SVG 是否位于 `assets/icons`，以及 `Svg` 上是否设置了 `.text_color(...)`；重新构建使 `build.rs` 收录。
- **弹窗打开后键盘输入无效：** 确认首个输入框通过打开辅助函数获得 `pending_focus`（`focus_input`），且输入框带有 `track_focus`（TextInput 已自带）。并在 `WhalerInput` 键位上下文中测试 Enter/Esc。
- **点击子控件时父行也被触发：** 在子监听器中调用 `cx.stop_propagation()`。
- **引擎显示离线：** 在与 Whaler 相同的环境中，用配置里的二进制与全局参数在终端执行 `docker info` / `podman info`；检查 socket 权限、Docker Desktop/守护进程状态以及 Podman machine/connection 设置。

### Registry / 更新问题

- **所有 Docker Hub 检查都超时：** 启动 Whaler 的进程环境无法访问 `registry-1.docker.io` / `auth.docker.io`。请为该环境配置网络或代理。
- **GHCR 可用但私有镜像提示未授权：** 更新雷达会复用标准 Docker/Podman 认证文件中的直接 `auths` 条目。请确认 `docker login` / `podman login` 确实为该仓库写入了 auth 条目（暂不支持 credential helper 与自定义代理），也可在镜像页使用“仓库登录”重新登录。
- **触发限流：** 降低扫描频率；HTTP 429 会映射为限流提示。

### 测试问题

- **真实引擎测试无法连接：** 确认当前用户的引擎 CLI 可用，且没有测试配置冲突。Docker 测试使用 `Profile::local(EngineKind::Docker)`；Podman 测试使用 `Profile::local(EngineKind::Podman)`。
- **真实 Registry 测试失败/超时：** 该测试默认被忽略且需要访问 `ghcr.io`；受限网络可直接跳过。
- **Podman 测试中断后残留临时 Pod：** 执行 `podman pod ls`，再执行 `podman pod rm -f whaler-pod-test-*`。

## 10. 跨平台注意事项与发布清单

### 跨平台注意事项

| 方面 | Linux | macOS | Windows |
| --- | --- | --- | --- |
| 窗口 | 启用 X11/Wayland feature；已在 KDE Wayland 验证 | GPUI 原生；未验证 | GPUI 原生；未验证 |
| 快捷键 | 使用 `ctrl-*` 绑定（同时注册 `cmd-*` 变体） | `cmd-*` 绑定生效（Ctrl 变体是否同时生效取决于 keymap） | `ctrl-*` 绑定 |
| 引擎二进制 | 期望 `docker` / `podman` 位于 PATH | 可能在 `/usr/local/bin`、`/opt/homebrew/bin` 或 Docker Desktop 路径；需显式设置自定义二进制 | 可能是 `docker.exe`/`podman.exe` 或完整路径；已隐藏控制台窗口 |
| 配置位置 | `~/.config/whaler/config.json`（通过 `dirs`） | `~/Library/Application Support/whaler/config.json` | `%APPDATA%\whaler\config.json` |
| 系统主题/语言 | `window.appearance()`（Wayland 经 XDG portal，X11 回退）与 `sys-locale`（`LANG` 等） | `NSAppearance` + macOS locale（`sys-locale`）；跟随系统未实机验证 | GPUI 窗口外观 + Windows locale（`sys-locale`）；未实机验证 |
| 字体 | 显式无衬线 CJK 回退链（Noto Sans CJK 等），仍需系统字体 | 回退链包含 PingFang SC / Hiragino Sans GB；未验证 | 回退链包含 Microsoft YaHei UI / 微软雅黑；未验证 |
| 打包 | 通过 `scripts/package-linux.sh` 生成 AppImage、`.deb`、pacman 包；用户级 `scripts/install-linux.sh`；AppStream + hicolor + 桌面入口 | 预留模板 `packaging/macos/Info.plist`；尚无 `.app`/DMG 构建 | 预留模板 `packaging/windows/whaler.rc`；尚无安装器/manifest 构建 |

### Linux 软件包构建

发布产物由 `scripts/package-linux.sh [all|appimage|deb|pacman ...]` 生成到 `dist/`（已加入 git 忽略）：

- **应用标识：** `me.whynbnb.whaler` 在 `src/lib.rs` 中定义为 `APP_ID`，必须与 `assets/linux/me.whynbnb.whaler.desktop`、`assets/linux/me.whynbnb.whaler.metainfo.xml`、hicolor 图标名、`packaging/arch/PKGBUILD`、deb 的 `Package` 字段、Windows AUMID（`cx.set_app_identity`）以及 macOS bundle identifier 保持一致。
- **AppImage：** 基于 release 二进制与 `packaging/appimage/AppRun` 组装；`appimagetool` 依次从 `APPIMAGETOOL`、`PATH` 获取，否则下载到 `~/.cache/whaler-packaging`，并通过 `APPIMAGE_EXTRACT_AND_RUN=1` 运行（无需 FUSE）。
- **Deb：** 直接用 `tar` + `ar` 组装（无需 `dpkg-deb`），安装 `/usr/bin/whaler`、桌面入口、AppStream 元数据、hicolor 图标与 `copyright`；`packaging/deb/postinst`/`postrm` 刷新桌面/图标/AppStream 缓存。`libc6 (>= …)` 依赖通过 `objdump` 从二进制的实际 GLIBC 符号版本推导。
- **pacman：** `packaging/arch/PKGBUILD`（包名 `me.whynbnb.whaler`）从工作树源码归档（含已跟踪与未跟踪文件，排除忽略项）通过 `makepkg --cleanbuild` 构建；脚本会按 `Cargo.toml`/`PKGREL` 重写 `pkgver`/`pkgrel`。
- **可移植二进制：** deb/AppImage 的 glibc 下限取决于所打包的二进制。在滚动发行版（例如 glibc 2.44 的 Arch）上构建会抬高 deb 的 `libc6` 下限并限制 AppImage 兼容性。如需广泛兼容的 deb/AppImage，请在较旧基线（例如 Ubuntu 24.04，glibc 2.39）上构建二进制，并把 `WHALER_BIN=/path/to/whaler` 传给 `scripts/package-linux.sh`；pacman 包始终在本地从源码构建。
- **Windows/macOS：** 模板预留在 `packaging/windows/`（`whaler.rc`）与 `packaging/macos/`（`Info.plist`），尚未实际构建或验证。

### 发布前清单

- [ ] `cargo fmt --check`
- [ ] `cargo check` 零警告
- [ ] `cargo test --lib` 通过
- [ ] 在具备引擎的机器上可选运行真实测试：`docker_live_snapshot`、`podman_live_snapshot`、`podman_pod_create_and_remove`
- [ ] 在目标平台完成手动验收清单，包括设置弹窗、三种主题模式与两种界面语言
- [ ] 中英文 README 与文档同步更新；界面变化时刷新截图
- [ ] 更新版本引用（`Cargo.toml`；`APP_VERSION` 由 `CARGO_PKG_VERSION` 派生；文档）
- [ ] 不残留测试容器、Pod、`~/.config/whaler` 测试配置或临时日志
- [ ] `cargo build --release` 成功，并在全新配置下能启动
- [ ] `desktop-file-validate assets/linux/me.whynbnb.whaler.desktop` 与 `appstreamcli validate --no-net assets/linux/me.whynbnb.whaler.metainfo.xml` 通过
- [ ] `scripts/package-linux.sh` 在 `dist/` 生成 AppImage、`.deb` 与 `.pkg.tar.zst`，且各包安装/启动后带有 `me.whynbnb.whaler` 桌面入口与图标

仓库目前尚未包含 CI 工作流。最小流水线可在 Linux 上运行 `cargo fmt --check`、`cargo check`、`cargo test --lib`（可选增加 macOS/Windows 构建任务）。真实引擎测试应保持手动触发，在自托管/特权 runner 或发布前人工执行。

## 11. 文档工作流

- **语言：** `README.md`（英文，默认）与 `README.zh-CN.md`（中文）保持同步，顶部最上方为居中的宣传插画，其后为另一语言链接。详细指南位于 `docs/en/` 与 `docs/zh-CN/`，文件名一一对应（`user-guide.md`、`security-and-updates.md`、`architecture.md`、`development.md`、`roadmap.md`）。
- **入口：** `docs/README.md` 是文档总入口；`docs/en/README.md` 与 `docs/zh-CN/README.md` 是各语言的目录页。
- **截图：** 统一放在 `docs/screenshots/`，文档中以相对路径引用（`../screenshots/<name>.png`），根 README 使用 `docs/screenshots/<name>.png`。界面布局变化时请更新截图。README 顶部插画位于 `docs/images/hero.png`。
- **英文文档中的界面标签：** 引用简体中文标签并附英文释义，两者分别对应应用在中文/英文界面下显示的标签。
- **版本：** 文档描述仓库中当前发布的版本。进行破坏性变更时，请在同一个提交中同步更新代码、测试、文档与（如适用）路线图。

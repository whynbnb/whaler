# 架构说明

[English](../en/architecture.md) | **简体中文**

本文档说明 Whaler v0.1.0 的内部结构：状态模型、渲染方式、异步任务与流机制、Docker/Podman CLI 适配、持久化，以及扩展代码库的实用配方。

**目录**

1. [概览与设计目标](#1-概览与设计目标)
2. [技术栈与仓库结构](#2-技术栈与仓库结构)
3. [进程与线程模型](#3-进程与线程模型)
4. [状态模型](#4-状态模型)
5. [渲染管线](#5-渲染管线)
6. [后端数据模型与配置](#6-后端数据模型与配置)
7. [引擎 CLI 命令矩阵](#7-引擎-cli-命令矩阵)
8. [异步工作流](#8-异步工作流)
9. [Registry 更新雷达设计](#9-registry-更新雷达设计)
10. [安全巡检引擎](#10-安全巡检引擎)
11. [扩展配方](#11-扩展配方)
12. [取舍与后续演进](#12-取舍与后续演进)

---

## 1. 概览与设计目标

Whaler 是一个单进程 GPUI 桌面应用，后端为运行在后台线程上的阻塞式 CLI 驱动实现。设计优先考虑：

- **双引擎一致性**：面对 Docker 与 Podman 不同的输出格式与能力，提供同一套界面。
- **响应速度**：任何 CLI 进程或 HTTP 请求都不在 UI 线程执行；GPUI 只从内存状态渲染。
- **过程透明**：每个变更都是一次可见的命令/argv 操作，并伴随活动记录、Toast 与刷新。
- **低资源占用**：没有旁路守护进程、数据库或网络监听，只有一个 JSON 配置文件。
- **易于修改**：模块小而清晰，使用朴素数据结构、同步后端函数，并按页面组织视图代码。

v0.1.0 的非目标包括嵌入式 PTY 终端、Compose 文件解析与部署、镜像构建与 Kubernetes 集成。

## 2. 技术栈与仓库结构

| 层面 | 选择 |
| --- | --- |
| 语言 | Rust，edition 2024 |
| UI 框架 | GPUI 0.3（`gpui`）、GPUI Platform 0.3，启用 `x11` 与 `wayland` feature |
| GPU 渲染 | 由 GPUI 提供（已验证环境为 Linux 上的 wgpu/Vulkan；macOS 为 Metal，Windows 为 DX11/wgpu） |
| HTTP 客户端 | `ureq` 3.6（rustls，JSON feature），更新雷达使用 7 秒全局超时 |
| 序列化 | `serde` + `serde_json`，用于配置、CLI JSON 与测试 |
| 时间 | `chrono` |
| 配置目录 | `dirs` 6 |
| 系统语言 | `sys-locale` 0.3（驱动“跟随系统”语言选项） |
| 命令行引号解析 | `shell-words` 1.1（全局参数、启动命令词法切分） |
| 文本编辑 | `unicode-segmentation`（按字素移动光标） |
| 日志 | `log` + `env_logger`（默认过滤级别 `warn`） |

```
.
├── build.rs                  # 扫描 assets/icons 并生成 embedded_icons.rs
├── Cargo.toml / Cargo.lock
├── README.md / README.zh-CN.md
├── LICENSE
├── assets/
│   ├── fonts/                # IBM Plex Sans（Regular/SemiBold/Italic）、JetBrains Mono（Regular/Bold）
│   ├── icons/                # Lucide SVG 与 whale.svg
│   ├── linux/                # me.whynbnb.whaler .desktop + metainfo.xml + hicolor 图标主题
│   ├── app-icon.png          # 1024 px 应用图标母版（另有 ICO/ICNS）
│   └── app-icon-256.png      # 内嵌应用图标（界面品牌标志 + X11 窗口图标）
├── docs/                     # 双语文档、images/hero.png 与截图
├── packaging/
│   ├── arch/PKGBUILD         # me.whynbnb.whaler 的 Arch 打包配方
│   ├── appimage/AppRun       # AppImage 启动脚本
│   ├── deb/                  # postinst/postrm 维护脚本
│   ├── windows/              # 预留 Win32 资源模板（尚未构建）
│   └── macos/                # 预留 Info.plist bundle 模板（尚未构建）
├── scripts/
│   ├── install-linux.sh      # Linux 用户级安装：二进制、桌面入口、元数据与图标
│   └── package-linux.sh      # 在 dist/ 中构建 AppImage、.deb 与 pacman 包
├── tests/live_engines.rs     # 默认忽略的真实 Docker/Podman 集成冒烟测试
└── src/
    ├── main.rs               # 日志、资源源、快捷键、窗口创建与启动
    ├── lib.rs                # APP_ID/APP_NAME 常量与库模块导出
    ├── app.rs                # Whaler 状态、Page/Modal/Drawer/Toast 模型、根 Render 实现
    ├── actions.rs            # 全部状态迁移、异步任务、流与刷新逻辑
    ├── assets.rs             # AssetSource、内嵌字体/应用图标、icon() 辅助（优先直接使用数据）
    ├── theme.rs              # ThemeMode + 深海夜色/晨雾双色板、语义颜色 token、字体族名
    ├── i18n.rs               # LanguageMode、t()/tr()/tf! 辅助与语言解析
    ├── i18n_en.rs            # 生成的排序英文翻译表与测试
    ├── charts.rs             # Canvas 绘制资源曲线、评分环、迷你曲线
    ├── widgets.rs            # 按钮、徽章、卡片、复选框、开关、输入框、键值行、代码块
    ├── input.rs              # 自绘单行 TextInput 实体 + Element + 输入处理器
    ├── views/
    │   ├── mod.rs            # 页面分发
    │   ├── chrome.rs         # 侧边栏、引擎菜单、顶栏、加载页、离线页、Toast、搜索框
    │   ├── overlays.rs       # 弹窗外壳与全部弹窗内容；抽屉
    │   ├── dashboard.rs
    │   ├── containers.rs
    │   ├── container_detail.rs
    │   ├── images.rs / volumes.rs / networks.rs / stacks.rs / pods.rs
    │   ├── cleanup.rs / security.rs / updates.rs / events.rs
    │   ├── settings.rs       # 独立弹出的设置界面（外观/语言、引擎连接、刷新、模板）
    │   ├── about.rs          # 独立弹出的关于界面（版本、上游地址、特性、配置、致谢）
    └── backend/
        ├── mod.rs
        ├── models.rs         # 领域类型、大小/时间解析、格式化、RunSpec、模板、AppConfig
        ├── engine.rs         # CLI 执行器、解析器、引擎操作、快照、流参数
        ├── audit.rs          # 离线规则引擎与评分
        ├── registry.rs       # 引用解析、Registry v2 请求、并发更新检查
        ├── stream.rs         # LineStream：长驻子进程 + 读取线程
        └── config.rs         # 配置加载/保存/修正、配置与模板工厂
```

crate 拆分为 `lib` + 二进制，使后端逻辑与辅助函数无需打开窗口即可测试（`cargo test --lib`）；`main.rs` 是唯一的可执行入口。

## 3. 进程与线程模型

```
┌──────────────────────────────────────────────────────────────────────────┐
│ GPUI 前台线程                                                             │
│  ├─ Whaler 实体状态、视图树、事件监听器                                    │
│  ├─ 前台任务（cx.spawn / WeakEntity::update）                              │
│  ├─ 300 ms 定时循环（on_tick）：流轮询、Toast 过期、自动刷新               │
│  └─ render() → 视图树 → GPU Canvas、文本排版、SVG alpha 蒙版               │
└───────────────▲──────────────────────────────────────────────┬───────────┘
                │ WeakEntity::update(结果)                      │ background_spawn（阻塞）
                │                                              ▼
┌───────────────┴──────────────────────────────────────────────────────────┐
│ GPUI 后台执行器（线程池）                                                  │
│  ├─ fetch_snapshot：CLI 调用（info、ps、images、networks…）                │
│  ├─ run_task 闭包：启动/停止/删除/拉取/重命名/清理/创建…                    │
│  ├─ inspect_container / inspect_image / logs / exec                       │
│  ├─ check_updates：作用域工作线程（≤ 6）→ Registry HTTP + 令牌             │
│  └─ audit：顺序 inspect + 离线规则                                         │
└──────────────────────────────────────────────────────────────────────────┘
                ▲ 读取行（Mutex<Vec<String>>）
┌───────────────┴──────────────────────────────────────────────────────────┐
│ LineStream 的 OS 线程（每个活动流 1 个，加 2 个读取线程）                   │
│  ├─ docker/podman events（follow）                                         │
│  └─ docker/podman logs --follow（最多一个容器详情焦点）                    │
└──────────────────────────────────────────────────────────────────────────┘
```

关键规则：

- **UI 状态只在前台线程修改。** 后台工作只返回可 `Send` 的朴素数据（`Snapshot`、`Result<String, String>`、`Vec<UpdateResult>`、`AuditReport`、`ContainerDetail` 等）；前台闭包通过 `WeakEntity::update(cx, |this, cx| …)` 应用结果。
- **每个前台闭包都可失败，实体/窗口不存在时直接忽略。** 定时循环在 `WeakEntity::update` 失败时退出。
- **刷新使用 generation 计数。** 每次 `refresh_all` 递增 `generation`；快照完成后只有捕获的 generation 仍等于当前值才会应用。
- **按配置隔离的工作使用 epoch 计数。** 切换引擎时递增 `epoch`；事件预填、巡检、更新扫描、单镜像重检在 epoch 变化后丢弃结果。切换时还会清空更新结果、巡检、事件、历史与详情焦点。
- **变更任务会计数。** `pending_tasks` 用于暂停自动刷新，并驱动顶栏的“N 项任务中”提示。
- **流通过轮询消费，而不是通过通道推送。** 读取线程把行追加到共享的有界 `Vec<String>`；300 ms 的 `on_tick` 使用各自的游标（`event_seen`、`focus.log_seen`）消费新行。

定时循环在 `Whaler::boot`（窗口创建后立即调用）中启动一次：

```rust
cx.spawn(async move |this, cx| loop {
    cx.background_executor().timer(Duration::from_millis(300)).await;
    let alive = this.update(cx, |this, cx| this.on_tick(cx)).is_ok();
    if !alive { break; }
}).detach();
```

## 4. 状态模型

`Whaler`（位于 `src/app.rs`）是唯一实现 `Render` 的 GPUI 实体；所有视图都是 `Whaler` 上的方法，或从 `&Whaler` + `Context<Whaler>` 构建 GPUI 元素的自由函数。没有独立的视图模型层。

### 4.1 `Whaler` 字段

| 分组 | 字段 | 说明 |
| --- | --- | --- |
| 配置 | `config: AppConfig` | 持久化；包含 `active_profile`、`theme` 与 `language`。`active()` 回退到第一个已启用配置或第一个配置。 |
| 快照 | `snapshot: Snapshot`、`initial_loaded`、`loading`、`refreshing`、`last_updated`、`generation` | 仅首次快照前 `loading` 为真；`refreshing` 控制顶栏强调色。 |
| 调度 | `pending_tasks`、`next_auto_refresh`、`epoch` | 见线程规则。`next_auto_refresh` 为 `Instant`。 |
| 历史 | `cpu_history: VecDeque<f32>`、`mem_history: VecDeque<u64>` | 容量 48；在 `apply_snapshot` 中追加。 |
| 页面导航 | `page: Page` | 共 11 个页面，默认工作台。设置是弹窗，不再是 `Page`。 |
| 搜索/筛选 | `query`、`search_input: Entity<TextInput>`、`_search_sub`、`container_filter`、`image_filter`、`events_filter`、`audit_filter` | 共享一个页面搜索输入框；导航、打开容器与切换配置时清空 query。 |
| 容器选择/焦点 | `selected_containers: HashSet<String>`、`focus: Option<ContainerFocus>`、`terminal_sub: Option<Subscription>` | 焦点持有终端 `Entity<TextInput>` 及其订阅。 |
| 更新 | `updates: HashMap<String, UpdateResult>`、`updates_scanning`、`updates_last_scan` | 键为 `"{image.id}|{image.reference()}"`。 |
| 巡检 | `audit: Option<AuditReport>`、`audit_loading`、`audit_errors` | 内存态；受 epoch 保护。 |
| 事件 | `events: Vec<EventItem>`、`event_stream: Option<LineStream>`、`event_seen`、`events_following` | 最新在前；最多 500 条。 |
| 清理 | `cleanup_sel: CleanupSelection` | 仅 UI 状态，不持久化。 |
| 浮层 | `engine_menu_open`、`settings_open`、`about_open`、`modal: Modal`、`modal_subs: Vec<Subscription>`、`drawer: Option<Drawer>`、`pending_focus: Option<FocusHandle>` | 同时最多一个弹窗、一个抽屉；引擎菜单、设置界面与关于弹窗是独立布尔状态；关于叠在设置之上，弹窗可叠在二者之上。 |
| 外观同步 | `appearance_sub: Option<Subscription>`、`applied_theme_mode: Option<ThemeMode>` | 首次渲染时注册的操作系统外观观察者，以及上次应用到窗口外观的模式。 |
| 反馈 | `toasts: Vec<Toast>`、`toast_seq`、`activity: Vec<ActivityEntry>` | ID 单调递增（`u64`）。 |

`Page` 是枚举（`Dashboard`、`Containers`、`Images`、`Volumes`、`Networks`、`Stacks`、`Pods`、`Cleanup`、`Security`、`Updates`、`Events`），提供 `title`、`subtitle`、`icon`、`nav_id` 方法，以及侧边栏分组常量。`title`/`subtitle` 每次渲染时都通过 `i18n::t` 解析。

### 4.2 `ContainerFocus`

容器详情打开期间由 `Whaler::focus` 持有：

- `id`、`tab`（`Overview | Logs | Terminal | Config`）
- `detail: Option<ContainerDetail>`、`detail_loading`、`detail_error`
- 日志：`logs: String`、`log_loading`、`log_loaded`、`log_error`、`follow`、`log_stream: Option<LineStream>`、`log_seen: usize`、`log_scroll: ScrollHandle`
- 终端：`terminal_input: Entity<TextInput>`、`terminal_lines: Vec<TerminalEntry>`、`terminal_running: bool`、`terminal_scroll: ScrollHandle`
- `config_scroll: ScrollHandle`

保留 ScrollHandle 是为了流轮询时调用 `scroll_to_bottom()`，并让滚动位置在重渲染后保持。关闭焦点（`close_focus`）时会停止日志流（kill 并回收子进程）、释放终端订阅并将焦点设为 `None`。

### 4.3 弹窗与订阅

`Modal` 是包含弹窗数据的可克隆枚举：

| 变体 | 数据 | 首个聚焦输入框 |
| --- | --- | --- |
| `Run(RunModal)` | 11 个 `Entity<TextInput>` 字段 + 重启策略 + 4 个开关 | 镜像 |
| `Pull(PullModal)` | 引用输入框 | 引用 |
| `CreateVolume(CreateVolumeModal)` | 名称、驱动、标签输入框 | 名称 |
| `CreateNetwork(CreateNetworkModal)` | 名称、子网、网关输入框；`driver: String`；`internal: bool` | 名称 |
| `CreatePod(CreatePodModal)` | 名称、端口、共享命名空间输入框 | 名称 |
| `AddProfile(AddProfileModal)` | 名称、可执行文件、全局参数输入框；`kind: EngineKind` | 名称 |
| `Rename(RenameModal)` | id + 名称输入框 | 名称 |
| `TagImage(TagImageModal)` | 来源 + 目标输入框 | 目标 |
| `Confirm(ConfirmModal)` | 标题、消息、确认按钮文字、危险标志、`ConfirmAction` | 无 |
| `Palette(PaletteModal)` | 输入框 + 选中下标 | 命令面板输入框 |

由于弹窗数据包含 `Entity` 句柄，渲染时会克隆当前 `Modal` 值，并通过 `input.read(cx).value()` 读取实时输入值。输入订阅保存在 `modal_subs` 中，每次打开或关闭弹窗时清空：

- `Change` → 将命令面板选中下标重置为 0，并 `cx.notify()`，使预览与校验实时更新。
- `Submit`（Enter）→ `submit_modal(cx)`。
- `Cancel`（Esc）→ `close_modal(cx)`。
- `Up` / `Down` → `palette_move(±1, cx)`（非命令面板弹窗中不会命中 `Palette` 分支，因此无效果）。

`open_*` 辅助函数负责创建输入框、设置弹窗、注册订阅并写入 `pending_focus`。`Render::render` 最开始会取出待聚焦句柄并调用 `window.focus(&handle, cx)`。这样既绕开了许多状态迁移闭包（尤其是命令面板执行与异步任务完成）没有 `Window` 的限制，也保证了首个输入框的一致自动聚焦。

设置界面**不是** `Modal` 变体：它由 `settings_open: bool` 控制，并在 `views/settings.rs` 中用独立的 `render_settings_modal`（id 为 `settings-panel`）渲染。关于弹窗同样是根级布尔浮层（`about_open: bool`，`views/about.rs::render_about_modal`，id 为 `about-overlay`/`about-panel`），由设置底栏可点击的 **Whaler v0.1** 徽章或命令面板 `act:about` 打开，位于设置界面之上、`Modal` 之下。`open_settings` 会关闭引擎菜单与抽屉并清除 `about_open`；`close_overlay` 按 弹窗 → 关于 → 设置界面 → 抽屉 → 引擎菜单 → 容器详情焦点 的顺序关闭，因此关闭关于后会回到原先打开的设置界面。从设置中打开的弹窗（添加连接、运行容器/新建模板）叠在二者之上，关闭后回到仍处于打开状态的设置界面。

`ConfirmAction` 集中管理破坏性操作，使通用确认弹窗在确认后可以统一分发：

```
RemoveContainer { id, name }
RemoveContainers(Vec<(id, name)>)
RemoveImage { target, label }
RemoveVolume { name }
RemoveNetwork { name }
RemovePod { name }
Prune(Vec<PruneKind>)
StopAll
PullAllUpdates(Vec<String>)
```

### 4.4 抽屉、菜单与命令面板

- `Drawer`：`Image { image, detail, loading, error }`、`Volume(Volume)`、`Network(Network)`、`Pod(Pod)`、`Activity`。镜像详情加载是由 `open_image_drawer` 启动的异步任务；其余抽屉直接使用快照中已有数据。
- 引擎菜单：用布尔值 `engine_menu_open` 控制。当前实现是根级浮层（`render_engine_menu`），定位在引擎切换器下方，并带全窗口点击捕获层，避免被侧边栏滚动容器裁剪。
- 命令面板：命令列表由 `palette_items()` 按需生成，`palette_filtered(cx)` 使用实时输入值过滤。空查询只返回前 8 条；输入查询后，以空白分隔的每个关键词都必须命中标题、副标题、分类与 id 拼接成的小写字符串。执行时按静态 id（`nav:*`、`act:*`）匹配。`act:settings` 调用 `open_settings`；“设置”分类下同时列出设置与添加引擎连接（`act:add-profile`）；`act:about` 在“帮助”分类下打开关于弹窗。
- 设置界面：由 `open_settings` 从侧边栏“偏好”项/底部连接卡、引擎菜单、离线卡片或命令面板打开。浮层在外部点击时关闭；面板阻止冒泡；`Esc` 通过 `close_overlay` 关闭（若其上有弹窗则先关闭弹窗并回到设置界面）。

### 4.5 搜索输入框订阅

`Whaler::new` 创建共享的 `search_input` 并订阅其事件：`Change` 在值不同时更新 `query`，`Cancel` 清空两者。程序化重置使用 `TextInput::set_value_silent`，无需 `Window`；该方法仍会发出 `Change` 与 `notify`，但处理器会做相等判断，不会产生副作用。

## 5. 渲染管线

### 5.1 根组合

`impl Render for Whaler`：

1. 调用 `sync_theme(window, cx)`：首次渲染时注册 `cx.observe_window_appearance(...)`；每次渲染核对持久化的 `theme` 模式（模式变化时设置/清除平台窗口外观，在跟随系统模式下读取 `window.appearance()`），并在解析出的色板变化时调用 `theme::set_variant(...)`。这一步在任何元素构建之前完成，因此本帧所有 `theme::*` 读取都使用正确色板。
2. 消费 `pending_focus` 并调用 `window.focus`。
3. 更新原生窗口标题：`Whaler · {页面标题、“关于”或“设置”} — {当前配置名称}`。`APP_VERSION`（`src/app.rs`）由 `CARGO_PKG_VERSION_MAJOR` + `CARGO_PKG_VERSION_MINOR` 拼接，因此界面显示 `v0.1`；`src/lib.rs` 中的 `UPSTREAM_URL` 为 `https://github.com/whynbnb/whaler`。
4. 构建根 `div`：
   - `key_context("WhalerRoot")`，监听 `OpenPalette`、`RefreshEngine`、`CloseOverlay` 动作；
   - 相对定位、全尺寸、主题背景/文字/字体、隐藏溢出；
   - 子节点顺序：侧边栏、主列（顶栏 + 页面）、引擎菜单浮层（打开时）、抽屉浮层（存在时）、设置界面浮层（`settings_open` 时）、关于弹窗浮层（`about_open` 时）、弹窗浮层（存在时）、Toast。
5. 浮层使用 `absolute().inset_0()`，依靠文档顺序决定层级。全屏浮层调用 `.occlude()`，使其后方的命中区域（包括可滚动容器）不再接收鼠标/滚动事件——滚动关于弹窗不会带动后面的设置界面，滚动设置界面也不会带动页面。面板阻止点击冒泡，因此浮层上的外部点击处理只在遮罩区域触发。

### 5.2 页面分发

`views/mod.rs::render_page` 根据引导/离线状态做前置判断：

- 首次快照前（`!initial_loaded`）显示加载页。
- 加载完成但引擎离线时显示离线卡片；其中的**打开连接设置**按钮会打开设置界面（设置界面由根渲染，不依赖页面分发，因此在任何页面都可用）。
- 其他情况按 `page` 分发：工作台、容器（根据 `focus` 显示列表或详情）、镜像、数据卷、网络、应用栈、Pods、资源清理、安全巡检、镜像更新、事件流。

视图方法形如 `fn render_xxx(&self, cx: &mut Context<Self>) -> AnyElement`。它们接收 `&self`，因为所有交互都通过 `cx.listener` 闭包完成，事件发生时闭包会收到 `&mut Whaler`。元素使用 GPUI 的类 Tailwind `Styled`/`FluentBuilder` API 组合；模块边界使用 `AnyElement` 简化异构子元素。

### 5.3 主题与设计 token

`theme.rs` 暴露基于当前运行时色板的语义颜色函数：

- `ThemeMode`（默认 `System`，可选 `Dark`、`Light`；serde 小写）持久化在 `AppConfig.theme`。`ThemeVariant`（`Dark | Light`）是解析后的色板；`resolve_variant(mode, system_dark)` 为纯函数并有单元测试。`apply_mode`/`set_variant`/`variant` 读写进程级 `AtomicU8`（GPUI 在主线程渲染与修改 UI 状态，因此安全）。
- **深海夜色**（深色）保留原有低眩光配色；**晨雾**（浅色）使用近白表面、石板色文字与更深的青绿强调色以保证对比度。两套色板都定义背景层（`bg`、`sidebar`、`surface`、`surface2`、`surface3`、`surface_hover`）、边框、文字层级、强调色与柔和变体，以及语义辅助函数，例如 `code_bg`/`code_text`、`overlay`、`nav_active_bg`/`nav_active_border`、`accent_surface`、`hero_bg_start`/`hero_bg_end`/`hero_border`、`brand_end`/`brand_ink`、`error_text`、`engine_color(kind)`、`grade_color(score)` 与 `state_color`/`state_soft`。
- `Render::render` 中的 `sync_theme` 结合 `window.appearance()` 解析模式；跟随系统会注册 `cx.observe_window_appearance` 并响应系统外观变化。显式深色/浅色在每次模式变化时调用一次 `cx.set_window_appearance(Some(...))`；跟随系统用 `None` 清除覆盖。在设置中切换会执行 `set_theme_mode` → 保存配置 → `apply_theme` → `cx.notify()`，下次渲染时所有位置（包括 canvas 绘制闭包）都会读取新色板。
- 界面字体为 `IBM Plex Sans`，等宽字体为 `JetBrains Mono`。`theme.rs` 外不再硬编码 `rgb(...)`；`input.rs` 的选区使用 `theme::accent().opacity(0.35)`。共享组件位于 `widgets.rs`：

- `make_btn` 及便捷构造（`btn_primary`、`btn_secondary`、`btn_ghost`、`btn_soft_sm`、`btn_danger`、`btn_danger_ghost` 及 small 变体）
- `icon_btn`、`icon_btn_disabled`、`pill`、`pill_icon`、`state_pill`、`dot`、`checkbox`、`toggle`
- `input_box(Entity<TextInput>, mono, height)`、`labeled_field`、`info_row`、`kv_row`、`code_block`、`empty_state`、`brand_mark`、`kind_tile`

可点击元素都必须带显式 `.id(...)`（GPUI 要求有 id 才能使用 `on_click`）。页面级列表使用格式化 id（如 `format!("container-row-{i}")`）；静态控件使用稳定字符串 id，保证 GPUI 的交互状态跨帧保持。

### 5.4 资源、字体与 SVG 着色规则

- **图标：** `build.rs` 扫描 `assets/icons/*.svg`，排序后把匹配 `"icons/<name>.svg"` → `include_bytes!(<绝对路径>)` 的代码写入 `$OUT_DIR/embedded_icons.rs`。`cargo:rerun-if-changed=assets/icons` 会在目录变化时触发重新生成。新增图标只需把 SVG 放入该目录并重新构建。
- **资源源：** `Assets` 实现 `AssetSource`，按图标路径返回内嵌字节。`icon(name)` 优先使用 `gpui::svg().data(bytes)` 直接渲染字节，找不到时才回退到 `svg().path(...)`；同时附加 `.flex_none().text_color(theme::text())`。
- **为什么必须显式设置 `text_color`：** GPUI 的 `Svg` 元素在绘制时读取的是**自身**解析样式中的 `style.text.color`，并不像文本那样从父级 `div().text_color(...)` 继承。因此 `icon()` 提供了默认颜色，调用方需要在 `Svg` 上链式 `.text_color(color)`（装饰性图标可使用中性默认色）。在彩色图标块或按钮中新增图标时，请写成 `icon(name).size(...).text_color(color)`。
- **图标格式：** `assets/icons` 中的 Lucide 图标以 `stroke="#000000"` 与 `fill="none"` 提供，由 GPUI 渲染为 alpha 蒙版后着色。鲸鱼标志是同样处理的 Twemoji SVG（用于工作台背景水印）。因为使用单色 alpha 蒙版，只有轮廓有效，多色 SVG 会被渲染成单色。
- **应用图标与身份标识：** `assets/app-icon-256.png` 以 `APP_ICON_ASSET`（`branding/app-icon.png`）内嵌，供基于 `img()` 的 `brand_mark` 显示，并由 `assets::window_icon()` 解码为 RGBA 传入 `WindowOptions.icon`（X11 `_NET_WM_ICON`）。Wayland 忽略该字段；合成器通过 `app_id = "me.whynbnb.whaler"` 关联已安装的 `me.whynbnb.whaler.desktop` 与其 `hicolor` 图标（`me.whynbnb.whaler.png`，16–512 px）。`src/lib.rs` 定义 `APP_ID = "me.whynbnb.whaler"` 与 `APP_NAME = "Whaler"`；`main.rs` 用它们设置 `WindowOptions.app_id` 与 `cx.set_app_identity(APP_ID, APP_NAME)`（Windows AUMID）。`assets/app-icon.png` 为 1024 px 母版，`.ico`、`.icns` 与 `assets/linux/icons/hicolor/` 均由它生成。`assets/linux/me.whynbnb.whaler.metainfo.xml` 提供 AppStream 元数据（已通过 `appstreamcli validate --no-net` 验证）。
- **字体：** `assets.rs` 通过 `include_bytes!` 内嵌 IBM Plex Sans Regular/SemiBold/Italic 与 JetBrains Mono Regular/Bold；`load_fonts(cx)` 在 `main` 中调用一次 `cx.text_system().add_fonts(...)`。中文使用操作系统的 CJK 字体，但根视图通过 `theme::sans_font()` 指定了显式 `FontFallbacks` 无衬线回退链（Noto Sans CJK SC/TC/JP/KR/HK、Noto Sans SC、思源黑体、文泉驿微米黑、PingFang SC、Hiragino Sans GB、Microsoft YaHei、Noto Sans、DejaVu Sans）。该链可避免 cosmic-text 在 Linux 上为中文选择衬线 CJK 字体；不内嵌 CJK 字体。
- **主题：** 提供可运行时切换的两套色板（深色“深海夜色”与浅色“晨雾”）以及跟随系统，见[5.3](#53-主题与设计-token)。

### 5.5 自绘文本输入框（`input.rs`）

Whaler 不使用平台原生文本框。`TextInput` 是 GPUI 实体，实现 `Focusable`、`EntityInputHandler` 与 `Render`；私有 `TextElement` 实现 `Element`，负责文本排版、绘制与命中测试。

已支持的行为：

- 用于输入法组合与选区的 UTF-16 ↔ UTF-8 范围转换（多字节文本已验证）；基于 `unicode-segmentation` 的字素级光标移动。
- 鼠标点击定位光标、拖动选择、Shift 点击扩选；双击按普通点击处理（不支持按词选择）。
- 动作与按键绑定：`Backspace`、`Delete`、`Left`、`Right`、`SelectLeft/Right`、`SelectAll`、`Home`、`End`、`Paste`、`Cut`、`Copy`、`ShowCharacterPalette`、`Submit`（Enter）、`Cancel`（Esc）、`Up`、`Down`。
- 粘贴时换行替换为空格（单行输入框）；剪切/复制/粘贴使用 GPUI 剪贴板接口。
- 发出 `InputEvent::{Change, Submit, Cancel, Up, Down}`。
- 外观样式来自外层容器（`input_box` 设置字体族、字号与颜色）；占位符使用 `theme::faint()`，选区为半透明强调色，光标为强调色且仅在聚焦时绘制。
- `set_value`（需要 `Window`）、`set_value_silent`（不需要 `Window`）与 `set_placeholder` 用于程序化更新内容/占位符（切换语言时会刷新常驻输入框的占位符）。

限制：单行值超出输入框宽度不会水平滚动（排版行会被元素边界裁剪）；`multiline(true)` 会按 `\n` 逐行排版并映射每行光标/选区，Enter 插入换行（Compose YAML 编辑器使用），但没有语法高亮、自动换行控制、超长行水平滚动、撤销/重做或按词移动光标。

按键在 `main.rs` 的 `"WhalerInput"` 上下文中注册，编辑与全局快捷键同时绑定 `cmd-*` 与 `ctrl-*` 变体，使 Linux/Windows（Ctrl）与 macOS（⌘）行为一致。全局绑定（`cmd/ctrl-k`、`cmd/ctrl-r`）不限定上下文；`Esc` 在焦点不在输入框时映射到 `"WhalerRoot"` 上下文的 `CloseOverlay`。

### 5.6 Canvas 图表（`charts.rs`）

- `resource_chart(cpu, mem)` 在填满父容器的 `canvas` 上绘制：4 条水平网格线、CPU 与内存面积填充、两条折线路径以及最新点标记。CPU 按 `max(10, 最大值) * 1.15` 缩放；内存按观测最大值 × 1.12 缩放。路径通过 `PathBuilder::fill/stroke` 构建并用 `window.paint_path` 绘制，实心点使用 `window.paint_quad(quad(...))`。
- `score_ring(score, color)` 绘制 96 段圆环轨道、按比例计算的弧线以及末端刻度圆点。
- `sparkline(values, color)` 目前未被页面使用，保留给后续统计卡。
- Canvas 闭包捕获复制的数据（`Vec<f32>`、`Vec<u64>`），不与渲染线程共享状态。

### 5.7 国际化（`i18n.rs`、`i18n_en.rs`）

- `LanguageMode`（默认 `System`，可选 `Zh`、`En`；serde 小写）持久化在 `AppConfig.language`；`Lang`（`Zh | En`）是解析后的界面语言，保存在进程级 `AtomicU8`。`resolve_language(mode, system)` 为纯函数并有单元测试。`system_language()` 调用 `sys_locale::get_locale()`，locale 以 `zh` 开头时视为中文，其余视为英文。
- **以源字符串为键：** UI 代码通过 `crate::i18n` 调用 `t("简体中文")`（常量字符串）、`tf!("模板 {} 个", count)`（位置 `{}` 格式化：先翻译模板再替换参数）或 `tr(&runtime_string)`（用于内置模板名等持久化/动态字符串）。中文模式下 `t` 原样返回源字符串，英文模式下在 `i18n_en::translate` 中查找。`tf!` 是 crate 根导出的声明宏，用 `format!("{}", arg)` 求值参数并调用 `format_template`；后者只支持位置 `{}` 占位符（格式说明在调用处预先格式化）。
- `i18n_en.rs` 保存按 key 排序的 `static EN: &[(&str, &str)]` 表（840+ 条目），由翻译目录生成并使用二分查找。单元测试断言表有序、非空、每条 `{}` 数量一致，并验证若干已知翻译。视图、弹窗、后端错误、巡检发现、更新消息、引擎命令标签与占位符文本中的所有用户可见字符串都已包装；注释与代码标识符保持英文。
- `Whaler::new` 在创建共享 `search_input` **之前**调用 `i18n::set_language(config.language)`，使占位符使用已保存语言。`set_language_mode` 保存配置、应用语言、更新常驻占位符（搜索框与容器终端）、刷新快照（重建引擎错误前缀与清理标签）、重新运行已有安全巡检并重新扫描已有更新雷达，使预先生成的消息使用新语言。已有活动日志与 Toast 保留记录时的语言。
- 内置模板以规范简体中文保存，渲染时用 `tr(...)` 翻译；自定义模板与配置名称属于用户数据，不翻译。
- i18n/主题/配置测试位于 `i18n.rs`、`i18n_en.rs`、`theme.rs` 与 `backend/config.rs`（语言解析、模板替换、排序表、占位符一致性、主题模式解析、旧配置默认值）。

## 6. 后端数据模型与配置

### 6.1 领域类型（`backend/models.rs`）

| 类型 | 关键字段 | 说明 |
| --- | --- | --- |
| `EngineKind` | `Docker`、`Podman` | 序列化为小写；`binary()`、`display()`、`supports_pods()`、`accent()` |
| `Profile` | `id`、`name`、`kind`、`binary`、`args: Vec<String>`、`enabled` | `exec_args()` 去除首尾空白并丢弃空参数 |
| `RunSpec` | image/name/ports/env/volumes/command/restart/network/working_dir/memory/cpus/privileged/auto_remove/publish_all | `args()` 构建 argv；`preview(&Profile)` 生成带 shell 引号的展示命令 |
| `Preset` | `id`、`name`、`description`、`spec: RunSpec`、`builtin` | 四个内置模板由 `Preset::defaults()` 以规范中文生成；显示时通过 `tr()` 翻译内置名称 |
| `AppConfig` | `profiles`、`active_profile`、`refresh_secs`、`presets`、`theme: ThemeMode`、`language: LanguageMode` | Serde 默认值支持缺字段或较旧文件；`theme`/`language` 默认为 `system` |
| `Port` | `host_ip`、`host_port`、`container_port`、`protocol` | `short()`、`host_binding()`、`public()` |
| `Container` | id、name、image、image_id、command、state、status、health、created/created_ts、ports、labels、networks、mounts、size、pod | `project()` / `service()` 同时读取两种引擎的 Compose 标签；`is_running()`、`is_active()`、`state_label()`、`ports_text()` |
| `ContainerDetail` | id/name/image/image_id、command/entrypoint、created、状态标记、pid/exit/error/时间、health、restart_count、user、working_dir、hostname、env、labels、ports、mounts、networks、`host: HostPolicy`、raw JSON | 由 inspect 生成，见 `inspect_container` |
| `HostPolicy` | 网络/pid/ipc/uts/userns 模式、privileged、readonly_rootfs、auto_remove、memory、nano_cpus、pids_limit、cap_add/drop、security_opt、重启策略/次数、runtime、log_driver、shm_size、publish_all | 巡检与概览使用的子集 |
| `Image` | id、repo、tag、digest、repo_digests、size_bytes、created/_ts、containers | `reference()`、`is_dangling()`、`local_digest()`、`update_key()` |
| `ImageDetail` | id、repo_tags/digests、created、size、os/arch、author、env、cmd/entrypoint、working_dir、exposed_ports、labels、layers、raw | `inspect_image` |
| `Volume` | name、driver、scope、mountpoint、created、labels、options、raw | |
| `Network` | id、name、driver、scope、subnet、gateway、internal、ipv6、created、labels、containers、raw | |
| `Pod`、`PodContainer` | id、name、status、created、infra_id、containers、networks、labels、raw | 仅 Podman |
| `EngineInfo` | connected、kind、版本、os、arch、cpus、mem_total、kernel、host、driver、cgroup、root_dir、runtime、log_driver、network_backend、rootless、计数、error、warnings | |
| `ContainerStats` | id、name、cpu_percent、mem_usage/limit/percent、网络/块 I/O、pids | |
| `DiskUsageRow` | kind、label、total_count、active、size/reclaimable 字节数与文本 | |
| `EventItem` | time、nanos、type、action、actor_id、name、image、attributes | Docker/Podman 归一化 |
| `Snapshot` | info、containers、images、volumes、networks、pods、stats、disk、errors | 辅助方法 `container(id)`、`stats_for(id)` 按完整 id、前缀或名称匹配 |

辅助函数包括 `short_id`（去掉 `sha256:` 后取 12 位）、`parse_human_size`、`parse_pair`、`format_bytes`、`parse_timestamp`、`parse_epoch_value`、`humanize_epoch`、`relative_from_epoch` 与 `shell_quote`。

**大小解析细节：** `parse_human_size` 同时接受十进制单位（`kB/MB/GB/TB`）与二进制单位（`KiB/MiB/GiB/TiB`），会去掉类似 ` (42%)` 的后缀，并把 `N/A`/`-` 视为 0。`format_bytes` 始终使用十进制单位格式化。因此从 Docker 的二进制 `KiB` 输出解析后再由 Whaler 格式化，会出现十进制标签；体积只用于展示，不用于精确核算。

**相对时间：** 不足 1 分钟显示“刚刚”；不足 1 小时显示分钟；不足 24 小时显示小时；其余显示天数。这些标签与状态标签在调用/渲染时通过 `t()` 解析，因此会跟随当前语言。

### 6.2 配置生命周期（`backend/config.rs`）

- `config_dir()` = `dirs::config_dir()/whaler`（回退 `.whaler`）；`config_path()` = `config_dir()/config.json`。
- `load_config()` 读取并反序列化 JSON。解析失败时打印警告，将原始内容复制到 `config.invalid.json`，并返回 `AppConfig::default()`。
- 每次加载都会运行 `sanitize()`：配置列表为空 → 默认配置；`binary` 为空 → 引擎默认值；当前 id 不存在 → 第一个已启用配置或第一个配置；刷新间隔不是 `0` 或 `2..=120` → 重置为 5。缺少 `theme`/`language` 时由 serde 默认值补为 `system`；写入未知枚举值会像其他非法 JSON 一样解析失败。
- 主题与语言变更会由 `set_theme_mode`/`set_language_mode` 立即调用 `save_config`。
- `save_config()` 创建目录、格式化 JSON 并写文件；失败由调用处以 Toast 文本呈现。
- `new_profile()` 使用 `shell_words::split` 解析全局参数（失败则按空白切分）；id 为 `<kind>-<Unix 毫秒>`。
- `new_preset()` 创建 id 为 `tpl-<Unix 毫秒>`、`builtin: false` 的用户模板。

全新启动后的默认值：

```
profiles        docker-local（"Local Docker"，docker，[]，true）、
                podman-local（"Local Podman"，podman，[]，true）
active_profile  docker-local
refresh_secs    5
theme           system
language        system
presets         tpl-nginx、tpl-postgres、tpl-redis、tpl-uptime-kuma
```

## 7. 引擎 CLI 命令矩阵

`backend/engine.rs` 负责全部引擎命令。`base_command(profile)` 用 `Command::new(binary)` 并附加全局参数；Windows 上额外设置 `CREATE_NO_WINDOW`。`run_raw(profile, &args)` 以 stdin 为空捕获 stdout/stderr，成功返回去除尾部空白的 stdout，失败返回错误字符串（优先 stderr，其次 stdout，最后带退出码的通用消息）。`run_owned` 包装拥有所有权的参数向量。

### 7.1 按操作列出的命令

| 操作 | Docker | Podman | 解析 / 说明 |
| --- | --- | --- | --- |
| 引擎信息 | `info --format '{{json .}}'` | `info --format json` | 映射为 `EngineInfo`（见用户指南 4.5） |
| 列出容器 | `ps -a --no-trunc --size --format '{{json .}}'` | `ps -a --no-trunc --size --format json` | Docker 每行一个 JSON 对象；Podman 为 JSON 数组。Podman 跳过 `IsInfra` 条目。 |
| Inspect 容器 | `inspect <id>` | `inspect <id>` | 解析第一个 JSON 元素；原始 JSON 格式化保存。 |
| 资源统计 | `stats --no-stream --no-trunc --format '{{json .}}'` | `stats --no-stream --no-trunc --format json` | 仅当至少一个容器运行时调用。CPU/内存/IO 百分比与数值对会被解析为数字。 |
| 磁盘占用 | `system df --format '{{json .}}'` | `system df --format json` | 缺失的构建缓存行补 0。 |
| 镜像列表 | `images --digests --format '{{json .}}'` | `images --digests --format json` | Podman 的 `Digest` 必要时从 `RepoDigests` 归一化。 |
| Inspect 镜像 | `image inspect <id>` | `image inspect <id>` | 取第一个元素；原始 JSON 格式化。 |
| 拉取镜像 | `pull <ref>` | `pull <ref>` | 输出汇总为 Toast 的最后几行。 |
| 删除镜像 | `rmi [-f] <target>` | `rmi [-f] <target>` | 界面固定 `force = false`。 |
| 标记镜像 | `tag <source> <target>` | `tag <source> <target>` | |
| 数据卷列表 | `volume ls --format '{{json .}}'` + `volume inspect <每批 80 个>` | `volume ls --format json` | Docker：先取行，再批量 inspect 补充标签/选项/创建时间/原始 JSON。Podman：数组字段 + 原始条目 JSON。 |
| 创建数据卷 | `volume create --driver <d> [--label …] <name>` | 相同 | 标签按逗号/换行拆分。 |
| 删除数据卷 | `volume rm [-f] <name>` | 相同 | 界面固定 force=false。 |
| 网络列表 | `network ls --format '{{json .}}'` + `network inspect <每批 80 个>` | `network ls --format json` | Docker inspect 补充子网/网关/创建时间/容器/原始 JSON。Podman 解析小写字段与 `subnets[]`，作用域固定为 `local`。 |
| 创建网络 | `network create --driver <d> [--subnet] [--gateway] [--internal] <name>` | 相同 | |
| 删除网络 | `network rm <name>` | 相同 | |
| Pods | — | `pod ls --format json` | Docker 直接返回空列表，不调用 CLI（由 `supports_pods()` 保护）。 |
| 创建 Pod | 客户端直接拒绝 | `pod create --name <n> [--share <s>] [--publish …]` | |
| Pod 操作 | 客户端直接拒绝 | `pod start\|stop\|restart <id>` | 界面提供启动/停止/重启。 |
| 删除 Pod | 客户端直接拒绝 | `pod rm -f <id>` | 界面固定 force=true。 |
| 容器操作 | `start\|stop\|restart\|pause\|unpause\|kill <id>` | 相同 | 界面使用启动/停止/重启；批量辅助函数复用。 |
| 删除容器 | `rm [-f] <id>` | 相同 | 单个与批量界面均使用 force=true。 |
| 重命名容器 | `rename <id> <new>` | 相同 | |
| 运行容器 | `run -d [flags] <image> [cmd…]` | 相同 | 参数顺序见 `RunSpec::args()`。 |
| 日志 | `logs --tail N <id>` / `logs --tail N --follow <id>` | 相同 | 静态与跟随日志都会去除 ANSI。 |
| 执行命令 | `exec <id> /bin/sh -c <cmd>` | 相同 | 非交互式。 |
| 事件流 | `events --format '{{json .}}' --since <epoch>` | `events --stream --format json --since <epoch>` | LineStream；由 `parse_event_line(kind, line)` 归一化。 |
| 历史事件 | `events --since <start> --until <now> --format '{{json .}}'` | `events --stream=false --since <start> --until <now> --format json` | 用于 120 分钟预填；最新在前排序。 |
| 清理 | `container prune -f`、`image prune -f`、`image prune -a -f`、`volume prune -f`、`network prune -f`、`builder prune -f` | 相同 | `PruneKind::args()`。 |

### 7.2 容器列表归一化

Docker 行（`parse_docker_container`）：

- `Names` 为逗号分隔字符串，只取第一个名称。
- `State` 转为小写（`running`、`exited`、`created`、`paused`、`restarting`、`dead`、`removing`）。
- `CreatedAt` 支持 `%Y-%m-%d %H:%M:%S %z %Z`、`%Y-%m-%d %H:%M:%S %z` 与 RFC 3339 等格式；解析失败时展示回退为 `RunningFor`。
- `Ports` 字符串（如 `0.0.0.0:8080->80/tcp, [::]:8080->80/tcp, 80/tcp`）解析为 `Port` 并去重，同时保留已发布与仅暴露条目。
- `Labels` 按逗号拆分为 `k=v` 对（值内含逗号时会在逗号处截断；Compose 项目/服务键通常不受影响）。
- `HealthStatus` 为 `none` 或空时丢弃。
- `Networks` 按逗号拆分；`Mounts` 保留为字符串列表。

Podman 行（`parse_podman_container`）：

- `Names` 为数组；`Command` 可以是数组或字符串。
- `Created` 为 epoch（旧版本可能是 ISO 字符串），通过 `parse_epoch_value` 解析；`CreatedAt` 非纯数字时用作展示字符串。
- `Ports` 通常为 `{host_ip, host_port, container_port, protocol, range}` 数组，也兼容 Docker API 风格的对象映射；端口范围会被展开。
- `Size` 优先使用 `rwSize`，否则使用 `rootFsSize`。
- `Labels`/`Networks`/`Mounts` 可能是对象、数组或字符串，全部归一化。
- `IsInfra` 为真的 infra 容器不会进入容器列表。

排序（`sort_containers`）：状态优先级 `running(0), restarting(1), paused(2), created(3), exited(4), dead(5), other(6)`，然后创建时间倒序，最后名称。

### 7.3 容器 inspect 归一化

`inspect_container(profile, id, baseline_ports)` 执行 `inspect <id>`，解析第一个元素并带防御性回退地填充字段：

- `Config.Env` 数组 → 按第一个 `=` 拆分为 `(key, value)` 对。
- `Config.Labels` 对象 → 排序后的键值对。
- `Mounts[]` → `MountInfo { kind, name, source, destination, mode, rw }`。
- 网络：优先读取 `NetworkSettings.Networks` 映射；否则用 `HostConfig.NetworkMode` 生成单个附件（Podman 的 `pasta` 模式即如此），IP/网关/MAC 取自顶层 `IPAddress`/`Gateway`/`MacAddress`。
- 端口：`HostConfig.PortBindings` 提供已发布绑定；若没有，则 `Config.ExposedPorts` 成为“仅暴露”条目。随后 `merge_baseline_ports` 合并列表快照：已发布的基线映射会替换同容器端口/协议的“仅暴露”条目（缺失时追加），仅暴露的基线条目只在该容器端口没有任何映射时加入；完全重复的条目会跳过。这样在 inspect 省略绑定时，Podman 的已发布端口仍能在详情与巡检中正确显示。
- `HostConfig` 的值复制进 `HostPolicy`，缺失/null 字段使用默认值；重启策略来自 `RestartPolicy.Name`/`MaximumRetryCount`。
- 空的 `Config.User` 显示为 `root (默认)`。
- 以 `0001-01-01` 开头或为空的时间变为 `—`；其他时间解析为本地 `YYYY-MM-DD HH:MM:SS`。
- 原始 JSON 由 inspect 响应格式化得到（单元素数组会被解包）。

### 7.4 镜像、数据卷与网络解析说明

- **镜像：** Docker 列表直接给出 12 位 id 与 `Digest`；Podman 的 id 为完整 64 位十六进制，`Digest` 可能是镜像 id，因此会从 `RepoDigests` 中寻找 `sha256:` 摘要。悬空镜像的 repo/tag 为 `<none>` 或空。镜像列表排序为悬空最后，再按 repo、tag 排序。
- **数据卷：** Podman 列表条目本身已足够详细（`CreatedAt` 会解析并人性化显示）。Docker 列表通过分批 `volume inspect` 补充；原始 JSON 来自 inspect 对象；批量 inspect 失败时仍可显示简要行。
- **网络：** Docker 列表通过分批 `network inspect` 补充；多个子网以 `, ` 连接，只保留第一个网关，已连接容器名来自 `Containers` 映射。Podman 读取小写 JSON 字段（`name`、`id`、`driver`、`created`、`subnets`、`internal`、`ipv6_enabled`，可选 `containers`/`labels`）。
- **Pods：** `pod ls --format json` 给出 id、名称、状态、创建时间、infra id、容器列表（id、名称、状态）、网络（字符串或对象）与标签；原始 JSON 为格式化后的列表条目。

### 7.5 引擎信息映射

- Docker：`ServerVersion`、`OSType` + `OperatingSystem`、`Architecture`、`NCPU`、`MemTotal`、`KernelVersion`、`Name`、`Driver`、`CgroupVersion`/`CgroupDriver`、`DockerRootDir`、`DefaultRuntime`、`LoggingDriver`、网络插件（优先非内置名称，否则取前三个）、`SecurityOptions` 判断 rootless、数量统计与 warnings。`ApiVersion` 留空。
- Podman：`version.Version`/`APIVersion`，系统取自 `version.Os` 与发行版，`host.arch` 归一化，`host.cpus`、`host.memTotal`、`host.kernel`、`host.hostname`、`host.security.rootless`、`store.graphDriverName`/`graphRoot`、cgroup 版本与管理器、`host.ociRuntime.name`、`host.logDriver`、`host.networkBackend`、`store.containerStore`/`imageStore` 数量。
- 错误会被截断到最多 420 字符（`clean_engine_error`）。

### 7.6 快照获取

`fetch_snapshot(profile)` 为顺序、防御式流程：

1. `engine_info`；若未连接，记录错误并立即返回（所有列表为空）。
2. 容器、镜像、数据卷、网络——每项失败只把首行错误写入 `snapshot.errors`，不会中断其余项。
3. 仅 Podman 获取 Pods。
4. 仅当存在 `state == "running"` 的容器时获取统计。
5. 获取磁盘占用。

工作台目前不会把 `snapshot.errors` 作为横幅展示；部分失败表现为对应区域为空。主要的“引擎不可达”路径由离线卡片处理。

### 7.7 流（`backend/stream.rs`）

`LineStream::spawn(profile, args)`：

- 启动 CLI，stdout/stderr 使用管道，stdin 为空。
- 每个管道一个读取线程；每行推入共享 `Vec<String>`，上限 `MAX_LINES = 4000`（达到上限时丢弃最旧的一半）。
- `snapshot()` 克隆当前行；消费方维护自己的游标。
- `is_running()` 调用 `try_wait()`；`stop()` 杀死并回收子进程。
- `Drop` 会停止子进程，防止 `Whaler` 被丢弃或替换时泄漏进程。

日志行由 `clean_log_line` 清理（去除 ANSI 转义与尾部 `\r`）。引擎写入 stderr 的错误也会进入同一个缓冲区（对日志而言，如果进程报告错误，错误文本会出现在日志视图中）。

## 8. 异步工作流

### 8.1 启动流程

`main.rs` 创建窗口与 whaler 实体后调用 `whaler.update(cx, |w, cx| w.boot(cx))`：

1. `refresh_all(cx)`：递增 generation、标记 loading、在后台执行器安排快照任务。
2. `start_events(true, cx)`：停止已有流、清空事件、自“当前时刻”建立跟随流，并在后台执行 `recent_events(profile, 120)` 预填（受 `epoch` 保护）。
3. `start_ticker(cx)`：启动 300 ms 循环。

### 8.2 刷新

```
refresh_all(cx)
  profile = 当前配置                            （缺失 → 错误 Toast）
  generation += 1; refreshing = true; loading = !initial_loaded
  next_auto_refresh = now + max(secs, 2)（手动模式为 +30s）
  cx.spawn:
     snap = background_spawn(fetch_snapshot(profile))
     this.update:
        if this.generation == 捕获值 {
            apply_snapshot(snap, cx)
        }
```

`apply_snapshot`：

1. 设置 `refreshing=false`、`loading=false`、`initial_loaded=true`、`last_updated=now`，替换 `snapshot`。
2. 若本次刷新实现“离线 → 已连接”跃迁且没有事件流/事件，调用 `start_events(true)`。
3. 根据仍存在的 id 裁剪 `selected_containers`。
4. 将 CPU% 总和（统计之和，并归一化以清除 `-0.0`）与内存总和追加到历史，裁剪到 48 条。
5. 若已连接、存在容器焦点，且快照中仍能找到对应 id/名称，则触发 `reload_focus_detail`。
6. `cx.notify()`。

`refresh_now` 调用 `refresh_all`，如果日志标签处于静态快照状态（非跟随）还会重新加载。

### 8.3 通用任务路径

```
run_task(title, cx, op: FnOnce(&Profile) -> Result<String, String>)
  pending_tasks += 1
  cx.spawn:
    result = background_spawn(op(&profile))
    this.update: finish_task(title, result, cx)
```

`finish_task` 递减 `pending_tasks`、写入活动条目、显示 Toast（成功或错误，错误取首行并省略过长内容），然后调用 `refresh_all`。部分失败的结果（例如批量删除中部分失败）以 `Err("成功 N 个，失败 M 个：…")` 返回，会作为错误 Toast 展示，但仍触发刷新。

使用 `run_task` 的任务：拉取镜像（弹窗）、创建数据卷/网络/Pod、重命名容器、标记镜像、单个与批量删除容器、删除镜像/数据卷/网络/Pod、停止全部、执行清理。需要后续导航或特殊处理的操作使用自定义任务。

### 8.4 运行容器

`start_run(spec)`（自定义任务）：

1. `pending_tasks += 1`，将下次自动刷新推迟到 8 秒后，通知界面。
2. 后台：`engine::run_container(profile, spec)` → `run -d …`，返回容器 id（去除空白后的 stdout）。
3. 前台 `finish_run`：
   - 成功：写入活动与 Toast，切换到容器页，清空选择/筛选/搜索，`open_container(id, Overview)`（启动详情 inspect 并创建终端输入框），随后 `refresh_all`。
   - 失败：写入活动与错误 Toast，不导航。

界面不会流式展示 `docker run` 的镜像拉取进度；较慢的镜像拉取期间任务计数保持有效。

### 8.5 更新拉取

- `pull_single_update(image)`：仅在成功后移除该镜像的映射条目，写入活动/Toast 并刷新。
- `pull_all_updates(refs)`：开始前清空整个映射，顺序拉取，生成合并的成功/部分失败结果，再走 `finish_task`。
- `recheck_single_update(image)`：对单个镜像运行 `check_image_update`，在 epoch 保护下插入/替换映射条目，若此前未设置则记录 `last_scan`。

### 8.6 焦点、日志、终端与 inspect

- `open_container(id, tab)`：停止已有日志流；创建终端 `TextInput` 并订阅其 `Submit`（→ `exec_terminal`）；构建 `ContainerFocus`；将页面设为容器并清空 query；启动 `reload_focus_detail`；若请求非概览标签则切换。
- `reload_focus_detail`：以快照中的基线端口为参数，对 `focus.id` 执行 `inspect_container`；只有 `focus.id` 未变化时才应用结果。仅当尚无详情时显示加载状态，因此自动刷新带来的重载是静默的。
- `switch_focus_tab`：
  - 离开日志时停止流、重置跟随与游标；
  - 进入日志时总是调用 `load_focus_logs` 获取新的静态快照；
  - 进入终端时将 `pending_focus` 设为终端输入框。
- `load_focus_logs`：停止任何流、标记加载中、执行 `container_logs(profile, id, 500)`；用结果加尾随换行替换 `logs`，失败则记录 `log_error`。
- `toggle_log_follow`：若正在跟随 → `load_focus_logs`；否则停止旧流，为 `logs --tail 500 --follow <id>` 启动 `LineStream`，清空日志与游标并设置 `follow=true`。启动失败会记录错误并弹出 Toast。
- `on_tick` 的日志处理：消费新行、追加清理后的行；缓冲超过 260,000 字符时从开头裁剪到下一个换行处（约剩 200,000 字符）；滚动到底部；若子进程已退出则关闭跟随。
- `exec_terminal`：忽略空命令以及 `terminal_running` 期间的提交；追加 `Command` 条目，静默清空输入并滚动，然后执行 `exec_in_container`。输出为空时追加“（命令执行成功，无输出）”；错误作为 `Error` 追加。条目超过 240 条后裁剪到最新 200 条。

### 8.7 事件生命周期

- `stop_events` 取出流并停止，清空 `events_following` 与 `event_seen`。
- `attach_event_stream(profile)` 自当前时刻启动跟随进程。
- `start_events(prefill, cx)` 停止并清空事件；若引擎不是已知离线则建立事件流；可选地在后台拉取 120 分钟历史。预填事件追加后按最新在前排序、按 `(time, timeNano, actorId, action)` 去重（排序后仅去除相邻重复项），并截断到 500 条。
- `toggle_events_follow`：正在跟随时 → 停止（保留事件）；否则 → `start_events(true)`（重启并替换列表）。
- 实时事件在 `on_tick` 中通过 `parse_event_line(kind, line)` 解析，插入到下标 0，最多 500 条。子进程退出时丢弃流并关闭跟随。
- 由于工作台卡片会显示暂停状态，在事件流页之外也能看到暂停效果。

### 8.8 其他异步流程

- 镜像抽屉：通过 `inspect_image` 执行 `image inspect`；只有抽屉仍展示同一镜像 id 时才应用结果。
- 安全巡检：见[第 10 节](#10-安全巡检引擎)。
- 更新扫描：`scan_updates` 在后台运行 `registry::check_updates(images)`；结果在 epoch 保护下按键映射；Toast 汇总数量。
- 重连后事件：`apply_snapshot` 仅在之前快照为离线、当前没有事件流且事件列表为空时启动事件流。

## 9. Registry 更新雷达设计

详细协议行为见[安全巡检与更新雷达](security-and-updates.md#第二部分--镜像更新雷达)。架构摘要：

- `registry.rs` 中的纯函数：`parse_image_ref`、`fetch_remote_digest`、`check_image_update`、`check_updates`，以及百分号编码、Bearer 质询解析、令牌获取与错误缩短等辅助函数。
- 不在检查之间共享 HTTP agent：`make_agent()` 为每个镜像配置 7 秒全局超时并把 HTTP 状态码视为数据，从而隔离慢仓库与令牌流程。
- `check_updates` 使用 `std::thread::scope`、`AtomicUsize` 索引与 `Mutex<Vec<Option<UpdateResult>>>`，在最多 6 个工作线程下保持输入顺序。
- 界面以 `image.id|reference` 为键保存结果；不保存原始令牌或 HTTP 响应，扫描之间及重启后均不缓存。
- 网络 I/O 是阻塞式的，只在后台任务（`scan_updates`、`recheck_single_update`）中执行；镜像被克隆进后台闭包，因此快照可独立变化。

## 10. 安全巡检引擎

`backend/audit.rs` 只包含纯数据转换：

```
audit_containers(&[ContainerDetail]) -> AuditReport {
    score, grade, grade_label(), grade_color(), containers: Vec<ContainerAudit>,
    findings: Vec<Finding>, high, medium, low, scanned_at
}
```

- 每个容器独立评估为 `Vec<Finding>`；扣分求和后从 100 中扣除并下限截断到 0。
- `Finding` 携带严重级别、类别、标题、详情、建议与扣分，并克隆 `container_id`/`container_name`，使报告自包含，不依赖实时快照。
- 容器按得分升序排列；发现按严重级别、扣分降序、容器名排序；全局列表是每容器发现合并排序后的副本。
- 综合得分为容器得分的四舍五入平均值（零容器时为 100）。等级 A–E 阈值见功能指南。
- 过期检测由界面完成：将报告中的容器 id/数量与当前快照比较。报告不保存配置哈希。
- 单元测试覆盖：干净容器（100 分/A 级）、刻意构造的危险容器（多条高危、得分 < 30、凭据不泄漏到详情字符串）、敏感路径边界行为。
- 巡检发现以当前界面语言生成（标题/详情/建议都经过 `t`/`tf!`）；切换语言时会重新运行已有巡检报告，使保存的文本匹配新语言。

## 11. 扩展配方

### 11.1 新增页面

1. 在 `app.rs` 的 `Page` 中增加变体，实现 `title`、`subtitle`、`icon`、`nav_id`（文本用 `t(...)` 翻译），并加入 `Page::PRIMARY_NAV` 或 `INSIGHT_NAV`。
2. 如有需要，在 `views/chrome.rs::render_sidebar` 添加侧边栏徽章逻辑。
3. 如有需要，在 `chrome.rs::topbar_actions` 中添加顶栏操作（增加 `Page::…` 分支）。
4. 新建 `views/<page>.rs`，实现 `impl Whaler { pub(crate) fn render_<page>(&self, cx: &mut Context<Self>) -> AnyElement }`，在 `views/mod.rs` 注册模块并在 `render_page` 中增加分发分支。
5. 在 `palette_items` 中加入页面条目（进入导航切片后会自动出现），并在 `palette_execute` 中为其 `nav_id` 添加匹配分支。
6. 如需要共享页面搜索，使用 `self.render_search_box(cx)` 并基于 `self.query` 过滤；`navigate` 已处理清空逻辑。
7. 为后端辅助逻辑补充测试，并同步更新中英双语用户指南。

### 11.2 新增顶栏按钮或命令面板命令

- **按钮：** 在 `topbar_actions` 中添加带唯一 id 的 `btn_primary(...)`/`btn_secondary(...)`，并绑定 `on_click(cx.listener(|this, _, _, cx| this.some_method(cx)))`。
- **命令面板：** 在 `palette_items` 中添加 `PaletteItem { id, title, subtitle, icon, category }`（所有可见文案用 `t(...)` 包装），并在 `palette_execute` 中匹配相同 id。使用 `nav:<page>` 或 `act:<name>` 命名。空查询只显示前 8 条，因此请把最常用的命令排在前面。

### 11.3 新增弹窗

1. 定义 `#[derive(Clone)] struct XModal { … Entity<TextInput> 字段 }` 以及枚举变体 `Modal::X(XModal)`。
2. 添加 `open_x_modal` 辅助：调用 `begin_modal()`、用 `make_input` 创建输入框、设置 `self.modal`、调用 `track_modal_inputs`、设置 `pending_focus` 并通知。
3. 在 `submit_modal` 中增加分支：读取输入、校验、调用 `close_modal`，再启动 `run_task`（需要后续行为时使用自定义任务）。
4. 在 `views/overlays.rs` 中实现 `render_x_modal` 并在 `render_modal` 中匹配。使用 `modal_shell` 提供图标、标题、副标题、主体与底栏（标准取消/确认可用 `modal_footer`）。
5. 破坏性操作应增加 `ConfirmAction` 变体并在 `execute_confirm` 中处理。

### 11.4 新增引擎操作 / 任务

- 在 `backend/engine.rs` 中添加函数，构建拥有所有权的参数向量并调用 `run_owned`，返回 `Result<String, String>`。
- 在 `actions.rs` 中调用 `self.run_task(title, cx, move |profile| engine::op(profile, …))`。界面按钮与元素使用唯一 id。
- 需要导航、后续处理或进度的操作：编写自定义 `cx.spawn` 任务，手动增减 `pending_tasks`，若与配置相关则用 `epoch` 保护，最后调用 `refresh_all`。
- 若操作会影响当前打开的容器，请适当关闭或重新加载焦点（参考 `execute_confirm` 中的 `RemoveContainer`）。

### 11.5 新增或调整 Docker/Podman 命令

- 在 `engine.rs` 中定位对应操作；输出格式不同时保留 Docker 与 Podman 分支。优先使用 JSON 输出，仅在 Docker 必要时使用 Go 模板。
- 复用/扩展解析辅助函数（`vstr`、`vstr_any`、`vi64`、`vu64`、`vbool`、`parse_json_stream`），并用真实样例行添加单元测试。
- 若用户可见行为变化，同步更新本文档的命令矩阵与用户指南。

### 11.6 新增巡检规则

1. 在 `audit_containers` 中现有规则之后添加检查，使用 `push(severity, category, title, detail, recommendation, penalty)` 闭包，扣分选择与评分表保持一致。
2. 标题与详情中绝不能包含凭据值。
3. 在 `audit.rs` 中补充/更新单元测试，并更新[安全巡检与更新雷达](security-and-updates.md)的规则表及英文版本。
4. 若规则需要 `ContainerDetail`/`HostPolicy` 尚未解析的数据，请在 `parse_container_detail` 中做防御式扩展，并为缺失字段保留默认值。

### 11.7 新增图标

1. 将 SVG 放入 `assets/icons/<name>.svg`。Lucide 风格的黑色描边轮廓（`stroke="#000000"`/`fill="none"`）或任意纯黑剪影均可（会作为 alpha 蒙版着色）。鲸鱼标志表明彩色 SVG 也会被渲染为剪影。（全彩应用图标单独处理：替换 `assets/app-icon*.png` 并重新生成 `.ico`、`.icns` 与 hicolor 各尺寸。）
2. 重新构建，`build.rs` 会重新生成内嵌匹配代码。
3. 使用 `icon("name").size(px(…)).text_color(color)`；注意 GPUI 不会把父级文字颜色继承给 SVG。

### 11.8 新增字体

1. 将字体文件放入 `assets/fonts/`（注意许可证）。
2. 在 `assets.rs` 中增加 `include_bytes!` 常量，并加入 `load_fonts` 的 `fonts` 向量。
3. 在 `theme.rs` 或具体组件中引用该字体的 family 名称。

### 11.9 支持新的仓库类型

`parse_image_ref` 与 `fetch_remote_digest` 已覆盖标准 Registry v2 / OCI Distribution 端点及 Bearer/Basic 认证，存在凭据时会复用 Docker/Podman 认证文件中的直接 `auths` 条目。对于非标准仓库，请扩展 `parse_image_ref`（主机/端口判定、协议规则）以及 `fetch_remote_digest_with` / `obtain_token` 的质询处理，并补充引用解析与认证文件解析单元测试；网络可用时再添加默认忽略的真实查询测试。

### 11.10 新增或修改界面文案（i18n）

1. 所有用户可见的简体中文文案都用 `t("…")`（静态）或 `tf!("… {} …", arg)`（位置参数）包装；持久化/运行时字符串在渲染时使用 `tr(...)`。除 `Preset::defaults()` 的规范数据和测试夹具外，UI/后端消息中不要留下裸中文。
2. 在 `src/i18n_en.rs` 中添加简体中文源字符串及英文翻译（表必须按 key 排序，单元测试会强制检查），`{}` 占位符数量与顺序保持一致。
3. 当一个英文词无法适配多个语境时（如字段标签与页面标题），使用不同的中文源字符串进行区分。
4. `tf!` 模板中不要使用格式说明或命名占位符——在调用处预先格式化（如 `format!("{:.1}", x)`）。
5. 如果文本会提前生成并保存在状态中，需要考虑切换语言后的处理（参考 `set_language_mode` 的刷新/重跑）或在渲染时使用 `tr(...)`。

### 11.11 新增或修改主题颜色

1. 在 `theme.rs` 的 `DARK` 与 `LIGHT` 两个 `Palette` 结构体中同时添加字段，并暴露语义访问函数。
2. 将调用处所有硬编码 `rgb(...)`/`rgba(...)` 替换为访问函数；`theme.rs` 之外不应出现颜色字面量。
3. 在两套主题下检查对比度（浅色主题需要更深的强调色/文字），并运行 `cargo test --lib`（包含主题模式解析测试）。

## 12. 取舍与后续演进

- **CLI 优先 vs. Engine API：** CLI 调用可在不同 Docker/Podman 版本间保持一致，并继承引擎的上下文与凭据配置；代价是每次调用启动进程、`stats --no-stream` 通常需要一秒以上、文本解析存在细节差异，且无法流式获取统计/拉取进度。未来可在相同领域类型之后增加 HTTP API 或事件驱动的统计后端。
- **单一根实体：** 所有状态集中在 `Whaler` 中，数据流直观且无需层层传递属性，但 `app.rs`、`actions.rs` 与视图文件较大。进一步增长时适合按领域拆分控制器，或让每个页面成为更小的 GPUI 实体。
- **定时循环轮询流：** 简单稳健，日志/事件延迟最高约 300 ms。改由通道驱动的前台任务可降低延迟，但取消逻辑会更复杂。
- **全局色板与源字符串翻译表：** 主题颜色是基于进程级 `AtomicU8` 的函数，翻译是 `t()`/`tf!` 对静态排序表的查找（键为简体中文源字符串）。调用点简洁且无需管理 key，但假设渲染是单线程的，要求每个新的用户可见字符串都被包装并加入表中，也无法表达复数规则或同一源字符串的语境变体（必要时使用不同的中文源字符串区分）。活动日志/Toast 等提前生成的内存字符串不会在切换语言时被回溯翻译。
- **多数派生数据仅存内存：** 巡检报告、更新结果、事件保持临时性；活动日志已持久化到 `activity.json`（最多 150 条），其余若持久化则需要设计 schema、版本与隐私策略。
- **阻塞式 HTTP + 小型线程池：** 更新扫描优先简单可靠，尚未实现缓存、条件请求、分页或私有仓库认证，这些是自然的下一步。
- **测试组合：** 纯逻辑有单元测试，真实引擎冒烟测试为可选项；v0.1.0 的 UI 交互为人工验证，清单见[开发指南](development.md#5-手动验收清单)。

# Whaler · Container Cockpit

> 使用 Rust + [GPUI](https://gpui.rs) 构建的跨平台 Docker / Podman 双引擎桌面容器管理软件。
> 一个窗口同时管理本地与远程的 Docker、Podman，内置 Compose 应用栈、Podman Pod、安全巡检、镜像更新雷达、资源清理中心与命令面板。

![工作台](docs/screenshots/dashboard.png)

## 功能总览

### 双引擎与多连接
- **Docker + Podman 同时支持**：通过官方 CLI 调用，自动适配两套引擎在容器、镜像、数据卷、网络、事件与统计输出格式上的差异。
- **多连接管理**：本地 Docker / Podman、远程 Context（`--context` / `--host` / `--remote --url`）、自定义二进制路径均可保存为连接，侧边栏一键切换并自动持久化。
- 离线时可读的错误卡片、重试与快速切换其他引擎；切换引擎后自动隔离状态并重新建立事件流。

### 工作台
- 引擎健康状态与版本、操作系统、CPU / 内存、存储驱动、Cgroup、运行时、日志驱动、Rootless 等概览。
- 容器 / 镜像 / 数据卷 / 网络指标卡，一键跳转对应模块。
- **实时资源趋势**：CPU 与内存历史曲线（GPU Canvas 自绘，最多保留最近 48 次采样）。
- 快速启动模板、最近事件与容器概览，可直接进入容器详情。

### 容器
- 搜索、状态筛选（全部 / 运行中 / 已停止 / 需关注）、多选批量启动 / 停止 / 重启 / 删除。
- 每行显示状态、镜像、端口、实时 CPU / 内存、项目标签与相对创建时间。
- **容器详情**：概览（资源统计、基本信息、端口、挂载、网络、环境变量、标签）、**日志**（支持 `--follow` 实时跟随、复制、刷新）、**终端**（容器内 `/bin/sh -c` 非交互命令控制台 + 快捷命令 + 一键复制交互式 `exec` 命令）、**配置**（完整 Inspect JSON，可滚动 / 复制 / 刷新）。
- 生命周期操作、重命名、复制 ID、删除确认；环境变量中的敏感字段在界面中自动脱敏。

### 运行容器与启动模板
- 完整的运行表单：镜像、名称、端口、环境变量、数据卷、启动命令、网络、工作目录、内存 / CPU 限制、重启策略、特权模式、退出后自动删除、发布所有端口，并实时生成等价 CLI 命令预览与一键复制。
- **启动模板（Runbook）**：内置 Nginx、PostgreSQL、Redis、Uptime Kuma 模板；可在运行容器时勾选“保存为启动模板”，模板随配置持久化并在工作台 / 设置中管理。

### 镜像
- 镜像列表、搜索、按“可更新 / 悬空镜像”筛选，展示仓库、标签、镜像 ID、体积、摘要、使用容器数与相对创建时间。
- 拉取镜像（带常用镜像快捷选项）、基于镜像运行容器、标记新标签、删除、**镜像详情抽屉**（配置、环境变量、标签、摘要、原始 Inspect JSON）。

### 镜像更新雷达（差异化）
- 通过标准 Registry v2 API 并发比较本地摘要与远程 manifest 摘要，支持 Docker Hub、GHCR、Quay 及其他标准仓库，自动完成匿名 Bearer 认证。
- 结果分类：可更新 / 已是最新 / 仅本地 / 检查失败；展示本地与远程摘要短码及失败原因（超时、DNS、限流、未授权等）。
- 支持单镜像重试、单镜像拉取更新、批量拉取全部更新，并提示“更新后需重新创建容器才会生效”。

### 应用栈（Compose）
- 自动按 `com.docker.compose.project` / `io.podman.compose.project` 标签聚合 Compose 项目，展示工作目录与 Compose 配置文件标签。
- 项目级启动全部 / 停止全部 / 重启全部、运行进度条、服务级状态 / 端口 / CPU / 内存，点击服务直达容器详情。

### Pods（Podman 专属）
- Podman 连接下展示 Pod 列表、状态、Infra 容器、包含容器与网络，支持创建 / 启动 / 停止 / 重启 / 删除与原始 JSON 抽屉。
- Docker 连接下展示 Podman 能力说明，并可一键切换到已有 Podman 连接或添加新连接。

### 数据卷与网络
- 数据卷：卡片网格、搜索、新建（名称 / 驱动 / 标签）、Inspect 抽屉、复制挂载点、删除确认。
- 网络：卡片网格展示驱动、作用域、子网、网关、已连接容器、内部网络 / IPv6 标记；支持新建（bridge / overlay / macvlan、子网、网关、internal）、Inspect 抽屉、删除；内置网络禁止误删。

### 资源清理中心（差异化）
- 磁盘占用概览（镜像 / 容器 / 数据卷 / 构建缓存）与可回收空间统计。
- 按项勾选清理：已停止容器、悬空镜像、未使用镜像（谨慎）、未使用数据卷（谨慎）、未使用网络、构建缓存；实时估算可回收空间。
- 执行前二次确认；另提供“停止全部容器”。默认只勾选安全项，数据删除类选项默认关闭。

### 安全巡检（差异化）
- 离线静态分析每个容器的运行配置，生成 **0–100 安全评分**、等级（A–E）与环形评分图。
- 检查项：特权模式、host 网络 / PID / IPC、挂载 Docker / Podman / containerd 套接字、敏感宿主机路径挂载、高危 Capabilities（SYS_ADMIN、SYS_PTRACE、NET_ADMIN、ALL 等）、root 用户运行、环境变量明文凭据（不展示明文值）、缺少 CPU / 内存限制、latest / 未固定标签、端口监听所有网卡、可写根文件系统。
- 按高危 / 中危 / 低危筛选；每条发现包含说明与可执行加固建议；容器风险排行可点击进入容器详情；容器变化后提示重新巡检。

### 事件流
- 监听 `docker events` / `podman events`，进入时回放最近 2 小时历史事件，新事件实时追加（最多保留 500 条）。
- 暂停 / 恢复、重新加载、清空、按类型筛选（容器 / 镜像 / 网络 / 数据卷 / 其他），容器事件可点击跳转详情。

### 体验与效率
- **命令面板（Ctrl / ⌘ + K）**：搜索并执行页面跳转、运行容器、拉取镜像、安全巡检、刷新、切换引擎、添加连接、事件流开关等命令，支持方向键与回车。
- 全局 **Ctrl / ⌘ + R** 立即刷新；抽屉 / 弹窗 / 菜单支持 **Esc** 关闭；表单输入框 Enter 提交。
- 操作完成 Toast、可展开的**活动日志**（记录本次会话的全部变更操作与引擎返回）。
- 自动刷新间隔可配置（2 / 5 / 10 / 30 秒或手动），执行变更任务时自动让路；状态栏显示任务计数与最后更新时间。
- 深海夜色（Deep Ocean）低眩光深色主题，IBM Plex Sans（中文自动回退系统 CJK 字体）与 JetBrains Mono 等宽字体的清晰排版。

## 界面预览

| 容器列表 | 容器详情 |
| --- | --- |
| ![容器](docs/screenshots/containers.png) | ![详情](docs/screenshots/container-detail.png) |

| 安全巡检 | 镜像更新雷达 |
| --- | --- |
| ![安全巡检](docs/screenshots/security.png) | ![更新雷达](docs/screenshots/updates.png) |

| 资源清理 | 命令面板 |
| --- | --- |
| ![清理](docs/screenshots/cleanup.png) | ![命令面板](docs/screenshots/command-palette.png) |

## 快速开始

### 环境要求
- Rust 工具链（edition 2024，建议使用最新 stable 或 nightly；本项目在 `rustc 1.103.0-nightly` 下开发验证）。
- Linux 需要 GPUI 的系统依赖（X11 或 Wayland、Vulkan / EGL 驱动，以及 `libxcb`、`libxkbcommon`、`fontconfig`、`freetype` 等开发库；具体列表见 [GPUI Get Started](https://gpui.rs/get-started)）。
- 已安装并在 `PATH` 中的 `docker` 和 / 或 `podman` CLI，且当前用户有权限访问对应引擎。

macOS 与 Windows 由 GPUI 原生支持；本项目的后端通过 CLI 调用引擎，并对 Windows 做了隐藏控制台窗口处理。当前版本仅在 Linux（KDE Wayland）上进行了实机验证。

### 构建与运行

```bash
cargo run --release
```

开发构建：

```bash
cargo build
./target/debug/whaler
```

如不需要启用 X11 / Wayland 中的某一个，可调整 `Cargo.toml` 中 `gpui_platform` 的 features。

### 测试

```bash
# 纯逻辑单元测试（解析、命令构造、安全规则、Registry 引用等）
cargo test --lib

# 针对本机真实 Docker / Podman 的集成冒烟测试（会创建并清理临时资源）
cargo test --test live_engines -- --ignored --nocapture
```

## 快捷键

| 快捷键 | 作用 |
| --- | --- |
| `Ctrl / ⌘ + K` | 打开 / 关闭命令面板 |
| `Ctrl / ⌘ + R` | 立即刷新当前引擎 |
| `Esc` | 关闭弹窗 / 抽屉 / 引擎菜单，或退出容器详情 |
| `↑` / `↓` | 在命令面板中选择命令 |
| `Enter` | 提交当前表单 / 执行命令面板选中项 / 终端执行命令 |
| `Ctrl / ⌘ + A / C / V / X` | 输入框全选 / 复制 / 粘贴 / 剪切 |

## 架构说明

```
src/
├── main.rs              # 应用入口、窗口选项、全局快捷键绑定
├── app.rs               # 全局状态、页面/弹窗/抽屉模型、根渲染
├── actions.rs           # 异步任务、引擎切换、刷新、事件/日志流、审计、更新雷达、命令面板
├── input.rs             # 基于 GPUI EntityInputHandler 的自绘单行输入框（支持中文 IME、选区、剪贴板）
├── widgets.rs           # 设计系统：按钮、徽章、卡片、输入框、键值行、空状态
├── charts.rs            # GPU Canvas 自绘：资源趋势图、评分环、迷你曲线
├── theme.rs / assets.rs # 深海夜色主题、内嵌字体与 SVG 图标（构建时自动收集 assets/icons）
├── views/               # 各页面与弹窗/抽屉渲染
└── backend/
    ├── models.rs        # 数据模型、大小/时间解析与格式化
    ├── engine.rs        # Docker / Podman CLI 适配、快照、统计、日志、事件、清理
    ├── audit.rs         # 离线安全规则引擎与评分
    ├── registry.rs      # Registry v2 更新雷达（并发、Bearer 认证、摘要比较）
    ├── stream.rs        # 长驻子进程行流（logs -f / events）
    └── config.rs        # 跨平台配置目录与持久化
```

### 设计取舍
- **CLI 优先而不是 Engine API**：同一套实现天然覆盖 Docker 与 Podman 的所有主流版本、远程 Context、Podman rootless / remote，以及 Compose 标签；后续可在 `backend/engine.rs` 内替换为 API 实现而不影响 UI。
- **所有耗时操作在后台线程池执行**：UI 线程只处理状态与渲染；列表刷新带 generation 校验，避免旧请求覆盖新引擎数据。
- **事件 / 日志流**：使用长驻子进程 + 内存环形缓冲，UI 每 300ms 轮询追加，退出或切换页面时可靠终止子进程。
- **更新检查并发受限**：最多 6 个并发请求，单个请求 7 秒超时，避免不可达仓库拖慢整体体验。

## 配置文件

- Linux：`~/.config/whaler/config.json`
- macOS：`~/Library/Application Support/whaler/config.json`
- Windows：`%APPDATA%\whaler\config.json`

保存引擎连接（名称、类型、二进制路径、全局参数）、当前引擎、自动刷新间隔与启动模板。文件损坏时会自动备份为 `config.invalid.json` 并回退默认配置。Whaler 不上传任何容器数据或凭据。

## 已知边界与后续路线

- 容器终端是**非交互式命令控制台**（`/bin/sh -c`），交互式 shell 请复制界面生成的 `exec -it` 命令在本机终端运行；后续可接入 PTY 与终端模拟器实现内嵌交互式终端。
- 安全巡检是配置侧的启发式加固检查，**不替代**镜像 CVE 漏洞扫描。
- 更新雷达目前使用匿名拉取令牌；私有仓库若要求登录会显示“未授权”，后续可复用引擎凭据存储或增加仓库登录管理。
- 日志为纯文本展示（已清理 ANSI 转义），暂不解析容器日志驱动的时间戳与多路复用流。
- Docker 的 Pod 页面展示 Podman 能力介绍；这是引擎能力差异而非缺陷。
- 尚未实现：Compose 文件编辑 / `up` 部署、镜像构建、容器文件浏览与下载、Kubernetes、系统托盘与开机自启。这些均在路线图中。

## 第三方资源与许可

- 应用代码：Apache-2.0（见 `LICENSE`）。
- [GPUI](https://github.com/zed-industries/gpui)：Apache-2.0。
- 图标：[Lucide](https://lucide.dev)：ISC License。
- 鲸鱼标志：改编自 [Twemoji](https://github.com/jdecked/twemoji) 1F433，CC-BY 4.0。
- 字体：IBM Plex Sans（SIL Open Font License 1.1）、JetBrains Mono（SIL Open Font License 1.1）。

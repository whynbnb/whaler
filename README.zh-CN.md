<p align="center">
  <img src="docs/images/hero.png" alt="Whaler — Docker / Podman 桌面容器驾驶舱" width="400">
</p>

[English](README.md) | **简体中文**

# Whaler · Container Cockpit

> Vibe Coding而成（DeepSeek V4.1 Flash 1214 / OpenCode / HITL）

> 使用 **Rust** 与 **[GPUI](https://gpui.rs)** 构建的跨平台 **Docker / Podman 双引擎**桌面容器驾驶舱。
> 在一个专注的工作区里同时管理本地与远程引擎：容器、镜像、数据卷、网络、Compose 应用栈、Podman Pod、实时日志、内置命令终端、安全巡检、镜像更新雷达与资源清理中心。

![Whaler 工作台](docs/screenshots/dashboard.png)

> **语言与主题：** 本 README 与全部详细文档均提供英文与简体中文版本。软件界面可在独立弹出的**设置**窗口中切换 **简体中文 / English**（或跟随系统语言），并在**深色 / 浅色**主题之间切换（或跟随系统外观）。

## 为什么选择 Whaler

- **双引擎，一个驾驶舱。** Docker 与 Podman 在输出格式、资源模型、Pod 支持和网络细节上存在差异。Whaler 将它们归一化到同一套界面，并支持在侧边栏随时切换引擎或远程连接。
- **不止于增删改查。** Whaler 内置成体系的运维工具：可部署/更新/查看日志/移除的 Compose 应用栈编辑器与应用模板、镜像构建/搜索/推送/保存/加载、数据卷备份/恢复、带回收估算的清理中心、带评分与加固建议的静态安全巡检、通过 Registry v2 manifest 摘要比较的镜像更新雷达（支持复用 CLI 登录凭据的私有仓库），以及键盘优先的命令面板。
- **本地优先、过程透明。** 所有引擎操作都通过官方 `docker` / `podman` CLI 执行，运行容器时实时生成等价命令预览。没有额外守护进程、没有遥测；除镜像仓库摘要/搜索查询以及你主动触发的辅助镜像拉取外，数据不会离开本机。
- **为日常使用而设计。** GPU 渲染的 GPUI 界面、实时资源曲线、单容器趋势图、跟随模式日志与应用栈日志、容器文件浏览、事件时间线、可选桌面通知、可保存的启动模板、持久化活动历史与 Toast 提示，并提供默认跟随系统的深色（“深海夜色”）与浅色（“晨雾”）主题。

## 功能概览

### 引擎与连接
- 自动识别本地 Docker 与 Podman 配置，支持自定义连接（自定义二进制路径、Docker Context、远程 Podman / SSH 参数）。
- 一键切换引擎，按引擎隔离状态、自动重连、离线诊断，并重建实时事件流。

### 工作台
- 引擎摘要、运行 / 已停止容器指标、镜像与数据卷占用、网络数量。
- Canvas 自绘 CPU 与内存历史曲线、最近事件、活跃容器列表与一键启动模板。

### 容器
- 搜索、状态筛选、多选批量启动 / 停止 / 重启 / 删除，展示实时 CPU / 内存、端口映射与 Compose 项目徽章。
- **容器详情**提供五个标签页：概览（统计、单容器 CPU/内存趋势图、端口、挂载、网络、环境变量及敏感值脱敏、标签）、**日志**（tail 500、实时跟随模式、复制）、**终端**（非交互式 `/bin/sh -c` 控制台、快捷命令、可复制的交互式 `exec` 命令）、**文件**（通过 `ls` 浏览目录，通过 `cp` 下载 / 上传）、**配置**（完整 Inspect JSON）。
- 生命周期操作（含暂停 / 恢复、强制终止）、克隆容器配置、更新资源限制 / 重启策略、提交为新镜像、导出文件系统 tar、重命名、复制 ID，以及破坏性操作的二次确认。

### 运行容器与启动模板
- 完整的运行表单：镜像、名称、端口、环境变量、数据卷、启动命令、网络、工作目录、内存 / CPU 限制、重启策略、特权模式、退出后自动删除、发布全部暴露端口、可选加入 Podman Pod（`--pod`）、仅创建不启动，并提供可复制的实时 CLI 预览。
- 内置模板（Nginx、PostgreSQL 16、Redis 7、Uptime Kuma），并可在运行容器时勾选“保存为启动模板”，在工作台与设置中管理自定义模板。

### 镜像与更新雷达
- 镜像列表支持搜索、悬空镜像 / 可更新筛选，展示摘要、体积与使用数量，支持运行、Inspect 抽屉、打标签与删除。
- **镜像操作：** Dockerfile 构建弹窗（带实时命令预览）、远程仓库搜索、推送、保存 / 加载 tar，以及仓库登录 / 退出（密码掩码输入并通过 stdin 传递）。
- **镜像更新雷达**：针对 Docker Hub、GHCR、Quay、私有仓库及其他标准 Registry，将本地仓库摘要与远程 Registry v2 manifest 摘要并发比较；自动复用 `docker login` / `podman login` 保存的凭据，支持单镜像重试、单镜像拉取更新与批量“拉取全部更新”。

### 应用栈、Pods、数据卷与网络
- **应用栈：** 按 Docker / Podman Compose 项目标签自动聚合；支持多行 Compose YAML 编辑器部署 / 更新、`compose down`、应用栈日志抽屉，以及 10 个可编辑的一键应用模板（Nginx、PostgreSQL、MySQL、Redis、MongoDB、WordPress、Gitea、Uptime Kuma、Portainer CE、File Browser）。
- **Pods（仅 Podman）：** 列出、创建、启停、重启、删除 Podman Pod，可在运行表单中选择加入 Pod；Docker 配置下展示说明并可直接切换到 Podman。
- **数据卷与网络：** 卡片网格、新建对话框、Inspect 抽屉、复制快捷操作与受保护的删除；数据卷支持辅助容器备份 / 恢复与使用容器关联；网络支持连接 / 断开容器。

### 资源清理中心
- 磁盘占用拆分（镜像、容器、数据卷、构建缓存）与可回收空间估算。
- 可勾选清理项：已停止容器、悬空镜像、未使用镜像（谨慎）、未使用数据卷（谨慎）、未使用网络、构建缓存。估算随勾选实时更新，清理必须经过二次确认。

### 安全巡检
- 对每个容器进行离线静态分析，生成 **0–100 评分**、A–E 等级与风险排行。
- 检测特权模式、host 命名空间、挂载运行时套接字、敏感宿主机路径挂载、高危 Capabilities、root 用户运行、环境变量明文凭据（绝不展示明文值）、缺少资源限制、未固定标签、全网卡端口暴露与可写根文件系统，并给出可执行的加固建议。
- 可在安全巡检页把完整报告复制为 Markdown 或 JSON。

### 事件流、命令面板与活动日志
- 实时监听 `docker events` / `podman events`，预填最近 2 小时历史事件，支持暂停 / 恢复、重新加载、类型筛选与点击跳转容器。
- 可在设置中开启桌面通知（`notify-send`），在容器异常退出、OOM 或健康检查失败时提醒。
- 命令面板（`Ctrl/⌘ + K`）支持键盘选择，全局刷新（`Ctrl/⌘ + R`），Toast 提示与本地持久化活动日志（`activity.json`，最多保留 150 条，可复制 JSON）。

### 设置弹窗、主题与语言
- **独立弹出的设置界面**（侧边栏“偏好 → 设置”、侧边栏连接卡片、引擎菜单、离线卡片或命令面板）：引擎连接、外观、语言、自动刷新间隔、事件通知与启动模板。底栏显示可点击的版本（`Whaler v0.1`），点击打开**独立的关于弹窗**，包含上游仓库（`https://github.com/whynbnb/whaler`）、版本与许可、核心特性、配置路径与第三方致谢。
- **主题切换：** 跟随系统 / 深色（深海夜色）/ 浅色（晨雾），即时生效并持久化到 `config.json`（`theme`）。
- **语言切换：** 跟随系统 / 简体中文 / English，界面标签、弹窗、Toast、引擎消息、巡检发现、更新结果与内置模板名称即时切换并持久化（`language`）。

## 界面预览

> 截图展示默认的简体中文深色界面；主题与语言可在设置弹窗中切换。

| 容器列表 | 容器详情 |
| --- | --- |
| ![容器](docs/screenshots/containers.png) | ![容器详情](docs/screenshots/container-detail.png) |

| 安全巡检 | 镜像更新雷达 |
| --- | --- |
| ![安全巡检](docs/screenshots/security.png) | ![更新雷达](docs/screenshots/updates.png) |

| 资源清理 | 命令面板 |
| --- | --- |
| ![清理中心](docs/screenshots/cleanup.png) | ![命令面板](docs/screenshots/command-palette.png) |

## 快速开始

### 环境要求
- 较新的 Rust 工具链（edition 2024；开发与验证环境为 `rustc 1.103.0-nightly`）。
- Linux 需要 GPUI 所需的桌面依赖（X11 或 Wayland、Vulkan / EGL 驱动、`libxcb`、`libxkbcommon`、`fontconfig`、`freetype` 等，详见 [GPUI Get Started](https://gpui.rs/get-started)）。
- `docker` 和 / 或 `podman` CLI 已安装且在 `PATH` 中，当前用户有权限访问引擎。使用简体中文界面时，建议系统安装支持 CJK 的字体。
- GPUI 原生支持 macOS 与 Windows，后端代码也按跨平台方式编写；但 **v0.1.0 仅在 Linux（KDE Wayland）上完成实机验证**。

### 构建与运行

```bash
git clone <repository-url> whaler
cd whaler

# 运行 release 构建
cargo run --release

# 或构建 debug 二进制
cargo build
./target/debug/whaler
```

### Linux 软件包

发布包统一使用应用标识 `me.whynbnb.whaler`（启动器 ID、Wayland `app_id`、AppStream ID 与包名），安装 `whaler` 二进制、桌面入口、AppStream 元数据与 `hicolor` 图标，适配 KDE Plasma、GNOME、XFCE 等 freedesktop 桌面环境。

| 格式 | 安装 / 运行 |
| --- | --- |
| AppImage | `chmod +x me.whynbnb.whaler-0.1.0-x86_64.AppImage && ./me.whynbnb.whaler-0.1.0-x86_64.AppImage` |
| Debian / Ubuntu（`.deb`） | `sudo apt install ./me.whynbnb.whaler_0.1.0-1_amd64.deb` |
| Arch / EndeavourOS（pacman） | `sudo pacman -U me.whynbnb.whaler-0.1.0-1-x86_64.pkg.tar.zst` |

运行 `scripts/package-linux.sh` 可在 `dist/` 中一次生成三种格式（也可传入 `appimage`、`deb` 或 `pacman` 单独构建）。脚本需要 `cargo`、`ar`/`tar` 以及构建 pacman 包所需的 `makepkg`；缺少 `appimagetool` 时会自动下载到 `~/.cache/whaler-packaging`。Windows 与 macOS 打包目前以模板形式预留在 [`packaging/windows/`](packaging/windows/README.md) 与 [`packaging/macos/`](packaging/macos/README.md)，尚未实际构建。

### 首次启动
1. Whaler 默认从 **Local Docker** 配置开始（或上次使用的连接）。
2. 引擎可达时，工作台会加载容器、镜像、数据卷、网络、资源统计与磁盘占用；不可达时会显示离线卡片，包含引擎错误信息、重试与连接设置入口。
3. 点击侧边栏顶部的引擎切换器即可在 Docker 与 Podman 之间切换；也可打开**设置**（侧边栏“偏好”、连接卡片、引擎菜单或命令面板），在弹窗右上角点击**添加连接**登记远程引擎。
4. 按 `Ctrl/⌘ + K` 可从命令面板访问全部页面与常用操作。

## 快捷键

| 快捷键 | 作用 |
| --- | --- |
| `Ctrl / ⌘ + K` | 打开 / 关闭命令面板 |
| `Ctrl / ⌘ + R` | 立即刷新当前引擎 |
| `Esc` | 关闭弹窗 / 设置窗口 / 抽屉 / 引擎菜单，或退出容器详情 |
| `↑` / `↓` | 在命令面板结果中移动 |
| `Enter` | 提交表单 / 执行命令面板选中项 / 执行终端命令 |
| `Ctrl / ⌘ + A / C / V / X` | 输入框内全选 / 复制 / 粘贴 / 剪切 |

## 文档

README 只是快速导览，完整、成体系的双语文档位于 [`docs/`](docs/README.md)：

| 文档 | English | 简体中文 |
| --- | --- | --- |
| 文档索引 | [docs/en/README.md](docs/en/README.md) | [docs/zh-CN/README.md](docs/zh-CN/README.md) |
| 竞品对比 | [docs/en/comparison.md](docs/en/comparison.md) | [docs/zh-CN/comparison.md](docs/zh-CN/comparison.md) |
| 用户指南 | [docs/en/user-guide.md](docs/en/user-guide.md) | [docs/zh-CN/user-guide.md](docs/zh-CN/user-guide.md) |
| 安全巡检与更新雷达 | [docs/en/security-and-updates.md](docs/en/security-and-updates.md) | [docs/zh-CN/security-and-updates.md](docs/zh-CN/security-and-updates.md) |
| 架构说明 | [docs/en/architecture.md](docs/en/architecture.md) | [docs/zh-CN/architecture.md](docs/zh-CN/architecture.md) |
| 开发指南 | [docs/en/development.md](docs/en/development.md) | [docs/zh-CN/development.md](docs/zh-CN/development.md) |
| 路线图与已知边界 | [docs/en/roadmap.md](docs/en/roadmap.md) | [docs/zh-CN/roadmap.md](docs/zh-CN/roadmap.md) |

详细文档重点：
- [架构说明](docs/zh-CN/architecture.md) —— 进程与状态模型、引擎 CLI 命令矩阵、Registry v2 与 CLI 凭据复用流程、异步任务与流式设计、扩展配方。
- [与 Portainer、1Panel、DPanel 对比](docs/zh-CN/comparison.md) —— 能力矩阵、本轮补齐的缺口与有意保留的边界。
- [安全巡检与更新雷达](docs/zh-CN/security-and-updates.md) —— 全部巡检规则、扣分、等级阈值、仓库归一化与失败原因映射、隐私与安全边界。
- [开发指南](docs/zh-CN/development.md) —— 工具链准备、测试、资源流水线、手动验收清单、跨平台注意事项与故障排查。

## 项目状态

- **版本：** `0.1.0`
- **已验证平台：** Linux（KDE Wayland，Vulkan / RADV）。macOS 与 Windows 在代码层已支持，但尚未在真实硬件上验证。
- **软件界面：** 支持简体中文与 English（默认跟随系统语言）；提供深色“深海夜色”与浅色“晨雾”主题（默认跟随系统外观）。文档维护中英双语。
- **引擎支持：** 通过 CLI 支持 Docker 与 Podman；Pod 功能需要 Podman。开发网络无法访问 Docker Hub（更新雷达会显示超时）；GHCR 查询以及 Docker 29.10.2 / Podman 6.2.1 的完整引擎流程已通过实机验证。

已知边界与后续计划（内嵌 PTY 终端、可编辑容器文件、Git 应用栈、镜像漏洞扫描等）见[与 Portainer、1Panel、DPanel 对比](docs/zh-CN/comparison.md)与[路线图](docs/zh-CN/roadmap.md)。

## 配置文件

Whaler 将引擎连接、当前配置、自动刷新间隔、启动模板、主题、语言与事件通知开关保存在 `config.json` 中；活动日志保存在同目录的 `activity.json` 中：

| 平台 | 路径 |
| --- | --- |
| Linux | `~/.config/whaler/config.json` |
| macOS | `~/Library/Application Support/whaler/config.json` |
| Windows | `%APPDATA%\whaler\config.json` |

JSON 无效时会在同目录备份为 `config.invalid.json`，并自动回退默认配置。`theme` 可选 `system`（默认）、`dark`、`light`；`language` 可选 `system`（默认）、`zh`、`en`；`event_notifications` 控制桌面通知开关。通过 Whaler 创建的 Compose 应用栈保存在同目录的 `stacks/<project>/compose.yaml`。Whaler 不会上传任何容器数据或凭据。

## 测试

```bash
# 纯逻辑单元测试（解析器、命令构造、巡检规则、Registry 引用、配置、主题、i18n）
cargo test --lib

# 针对本机真实 Docker / Podman 的集成冒烟测试（会创建并清理临时资源）
cargo test --test live_engines -- --ignored --nocapture
```

## 第三方资源与许可

- 应用代码：**Apache-2.0**，见 [LICENSE](LICENSE)。
- [GPUI](https://github.com/zed-industries/gpui)：Apache-2.0。
- 图标：[Lucide](https://lucide.dev) —— ISC License。
- 界面鲸鱼图形（`assets/icons/whale.svg`）：改编自 [Twemoji](https://github.com/jdecked/twemoji) `1F433` —— CC-BY 4.0。
- 应用图标与 README 顶部插画：Whaler 专用自定义图形，位于 `assets/app-icon.png` 与 `docs/images/hero.png`。
- 字体：IBM Plex Sans 与 JetBrains Mono —— SIL Open Font License 1.1。

英文版见 [README.md](README.md)，完整文档见 [`docs/`](docs/README.md)。

# Whaler User Guide

**English** | [简体中文](../zh-CN/user-guide.md)

This guide covers every user-facing feature of Whaler v0.1.0: installation, first launch, each page, every dialog and field, shortcuts, limits, and troubleshooting.

> UI labels in this guide are written as “简体中文 *(English gloss)*”. The app shows the Chinese or English label depending on the interface language (**跟随系统 / 简体中文 / English**); both forms map to the same control. Theme and language are configured in the standalone Settings dialog — see [Settings and configuration](#17-settings-and-configuration) and [Roadmap: themes and language](roadmap.md#5-themes-and-language).

**Contents**

1. [Requirements and installation](#1-requirements-and-installation)
2. [First launch and mental model](#2-first-launch-and-mental-model)
3. [Window layout](#3-window-layout)
4. [Engines and connections](#4-engines-and-connections)
5. [Dashboard](#5-dashboard)
6. [Containers](#6-containers)
7. [Images](#7-images)
8. [Volumes](#8-volumes)
9. [Networks](#9-networks)
10. [Stacks](#10-stacks)
11. [Pods](#11-pods)
12. [Cleanup center](#12-cleanup-center)
13. [Security audit and image update radar](#13-security-audit-and-image-update-radar)
14. [Events](#14-events)
15. [Command palette](#15-command-palette)
16. [Activity log, toasts, and global behaviors](#16-activity-log-toasts-and-global-behaviors)
17. [Settings and configuration](#17-settings-and-configuration)
18. [Keyboard shortcuts](#18-keyboard-shortcuts)
19. [Limits and behavior reference](#19-limits-and-behavior-reference)
20. [FAQ and troubleshooting](#20-faq-and-troubleshooting)

---

## 1. Requirements and installation

### 1.1 Requirements

| Requirement | Details |
| --- | --- |
| Operating system | Linux (verified), macOS and Windows (supported in code, not validated on hardware in v0.1.0) |
| Rust | Edition 2024; developed with `rustc 1.103.0-nightly` |
| Desktop stack (Linux) | X11 or Wayland session, working Vulkan/EGL GPU drivers, and GPUI’s native build dependencies (`libxcb`, `libxkbcommon`, `fontconfig`, `freetype`, etc.). See the [GPUI Get Started guide](https://gpui.rs/get-started). |
| Engine CLI | `docker` and/or `podman` in `PATH`, with permission to access the engine (socket, rootless Podman, or remote context) |
| Fonts | A CJK-capable system font for the Simplified Chinese UI. Whaler bundles IBM Plex Sans and JetBrains Mono for Latin text; CJK glyphs fall back to the operating system. |

Whaler is a **client**: it does not ship or start a container engine. Docker Desktop, `dockerd`, rootless Podman, or a remote engine reachable through CLI arguments must already work in your terminal.

### 1.2 Build and run

```bash
# From the repository root
cargo build                 # debug binary at target/debug/whaler
./target/debug/whaler

# Or build and run an optimized release binary
cargo run --release
```

Build profiles:

- `dev`: the crate itself uses `opt-level = 1`; dependencies use `opt-level = 3` for responsive GPUI rendering during development.
- `release`: `opt-level = 3`, thin LTO, and symbols stripped.

The first build compiles GPUI and its renderer stack and can take several minutes. The window opens at 1520×960 logical pixels with a minimum size of 1320×800.

### 1.3 Installing on Linux desktops

Whaler uses the reverse-DNS application identifier **`me.whynbnb.whaler`** everywhere: package name, `me.whynbnb.whaler.desktop`, AppStream metainfo ID, `hicolor` icon name, Wayland `app_id`, X11 `WM_CLASS`/`StartupWMClass`, Windows AUMID, and the macOS bundle identifier.

Release formats built by `scripts/package-linux.sh` into `dist/`:

| Format | File | Install / run |
| --- | --- | --- |
| AppImage | `me.whynbnb.whaler-0.1.0-x86_64.AppImage` | `chmod +x` then execute directly; self-contained AppDir with `AppRun` |
| Debian / Ubuntu | `me.whynbnb.whaler_0.1.0-1_amd64.deb` | `sudo apt install ./me.whynbnb.whaler_0.1.0-1_amd64.deb` |
| Arch / EndeavourOS | `me.whynbnb.whaler-0.1.0-1-x86_64.pkg.tar.zst` | `sudo pacman -U me.whynbnb.whaler-0.1.0-1-x86_64.pkg.tar.zst` |

Packages install `/usr/bin/whaler`, `/usr/share/applications/me.whynbnb.whaler.desktop`, `/usr/share/metainfo/me.whynbnb.whaler.metainfo.xml`, and `hicolor` icons (`16`–`512` px) as `me.whynbnb.whaler.png`. This gives KDE Plasma, GNOME, XFCE, and other freedesktop desktops the launcher entry, menu/search metadata, and taskbar/window icon. On X11 the window also receives the icon directly through `WindowOptions.icon`; on Wayland the compositor matches `app_id = me.whynbnb.whaler` to the desktop file. There is no tray icon, autostart entry, or file association. Make sure the launcher’s `PATH` includes `docker` and/or `podman`.

For a per-user install without root, run `scripts/install-linux.sh` after `cargo build --release`: it installs `~/.local/bin/whaler`, `~/.local/share/applications/me.whynbnb.whaler.desktop` (with an absolute `Exec`), `~/.local/share/metainfo/me.whynbnb.whaler.metainfo.xml`, and the hicolor icon theme, and removes the legacy `whaler.desktop`/`whaler.png` entries. `cargo install --path .` alone still installs only the binary into Cargo’s bin directory.

---

## 2. First launch and mental model

### 2.1 What happens on startup

1. Embedded fonts are registered and the GPUI window opens.
2. Whaler loads `config.json` (or creates defaults in memory), applies the saved interface language (`language`, default: follow system) and resolves the theme (`theme`, default: follow system → dark “Deep Ocean” or light “Morning Mist”).
3. The active profile is refreshed: Whaler runs `docker info` or `podman info` and, when connected, lists containers, images, volumes, networks, Podman Pods, live resource stats (only if at least one container is running), and disk usage.
4. A live event stream is started, and recent events from the last 120 minutes are loaded in parallel.
5. A 300 ms UI ticker begins handling stream polling, toast expiry, and auto-refresh scheduling.

While the first snapshot is loading, a branded loading screen is shown. If the engine cannot be reached, an offline card explains the error and offers retry, settings, and switching to another engine.

### 2.2 Core concepts

- **Profile / connection** — a saved engine definition: name, kind (Docker or Podman), binary path, and global CLI arguments. Two local profiles are created by default: `docker-local` and `podman-local`.
- **Active profile** — the profile shown in the sidebar and used for every operation. Switching profiles clears transient state (selection, filters, search, audit, update results, events, logs, focus) and reloads everything from the new engine.
- **Snapshot** — the result of one refresh: engine info, containers, images, volumes, networks, Pods, stats, disk usage, and a list of per-section errors. Rendering always reads from the latest applied snapshot.
- **Task** — an asynchronous mutating operation (start, pull, prune, create, rename, etc.). Tasks are counted in the top bar, block auto-refresh while running, and emit a toast plus an activity-log entry on completion.
- **Compose project labels** — containers carrying `com.docker.compose.project` or `io.podman.compose.project` are grouped into Stacks automatically. No Compose file parsing is required.
- **Managed vs. read-only operations** — reading lists/stats/events/logs does not write to the activity log. Mutating operations executed as tasks are recorded in the local activity log persisted to `activity.json` (last 150 entries).

### 2.3 Offline behavior

If `docker info` / `podman info` fails, Whaler shows the raw error (trimmed to a readable length) on an offline card and does not run the remaining list commands for that refresh. From the card you can:

- **重试连接** *(Retry)* — refresh immediately.
- **打开连接设置** *(Open connection settings)* — open the standalone Settings dialog.
- **切换到其他引擎** *(Switch to another engine)* — available when another enabled profile exists.

The footer of the sidebar and the engine switcher both reflect offline state. Whaler keeps retrying according to the auto-refresh schedule (or every 30 seconds when auto-refresh is off).

---

## 3. Window layout

Whaler uses native window decorations and a custom three-layer in-app layout:

### 3.1 Sidebar (left, 232 px)

- **Brand:** illustrated app icon, “Whaler”, and the “CONTAINER COCKPIT” subtitle.
- **Engine switcher:** current profile name, engine kind and version (or offline status), and a chevron. Clicking opens an overlay menu listing every profile with a connection dot for the active one, plus **管理引擎连接…** *(Manage engine connections…)*.
- **工作区 (Workspace) navigation:** 工作台, 容器, 镜像, 数据卷, 网络, 应用栈, and Pods (only when the active engine is Podman). Badges show running/total containers, image/volume/network counts, Compose project count, and Pod count.
- **洞察与工具 (Insights & tools):** 资源清理, 安全巡检, 镜像更新, 事件流. Badges show the latest audit grade, the number of available image updates, and a green dot while the event stream is following.
- **偏好 (Preferences):** 设置 — opens the standalone Settings dialog.
- **Footer:** connection status card (green connected, amber connecting, red offline) that opens the Settings dialog.

The navigation region scrolls independently on short windows.

### 3.2 Top bar

- Page title and subtitle; container detail replaces the title with “容器详情” and the container name.
- Page-specific actions (for example “运行容器”, “拉取镜像”, “检查更新”, “新建数据卷”, “新建网络”, “创建 Pod”, “重新巡检”). **添加连接** lives in the Settings dialog header.
- A search/jump button opening the command palette, with the `Ctrl/⌘ + K` hint.
- Pending task counter (“N 项任务中”) while background tasks run.
- Refresh button (accent-colored while a refresh is in flight) and the activity-log button (with a dot when activity exists).

### 3.3 Overlays and ordering

From bottom to top, overlays are: engine switcher menu, right-side drawer, the standalone Settings dialog, the standalone About dialog, centered modal / command palette, and toasts. Each overlay dims or blocks the workspace beneath it; clicking outside a panel (or pressing `Esc` where focus allows) closes it. Opening About from Settings stacks it above Settings and closing About returns to Settings. Modals opened from Settings (add connection, run container/new template) stack above both and return to it when closed.

---

## 4. Engines and connections

### 4.1 How commands are built

Every engine invocation is:

```
<binary> <global args...> <subcommand and arguments...>
```

- Default binaries are `docker` and `podman`.
- Global arguments are passed before the subcommand, for example `--context prod`, `--host ssh://user@host`, or `--connection prod`.
- On Windows the child process is created with `CREATE_NO_WINDOW`; stdin is closed for one-shot commands, stdout/stderr are captured, and processes are launched without a shell.
- Successful command output is returned as trimmed stdout. Failures return trimmed stderr (or stdout if stderr is empty), or a generic message with the exit code.

### 4.2 Switching engines

Click the engine switcher to open the profile menu. Selecting the active profile simply closes the menu. Selecting another profile resets transient UI state, persists `active_profile` to `config.json`, and reloads from the new engine.

### 4.3 Adding an engine connection

Open **添加连接** *(Add connection)* in the Settings dialog header, click the add-connection card in **设置 → 引擎连接**, or run **添加引擎连接** from the command palette. The modal contains:

| Field | Required | Default / notes |
| --- | --- | --- |
| Engine kind | — | Segmented choice between **Docker** and **Podman**; defaults to Docker |
| 连接名称 *(Connection name)* | No | Used only for display. If empty, defaults to “Docker 连接” / “Podman 连接” |
| 可执行文件 *(Executable)* | No | Defaults to `docker` or `podman`. Accepts an absolute path, including `.exe` paths on Windows |
| 全局参数 *(Global arguments)* | No | Parsed with shell-word rules (quotes supported), falling back to whitespace splitting. Stored as an argument array, not a shell string |

On submit the profile is created with a timestamp-based id (`docker-…` or `podman-…`), marked enabled, persisted, and immediately activated. The modal also lists common examples:

- Remote Docker: `--context prod` or `--host ssh://user@host`
- Remote Podman: `--remote --url ssh://user@host` or `--connection prod`
- Windows: full path to `docker.exe` / `podman.exe`

> Whaler does not validate a connection when you save it. If the arguments are wrong, the new profile simply shows as offline with the engine’s error message.

### 4.4 Managing connections

In the Settings dialog, **设置 → 引擎连接** *(Settings → Engine connections)* shows each profile as a card with its kind, name, id, enabled state, and the effective binary plus arguments (or “无额外参数”). Actions:

- **设为当前** *(Make active)* — available for non-active profiles; performs a full switch.
- **删除** *(Delete)* — removes the profile. Deleting the active profile switches to the first remaining profile. Deleting the last profile is rejected with a toast: “至少需要保留一个引擎连接”.

### 4.5 Engine information fields

The dashboard’s engine card and the offline/connected indicators are built from `docker info --format '{{json .}}'` or `podman info --format json`:

| Field | Docker source | Podman source |
| --- | --- | --- |
| Version | `ServerVersion` | `version.Version` |
| OS / distro | `OSType` + `OperatingSystem` | `version.Os` (or `linux`) + `host.distribution.distribution` |
| Architecture | `Architecture` | `host.arch` mapped to Go-style names (`amd64` → `x86_64`, `arm64` → `aarch64`) |
| CPU / memory | `NCPU`, `MemTotal` | `host.cpus`, `host.memTotal` |
| Storage driver / root | `Driver`, `DockerRootDir` | `store.graphDriverName`, `store.graphRoot` |
| Cgroup | `CgroupVersion` + `CgroupDriver` | `host.cgroupVersion` + `host.cgroupManager` |
| Runtime / log driver | `DefaultRuntime`, `LoggingDriver` | `host.ociRuntime.name`, `host.logDriver` |
| Network backend | network plugins (shortened list) | `host.networkBackend` |
| Rootless | detected from `SecurityOptions` | `host.security.rootless` |
| Counts | `Containers`, `ContainersRunning`, `Images` | `store.containerStore`, `store.imageStore` |

---

## 5. Dashboard

The Dashboard (“工作台”) is the landing page and a quick overview of the active engine.

### 5.1 Hero card

Shows connection badges (engine online, engine kind, and `Rootless` when applicable), a greeting with the profile name, and the summary line `Kind Version · OS · Arch · N vCPU / memory`. Buttons: **运行容器** *(Run container)*, **拉取镜像** *(Pull image)*, **安全巡检** *(Security audit — opens the Security page and starts a scan if none exists)*.

### 5.2 Metric cards

Four clickable cards navigate to their pages:

| Card | Primary value | Secondary line |
| --- | --- | --- |
| 容器 | Running containers | Total and stopped count |
| 本地镜像 | Number of images | Sum of listed image sizes; update checks live on the Images page |
| 数据卷 | Number of volumes | Volume footprint from disk-usage data |
| 网络 | Number of networks | Count of custom networks (excludes `bridge`, `host`, `none`, `podman`) |

### 5.3 Resource trend

- Two series are drawn on a GPU canvas: **CPU** (teal, percentage) and **Memory** (blue, bytes).
- After each applied snapshot, the total CPU% and total memory across running containers are appended to history buffers. Up to **48 samples** are kept.
- With no running containers (or only zero samples), an empty-state message is overlaid on the grid. The legend always shows the latest CPU percentage and memory total.
- The secondary line shows the active refresh interval and how many samples are retained. Sampling follows the refresh cadence; manual refresh also adds samples.

### 5.4 Engine info card

Displays 12 fields in a two-column grid (version, OS, architecture, CPU/memory, storage driver, Cgroup, runtime, log driver, network backend, hostname, rootless mode, kernel) plus the data root path. See [4.5](#45-engine-information-fields) for the source mapping.

### 5.5 Container overview

- Lists up to **five containers**, in snapshot order: running → restarting → paused → created → exited → dead → other, then newest first, then name.
- Columns: state dot, name, image, ports, state pill, CPU, memory, relative creation time.
- Clicking a row opens that container’s detail overview. **全部容器** opens the Containers page.
- When there are no containers, an empty state points to templates and the run form.

### 5.6 Quick launch templates

- Shows up to **four presets** in configuration order.
- The play button opens the Run container modal prefilled from the preset; nothing starts until you confirm.
- **管理** opens the Settings dialog. When all presets are deleted, a hint explains how to save one from the run form.

### 5.7 Recent events

- Shows up to **five latest events** with a shortened action badge, actor name, image or id, and local time.
- A legend dot is green while the event stream is following; if paused, the card explains that the stream is paused.
- **事件流** opens the Events page.

---

## 6. Containers

The Containers page (“容器”) is the operational core of Whaler.

### 6.1 List view

**Toolbar**

- Filter chips with counts: 全部 *(All)*, 运行中 *(Running — `running` or `restarting`)*, 已停止 *(Stopped — `exited` or `created`)*, 需关注 *(Needs attention — `paused`, `restarting`, `dead`, or health `unhealthy`/`starting`)*.
- Search box: case-insensitive, whitespace-separated terms must all match across name, id, image, port summary, state and its localized label, Compose project, and Compose service. Search and the active filter combine with AND.

**Table columns**

| Column | Notes |
| --- | --- |
| Checkbox | Multi-select. The header checkbox selects/clears all currently visible containers. Selection is pruned after every refresh if containers disappear. |
| 容器 / ID | State dot, bold name, short 12-character id, and (when present) the Compose project name. |
| 镜像 / 状态 | Image reference, with the Compose service (`#service`) or engine status underneath. |
| 状态 | Colored state pill: 运行中, 已停止, 已暂停, 已创建, 重启中, 删除中, 异常, 未知. |
| 端口 | Published mappings first (up to two unique `host→container/proto` entries plus a `+N` suffix), otherwise exposed ports, otherwise “—”. |
| CPU / 内存 | Live values from `stats --no-stream` for running containers only; “—” otherwise. |
| 创建 | Relative time computed from the parsed creation timestamp, falling back to the engine-provided string. |
| 操作 | Start/stop toggle, restart, logs, terminal (enabled only while running), delete. |

Clicking anywhere on a row (other than a control) opens the container detail page. Row action clicks stop propagation so they do not open the detail view.

**Bulk action bar**

When one or more containers are selected, a bar appears above the table showing “已选择 N 个容器” with:

- **取消选择** — clear selection.
- **启动 / 停止 / 重启** — run the action sequentially across every selected container; failures are collected per container and reported.
- **删除** — opens a confirmation listing up to four names (plus “等 N 个”); on confirm, containers are force-removed (`rm -f`) one by one, the selection is cleared, and the detail view is closed if it showed one of the removed containers.

Bulk operations are **not transactional**: some containers may succeed while others fail; the toast and activity entry summarize successes and failures.

**Empty states**

- No containers: “还没有容器” with a **运行第一个容器** button.
- No matches: “没有匹配的容器” with a **重置筛选** button that clears the search and restores the All filter.

**Sorting**

Containers are sorted by state priority (running, restarting, paused, created, exited, dead, other), then newest creation timestamp, then name.

### 6.2 Run container form reference

Open the modal from the Dashboard hero, the Containers page action, the palette, a template, an image row, or an image drawer (“用此镜像运行容器”). It is available on both Docker and Podman.

**Fields**

| UI field | CLI flag | Format / parsing | Default |
| --- | --- | --- | --- |
| 镜像 *(Image)* | positional | Required. Image reference; missing images are pulled automatically by the engine | empty |
| 容器名称 *(Name)* | `--name` | Optional | empty |
| 端口映射 *(Ports)* | `--publish` | Comma- or newline-separated entries, e.g. `8080:80`, `127.0.0.1:5432:5432` | empty |
| 环境变量 *(Env)* | `--env` | Comma- or newline-separated `KEY=VALUE` entries | empty |
| 数据卷挂载 *(Volumes)* | `--volume` | Comma- or newline-separated `source:target[:ro]` entries | empty |
| 启动命令 *(Command)* | positional after image | Optional command overriding the image CMD. Tokenized with shell-word rules (quotes supported), falling back to whitespace splitting | empty |
| 网络 *(Network)* | `--network` | Optional network name | empty |
| 工作目录 *(Working dir)* | `--workdir` | Optional | empty |
| 内存限制 *(Memory limit)* | `--memory` | Optional engine size string, e.g. `512m` | empty |
| CPU 限制 *(CPU limit)* | `--cpus` | Optional decimal core count, e.g. `1.5` | empty |
| 重启策略 *(Restart policy)* | `--restart` | Chips: `unless-stopped`, `always`, `on-failure`, `no` | `unless-stopped` |
| 特权模式 *(Privileged)* | `--privileged` | Toggle, default off | off |
| 退出后自动删除 *(Auto remove)* | `--rm` | Toggle, default off | off |
| 发布所有暴露端口 *(Publish all)* | `--publish-all` | Toggle, default off | off |
| 加入 Pod *(Join Pod)* | `--pod` | Podman profiles only; optional Pod name/ID | empty |
| 仅创建不启动 *(Create without starting)* | — | Toggle; runs `create` instead of `run -d` | off |
| 保存为启动模板 *(Save as preset)* | — | Toggle; reveals the template-name input | off |
| 模板名称 *(Template name)* | — | Optional; defaults to the container name, or the image if no name is set | empty |

**Generated command**

The container runs detached (`run -d`) unless **仅创建不启动** is enabled, in which case the subcommand is `create`. Flags are emitted in this order: `--rm`, `--name`, `--publish` (repeated), `--env` (repeated), `--volume` (repeated), `--restart`, `--network`, `--workdir`, `--memory`, `--cpus`, `--privileged`, `--publish-all`, `--pod` (Podman profiles), then the image, then command tokens. The preview block updates on every keystroke and **复制命令** copies the display-ready, shell-quoted command (for reading or pasting into a terminal; Whaler itself invokes argv directly without a shell).

**Submitting**

- `Enter` in any field or **启动容器** submits.
- An empty image is rejected with a toast and the focus returns to the image field.
- If “Save as preset” is enabled, the preset is appended to `config.json` before the run starts. Its description records the image plus “自定义模板”.
- Whaler runs `run -d …`. On success it switches to the Containers page, clears filters/search, opens the new container’s detail page using the returned container ID, and refreshes the snapshot. On failure it shows the engine’s error in a toast and records a failed activity entry.
- The engine CLI pulls missing images as part of `run`; Whaler does not stream pull progress in this modal. Watch the top-bar pending-task counter while it works.

### 6.3 Container detail

Opening a container replaces the list with a detail page (still inside the Containers navigation item). A **返回容器列表** link and the `Esc` key return to the list.

**Header card**

- State-tinted icon tile, container name, state pill, Compose project pill (if any), and badges for privileged mode and health (`healthy` / `unhealthy`).
- Sub-line: image, short id, creation time, engine status/health text.
- Actions: **启动 / 停止 / 恢复**, **暂停** (running), **强制终止**, **重启**, **日志**, **终端**, **克隆**, **重命名**, **调整资源**, **提交镜像**, **导出**, **复制 ID**, **删除**. Rename opens a modal (non-empty name required, `rename <id> <new-name>`); Clone pre-fills the run form from inspect data; Adjust resources updates memory/CPU/restart policy via `update`; Commit creates an image from the container filesystem; Export writes a tar to a host path; delete opens the confirmation dialog.

**Tabs**

#### Overview (“概览”)

- Four stat tiles: CPU usage, memory usage with limit and percentage (or network I/O when no limit is reported), PIDs, restart count with last non-zero exit code. Values come from the live snapshot; when the container is not running they show “—”.
- **容器资源趋势**: a per-container CPU/memory chart accumulating up to 48 samples from snapshot refreshes, with CPU/memory peak labels.
- Banners: loading notice, inspect errors with a retry action, and stale-data warnings when a refresh fails.
- **基本信息** card: image, image id, start command (entrypoint + command), user, working directory, hostname, restart policy, network mode, runtime and log driver, PID/IPC modes, start time, exit code/finish time (when applicable), OOM flag, inspect error, read-only root filesystem, added/dropped capabilities, and memory/CPU limits when set.
- **端口映射**: every known port mapping with a “已发布” *(published)* or “仅暴露” *(exposed only)* pill. For Podman, ports from the list snapshot are merged because inspect may not repeat bindings.
- **环境变量**: `KEY=value` rows. Keys that look secret (`PASSWORD`, `PASSWD`, `SECRET`, `TOKEN`, `API_KEY`, `APIKEY`, `PRIVATE_KEY`, `ACCESS_KEY`, `CREDENTIAL`, `AUTH_KEY`) display `••••••••（已隐藏）` instead of the value.
- **挂载**: type icon (volume vs. bind), destination, source/volume name, and `rw` / `ro` pill. Empty state explains there are no mounts.
- **网络**: network attachments with name, IP, gateway, and MAC as available. Podman’s inspect can be sparse; the network mode (e.g. `pasta`) is shown as a fallback attachment.
- **标签**: all labels as key/value rows with a wide key column; long values wrap.

#### Logs (“日志”)

- Entering the tab loads a static snapshot with `logs --tail 500 <id>`. Loading errors are shown inline.
- **实时跟随** starts `logs --tail 500 --follow <id>`, clears the previous buffer, and appends lines as they arrive. The header shows a green “实时跟随中” pill; the button becomes **暂停跟随**, which stops the stream and reloads a static snapshot. Leaving the Logs tab, closing the detail view, or switching pages also stops the stream.
- Lines are stripped of ANSI escape sequences. Output is trimmed to a single scrollable block; when live data grows beyond roughly 260,000 characters, older content is discarded down to about 200,000 characters. The view follows the bottom as new lines arrive.
- Empty containers show “暂无日志输出” with an explanation. **复制日志** copies the current text; **刷新** reloads a static snapshot.
- Logs are rendered as plain text: timestamps and container log-driver formatting are whatever the engine returns.

#### Terminal (“终端”)

- A non-interactive command console: each submission runs `exec <id> /bin/sh -c "<command>"` and prints stdout, or the error in red. It is designed for inspection tasks, not full TTY programs (no `top`, `vim`, interactive prompts, or TTY allocation).
- **复制 exec 命令** copies a locally runnable interactive command, e.g. `podman exec -it <id> /bin/sh`, including the active profile’s binary and global arguments.
- Quick commands: **系统信息** (`uname -a`), **发行版** (`cat /etc/os-release`), **磁盘** (`df -h`), **环境变量** (`env | sort`), **进程** (`ps aux 2>/dev/null || ps`), **网络** (`ip addr 2>/dev/null || ifconfig 2>/dev/null || hostname -I`).
- While a command is running, the output area shows “正在执行…” and additional submissions are ignored until it finishes. The history keeps roughly the newest 200 entries (it is trimmed after exceeding 240).
- If the container is not running, the console is replaced by a notice and a **启动容器** button.
- Images without `/bin/sh` (for example, distroless images) return an engine error; that is expected.

#### Files (“文件”)

- Enter a path inside the container (default `/`) and click **浏览** or press Enter; Whaler runs `exec <id> sh -c 'ls -la "$1"' _ <path>` and shows the listing.
- **下载文件** opens a `cp` modal to copy a container file/directory to a host path; **上传文件** copies from the host into the container. Both work for stopped containers; upload destination directories must already exist.
- **刷新列表** re-reads the current path. This tab is read-only: no in-browser editing, deletion, or chmod.

#### Config (“配置”)

- Shows the pretty-printed raw `inspect` JSON for the container in a scrollable monospace block, with **刷新** and **复制 JSON**.
- The detail data is refreshed after every snapshot when the container still exists; inspect errors are displayed above the content with a retry action.

---

## 7. Images

### 7.1 Toolbar and radar banner

- Filter chips: **全部镜像**, **可更新** *(images whose latest scan result is “update available”)*, **悬空镜像** *(dangling: missing repo or tag)*. The toolbar also offers **搜索镜像**, **构建镜像**, **加载 tar**, and **仓库登录**.
- Search matches repository, tag, id, and full reference, case-insensitively.
- The **更新雷达** banner summarizes scan state:
  - Not scanned: explains the feature with **检查更新**.
  - Scanning: shows a scanning message.
  - Finished: shows how many images were checked, how many are up to date, local-only, failed, and when the last scan completed, plus **更新中心** and **检查更新**.

### 7.2 Image table

Each row shows a layer icon, repository and tag pill, usage badge when reported by the engine, digest (or “没有仓库摘要（本地构建）”), short id, size, relative creation time, update status pill (with an inline **拉取更新** button when an update is available), and actions:

| Action | Behavior |
| --- | --- |
| Run (play) | Opens the Run container modal prefilled with the image reference (dangling images use their id) |
| Inspect (document) | Opens the image detail drawer |
| Tag | Opens the tag modal, prefilled with a suggestion (`repo:custom`, or `myimage:<short-id>` for dangling images) |
| Delete | Confirmation dialog, then `rmi <target>` without force. Target is `repo:tag` for tagged images or the id for dangling images |

Clicking a row opens the image detail drawer.

### 7.3 Image detail drawer

- Header actions: **用此镜像运行容器**, **复制引用**, **推送** (non-dangling images), and **保存 tar** (save one or more references to a host `.tar`).
- While `image inspect` is running, a loading line is shown; errors appear in a red box.
- Once loaded: mini stats (id, size, layer count), basic info (humanized creation time, OS/architecture, author, working dir, entrypoint, command), repository tags and digests (long digests truncate inside the drawer; the full value is in the raw JSON), environment variables, labels, and the raw inspect JSON.
- Dangling images can still be inspected and run by id.

### 7.4 Pull image modal

- Single required field with engine examples and five suggestion chips (`nginx:alpine`, `redis:7-alpine`, `postgres:16-alpine`, `ubuntu:24.04`, `ghcr.io/dockur/windows:5.07`).
- Clicking a chip fills and focuses the field.
- Submitting runs `pull <reference>` as a background task. Progress lines are not streamed; when finished, a toast summarizes the last output lines and the snapshot refreshes.
- For private registries, use **仓库登录** on the Images page (or `docker login` / `podman login` in a terminal); the password is sent to the CLI via stdin and hidden in the input.

### 7.5 Build, search, save/load, and registry login

- **构建镜像** opens a form for context directory, optional Dockerfile path, one or more tags, build args (`KEY=VALUE`), optional target stage, no-cache, and always-pull; the live preview shows the `build` command. Output is summarized in a toast/activity entry after completion.
- **搜索镜像** runs the engine's `search` command and lists results with official/automated/stars badges; **拉取** opens the pull modal prefilled with that image name.
- **加载 tar** runs `load -i <path>`; **保存 tar** (image drawer) runs `save -o <path> <refs>` (Podman adds `-m` for multiple images).
- **仓库登录** / **推送** log in/out via the engine CLI; the login modal supports a logout mode and never displays or stores the password in Whaler config.

### 7.6 Tag and delete details

- **Tag:** requires a non-empty target; runs `tag <source> <target>`. Source is the image id when the image is dangling, otherwise its reference.
- **Delete:** shows the confirmation with the reference; `rmi` is run without `-f`. If containers or child images depend on the image, the engine error is surfaced as a failed toast/activity entry.

---

## 8. Volumes

### 8.1 Volume cards

- Toolbar shows the total volume count, an optional “筛选出 N 个” pill, and search over name, driver, mountpoint, and labels.
- Volumes render as a three-column responsive grid. Each card shows name, creation time (when available), mountpoint in a code-style block, driver and scope pills, up to two labels plus a `+N` pill, a copy-mountpoint button, and a delete icon.
- Clicking the card opens the volume drawer; copy/delete clicks stop propagation.

### 8.2 Volume drawer

- **复制挂载点**, **备份**, **恢复备份** (helper-container tar.gz backup/restore to/from an absolute host path, default helper `alpine:latest`), summary rows (name, driver, scope, created, mountpoint), labels, driver options, and raw inspect JSON (for Docker, generated from `volume inspect`; for Podman, from the list record).
- A **挂载此数据卷的容器** card lists containers whose mounts reference this volume; clicking a row opens that container.
- Footer warns that volumes in use cannot be removed and offers **删除数据卷**, which opens a confirmation. Deletion runs `volume rm <name>` without force; in-use volumes are rejected by the engine.

### 8.3 New volume modal

| Field | CLI | Notes |
| --- | --- | --- |
| 数据卷名称 | positional | Required |
| 驱动 | `--driver` | Defaults to `local`; an empty value falls back to `local` |
| 标签 | `--label` (repeated) | Comma- or newline-separated `key=value` entries |

Runs `volume create --driver <driver> [--label …] <name>`. On success the engine’s volume name is shown in the toast. The data volume persists independently of containers.

---

## 9. Networks

### 9.1 Network cards

- Search covers name, id, driver, subnet, gateway, and attached container names.
- Two-column grid of cards showing name, short id and creation time, driver/scope pills, `内部网络` *(internal)*, `IPv6`, and `内置` *(built-in)* badges, subnet and gateway boxes, connected containers (first four plus `+N`), copy-subnet button, and delete icon.
- Built-in network names `bridge`, `host`, `none`, and `podman` are treated as non-deletable; their delete button is hidden and the drawer explains why.
- Attached containers reflect what the engine reports: Docker enriches networks through `network inspect`; Podman uses fields from `network ls --format json`, and its API may not list attached containers.

### 9.2 Network drawer

Shows summary rows (name, id, driver, scope, subnet, gateway, internal, IPv6, created), attached containers, a **连接容器** card listing every snapshot container with **连接** / **断开** buttons (`network connect <network> <container>` / `network disconnect <network> <container>`), labels, raw inspect JSON, and a delete action when the network is not built-in. Delete requires confirmation and runs `network rm <name>`.

### 9.3 New network modal

| Field | CLI | Notes |
| --- | --- | --- |
| 网络名称 | positional | Required |
| 驱动 | `--driver` | Chips: `bridge` (default), `overlay`, `macvlan` |
| 子网 | `--subnet` | Optional CIDR, e.g. `172.30.0.0/16` |
| 网关 | `--gateway` | Optional |
| 内部网络 | `--internal` | Toggle, default off (no external connectivity) |

Command: `network create --driver <driver> [--subnet …] [--gateway …] [--internal] <name>`.

---

## 10. Stacks

The Stacks page groups existing Compose projects from labels and also provides deployment and lifecycle controls:

- Top-bar **部署应用栈** opens a modal with a project name, a multiline Compose YAML editor, a command preview (`compose -p <name> -f <file> up -d --remove-orphans`), and saves managed stacks to `<config dir>/stacks/<project>/compose.yaml`. Existing stacks with a readable config file show **更新配置** (writes back to the resolved file) and **停止并移除** (`compose down --remove-orphans`).
- **应用模板** opens 10 curated templates (Nginx, PostgreSQL, MySQL, Redis, MongoDB, WordPress, Gitea, Uptime Kuma, Portainer CE, File Browser) that pre-fill the YAML editor for review before deploying.
- Each stack card has **查看日志** (compose logs tail 300, or per-container tail 120 fallback when no config file is available) opening a logs drawer with refresh and copy.
- Start/stop/restart all continue to act on the individual containers in the stack.

Whaler derives Compose stacks from container labels every time it renders:

- Project label: `com.docker.compose.project` or `io.podman.compose.project`.
- Service label: `com.docker.compose.service` or `io.podman.compose.service`.
- Optional metadata: `com.docker.compose.project.working_dir` / `io.podman.compose.project.working_dir` and the corresponding `config_files` label.

**Stack card**

- Header: project name, aggregate state pill (全部运行中 / 部分运行 / 已停止), a running/total pill, and working directory / config file labels when present. If those labels are absent, the card says so.
- Progress bar colored green (all running), amber (partially running), or gray (none running).
- Actions: **启动全部** (only containers not running), **停止全部** (only containers running), **重启全部** (all containers). These reuse the bulk container action flow, so they are sequential and report partial failures.
- Service rows: state dot, service name (or container name), container name and id, image, ports, state pill, live CPU/memory, and a chevron. Clicking a row opens the container detail overview.
- Search matches project name, working directory, service/container names, and images.

Containers without Compose labels are simply not shown here. Whaler does not parse compose files, run `compose up`, or create stacks in v0.1.0. When empty, the page shows the labels needed to register a container manually or via Compose.

---

## 11. Pods

### 11.1 With a Podman profile

- Toolbar shows total Pods, running Pods (status `running` or `degraded`), optional filtered count, and search over name, id, status, networks, and container names/ids.
- Two-column grid of Pod cards: name, state pill (运行中, 降级, 已创建, 已停止, 异常, 已暂停), short id, creation time, inspect/start-stop/restart/delete icon buttons, a list of included containers with status dots and pills, network pills, and the infra container id.
- Start/stop/restart run `pod start|stop|restart <id>`. Delete opens a confirmation and runs `pod rm -f <name>` (removes the Pod and its containers).
- The drawer (“Pod 详情”) shows summary rows, included containers, and the raw JSON record from `pod ls --format json`.
- The top-bar **创建 Pod** action opens the creation modal.

**Create Pod modal**

| Field | CLI | Notes |
| --- | --- | --- |
| Pod 名称 | `--name` | Required |
| 发布端口 | `--publish` (repeated) | Comma- or newline-separated port specs |
| 共享命名空间 | `--share` | Prefilled with `net,uts,ipc,pid`; editable, and omitted if cleared |

Command: `pod create --name <name> [--share <namespaces>] [--publish …]`.

### 11.2 With a Docker profile

Docker has no Pod concept. The Pods page explains this and lists Podman’s Pod capabilities (shared namespaces, Pod-level ports, infra container). If a Podman profile exists, a **切换到 …** button activates it; otherwise/additonally **添加 Podman 连接** opens the add-connection modal. The Pods navigation item is hidden from the sidebar while Docker is active, but the page remains reachable through the command palette.

---

## 12. Cleanup center

The Cleanup page (“资源清理”) is available for both engines.

### 12.1 Summary and disk usage

- A hero card shows the **estimated reclaimable space for the currently selected options**, the number of selected options, the engine-reported total reclaimable, and the count of active containers.
- Two actions: **停止全部容器** *(stop all containers; confirmation lists the count)* and **执行清理** *(prune selected options)*.
- Four disk-usage cards: images, containers, volumes, and build cache, each showing total size, count/active count, a reclaimable pill, and a short explanation. Values come from `system df` (Docker text JSON lines, Podman JSON; a missing Build Cache row is synthesized as zero).

### 12.2 Selectable prune operations

| Option | Engine command | Default | Estimate contribution |
| --- | --- | --- | --- |
| 已停止容器 | `container prune -f` | On | Containers reclaimable |
| 悬空镜像 | `image prune -f` | On | Images reclaimable |
| 未使用镜像 | `image prune -a -f` | Off (caution) | Same Images reclaimable pool; counted once if either image option is selected |
| 未使用数据卷 | `volume prune -f` | Off (caution) | Volumes reclaimable |
| 未使用网络 | `network prune -f` | On | Not counted in the estimate |
| 构建缓存 | `builder prune -f` | On | Build cache reclaimable |

- **恢复默认** restores the default selection shown above.
- The estimate is a planning aid, not a guarantee: engine reclaimable figures can be shared across categories, and actual results depend on what is in use. The UI and confirmation both state that the actual reclaimed amount is determined by the engine.
- Executing cleanup opens a confirmation listing every selected category. On confirm, Whaler runs the commands sequentially in this order: containers, dangling images, unused images, volumes, networks, build cache. Partial failures are reported and the snapshot refreshes.
- `builder prune` support depends on the engine version (Docker BuildKit / Podman buildah); an unsupported command is shown as an error.
- Cleanup defaults are UI state only and are not persisted.

> **Warning:** volume pruning permanently deletes volume data, and unused-image pruning removes images not referenced by any container. Double-check backups before enabling the caution options.

---

## 13. Security audit and image update radar

Both features have dedicated deep-dive documentation:

- **[Security audit & update radar](security-and-updates.md)** — every rule, penalty, grade threshold, stale detection, registry protocol detail, status mapping, and privacy notes.
- Quick tours: [Security audit](#131-security-audit-quick-tour) and [image update radar](#132-image-update-radar-quick-tour).

### 13.1 Security audit quick tour

- Navigate to **安全巡检**. If no report exists for the active profile, Whaler automatically starts an audit: it inspects every container (sequentially) and computes a score from offline rules.
- The summary card shows a score ring, grade (A–E), grade label, scan time, container count, optional “未检查” count for failed inspects, severity boxes (high/medium/low counts), and the scanned-container count.
- **重新巡检** in the top bar (or the stale-data banner) reruns the audit.
- The left column lists containers by ascending score, with score badge, image, and finding count. Clicking a row opens that container.
- The right column filters findings by severity and lists each finding with severity pill, category, title, container chip (clickable), detail text, and recommended remediation. Findings are sorted high → medium → low, then by penalty.
- When the number of containers or their ids no longer match the scanned set, a banner recommends re-running the audit. Configuration changes to the same container set are not detected until you rescan.
- An audit is not a vulnerability scan of image contents.

### 13.2 Image update radar quick tour

- On **镜像**, **检查更新** scans all local images. On **镜像更新**, the first visit shows an explanation of the three-step flow; use **开始检查更新** there.
- After a scan, the Updates page shows summary cards (可更新 / 已是最新 / 仅本地 / 检查失败), last-check time, and a table with local digest, remote digest, status, message, and actions. Checks reuse credentials saved in standard Docker/Podman auth files for private registries.
- Actions: **重试** for failed or pending rows, **拉取更新** for available updates, **全部拉取 (N)** in the top bar or summary, and **检查更新** to rescan everything.
- Pulling an update runs `pull <reference>`; existing containers keep using their current image until recreated. Single pulls clear that image’s scan result; bulk pull clears all results before starting.
- Update results live in memory only and are cleared when switching profiles.

---

## 14. Events

- Whaler starts a live event stream (`events` with a since-now start) after connecting and loads the last **120 minutes** of history via a non-streaming query. Live events are prepended newest-first; the list keeps at most 500 events.
- **Header card:** status pill (监听中 / 已暂停), engine event flavor (`docker events` / `podman events`), and buttons **暂停实时 / 恢复实时**, **重新加载**, **清空列表**.
  - Pausing terminates the stream but keeps existing events.
  - Resuming, reloading, or clearing **replaces** the list: the stream restarts from now and the last 120 minutes are re-fetched. Clearing alone only empties the in-memory list.
- **Type filters:** 全部, 容器, 镜像, 网络, 数据卷, 其他, each with a count computed over all loaded events.
- **Event rows:** type icon tile, shortened action badge, actor name, type pill, image or selected attributes, timestamp (`HH:MM:SS`) and short actor id. Action color categories: removal/death (red), stop/pause/disconnect (amber), start/create/restart/connect/pull (green), exec/attach/update/tag/mount (blue), others neutral.
- Container events whose actor id exists in the current snapshot are clickable and open that container; a chevron indicates this.
- If the underlying event process exits (for example because the engine stopped), the stream is marked paused; existing events remain.
- Events are never persisted to disk.

---

## 15. Command palette

Open with `Ctrl/⌘ + K`, the top-bar search button, or the palette entry points. Pressing the shortcut again closes it.

- The input filters commands live. Every whitespace-separated term must appear in the title, subtitle, category, or command id (case-insensitive).
- With an empty query, the first **8 commands** are shown (run container, pull image, security audit, refresh, toggle events, switch engine when multiple profiles exist, add connection, then Settings). Typing searches the full command list.
- `↑` / `↓` wrap through results, `Enter` executes the highlighted command, `Esc` or clicking outside closes the palette. Clicking a row also executes it.
- Available commands:
  - **操作 / Actions:** 运行容器, 拉取镜像, 刷新当前引擎, 暂停 / 恢复事件流, 切换引擎 (when more than one profile exists), 新建数据卷, 新建网络, 创建 Pod (Podman only), 清除当前筛选.
  - **洞察 / Insights:** 安全巡检, 检查镜像更新, 打开活动日志.
  - **设置 / Settings:** 设置 (opens the Settings dialog) and 添加引擎连接.
  - **帮助 / Help:** 关于 Whaler (opens the standalone About dialog).
  - **跳转 / Navigate:** every page (工作台, 容器, 镜像, 数据卷, 网络, 应用栈, Pods, 资源清理, 安全巡检, 镜像更新, 事件流), including Pods even on Docker.
- Executing a navigation command follows normal navigation rules: it clears the page search box and closes drawers and the container detail view; filter chips keep their current value.

---

## 16. Activity log, toasts, and global behaviors

### 16.1 Activity log

- Top-bar clock/history button opens the **活动日志** drawer.
- Each mutating task adds an entry when it finishes: local time, title, status dot (green/red), and the result or error text. Up to 150 entries are retained; the drawer shows the newest 80.
- Recorded operations include container actions and bulk actions, container create/delete/rename, image pull/tag/delete, single/bulk update pulls, volume/network/Pod create and delete, prune runs.
- Read-only actions (refresh, list loading, audit, update scans, log/terminal commands) are not recorded.
- Entries are recorded in the interface language active when the task completed; switching language later does not rewrite existing entries. Up to 150 entries are persisted to `activity.json` in the config directory and reloaded on startup; **复制 JSON** copies the list and **清空记录** clears it. The drawer shows an empty state before any task completes.

### 16.2 Toasts

- Appear at the top right with success, info, or error styling.
- At most five toasts are kept; newer toasts push out the oldest.
- Success and info toasts expire after about 5.2 seconds; error toasts after 9 seconds. Each can be dismissed immediately with its `×` button.
- Toasts summarize long engine output on a single line (first non-empty line, shortened); full details remain in the activity log.

### 16.3 Global refresh and auto-refresh

- **Ctrl/⌘ + R** or the top-bar refresh button triggers an immediate refresh. If the Logs tab is showing a static snapshot, entering logs is reloaded; live follow streams are not interrupted.
- Auto-refresh uses the interval from Settings (2/5/10/30 seconds, or manual). Default is 5 seconds.
- Auto-refresh is skipped while mutating tasks are pending or a refresh is already in flight. After each refresh a new deadline is scheduled; when auto-refresh is off, the internal timer still wakes every 30 seconds to retry an offline engine.
- If a container’s detail view is open and the container still exists, its inspect data reloads after each snapshot. Logs and terminal sessions are independent of snapshot refreshes.
- When an engine reconnects after being offline (and no stream/events are present), Whaler automatically starts the event stream and prefill.

---

## 17. Settings and configuration

### 17.1 Settings dialog

Settings is not a sidebar page; it opens as a standalone popup dialog over the current page. Open it from:

- Sidebar **偏好 → 设置** *(Preferences → Settings)*.
- The sidebar footer connection card.
- Engine switcher menu → **管理引擎连接…** *(Manage engine connections…)*.
- The offline card → **打开连接设置** *(Open connection settings)*.
- Command palette → **设置** *(Settings)*.

The dialog has a header with **添加连接** *(Add connection)* and a close button, a scrollable body, and a footer with a clickable **Whaler v0.1** badge on the left (opens About) plus **完成** *(Done)* on the right. `Esc`, the close button, or clicking the dimmed backdrop dismisses it. Modal forms launched from Settings (add connection, run container/new template) stack above it and return to Settings when closed.

Sections:

- **外观与语言 (Appearance & language)** — two segmented controls:
  - **界面主题 (Interface theme):** 跟随系统 *(Follow system)*, 深色 *(Dark — Deep Ocean)*, 浅色 *(Light — Morning Mist)*. A palette swatch strip previews the active palette and the row shows the resolved variant. Switching applies immediately, updates window chrome where supported (for example the macOS titlebar), persists `theme`, and in Follow system mode reacts live to OS appearance changes.
  - **界面语言 (Interface language):** 跟随系统 *(Follow system)*, 简体中文 *(Simplified Chinese)*, **English**. The row shows the active language and the detected system language. `system` resolves to Chinese when the OS locale starts with `zh`, otherwise English. Switching applies immediately, persists `language`, updates persistent input placeholders, refreshes the snapshot, re-runs an existing security audit, and re-scans an existing update radar so generated messages use the new language. Already-recorded activity entries keep the language they were recorded in.
- **引擎连接** — profile cards and the add-connection card; see [section 4](#4-engines-and-connections).
- **刷新、通知与快捷键** — auto-refresh chips (2 秒, 5 秒, 10 秒, 30 秒, 手动刷新), the **容器事件桌面通知** toggle (off by default; sends `notify-send` alerts for abnormal exit/OOM/unhealthy events and persists as `event_notifications`), and the shortcut reference.
- **快速启动模板** — full list of presets with built-in/custom pill, image/description line, **使用** (opens the prefilled run modal), and delete. **新建模板** opens a blank run modal (templates are created by checking “保存为启动模板” in that modal). Built-in preset names and descriptions are displayed in the active UI language; custom presets keep the text you entered. Deleting built-in presets is permanent until the config is reset; there is no dedicated “restore built-in presets” action.
- Clicking **Whaler v0.1** in the footer opens the standalone **关于 Whaler** *(About Whaler)* dialog described below. Changes are saved immediately; the footer **完成** button only closes the dialog.

### 17.2 About dialog

**关于 Whaler** is an independent popup dialog (it is not embedded in Settings). Open it by clicking the **Whaler v0.1** badge at the bottom-left of Settings or by running **关于 Whaler** from the command palette. It renders above Settings; clicking outside, the header close button, **关闭** *(Close)*, or `Esc` closes only About and returns to Settings if it was open.

Contents:

- **Hero:** app icon, **Whaler**, version pill **v0.1** (the app displays `major.minor` from the Cargo package version), GPUI/Rust pills, and a short product description.
- **上游地址 (Upstream repository):** `https://github.com/whynbnb/whaler`. Clicking the address or **在浏览器中打开** *(Open in browser)* opens it in the default browser; **复制链接** *(Copy link)* copies it to the clipboard.
- **版本与许可 (Version and license):** version `v0.1`, application ID `me.whynbnb.whaler`, license `Apache-2.0`, platform support (Linux verified; macOS/Windows supported in code), and tech stack (Rust, GPUI 0.3, Docker CLI, Podman CLI).
- **核心特性 (Highlights):** a two-column summary of the dual-engine cockpit, container lifecycle, images and update radar, stacks and resources, security audit, and themes/languages.
- **配置与数据 (Configuration and data):** configuration file path with **复制路径** *(Copy path)* and a privacy note.
- **第三方组件与致谢 (Third-party components and credits):** GPUI (Apache-2.0), Lucide icons (ISC), the `whale.svg` Twemoji glyph (CC-BY 4.0), IBM Plex Sans / JetBrains Mono (SIL OFL 1.1), custom app icon/hero artwork, and the Vibe Coding credit line.
- Footer: `© 2026 whynbnb · Apache-2.0` and a **关闭** button.

### 17.3 Configuration file

Location: `config_dir()/whaler/config.json` — on Linux `~/.config/whaler/config.json`, macOS `~/Library/Application Support/whaler/config.json`, Windows `%APPDATA%\whaler\config.json`.

```json
{
  "profiles": [
    {
      "id": "docker-local",
      "name": "Local Docker",
      "kind": "docker",
      "binary": "docker",
      "args": [],
      "enabled": true
    },
    {
      "id": "podman-local",
      "name": "Local Podman",
      "kind": "podman",
      "binary": "podman",
      "args": [],
      "enabled": true
    }
  ],
  "active_profile": "docker-local",
  "refresh_secs": 5,
  "theme": "system",
  "language": "system",
  "event_notifications": false,
  "presets": []
}
```

The activity log is stored separately in `activity.json` in the same directory (up to 150 entries). Compose stacks created in Whaler are stored under `stacks/<project>/compose.yaml`.

- `theme` accepts `system` (default), `dark`, or `light`; `language` accepts `system` (default), `zh`, or `en`. Both fields are optional in older files and default to `system` when missing.
- `presets` normally contains the four built-in presets plus any user presets; `[]` above is only a minimal shape example. Each preset stores `id`, `name`, `description`, `spec` (the full `RunSpec`), and `builtin`. Built-in preset names/descriptions are stored in their canonical Chinese form and translated for display when English is active; custom presets keep the text you entered.
- `enabled` exists in the schema and defaults to `true`; the v0.1.0 UI does not expose toggling it.
- On load, Whaler repairs missing defaults: an empty profile list is replaced with the two local profiles, empty binary values fall back to `docker`/`podman`, a missing active id falls back to the first enabled profile, `refresh_secs` values other than `0` or `2..=120` are reset to 5, and missing `theme`/`language` fields default to `system`. Unknown values for `theme`/`language` fail JSON parsing like any other invalid config.
- Invalid JSON is copied to `config.invalid.json` in the same directory and defaults are used.
- The file is written pretty-printed whenever connections, refresh interval, presets, theme, language, or the notification toggle change.

### 17.3 Built-in launch presets

| Name | Image | Ports | Environment | Volume | Restart default |
| --- | --- | --- | --- | --- | --- |
| Nginx 静态站点 | `nginx:alpine` | `8080:80` | — | — | `unless-stopped` |
| PostgreSQL 16 | `postgres:16-alpine` | `5432:5432` | `POSTGRES_PASSWORD=whaler`, `POSTGRES_DB=app` | `whaler-pgdata:/var/lib/postgresql/data` | `unless-stopped` |
| Redis 7 | `redis:7-alpine` | `6379:6379` | — | — | `unless-stopped` |
| Uptime Kuma | `louislam/uptime-kuma:1` | `3001:3001` | — | `whaler-uptime-kuma:/app/data` | `unless-stopped` |

The template names and descriptions are stored in the user’s config; in English mode the built-in names/descriptions are displayed with their English labels. The PostgreSQL password `whaler` is a placeholder for local testing and should be changed before any real use.

---

## 18. Keyboard shortcuts

| Shortcut | Context | Action |
| --- | --- | --- |
| `Ctrl / ⌘ + K` | Global | Open or close the command palette |
| `Ctrl / ⌘ + R` | Global | Refresh the active engine now |
| `Esc` | Overlay focus / root | Close the topmost overlay; in a text input, emits Cancel (which closes the modal / clears page search) |
| `Enter` | Text inputs | Submit the modal or run the terminal command; in the palette, execute the selection |
| `↑` / `↓` | Palette input | Move selection (wraps) |
| `←` / `→`, `Shift + ←/→` | Text inputs | Cursor movement / selection |
| `Home` / `End` | Text inputs | Line start / end |
| `Backspace`, `Delete` | Text inputs | Delete selection or adjacent grapheme |
| `Ctrl / ⌘ + A` | Text inputs | Select all |
| `Ctrl / ⌘ + C / X / V` | Text inputs | Copy / cut / paste (pasted newlines become spaces) |
| `Ctrl + ⌘ + Space` (macOS) | Text inputs | Show character palette |

Both `cmd-*` and `ctrl-*` bindings are registered for editing and global shortcuts so the same keys work on Linux/Windows (`Ctrl`) and macOS (`⌘`).

---

## 19. Limits and behavior reference

| Area | Limit / behavior |
| --- | --- |
| UI ticker | 300 ms; drives stream consumption, toast expiry, auto-refresh |
| Resource history | 48 samples (CPU total %, memory total bytes) |
| Resource stats | `stats --no-stream` is fetched only when at least one container is running |
| Auto-refresh | 2 / 5 / 10 / 30 seconds or manual; default 5 s; skipped while tasks are pending; 30 s internal fallback timer |
| Events | Last 120 minutes prefilled; up to 500 events in UI; newest first |
| Stream line buffer | 4,000 lines per stream (older half dropped when full) |
| Logs | Static and follow both use `--tail 500`; text trimmed to about 200,000 characters after exceeding 260,000 |
| Terminal | One command at a time; roughly newest 200 entries retained after exceeding 240 |
| Dashboard lists | 5 containers, 4 presets, 5 events |
| Command palette | 8 commands shown when the query is empty; all commands searchable |
| Activity log | Up to 150 entries kept; newest 80 displayed |
| Toasts | Up to 5; success/info about 5.2 s; error 9 s |
| Update radar | Up to 6 concurrent checks; 7 s timeout per HTTP agent; results in memory only |
| Cleanup | Sequential prune commands; no background progress; estimate from disk-usage data |
| Window | Default 1520×960; minimum 1320×800 |
| Config refresh interval | `0` or `2..=120`; other values sanitized to 5 |
| Themes | 跟随系统 / 深色（深海夜色） / 浅色（晨雾）; applied immediately; persisted as `theme` |
| Languages | 跟随系统 / 简体中文 / English; applied immediately; persisted as `language`; existing activity entries keep their recorded language |

---

## 20. FAQ and troubleshooting

### The app opens but icons look plain or text is hard to read
- CJK glyphs use a system fallback font. Install a CJK font (for example Noto Sans CJK) if Chinese characters render as boxes or look inconsistent. Bundled Latin fonts are IBM Plex Sans and JetBrains Mono.
- Whaler ships dark “Deep Ocean” and light “Morning Mist” palettes plus **Follow system**. Switch in the Settings dialog; if system-following picks an unexpected variant, select Dark or Light explicitly.

### The UI is in the wrong language
- Open the Settings dialog (sidebar **偏好 → 设置**) and choose **简体中文**, **English**, or **跟随系统**. The UI updates immediately without restarting; generated audit findings and update-radar results are refreshed in the new language. Existing activity-log entries keep the language they were recorded in.

### The engine shows as offline
- Docker: ensure the daemon/Desktop is running and your user can access the socket. Try `docker info` in the same terminal/environment in which Whaler runs. For remote engines, add `--context <name>` or `--host <url>` in the connection’s global arguments.
- Podman: on Linux the CLI works without a daemon; on macOS/Windows run `podman machine start` first. Remote Podman needs `--remote --url …` or a configured connection.
- Click **重试连接**, or check the offline card’s raw error for details.

### Update checks fail for Docker Hub images with a timeout
- Whaler performs registry requests itself (not through the Docker daemon). If your network blocks or cannot reach `registry-1.docker.io` / `auth.docker.io`, those checks fail with “连接超时…”. GHCR and other reachable registries continue to work.
- Make sure the process environment has any required proxy variables before launching Whaler. Proxy settings configured only inside Docker Desktop do not apply to Whaler’s own HTTP client.

### Update checks say “未授权” for a private image
- The radar reuses direct `auths` entries from standard Docker/Podman auth files. Credential helpers and custom proxies are not supported; use **仓库登录** on the Images page or re-login, then rescan. Check the error text: invalid credentials report `未授权（私有仓库凭据无效或缺少权限）`.

### Logs are empty
- The container may simply not have produced output. An exited container with no logs, or logs rotated by the engine, also yields an empty view. Logs are read with `logs --tail 500`; there is no “show all history” option.

### Terminal commands fail
- The console requires the container to be running. It executes `/bin/sh -c`, so images without a shell (distroless, scratch) cannot use it.
- Interactive or TUI programs are not supported inside the built-in console. Use **复制 exec 命令** and run it in your own terminal.
- Commands have no timeout in v0.1.0; a command that never exits keeps the console busy until the exec process ends or the container stops.

### A delete or cleanup action failed
- In-use containers, images referenced by containers, connected networks, volumes in use, and built-in networks are rejected by the engine. The toast shows the first line of the engine error; the activity log keeps the full text. Check the engine’s message, stop/remove dependents, and retry.

### Compose containers do not appear as a stack
- Ensure containers have `com.docker.compose.project` (or `io.podman.compose.project`) labels. Containers started outside Compose do not have them. The empty Stack page shows the labels needed.

### How do I reset Whaler?
- Close Whaler and delete the configuration file (or the whole `whaler` config directory). The next launch recreates the default Docker/Podman profiles, refresh interval, and four built-in presets.

### Where can I find more technical troubleshooting?
- Build failures, GPU/display issues, test setup, and platform notes are covered in the [Development guide](development.md#9-troubleshooting).

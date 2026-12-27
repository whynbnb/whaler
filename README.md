<p align="center">
  <img src="docs/images/hero.png" alt="Whaler — Docker and Podman container cockpit" width="400">
</p>

**English** | [简体中文](README.zh-CN.md)

# Whaler · Container Cockpit

> Vibe-coded with DeepSeek V4.1 Flash 1214 / OpenCode / HITL

> A cross-platform desktop container cockpit for **Docker and Podman**, built with **Rust** and **[GPUI](https://gpui.rs)**.
> Manage local and remote engines side by side — containers, images, volumes, networks, Compose stacks, Podman Pods, live logs, a built-in command terminal, security auditing, an image update radar, and a cleanup center — in one focused workspace.

![Whaler dashboard](docs/screenshots/dashboard.png)

> **Languages and themes:** this README and all detailed documentation are available in English and Simplified Chinese. The application UI can be switched between **Simplified Chinese and English** (or follow the system language), and between **dark and light themes** (or follow the system appearance) from the standalone Settings dialog.

## Why Whaler

- **Two engines, one cockpit.** Docker and Podman differ in output formats, resource models, Pod support, and network details. Whaler normalizes both behind one consistent UI and lets you switch engines (or remote connections) from the sidebar.
- **Beyond CRUD.** Whaler ships opinionated operations tooling: a Compose stack editor with deploy/update/logs/down and app templates, image build/search/push/save/load, volume backup/restore, a cleanup center with reclaim estimates, a static security audit with scoring and hardening advice, an image update radar that compares Registry v2 manifest digests (including private registries via saved CLI credentials), and a keyboard-driven command palette.
- **Local-first and transparent.** Every engine action is executed through the official `docker` / `podman` CLI and rendered as a real command preview. No daemon, no telemetry, no data leaves your machine except registry digest/search lookups and helper-image pulls you explicitly trigger.
- **Built for daily use.** GPU-rendered GPUI UI, live resource charts, per-container trends, follow-mode logs, stack logs, container file browser, event timeline, optional desktop notifications, saved launch presets, persisted activity history, and toasts — with dark (“Deep Ocean”) and light (“Morning Mist”) themes that follow the system by default.

## Feature highlights

### Engines and connections
- Auto-detected local Docker and Podman profiles, plus user-defined connections (custom binary, Docker contexts, remote Podman/SSH args).
- One-click engine switching with per-engine state isolation, automatic reconnect, offline diagnostics, and a live event stream.

### Dashboard
- Engine summary, running/stopped container metrics, image and volume footprints, network counts.
- Canvas-drawn CPU and memory history chart, recent events, active container list, and one-click launch templates.

### Containers
- Search, state filters, multi-select bulk start/stop/restart/delete, live CPU/memory, port mappings, and Compose project badges.
- **Container detail** with five tabs: Overview (stats, per-container CPU/memory trend chart, ports, mounts, networks, environment with secret masking, labels), **Logs** (tail 500, follow mode, copy), **Terminal** (non-interactive `/bin/sh -c` console, quick commands, copyable interactive `exec` command), **Files** (directory listing via `ls`, download/upload via `cp`), and **Config** (full Inspect JSON).
- Lifecycle actions including pause/resume and force kill, clone configuration, resource/restart-policy update, commit to image, export filesystem tar, rename, copy ID, and confirmation dialogs for destructive operations.

### Run container and launch presets
- Full run form: image, name, ports, environment variables, volumes, command, network, working directory, memory/CPU limits, restart policy, privileged mode, auto-remove, publish-all-ports, optional Podman Pod (`--pod`), create-without-start, with a live CLI preview that can be copied.
- Built-in presets (Nginx, PostgreSQL 16, Redis 7, Uptime Kuma) and custom presets saved from the run modal, managed from Dashboard and Settings.

### Images and update radar
- Image table with search, dangling/update filters, digests, sizes, usage counts, and actions: run, inspect drawer, tag, delete.
- **Image operations:** Dockerfile build modal with live command preview, remote registry search, push, save/load tar archives, and registry login/logout (masked password via stdin).
- **Image Update Radar**: compares local repository digests with remote Registry v2 manifest digests for Docker Hub, GHCR, Quay, private registries, and other standard registries, reusing credentials saved by `docker login` / `podman login`, with concurrent checks, per-image retry, single pull update, and bulk “pull all updates”.

### Stacks, Pods, volumes, networks
- **Stacks:** automatic grouping by Docker/Podman Compose project labels, plus a multiline Compose YAML editor to deploy or update stacks, `compose down`, per-stack logs drawer, and 10 editable one-click app templates (Nginx, PostgreSQL, MySQL, Redis, MongoDB, WordPress, Gitea, Uptime Kuma, Portainer CE, File Browser).
- **Pods (Podman only):** list, create, start/stop/restart/delete Podman Pods, join a Pod from the run form; Docker profiles show an explanation and a shortcut to switch to Podman.
- **Volumes and networks:** card grids, create dialogs, inspect drawers, copy shortcuts, guarded deletion; volumes support helper-container backup/restore and container usage links; networks support connecting/disconnecting containers.

### Cleanup center
- Disk usage breakdown (images, containers, volumes, build cache) with reclaimable estimates.
- Selectable prune operations: stopped containers, dangling images, unused images (caution), unused volumes (caution), unused networks, build cache. Estimates update live; cleanup runs only after a second confirmation.

### Security audit
- Offline static analysis of every container with a **0–100 score**, A–E grade, and risk ranking.
- Detects privileged mode, host namespaces, mounted runtime sockets, sensitive bind mounts, dangerous capabilities, root users, plaintext env credentials (values are never shown), missing resource limits, unpinned tags, wildcard port exposure, and writable root filesystems — each with a concrete remediation hint.
- Copy the full report as Markdown or JSON from the Security page.

### Events, palette, activity
- Live `docker events` / `podman events` timeline with a 2-hour prefill, pause/resume, reload, type filters, and click-through to containers.
- Optional desktop notifications (`notify-send`) for container abnormal exit, OOM, and unhealthy events, toggled in Settings.
- Command palette (`Ctrl/⌘ + K`) with keyboard navigation, global refresh (`Ctrl/⌘ + R`), toasts, and a persisted local activity log (`activity.json`, last 150 entries, copyable as JSON).

### Settings dialog, themes, and language
- **Standalone Settings dialog** (sidebar Preferences → Settings, sidebar connection footer, engine menu, offline card, or command palette): engine connections, appearance, language, auto-refresh interval, event notifications, and launch templates. The footer shows the clickable version (`Whaler v0.1`), which opens a **standalone About dialog** with the upstream repository (`https://github.com/whynbnb/whaler`), version and license, highlights, config path, and third-party credits.
- **Theme switching:** Follow system / Dark (Deep Ocean) / Light (Morning Mist). Changes apply instantly and persist in `config.json` (`theme`).
- **Language switching:** Follow system / Simplified Chinese / English. UI labels, dialogs, toasts, engine messages, audit findings, update results, and built-in preset names switch instantly and persist (`language`).

## Screenshots

> Screenshots show the default Simplified Chinese dark UI; theme and language are switchable from the Settings dialog.

| Containers | Container detail |
| --- | --- |
| ![Containers](docs/screenshots/containers.png) | ![Container detail](docs/screenshots/container-detail.png) |

| Security audit | Image update radar |
| --- | --- |
| ![Security audit](docs/screenshots/security.png) | ![Update radar](docs/screenshots/updates.png) |

| Cleanup center | Command palette |
| --- | --- |
| ![Cleanup center](docs/screenshots/cleanup.png) | ![Command palette](docs/screenshots/command-palette.png) |

## Quick start

### Requirements
- A recent Rust toolchain (edition 2024; developed and verified with `rustc 1.103.0-nightly`).
- Linux desktop dependencies required by GPUI (X11 or Wayland, Vulkan/EGL drivers, `libxcb`, `libxkbcommon`, `fontconfig`, `freetype`, etc. — see the [GPUI Get Started guide](https://gpui.rs/get-started)).
- `docker` and/or `podman` CLI installed and reachable in `PATH`, with permission to talk to the engine. A CJK-capable system font is recommended for the Simplified Chinese UI.
- macOS and Windows are supported by GPUI and the backend has been written with them in mind, but **v0.1.0 has only been verified on Linux (KDE Wayland)**.

### Build and run

```bash
git clone <repository-url> whaler
cd whaler

# Run a release build
cargo run --release

# Or build a debug binary
cargo build
./target/debug/whaler
```

### Linux packages

Release packages use the application ID `me.whynbnb.whaler` (launcher ID, Wayland `app_id`, AppStream ID, and package name) and install the `whaler` binary, a desktop entry, AppStream metadata, and `hicolor` icons for KDE Plasma, GNOME, XFCE, and other freedesktop desktops.

| Format | Install / run |
| --- | --- |
| AppImage | `chmod +x me.whynbnb.whaler-0.1.0-x86_64.AppImage && ./me.whynbnb.whaler-0.1.0-x86_64.AppImage` |
| Debian / Ubuntu (`.deb`) | `sudo apt install ./me.whynbnb.whaler_0.1.0-1_amd64.deb` |
| Arch / EndeavourOS (pacman) | `sudo pacman -U me.whynbnb.whaler-0.1.0-1-x86_64.pkg.tar.zst` |

Build all three formats locally into `dist/` with `scripts/package-linux.sh` (or pass `appimage`, `deb`, or `pacman` to build one). The script needs `cargo`, `ar`/`tar`, and `makepkg` for the pacman package; if `appimagetool` is missing it is downloaded to `~/.cache/whaler-packaging`. Windows and macOS packaging are reserved as templates under [`packaging/windows/`](packaging/windows/README.md) and [`packaging/macos/`](packaging/macos/README.md) and are not built yet.

### First launch
1. Whaler starts with the **Local Docker** profile (or whichever connection was active last time).
2. If the engine is reachable, the dashboard loads containers, images, volumes, networks, stats, and disk usage. If not, an offline card shows the engine error with retry and connection settings shortcuts.
3. Open the engine switcher at the top of the sidebar to move between Docker and Podman, or open **Settings** (sidebar Preferences, connection footer, engine menu, or command palette) and use **Add connection** to register remote engines.
4. Press `Ctrl/⌘ + K` to explore every page and common action from the command palette.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl / ⌘ + K` | Open or close the command palette |
| `Ctrl / ⌘ + R` | Refresh the active engine immediately |
| `Esc` | Close modal, Settings dialog, drawer, engine menu, or leave container detail |
| `↑` / `↓` | Move through command palette results |
| `Enter` | Submit a form, execute the selected palette command, or run a terminal command |
| `Ctrl / ⌘ + A / C / V / X` | Select all / copy / paste / cut in text inputs |

## Documentation

The README is the short tour. The complete, bilingual manual lives in [`docs/`](docs/README.md):

| Guide | English | 简体中文 |
| --- | --- | --- |
| Documentation index | [docs/en/README.md](docs/en/README.md) | [docs/zh-CN/README.md](docs/zh-CN/README.md) |
| Comparison | [docs/en/comparison.md](docs/en/comparison.md) | [docs/zh-CN/comparison.md](docs/zh-CN/comparison.md) |
| User guide | [docs/en/user-guide.md](docs/en/user-guide.md) | [docs/zh-CN/user-guide.md](docs/zh-CN/user-guide.md) |
| Security audit & update radar | [docs/en/security-and-updates.md](docs/en/security-and-updates.md) | [docs/zh-CN/security-and-updates.md](docs/zh-CN/security-and-updates.md) |
| Architecture | [docs/en/architecture.md](docs/en/architecture.md) | [docs/zh-CN/architecture.md](docs/zh-CN/architecture.md) |
| Development guide | [docs/en/development.md](docs/en/development.md) | [docs/zh-CN/development.md](docs/zh-CN/development.md) |
| Roadmap & known limitations | [docs/en/roadmap.md](docs/en/roadmap.md) | [docs/zh-CN/roadmap.md](docs/zh-CN/roadmap.md) |

Highlights from the detailed docs:
- [Architecture](docs/en/architecture.md) — process and state model, engine CLI matrix, Registry v2 flow with CLI credential reuse, async task and stream design, extension recipes.
- [Comparison with Portainer, 1Panel, and DPanel](docs/en/comparison.md) — capability matrix, closed gaps, and remaining deliberate non-goals.
- [Security audit & update radar](docs/en/security-and-updates.md) — every audit rule, penalty, grade threshold, registry normalization and failure mapping, privacy posture.
- [Development guide](docs/en/development.md) — toolchain setup, tests, asset pipeline, manual smoke checklist, cross-platform notes, troubleshooting.

## Project status

- **Version:** `0.1.0`
- **Verified platform:** Linux (KDE Wayland, Vulkan via RADV). macOS and Windows are supported in code but not validated on real hardware yet.
- **Application UI:** Simplified Chinese and English (follows the system language by default); dark “Deep Ocean” and light “Morning Mist” themes (follows the system appearance by default). Documentation is maintained in both languages.
- **Engine support:** Docker and Podman via CLI; Pod features require Podman. Docker Hub access was blocked in the development network (the radar shows timeouts); GHCR lookups and the full engine flows were verified live against Docker 29.10.2 and Podman 6.2.1.

See the [comparison with Portainer, 1Panel, and DPanel](docs/en/comparison.md) and the [roadmap](docs/en/roadmap.md) for known limitations and planned work (embedded PTY terminal, editable container files, Git-based stacks, vulnerability scanning, and more).

## Configuration

Whaler stores engine connections, the active profile, auto-refresh interval, launch presets, theme, language, and the event-notification toggle in `config.json`; the activity log is stored alongside it in `activity.json`:

| Platform | Path |
| --- | --- |
| Linux | `~/.config/whaler/config.json` |
| macOS | `~/Library/Application Support/whaler/config.json` |
| Windows | `%APPDATA%\whaler\config.json` |

Invalid JSON is backed up as `config.invalid.json` next to the config file, and Whaler falls back to defaults. `theme` accepts `system` (default), `dark`, or `light`; `language` accepts `system` (default), `zh`, or `en`; `event_notifications` toggles desktop alerts. Compose stacks created in Whaler are stored under `stacks/<project>/compose.yaml` in the same directory. Whaler never uploads container data or credentials.

## Testing

```bash
# Pure unit tests (parsers, command construction, audit rules, registry references, config, theme, i18n)
cargo test --lib

# Live integration smoke tests against locally running Docker / Podman (creates and removes temporary resources)
cargo test --test live_engines -- --ignored --nocapture
```

## License and third-party notices

- Application code: **Apache-2.0** — see [LICENSE](LICENSE).
- [GPUI](https://github.com/zed-industries/gpui): Apache-2.0.
- Icons: [Lucide](https://lucide.dev) — ISC License.
- Whale glyph in the interface (`assets/icons/whale.svg`): adapted from [Twemoji](https://github.com/jdecked/twemoji) `1F433` — CC-BY 4.0.
- Application icon and README hero artwork: custom Whaler artwork in `assets/app-icon.png` and `docs/images/hero.png`.
- Fonts: IBM Plex Sans and JetBrains Mono — SIL Open Font License 1.1.

For complete details, see the [Chinese README](README.zh-CN.md) and the documentation index under [`docs/`](docs/README.md).

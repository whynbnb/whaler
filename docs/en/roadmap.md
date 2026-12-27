# Roadmap and Known Limitations

**English** | [简体中文](../zh-CN/roadmap.md)

This document records what Whaler v0.1.0 ships, what it intentionally does not do yet, and the direction for future releases. Roadmap items are candidates, not commitments; priorities depend on real usage and contributions.

**Contents**

1. [Release status](#1-release-status)
2. [Shipped in 0.1.0](#2-shipped-in-010)
3. [Known limitations](#3-known-limitations)
4. [Roadmap](#4-roadmap)
5. [Themes and language](#5-themes-and-language)
6. [Non-goals](#6-non-goals)
7. [Versioning and compatibility](#7-versioning-and-compatibility)

---

## 1. Release status

| Item | Status |
| --- | --- |
| Version | `0.1.0` |
| Platforms validated on hardware | Linux (KDE Wayland, Vulkan via RADV) |
| Platforms supported in code | Linux, macOS, Windows |
| Engines verified live | Docker 29.10.2, Podman 6.2.1 (Linux, local profiles) |
| Application UI languages | Simplified Chinese, English (Follow system default) |
| Application themes | Follow system / Dark (Deep Ocean) / Light (Morning Mist) |
| Documentation languages | English, Simplified Chinese |
| Automated tests | Unit tests (26 passing, 1 ignored network test) + opt-in live engine smoke tests |
| Distribution | Source + `cargo build`; Linux AppImage, `.deb`, and pacman packages via `scripts/package-linux.sh`; user-level `scripts/install-linux.sh`; Windows/macOS packaging reserved |

## 2. Shipped in 0.1.0

- Dual engine profiles (Docker, Podman) with local/remote arguments and one-click switching.
- Dashboard with engine info, metrics, 48-sample CPU/memory chart, container overview, quick launch presets, and recent events.
- Container list with search, filters, multi-select bulk operations, and row-level lifecycle actions.
- Container detail with Overview, static + follow logs, non-interactive exec console (quick commands + copyable interactive exec command), and raw inspect JSON.
- Run container modal with live CLI preview, validation, options, and save-as-preset.
- Four built-in launch presets and custom preset management.
- Images page with filters, update status, image drawer, pull modal with suggestions, tag modal, and delete confirmation.
- Image update radar using Registry v2 anonymous Bearer auth, concurrent checks, per-image retry, single update pull, and pull-all.
- Volumes and networks pages with cards, create modals, inspect drawers, and guarded deletion.
- Compose stack aggregation with project-level start/stop/restart and service rows.
- Podman Pod management (list, create, start/stop/restart, delete, inspect drawer) and a Docker Podman-explainer page.
- Cleanup center with disk-usage breakdown, selectable prunes, reclaim estimates, confirmations, and stop-all.
- Offline security audit with 13 rule families, scoring, grading, risk ranking, severity filters, stale banner, and remediation advice.
- Live event stream with 120-minute prefill, pause/resume/reload/clear, type filters, and container click-through.
- Command palette, global refresh, toasts, in-memory activity log, persisted connections/refresh/presets/theme/language.
- Standalone Settings popup (engine connections, appearance and language selectors, refresh interval, launch templates) and a standalone About popup opened from the footer `Whaler v0.1` badge, with upstream URL, version/license, highlights, config path, and third-party credits.
- Theme switching (System / Dark “Deep Ocean” / Light “Morning Mist”) with live OS appearance following and immediate persistence.
- Language switching (System / 简体中文 / English) covering UI labels, dialogs, toasts, engine messages, audit findings, update-radar results, and built-in preset names, with eager regeneration of derived results.
- Application identifier `me.whynbnb.whaler` shared by Wayland/X11 `app_id`, desktop entry, AppStream metadata, hicolor icon theme, packages, Windows AUMID, and macOS bundle identifier.
- Linux release packages (AppImage, `.deb`, pacman) built by `scripts/package-linux.sh`, plus a user-level `scripts/install-linux.sh`; Windows/macOS packaging templates reserved under `packaging/`.
- Illustrated app icon (embedded in-app brand mark, X11 window icon, Linux hicolor theme, Windows ICO, macOS ICNS, README hero artwork).
- Bilingual long-form documentation (English / Simplified Chinese) and root READMEs in both languages.

## 3. Known limitations

### Platform and UI
- **macOS and Windows are unverified.** GPUI supports them, and the backend accounts for Windows process creation and config paths, but windowing, fonts, shortcuts, CLI discovery, and packaging have not been exercised on real machines.
- **Two built-in themes only.** Dark “Deep Ocean” and Light “Morning Mist” plus Follow system; there is no custom theme editor, accent picker, or dedicated high-contrast theme. System appearance detection depends on the platform (XDG desktop portal / X11 on Linux, NSAppearance on macOS, GPUI window appearance on Windows), and macOS/Windows remain hardware-unverified.
- **Translations are hand-maintained and limited to Chinese/English.** The UI uses a source-string-keyed table; there are no plural rules, localized date/number formatting, or additional languages. Some contexts use distinct Chinese source strings to disambiguate English labels.
- **Switching language regenerates derived data.** It refreshes the snapshot, re-runs an existing audit, and re-scans an existing update radar; already-recorded activity-log entries and toasts keep the language in which they were recorded, and custom profile/preset text is never translated (built-in preset names/descriptions are).
- **System language is sampled, not watched.** Follow system resolves `sys_locale` at startup and when selected; changing the OS locale while Whaler is running requires reselecting Follow system or restarting. Follow system theme reacts live to window appearance changes.
- **Desktop integration is limited to freedesktop basics.** AppImage, `.deb`, and pacman packages as well as `scripts/install-linux.sh` provide the desktop entry (`me.whynbnb.whaler.desktop`), AppStream metadata, and hicolor icons; verified on KDE Plasma Wayland, not yet on GNOME/XFCE or X11. There is no tray icon, autostart, notifications, or file association. The window uses native decorations and relies on the window manager for tiling/moving.
- **No CLI or headless mode.** Whaler is GUI-only.
- **Very long single-line input text is clipped.** The custom `TextInput` does not scroll horizontally; normal references and commands fit in practice, but multi-kilobyte single-line values will not be fully visible while editing.

### Containers and terminal
- **The terminal is not a PTY.** It executes `/bin/sh -c` inside the container, one command at a time, with no TTY, no interactive prompts, no job control, and no streaming output. TUI tools such as `top`, `less`, or `vim` will not work. Use **copy exec command** for an interactive shell.
- **Terminal commands have no timeout.** A command that never exits keeps that console busy until it finishes or the container/engine stops.
- **The terminal is Linux/Unix-shell oriented.** It assumes `/bin/sh`; Windows containers and distroless images are not supported.
- **No live stdout streaming for terminal commands.** Output appears when the command completes.
- **Logs are plain text.** ANSI codes are stripped; timestamps, colors, JSON log parsing, download, and search within logs are not implemented. Only the tail 500 lines are requested; there is no “all logs” option.
- **No file browser/editor or copy-to/from-container UI.** Use the terminal console or the engine CLI.
- **No container creation without starting**, no checkpoint/restore, no live migration, no container export/commit, no image build, no resource update on running containers, and no direct editing of container config. Pause/unpause/kill exist in the backend adapter but are not exposed as buttons in v0.1.0.
- **Ports shown for Podman detail rely on the list snapshot** because inspect may omit bindings.
- **Bulk operations are sequential and non-atomic.** Partial failures are reported; there is no rollback.
- **Docker label parsing on container lists splits on commas.** Values containing commas can be truncated for display/labels parsing (Compose project/service keys are generally safe).
- **Stats are one-shot snapshots.** The chart samples at the refresh cadence; it cannot show sub-refresh spikes, and `stats --no-stream` adds latency to refreshes when containers are running.

### Images, registry, and cleanup
- **Update radar is anonymous-only.** Private registries requiring credentials show “unauthorized”; engine login credentials are not reused. No registry login UI, no credential helpers, and no Docker daemon mirror/proxy configuration for Whaler’s own HTTP client.
- **Docker Hub was not reachable in the development network.** The radar reports timeouts for Docker Hub images there; GHCR was verified live. Other standard registries should work via the same Registry v2 flow but were not all exercised.
- **No scan cache or conditional requests.** Every scan checks every image again; results are in memory and disappear on restart or profile switch.
- **Multi-arch digest nuance.** Depending on the engine image store, a local platform digest may differ from the remote manifest-list digest, which can produce a “可用更新” result for an image that is effectively current.
- **Image pull progress is not streamed.** Pulls run as background tasks with completion toasts; no layer-by-layer progress bar.
- **No image build, export/import, save/load, layer history browser, or registry search.** Tagging, deletion, inspection, pulling, and running are supported.
- **Cleanup estimates are approximate.** Reclaimable values come from `system df`; shared pools (such as dangling vs. unused images) are counted once using simple rules. Networks have no estimate. Podman build-cache prune support depends on the engine version.
- **Cleanup does not preview exact resources to be deleted** beyond category names and counts; it lists categories in the confirmation.

### Compose, Pods, volumes, networks
- **Stacks are derived from labels only.** Whaler does not parse Compose YAML, validate projects, run `compose up/down`, follow logs per stack, or create/edit/delete Compose files. “Start/stop/restart all” acts on individual containers.
- **Compose Docker Compose vs. Podman Compose label variants:** both `com.docker.compose.*` and `io.podman.compose.*` are recognized for project/service; working dir/config file labels are read from the same two prefixes.
- **Pod features are Podman-only.** Docker profiles show an explainer page. Creating containers inside a Pod is done with the engine CLI/run form (there is no “run in Pod” selector in the run modal yet).
- **Podman networks may lack attached-container information** in the list output used by Whaler.
- **Volumes cannot be browsed, backed up, restored, or resized** from the UI; only create, inspect, copy mountpoint, and delete.
- **Network connect/disconnect for existing containers is not implemented** (create, inspect, delete only).

### Events, activity, and persistence
- **Events are polled every 300 ms.** Display lag is up to about 300 ms. Only the last 120 minutes are prefilled; only 500 events are kept in memory; nothing is persisted.
- **Resuming or reloading events clears the current list** and re-fetches history instead of merging.
- **Activity log covers mutating tasks only.** Read-only actions (refresh, audit, update scans, log/terminal commands) are not recorded. It lives in memory and is not exportable.
- **Only connections, the active profile, refresh interval, presets, theme, and language are persisted.** Filters, cleanup selections, window size, audit reports, and update results are not persisted.
- **`Profile.enabled` is a schema field without UI control.** All profiles created by the UI are enabled.
- **Built-in presets can be deleted and are only recreated when the config is removed**, not via a reset button. Template editing is done by reloading it via “使用” and saving a new preset; there is no in-place edit/rename.
- **Config JSON is not schema-versioned yet.** Fields use serde defaults; future incompatible changes will need migration logic.

### Security audit and self-protection
- **Audit is heuristic and config-only.** It does not scan image contents for CVEs or malware, does not observe runtime behavior, and does not score seccomp/AppArmor/SELinux, healthchecks, log drivers, user namespaces, or other hardening controls yet.
- **Stale detection compares container ids/counts only.** Changes to an existing container’s configuration do not mark the report stale until you rescan.
- **Some legitimate development setups are flagged** (root, writable rootfs, no limits, bind mounts under `/home` or `/var/lib`, `latest` tags, ports on all interfaces).
- **No audit history or export.** Reports are per-profile, in-memory only.
- **The raw Config tab and environment view still contain unmasked values in raw data**, even though secret-like keys are masked in the overview and never included in audit findings.

### Documentation and tests
- **No automated UI or screenshot tests.** Interaction coverage is manual via the smoke checklist.
- **No CI configuration is included.** Formatting, check, and unit tests are run manually; live tests are opt-in.
- **Documentation is maintained in two languages by hand.** Automated link/anchor checking is not set up, so PR reviewers should verify cross-links when adding pages.

## 4. Roadmap

Themes are ordered roughly by expected value. None of these items are guaranteed for a specific version.

### Near term (0.2 candidates)
- **Embedded PTY terminal:** real interactive shell inside a GPUI view (PTY allocation, terminal emulation, resize handling) while keeping the command console as a quick alternative.
- **Better logs:** optional timestamps, search/highlight, download, ANSI color support, clear distinction of stdout/stderr, and larger or streaming tail controls.
- **Compose workflow improvements:** “run in Pod” selector, per-stack logs view, `compose up/down` with explicit config/working-directory selection, optional Compose file viewer/editor.
- **Image build:** build from a Dockerfile with context selection and streamed BuildKit/Buildah output.
- **UI polish:** persisted window geometry, keyboard shortcuts for page switching, richer tooltips for icon-only actions, additional theme accents.
- **Localization polish:** plural-aware/English message catalog refinements, additional languages, localized date/number formatting.
- **UI automation:** headless/visual tests for key flows and screenshot generation (including light theme and English captures).

### Mid term
- **Registry and updates:** optional authenticated registries/credential integration, scan cache with TTL and conditional ETags, better multi-arch handling, pull progress streaming, update policy hints (e.g., pinned digests).
- **Container workspace:** file browser with upload/download/edit, container export/import, commit, resource updates on running containers, pause/unpause/kill buttons, “create without start”.
- **Security:** image vulnerability scanning integration (e.g., Trivy/Grype if installed), seccomp/AppArmor/user-namespace checks, audit history and export (JSON/Markdown).
- **Events/audit:** event triggers (toast/desktop notification for die/OOM/health events), persisted activity log with rotation, diagnostics export bundle.
- **Networking/volumes:** connect/disconnect containers to networks, volume backup/restore helpers, usage links between volumes/networks and containers.
- **Cross-platform validation and packaging:** tested macOS/Windows builds (including system theme/locale following), Windows installer/portable ZIP and macOS `.app`/DMG from the reserved `packaging/` templates, Flatpak and additional distro packages.

### Longer term / exploratory
- **Engine API backend option:** optional direct Docker/Podman API mode for streaming stats and events without CLI spawn, while retaining CLI compatibility.
- **Remote engine management:** guided SSH connection setup, context import, connection health checks, maybe a connection test button in the add-profile modal.
- **Multi-engine views:** side-by-side or combined dashboards across Docker and Podman, cross-engine comparisons.
- **Kubernetes:** out of scope for the near term; would be a separate module with its own resource model.
- **Plugin/preset ecosystem:** shareable runbooks, import/export of presets and stack definitions.

## 5. Themes and language

**Current state (v0.1.0):** theme and language switching shipped in the standalone Settings dialog.

- **Themes:** `theme` accepts `system` (default), `dark` (Deep Ocean), or `light` (Morning Mist). Dark and Light apply immediately and persist; Follow system reads the OS window appearance and reacts to live appearance changes. Palette tokens live in `theme.rs` and are read at render time, so switching updates every surface.
- **Languages:** `language` accepts `system` (default), `zh`, or `en`. Follow system treats OS locales starting with `zh` as Chinese and everything else as English. UI labels, dialogs, toasts, engine messages, audit findings, update results, audit/update failure details, and built-in preset names all switch immediately; derived in-memory results are regenerated (snapshot refresh, audit re-run, update re-scan). Historical activity-log entries and toasts keep their recorded language, and user-provided names/presets are not translated.
- **Implementation:** `t("简体中文")` / `tf!("… {} …", args)` / `tr(&str)` lookups into a sorted static English table generated in `src/i18n_en.rs`, backed by `LanguageMode`/`Lang` and `sys-locale`. See [Architecture: Internationalization](architecture.md#57-internationalization-i18nrs-i18n_enrs) and [Theme](architecture.md#53-theme-and-design-tokens).
- **Not yet:** additional languages, plural-aware catalogs, localized date/number formats, live OS-locale watching (theme Follow system is live; language Follow system is sampled on startup/selection), custom themes/accents, and screenshots refreshed for the light/English UI.

## 6. Non-goals

For the foreseeable 0.1.x/0.2 timeframe, Whaler is **not** trying to be:

- A replacement for container daemons, Compose, or Kubernetes control planes.
- A full image vulnerability scanner or runtime security agent (the audit is a configuration heuristic; CVE scanning is planned only as optional integration).
- An IDE, terminal emulator, or file manager (a PTY terminal is a candidate feature, not a wholesale terminal emulator replacement).
- A cloud container registry UI or Kubernetes IDE.
- A cross-engine scheduler/orchestrator; remote engine support is CLI-argument based.

## 7. Versioning and compatibility

- **0.1.x:** patch/minor line focused on correctness, docs, and polish; config schema may gain optional fields with defaults. Breaking config changes should include migration or a documented reset path.
- **0.x minor releases:** may introduce new features and UI changes; release notes should call out config/behavior changes and update both language editions of the docs.
- **Platform support:** Linux is the primary verified platform. macOS/Windows validation is tracked as roadmap work; issues from those platforms are welcome with logs and environment details.
- **Contributions:** new features should include backend tests where logic is non-trivial, both documentation languages updated, and manual smoke notes in the PR description.

# Development Guide

**English** | [简体中文](../zh-CN/development.md)

This guide is for contributors building, testing, debugging, and extending Whaler. It assumes v0.1.0 of the repository.

**Contents**

1. [Before you start](#1-before-you-start)
2. [Toolchain and platform prerequisites](#2-toolchain-and-platform-prerequisites)
3. [Build, run, and profiles](#3-build-run-and-profiles)
4. [Tests](#4-tests)
5. [Manual smoke checklist](#5-manual-smoke-checklist)
6. [Debugging and logging](#6-debugging-and-logging)
7. [Assets and the build script](#7-assets-and-the-build-script)
8. [Code conventions and patterns](#8-code-conventions-and-patterns)
9. [Troubleshooting](#9-troubleshooting)
10. [Cross-platform notes and release checklist](#10-cross-platform-notes-and-release-checklist)
11. [Documentation workflow](#11-documentation-workflow)

---

## 1. Before you start

- Read the [Architecture guide](architecture.md) first if you plan to change state management, async tasks, or backend commands.
- Skim the [User guide](user-guide.md) to understand the UI labels (documented as Simplified Chinese plus English gloss) quoted throughout the code and docs.
- Make sure `cargo test --lib` passes before and after your change.
- UI text is localized through `t()`/`tf!()` with the Simplified Chinese source string as the lookup key. New user-visible strings must be wrapped and added to `src/i18n_en.rs`; never hard-code colors outside `theme.rs` (see [Architecture: i18n](architecture.md#57-internationalization-i18nrs-i18n_enrs) and [theme](architecture.md#53-theme-and-design-tokens)).

## 2. Toolchain and platform prerequisites

### Rust

- Edition 2024 (requires a recent toolchain; verified with `rustc 1.103.0-nightly`).
- `cargo`, `rustfmt` (for `cargo fmt`).
- No extra system dependency for language/theme: `sys-locale` (already in `Cargo.toml`) reads the OS locale; appearance follows GPUI window appearance.

### Linux

GPUI on Linux builds with X11 and/or Wayland support and renders through a GPU backend. A typical Arch/Ubuntu setup needs:

- A running X11 or Wayland session (the app opens a native window).
- Vulkan and/or EGL/OpenGL drivers for your GPU (Mesa/RADV, NVIDIA proprietary, Intel, etc.).
- Development packages commonly needed by GPUI and its text/font stack, such as `libxcb`, `libxkbcommon`, `fontconfig`, `freetype`, `wayland`, `libglvnd`/Vulkan loader, and `pkg-config`/a C/C++ toolchain for build scripts.
- A CJK-capable system font (for example Noto Sans CJK) for Chinese text.

The exact package list for your distribution is maintained in the [GPUI Get Started guide](https://gpui.rs/get-started); if `cargo build` fails in a `-sys` crate (xcb, fontconfig, freetype, wayland, etc.), a development package is missing.

### macOS and Windows

GPUI 0.3 supports both platforms, and the backend avoids Unix-only assumptions (for example, `CREATE_NO_WINDOW` is applied to spawned commands on Windows). Neither platform was validated on real hardware for v0.1.0. When building there, expect to need platform toolchains (Xcode command line tools on macOS; MSVC build tools on Windows) and to verify fonts, window decorations, and CLI discovery. Contributions validating these platforms are welcome.

### Container engines for manual testing

- Docker: a reachable engine (`docker info` succeeds; typically `docker.service` or Docker Desktop).
- Podman: a working `podman` CLI (`podman info` succeeds). Pod features in the UI require a Podman profile.
- Some engine versions require a running `podman machine` (macOS/Windows) or remote connection flags.

## 3. Build, run, and profiles

```bash
cargo build                         # debug binary: target/debug/whaler
cargo run                            # build and launch debug
cargo run --release                 # optimized build and launch
cargo fmt                           # format the workspace
cargo check                         # fast type/warning check
```

`Cargo.toml` profiles:

- `[profile.dev]`: `opt-level = 1` for Whaler; `[profile.dev.package."*"]`: `opt-level = 3` so dependencies (GPUI, renderer, HTTP) stay fast in debug builds.
- `[profile.release]`: `opt-level = 3`, `lto = "thin"`, `strip = true`.

The first build is dependency-heavy (GPUI, renderer, wgpu, ureq/rustls). Subsequent incremental builds are quick.

**Window defaults:** 1520×960 logical pixels, minimum 1320×800, native decorations, app id `whaler`, title “Whaler”. The native title is updated at render time to `Whaler · <page or Settings> — <profile>`.

**Environment variables:**

- `RUST_LOG` controls `env_logger` output. The default filter is `warn`.
- Engine-related environment variables are inherited by child processes (`DOCKER_HOST`, `HTTP_PROXY`, etc., depending on the engine CLI).

## 4. Tests

### 4.1 Commands

```bash
# Pure logic tests (no engine or network required; one network test is ignored by default)
cargo test --lib

# Live engine integration smoke tests (requires running Docker and Podman; creates temporary resources)
cargo test --test live_engines -- --ignored --nocapture

# Optional: live GHCR manifest lookup (requires network access to ghcr.io)
cargo test --lib registry::tests::live_registry_lookup -- --ignored
```

### 4.2 What the unit tests cover

There are **26 passing tests** plus one ignored network test. They live next to the modules they cover behind `#[cfg(test)]` (most under `src/backend/`, with i18n/theme tests at the crate root):

| Module | Tests |
| --- | --- |
| `models.rs` | Human-size parsing and formatting; `RunSpec::args()`/`preview()` construction including quoted commands; timestamp parsing formats |
| `engine.rs` | Docker port-string parsing and baseline port merging; Docker container line parsing (including Compose labels); Podman stats JSON shape; event line parsing for both engines; ANSI stripping |
| `audit.rs` | Clean container scores 100/A; risky container accumulates high findings with a low score and never leaks secret values; sensitive-path boundary matching |
| `config.rs` | `new_profile` argument parsing and default binary; `sanitize` repairs missing active profile, empty binary, invalid refresh interval; legacy configs default `theme`/`language` to `system` and explicit values parse |
| `registry.rs` | Docker official reference normalization; Podman fully qualified reference; GHCR and Quay parsing; dangling references; Bearer challenge parsing; local digest selection; ignored live GHCR lookup |
| `theme.rs` | `ThemeMode` resolution for System/Dark/Light against system dark/light |
| `i18n.rs` | `LanguageMode` resolution; positional `{}` template substitution edge cases |
| `i18n_en.rs` | English table sorted/non-empty, `{}` placeholder count parity for every entry, known translations |

Tests avoid the network and engines by default so CI can run them anywhere. The ignored live registry test uses `ghcr.io/dockur/windows:5.07`; it can fail on networks that block GHCR.

### 4.3 Live engine tests (`tests/live_engines.rs`)

These are ignored by default and must be run explicitly:

- `docker_live_snapshot` and `podman_live_snapshot` call `fetch_snapshot` for local profiles, assert connectivity and non-empty images/networks, inspect up to three containers, run the audit, read logs for up to three containers, and print volume/network/Pod details.
- `podman_pod_create_and_remove` creates a temporary Pod (`whaler-pod-test-<timestamp>`) with a published port, asserts it is listed, and removes it.

They do not delete or modify pre-existing containers or images. If a test fails midway, inspect `podman pod ls` and remove any `whaler-pod-test-*` Pod manually.

### 4.4 Adding tests

- **Parser changes:** add a test with a real sample line/object (Docker and Podman branches if applicable).
- **Audit rules:** construct `ContainerDetail` values via a base helper, apply the risky field, assert on findings/score and that secrets never appear in detail strings.
- **Registry logic:** test reference parsing for new host/port shapes and challenge parsing; keep network tests `#[ignore]`.
- **Config sanitization:** add cases for any new config field defaults/migration.
- **i18n/theme:** add translations to the sorted table (the parity test checks placeholder counts); keep theme resolution pure and tested.

### 4.5 Known test gaps

- No automated UI/widget tests; rendering and interaction are verified manually (both themes and both languages should be spot-checked).
- No tests for `LineStream` process lifecycle (covered indirectly by live/manual use).
- No tests for Docker/Podman remote connection modes.
- No automated check that every CJK literal in source is wrapped in `t()`/`tf!()`; rely on review plus `cargo check`/manual English-mode traversal.

### 4.6 Translation and theme rules

- **Source-string keys:** wrap UI/backend messages with `t("简体中文")` or `tf!("… {} …", args)`; use `tr(...)` for persisted/dynamic strings (for example built-in preset names). Keep placeholders as positional `{}` and pre-format `:?`/`:.1` values at the call site.
- **Translation table:** add the English text to `src/i18n_en.rs` keeping keys sorted and `{}` counts identical. To disambiguate contexts, use a distinct Chinese source string (for example a field label vs. a page title).
- **No raw colors:** read colors through `theme::*` accessors at render time. Never cache an `Rgba` from a theme function across frames or store one in state, or theme switching will not update it. Add new tokens to both `DARK` and `LIGHT` palettes.
- **Generated strings:** eagerly produced strings stored in state (audit findings, update results, snapshot errors, activity entries) use the language at generation time; `set_language_mode` refreshes the snapshot, re-runs audits, and re-scans updates. Historical activity/toast entries intentionally keep their original language.

## 5. Manual smoke checklist

Use a disposable set of containers/Pods or clean up after yourself. Run the debug or release binary against a real Docker or Podman engine and check the following before a release.

### Startup and engines
- [ ] Fresh config (no `~/.config/whaler/config.json`): app opens on Dashboard with Local Docker; or shows the offline card with a readable error if Docker is unavailable. With `theme`/`language` absent the app follows the OS appearance and locale (`zh*` → Chinese, otherwise English).
- [ ] Engine switcher opens below the switcher card; switching to Local Podman resets data, sidebar gains the Pods item, and the title bar updates.
- [ ] Add a connection with empty fields (defaults to Docker); add or switch to a Podman connection; deleting a non-active profile works; deleting the last profile is rejected.
- [ ] Stop the engine (or switch to a bad connection): offline card appears; fix/retry restores data and the event stream resumes.

### Dashboard and containers
- [ ] Metric cards open their pages; engine info matches `docker info`/`podman info`.
- [ ] With at least one running container, the resource chart draws two series after several refreshes; with none, the empty overlay is shown.
- [ ] Container filters/search match expected rows; select-all checkbox affects visible rows; bulk start/stop/restart/delete updates statuses and reports failures.
- [ ] Row start/stop/restart/logs/terminal/delete icons do not open the row detail (propagation stopped).
- [ ] Explicit IDs have unique values (no duplicate-ID warnings/panics while opening overlays).
- [ ] Running a container from the modal with a local image: preview matches the equivalent CLI command; on success the detail view opens with running state, stats, ports, env.
- [ ] Empty image submission shows a validation toast and returns focus to the image field.
- [ ] Enter submits modal forms; Esc cancels/collapses overlays; Ctrl/⌘+A/C/V/X work in inputs.
- [ ] Overview shows environment values masked for secret-like keys; Config shows raw JSON; copy buttons work.
- [ ] Logs: static load works for a container with output; follow toggles on/off without leaving duplicate stream processes (`ps` check optional).
- [ ] Terminal: quick commands work on a running container; command without output shows the no-output message; error output is red; stopped containers show the start banner; copy exec command includes the active profile’s binary/global args.

### Images, volumes, networks, stacks, Pods
- [ ] Image drawer loads detail, truncates long digest chips, copies reference, and “用此镜像运行容器” prefills the run form.
- [ ] Pull suggestion chip fills the field; pull failure produces an error toast and activity entry.
- [ ] Tag and delete confirmations work; volumes/networks can be created and deleted; built-in networks have no delete action.
- [ ] Compose-labeled containers appear under Stacks; start/stop/restart all and service row click-through work.
- [ ] On Podman: create a Pod with default share and a published port; start/stop/restart and delete it. On Docker: Pods page explains Podman-only availability.

### Cleanup, security, updates, events
- [ ] Cleanup estimates update as options are toggled; execution requires confirmation; after pruning the summary refreshes; caution options default off.
- [ ] Security page starts an audit automatically on first visit; stale banner appears after adding/removing a container; findings filter; container chips navigate to details.
- [ ] Update radar handles UpToDate / LocalOnly / Error states gracefully (network permitting, verify a GHCR image as UpToDate or UpdateAvailable); private/unreachable images show errors without freezing the UI.
- [ ] Events prefill loads historical events; pause/resume/reload/clear behave as described; filters/counts update; container event rows open details.

### Settings, palette, and overlays
- [ ] Settings opens as a standalone popup (not a page) from sidebar Preferences → Settings, the sidebar footer card, the engine menu, the offline card, and the command palette; header has Add connection + close; footer has Done; Esc, backdrop click, and X close it; add-connection/new-template modals stack above Settings and return to it when closed.
- [ ] Appearance & language chips: theme Follow system / Dark / Light applies immediately, persists across restart, and updates all surfaces (sidebar, cards, code blocks, buttons, charts, icons) without leftover dark-only colors; language Follow system / Simplified Chinese / English applies immediately across pages, dialogs, toasts, and engine messages, updates the search/terminal placeholders, re-runs an existing audit and update scan, translates built-in preset names, and persists `theme`/`language` in `config.json`.
- [ ] Settings footer shows clickable `Whaler v0.1` on the left; clicking it opens the standalone About popup above Settings, `Esc`/outside click/Close returns to Settings, the upstream URL `https://github.com/whynbnb/whaler` opens in the browser and can be copied, and the palette `关于 Whaler` entry also opens it.
- [ ] Refresh interval chips persist and change the dashboard footer cadence; manual mode stops timed refreshes.
- [ ] Presets: use, delete, and create via “Save as preset”; Dashboard shows the first four; built-in preset names/descriptions switch language while custom ones stay as entered.
- [ ] Command palette opens with Ctrl/⌘+K and top-bar search; navigation and action commands work (Settings opens the dialog); empty query shows 8 commands; Up/Down/Enter/Esc work.
- [ ] Activity drawer lists completed mutating tasks and can be cleared; toasts expire and can be dismissed; existing activity entries keep their recorded language after a language switch.
- [ ] Config file appears at the documented path; corrupting it produces a backup and default startup; old configs without `theme`/`language` start in System/System.

## 6. Debugging and logging

- Logging uses `log` + `env_logger` with default filter `warn`:

  ```bash
  RUST_LOG=info cargo run
  RUST_LOG=gpui=debug,whaler=debug cargo run
  ```

- GPUI platform, renderer, and adapter selection logs come from `gpui_platform_linux` and `gpui_renderer_wgpu` at `info`/`debug`.
- Whaler has only two direct `eprintln!` paths: an invalid config file (`backend/config.rs`, which also writes a backup) and embedded-font registration failure (`assets.rs`). Most user-facing errors are surfaced as toasts/activity entries instead of logs.
- There is no built-in inspector or debug overlay bound in this app. You can enable GPUI’s `inspector` feature and use GPUI’s own facilities if needed, but it is not wired into Whaler.
- For UI state debugging, targeted temporary `eprintln!` calls in listeners/tasks are removed before committing; avoid leaving noisy logs in render paths.

## 7. Assets and the build script

### Icons

- Source folder: `assets/icons/*.svg`.
- `build.rs` runs at build time, lists `.svg` files sorted by name, canonicalizes each path, and writes `$OUT_DIR/embedded_icons.rs` with:

  ```rust
  fn embedded_asset(path: &str) -> Option<&'static [u8]> {
      match path {
          "icons/container.svg" => Some(include_bytes!("/abs/path/assets/icons/container.svg")),
          // …
          _ => None,
      }
  }
  ```

- `cargo:rerun-if-changed=assets/icons` is printed so adding/removing icons triggers regeneration.
- `assets.rs` includes the generated file, implements `AssetSource`, and provides `icon(name) -> Svg`. `icon()` uses `svg().data(bytes)` when found, otherwise `svg().path(path)`; it sets `.flex_none().text_color(theme::text())`.
- **Tint rule:** set `.text_color(color)` directly on the `Svg` (or accept the default neutral color). Do not rely on a parent’s `text_color` to tint an icon. This is a GPUI `Svg` behavior, not a design choice.
- **SVG shape:** icons are rendered as alpha masks and tinted. Use monochrome silhouettes; Lucide icons use a black stroke with no fill. The whale mark is a multi-color Twemoji silhouette rendered as a mask.
- **Application icon and ID:** `assets/app-icon.png` (1024 px master), `assets/app-icon-256.png` (embedded via `include_bytes!` in `assets.rs`), `assets/app-icon.ico`, `assets/app-icon.icns`, and `assets/linux/icons/hicolor/<size>x<size>/apps/me.whynbnb.whaler.png`. `brand_mark` renders the embedded PNG with `img()`; `WindowOptions.icon` receives the decoded RGBA from `assets::window_icon()` on X11. Wayland, X11 `WM_CLASS`, desktop launchers, packages, Windows AUMID, and the macOS bundle all share `APP_ID` (`me.whynbnb.whaler`, defined in `src/lib.rs`). Linux metadata lives in `assets/linux/me.whynbnb.whaler.desktop` (validated with `desktop-file-validate`) and `assets/linux/me.whynbnb.whaler.metainfo.xml` (validated with `appstreamcli validate --no-net`).
- Existing icon names are referenced as string literals in views; there is no compile-time check that a name exists. A missing name falls back to `svg().path(...)`, which returns no bytes from `Assets`, so the icon silently renders nothing. Double-check names when adding icons.

### Fonts

- `assets/fonts/` contains IBM Plex Sans Regular/SemiBold/Italic and JetBrains Mono Regular/Bold.
- `assets.rs` embeds them via `include_bytes!` and registers them in `load_fonts(cx)` using `cx.text_system().add_fonts(...)`; failures print a warning and the app continues with fallback fonts.
- Font family names used in styles: `IBM Plex Sans` and `JetBrains Mono` (`theme::FONT_SANS`, `theme::FONT_MONO`).
- CJK text relies on operating system fonts, but `theme::sans_font()` pins an explicit sans-serif `FontFallbacks` chain (`theme::CJK_SANS_FALLBACKS`: Noto Sans CJK, Source Han Sans, WenQuanYi Micro Hei, PingFang SC, Microsoft YaHei, …) so Chinese never falls back to a serif face. The root view in `app.rs` calls `.font(theme::sans_font())`; child `.font_family(...)` overrides inherit the fallback chain. Bundling a CJK font would add many megabytes; keep that in mind if the UI must work on systems without CJK fonts.

## 8. Code conventions and patterns

### General

- Format with `cargo fmt`. Keep `cargo check` free of warnings.
- Backend functions are synchronous and return `Result<T, String>` for user-facing errors; user-facing messages are localized through `t()`/`tf!()` (Simplified Chinese source keys, English table lookup). Engine stderr is preserved in error strings and summarized by `first_line`/`ellipsize` for toasts.
- Frontend strings are localized the same way (no bare Chinese literals outside the translation table keys and canonical built-in preset data in `Preset::defaults()`). Code identifiers, comments, and documentation are English; commit messages are English (for example `feat: …`, `docs: …`, `fix: …`).
- Theme: read colors only via `theme::*` semantic functions; never hard-code `rgb(...)` outside `theme.rs` or store theme colors in state.
- Avoid adding new dependencies without a clear need; the dependency graph is already sizeable due to GPUI and rustls.

### GPUI interaction rules

- Any element with `.on_click`, `.on_mouse_down`, `.hover`-only interactivity, `.track_scroll`, or `.track_focus` needs an explicit `.id(...)`. Use stable ids for static controls (“modal-close”, “tb-run”) and indexed/formatted ids for list rows (`format!("container-row-{i}")`).
- Inside click listeners use `cx.listener(|this, event, window, cx| { … })`. When a clickable control sits inside a clickable row, call `cx.stop_propagation()` first.
- Overlay panels must stop click propagation so overlay-level close handlers do not fire when clicking inside the panel.
- Visual text color is inherited by child divs, but **SVG icons need explicit `.text_color(...)`**. Buttons/helpers in `widgets.rs` already apply semantic colors; hand-written icons should pass a theme color.
- Use the shared widgets (`btn_*`, `pill*`, `state_pill`, `kv_row`, `code_block`, etc.) rather than introducing new one-off button styles. Rounded corners, text sizes, and spacing are mostly in the 8–16 px / 10–22 px ranges; match neighboring views.
- Long lists use scroll containers (`overflow_y_scroll` + `.id`), not GPUI `uniform_list`; this keeps variable-height content simple. Very long event/log lists are capped before rendering.

### State and async rules

- Never block the foreground thread with CLI or HTTP work; wrap it in `cx.background_spawn` or `run_task`.
- Any new background flow that updates the entity must use `WeakEntity::update` and ignore the error. State captured before the await must be re-validated (compare `generation` for snapshots, `epoch` for profile-scoped work, ids for focus/drawer payloads).
- New modal inputs must be registered with `track_modal_inputs` (or equivalent subscriptions) so `Change`/`Submit`/`Cancel` behave consistently and subscriptions are dropped on close.
- Do not hold borrows of `self` across `cx.spawn` closures; clone inputs/profile/ids first.
- When adding a mutation task, ensure it increments `pending_tasks` (or uses `run_task`) and that `finish_task`/the custom finish path decrements it exactly once, even on errors.
- Streams must be stopped when no longer needed (`stop_events`, `close_focus`, `load_focus_logs`, `switch_focus_tab` leaving Logs, modal/profile switches). `LineStream` also stops in `Drop`.

### Backend rules

- Docker and Podman output differences belong in `backend/engine.rs`; keep UI code free of engine-specific parsing.
- Parse JSON defensively: fields may be missing, null, or differently typed across engine versions. Use the `vstr`/`vi64`/`vbool`/`parse_json_stream` helpers and fallbacks.
- Never include secret environment values in errors, audit findings, or activity logs.
- When adding an operation, keep the argument vector separate from display quoting; only `RunSpec::preview`/`shell_quote` format commands for humans.
- Update the unit tests and the CLI matrix docs together with backend changes.

### Documentation rules

- UI strings and docs: the app UI supports Simplified Chinese and English plus Follow system; both localizations must be updated together (wrap new strings with `t()`/`tf!()` and add them to `i18n_en.rs`). Documentation is bilingual.
- Any user-visible or architectural change must be reflected in **both** `docs/en/*` and `docs/zh-CN/*` in the same commit. Root READMEs summarize and link to the detailed docs.
- Keep cross-document anchors and relative links working. The documentation hubs (`docs/README.md`, `docs/en/README.md`, `docs/zh-CN/README.md`) link to every guide.

## 9. Troubleshooting

### Build failures

- **Missing system libraries / pkg-config errors:** install the development packages required by GPUI for your distribution (X11/Wayland, xkbcommon, fontconfig, freetype, Vulkan loader, etc.).
- **Linker errors in `aws-lc-sys` / `ring` / TLS crates:** ensure a C compiler and `cmake`/`perl` (as required by the crate build scripts) are available. These come from the `ureq` rustls stack.
- **Edition 2024 errors:** update Rust; the crate uses the 2024 edition and recent GPUI APIs (for example `let` chains and `gen` is a reserved keyword, so variables use names like `generation`).
- **Out-of-date icons after adding SVGs:** `build.rs` watches `assets/icons`; if a stale build cache is suspected, run `cargo clean -p whaler` or touch `build.rs` and rebuild.

### Runtime issues

- **Language or theme looks stale after switching:** all colors must be read from `theme::*` during render, and generated strings stored in state are only refreshed by re-running their producer (snapshot refresh, audit, update scan). Existing activity/toast entries keep their original language by design.
- **A string appears in Chinese in English mode:** the source literal was not wrapped with `t()`/`tf!()` or is missing from `src/i18n_en.rs` (lookup falls back to the Chinese key). Add it to the table and rebuild.
- **Follow system picks the wrong theme/language:** theme reads `window.appearance()` (on Linux via the XDG desktop portal / X11; on macOS NSAppearance); language reads `sys_locale::get_locale()` at startup and when selecting Follow system. Pick Dark/Light or Chinese/English explicitly, or check the OS locale.
- **Window fails to open on Linux:** verify `WAYLAND_DISPLAY` or `DISPLAY` is set for the process and that a GPU driver is available. Run with `RUST_LOG=info` to see GPUI’s compositor/GPU logs. Under X11-only sessions, ensure the `x11` feature is enabled in `Cargo.toml` (it is by default via `gpui_platform` features); same for `wayland`.
- **Chinese text renders as boxes, serif, or looks inconsistent:** install a sans-serif CJK system font (for example Noto Sans CJK SC). The bundled fonts cover Latin only; `theme::CJK_SANS_FALLBACKS` lists the sans-serif CJK families Whaler tries before cosmic-text's default fallback.
- **Icons are invisible after adding/changing one:** check the name spelling, that the SVG is in `assets/icons`, and that `.text_color(...)` is set on the `Svg`. Rebuild so `build.rs` picks it up.
- **A modal opens but typing has no effect:** ensure the first input received `pending_focus` (set via `focus_input` in the open helper) and that the input has `track_focus` (TextInput render already does). Test Enter/Esc bindings with `WhalerInput` key context.
- **Clicks on a child control also trigger the parent row:** call `cx.stop_propagation()` in the child listener.
- **Engine shows offline:** run the exact binary/global args from the profile in a terminal (`docker info`, `podman info`) with the same environment. Check socket permissions, Docker Desktop/daemon state, and Podman machine/connection settings.

### Registry/update issues

- **All Docker Hub checks time out:** the app process itself cannot reach `registry-1.docker.io` / `auth.docker.io`. Configure network/proxy access for the environment that launches Whaler.
- **GHCR works but a private image says unauthorized:** the update radar reuses direct `auths` entries from standard Docker/Podman auth files. Check that `docker login` / `podman login` actually stored an auth entry for that registry (credential helpers and custom proxies are not supported), then try **仓库登录** on the Images page or re-login.
- **Rate limiting:** reduce scan frequency; HTTP 429 is mapped to a rate-limit message.

### Test issues

- **Live tests fail to connect:** ensure the engine CLI works for the current user and no test profile conflicts exist. Docker tests use `Profile::local(EngineKind::Docker)`; Podman tests use `Profile::local(EngineKind::Podman)`.
- **Live registry test fails/times out:** it is ignored by default and needs access to `ghcr.io`; skip it on restricted networks.
- **Temporary Pods remain after an interrupted Podman test:** `podman pod ls` and `podman pod rm -f whaler-pod-test-*`.

## 10. Cross-platform notes and release checklist

### Cross-platform notes

| Area | Linux | macOS | Windows |
| --- | --- | --- | --- |
| Windowing | X11/Wayland features enabled; verified on KDE Wayland | GPUI native; untested | GPUI native; untested |
| Shortcuts | `ctrl-*` bindings used (plus `cmd-*` variants accepted) | `cmd-*` bindings work (Ctrl variants may also be accepted depending on keymap) | `ctrl-*` bindings |
| Engine binaries | `docker` / `podman` expected in PATH | May live in `/usr/local/bin`, `/opt/homebrew/bin`, or Docker Desktop paths; set custom binary explicitly | May be `docker.exe` / `podman.exe` or full paths; console windows hidden |
| Config location | `~/.config/whaler/config.json` (via `dirs`) | `~/Library/Application Support/whaler/config.json` | `%APPDATA%\whaler\config.json` |
| System theme/locale | `window.appearance()` (XDG portal on Wayland; X11 fallback) and `sys-locale` (`LANG` etc.) | `NSAppearance` + macOS locale via `sys-locale`; follow-system untested on hardware | GPUI window appearance + Windows locale via `sys-locale`; untested on hardware |
| Fonts | Explicit sans-serif CJK fallback chain (Noto Sans CJK etc.), system fonts required | PingFang SC / Hiragino Sans GB in fallback chain; untested | Microsoft YaHei UI / YaHei in fallback chain; untested |
| Packaging | AppImage, `.deb`, pacman packages via `scripts/package-linux.sh`; user-level `scripts/install-linux.sh`; AppStream + hicolor + desktop entry | Reserved template in `packaging/macos/Info.plist`; no `.app`/DMG build yet | Reserved template in `packaging/windows/whaler.rc`; no installer/manifest build yet |

### Linux packaging

Release artifacts are built by `scripts/package-linux.sh [all|appimage|deb|pacman ...]` into `dist/` (git-ignored):

- **Application ID:** `me.whynbnb.whaler` is defined once as `APP_ID` in `src/lib.rs` and must match `assets/linux/me.whynbnb.whaler.desktop`, `assets/linux/me.whynbnb.whaler.metainfo.xml`, the hicolor icon name, `packaging/arch/PKGBUILD`, the deb `Package` field, the Windows AUMID (`cx.set_app_identity`), and the macOS bundle identifier.
- **AppImage:** staged from the release binary with `packaging/appimage/AppRun`; `appimagetool` is taken from `APPIMAGETOOL`, `PATH`, or downloaded to `~/.cache/whaler-packaging` and run with `APPIMAGE_EXTRACT_AND_RUN=1` (no FUSE required).
- **Deb:** assembled with `tar` + `ar` (no `dpkg-deb` needed), installs `/usr/bin/whaler`, desktop entry, AppStream metainfo, hicolor icons, and `copyright`; `packaging/deb/postinst`/`postrm` refresh desktop/icon/AppStream caches. The `libc6 (>= …)` dependency is derived from the binary’s actual GLIBC symbol versions with `objdump`.
- **pacman:** `packaging/arch/PKGBUILD` (package name `me.whynbnb.whaler`) builds from a source archive of the working tree (tracked + untracked, ignored files excluded) via `makepkg --cleanbuild`; the script rewrites `pkgver`/`pkgrel` from `Cargo.toml`/`PKGREL`.
- **Portable binary:** the deb/AppImage inherit the glibc requirement of the binary you package. On a rolling-release host (for example Arch with glibc 2.44) that raises the deb’s `libc6` floor and limits AppImage portability. Build the binary on an older baseline (for example Ubuntu 24.04, glibc 2.39) and pass `WHALER_BIN=/path/to/whaler` to `scripts/package-linux.sh` for broadly compatible deb/AppImage artifacts; the pacman package always builds natively from source.
- **Windows/macOS:** templates are reserved under `packaging/windows/` (`whaler.rc`) and `packaging/macos/` (`Info.plist`); they are not built or validated yet.

### Pre-release checklist

- [ ] `cargo fmt --check`
- [ ] `cargo check` with zero warnings
- [ ] `cargo test --lib` passes
- [ ] Optional on a machine with engines: live tests pass (`docker_live_snapshot`, `podman_live_snapshot`, `podman_pod_create_and_remove`)
- [ ] Manual smoke checklist completed on the target platform(s), including Settings popup, all three theme modes, and both UI languages
- [ ] README and docs updated in both English and Chinese; screenshots refreshed if UI changed
- [ ] Version references updated (`Cargo.toml`, `APP_VERSION` is derived from `CARGO_PKG_VERSION`, docs)
- [ ] No test containers, Pods, `~/.config/whaler` fixtures, or temporary logs left behind
- [ ] `cargo build --release` succeeds and the binary launches on a clean config
- [ ] `desktop-file-validate assets/linux/me.whynbnb.whaler.desktop` and `appstreamcli validate --no-net assets/linux/me.whynbnb.whaler.metainfo.xml` pass
- [ ] `scripts/package-linux.sh` produces AppImage, `.deb`, and `.pkg.tar.zst` in `dist/`, and each package installs/launches with the `me.whynbnb.whaler` desktop entry and icon

There is no CI workflow checked in yet. A minimal pipeline would run `cargo fmt --check`, `cargo check`, and `cargo test --lib` on Linux (plus optional build jobs on macOS/Windows). Live engine tests should stay opt-in and run on a self-hosted/privileged runner or manual release gate.

## 11. Documentation workflow

- **Languages:** keep `README.md` (English, default) and `README.zh-CN.md` (Chinese) in sync, each with the centered hero artwork at the very top followed by the language link. Detailed guides live under `docs/en/` and `docs/zh-CN/` with identical file names (`user-guide.md`, `security-and-updates.md`, `architecture.md`, `development.md`, `roadmap.md`).
- **Hubs:** `docs/README.md` is the top-level documentation hub; `docs/en/README.md` and `docs/zh-CN/README.md` are language-specific tables of contents.
- **Screenshots:** stored in `docs/screenshots/` and referenced relatively from docs (`../screenshots/<name>.png`) and from root READMEs (`docs/screenshots/<name>.png`). Refresh screenshots when UI layout changes. README hero artwork lives at `docs/images/hero.png`.
- **UI labels in English docs:** quote the Simplified Chinese label and add an English gloss in parentheses or italics; both forms correspond to labels the app can display depending on the language setting.
- **Versioning:** docs describe the current released version in the repository. When making a breaking change, update docs, code, tests, and (if applicable) the roadmap in one commit.

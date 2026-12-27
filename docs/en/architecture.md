# Architecture

**English** | [简体中文](../zh-CN/architecture.md)

This document describes how Whaler v0.1.0 is structured internally: the state model, rendering approach, async task and stream machinery, the Docker/Podman CLI adapter, persistence, and practical recipes for extending the codebase.

**Contents**

1. [Overview and design goals](#1-overview-and-design-goals)
2. [Technology stack and repository map](#2-technology-stack-and-repository-map)
3. [Process and threading model](#3-process-and-threading-model)
4. [State model](#4-state-model)
5. [Rendering pipeline](#5-rendering-pipeline)
6. [Backend data model and configuration](#6-backend-data-model-and-configuration)
7. [Engine CLI matrix](#7-engine-cli-matrix)
8. [Async workflows](#8-async-workflows)
9. [Registry update radar design](#9-registry-update-radar-design)
10. [Security audit engine](#10-security-audit-engine)
11. [Extension recipes](#11-extension-recipes)
12. [Trade-offs and future evolution](#12-trade-offs-and-future-evolution)

---

## 1. Overview and design goals

Whaler is a single-process GPUI desktop application with a blocking, CLI-driven backend running on background threads. The design optimizes for:

- **Engine parity** — one UI for Docker and Podman despite differing output formats and capabilities.
- **Responsiveness** — no CLI process or HTTP request ever runs on the UI thread; GPUI renders from in-memory state.
- **Explicitness** — every mutation is a visible command/argv operation with an activity entry, a toast, and a refresh.
- **Low operational footprint** — no sidecar daemon, database, or network listener; one JSON config file.
- **Hackability** — small modules with plain data structures, synchronous backend functions, and view code colocated by page.

Non-goals for v0.1.0 include embedded PTY terminals, Compose file parsing/deployment, image building, and Kubernetes integration.

## 2. Technology stack and repository map

| Layer | Choice |
| --- | --- |
| Language | Rust, edition 2024 |
| UI framework | GPUI 0.3 (`gpui`), GPUI Platform 0.3 with `x11` and `wayland` features |
| GPU rendering | Provided by GPUI (wgpu/Vulkan on Linux in the verified environment; Metal on macOS, DX11/wgpu on Windows) |
| HTTP client | `ureq` 3.6 (rustls, JSON feature) with a 7 s global timeout for the registry radar |
| Serialization | `serde` + `serde_json` for config, CLI JSON, and tests |
| Time | `chrono` |
| Config directory | `dirs` 6 |
| System locale | `sys-locale` 0.3 (drives the Follow system language option) |
| CLI quoting | `shell-words` 1.1 (global args, run command tokenization) |
| Text editing | `unicode-segmentation` (grapheme-aware cursor movement) |
| Logging | `log` + `env_logger` (default filter `warn`) |

```
.
├── build.rs                  # Scans assets/icons and generates embedded_icons.rs
├── Cargo.toml / Cargo.lock
├── README.md / README.zh-CN.md
├── LICENSE
├── assets/
│   ├── fonts/                # IBM Plex Sans (Regular/SemiBold/Italic), JetBrains Mono (Regular/Bold)
│   ├── icons/                # Lucide SVGs + whale.svg
│   ├── linux/                # me.whynbnb.whaler .desktop + metainfo.xml + hicolor icon theme
│   ├── app-icon.png          # 1024 px master app icon (PNG/ICO/ICNS siblings)
│   └── app-icon-256.png      # Embedded app icon (in-app brand mark + X11 window icon)
├── docs/                     # Bilingual documentation, images/hero.png, and screenshots
├── packaging/
│   ├── arch/PKGBUILD         # me.whynbnb.whaler Arch package recipe
│   ├── appimage/AppRun       # AppImage launcher script
│   ├── deb/                  # postinst/postrm maintainer scripts
│   ├── windows/              # Reserved Win32 resource template (not built yet)
│   └── macos/                # Reserved Info.plist bundle template (not built yet)
├── scripts/
│   ├── install-linux.sh      # User-level Linux install: binary, desktop entry, metainfo, icons
│   └── package-linux.sh      # Builds AppImage, .deb, and pacman package into dist/
├── tests/live_engines.rs     # Ignored live Docker/Podman smoke tests
└── src/
    ├── main.rs               # Logging, asset source, key bindings, window creation, boot
    ├── lib.rs                # APP_ID/APP_NAME constants + library module exports
    ├── app.rs                # Whaler state, Page/Modal/Drawer/Toast models, root Render impl
    ├── actions.rs            # All state transitions, async tasks, streams, refresh logic
    ├── assets.rs             # AssetSource, embedded fonts/app icon, icon() helper (data-first SVG)
    ├── theme.rs              # ThemeMode + Deep Ocean / Morning Mist palettes, semantic color tokens, fonts
    ├── i18n.rs               # LanguageMode, t()/tr()/tf! helpers, language resolution
    ├── i18n_en.rs            # Generated sorted English translation table + tests
    ├── charts.rs             # Canvas-drawn resource chart, score ring, sparkline
    ├── widgets.rs            # Buttons, pills, cards, checkboxes, toggle, inputs, kv rows, code blocks
    ├── input.rs              # Custom single-line TextInput entity + element + input handler
    ├── views/
    │   ├── mod.rs            # Page dispatch
    │   ├── chrome.rs         # Sidebar, engine menu, top bar, loading, offline, toasts, search box
    │   ├── overlays.rs       # Modal shells and all modal contents; drawer
    │   ├── dashboard.rs
    │   ├── containers.rs
    │   ├── container_detail.rs
    │   ├── images.rs / volumes.rs / networks.rs / stacks.rs / pods.rs
    │   ├── cleanup.rs / security.rs / updates.rs / events.rs
    │   ├── settings.rs       # Standalone Settings popup (appearance/language, engines, refresh, presets)
    │   ├── about.rs          # Standalone About popup (version, upstream URL, highlights, config, credits)
    └── backend/
        ├── mod.rs
        ├── models.rs         # Domain types, sizes/time parsing, formatting, RunSpec, presets, AppConfig
        ├── engine.rs         # CLI runner, parsers, engine operations, snapshot, streams args
        ├── audit.rs          # Offline rule engine and scoring
        ├── registry.rs       # Reference parsing, Registry v2 requests, concurrent update checks
        ├── stream.rs         # LineStream: long-running child process + reader threads
        └── config.rs         # Config loading/saving/sanitizing, profile/preset factories
```

The crate is split into `lib` + binary so backend logic and helpers can be tested without opening a window (`cargo test --lib`). `main.rs` is the only binary entry point.

## 3. Process and threading model

```
┌──────────────────────────────────────────────────────────────────────────┐
│ GPUI foreground thread                                                   │
│  ├─ Whaler entity state, view tree, event listeners                      │
│  ├─ foreground tasks (cx.spawn / WeakEntity::update)                     │
│  ├─ 300 ms ticker (on_tick): stream polling, toast expiry, auto refresh  │
│  └─ render() → view tree → GPU canvas, text shaping, SVG alpha masks     │
└───────────────▲──────────────────────────────────────────────┬───────────┘
                │ WeakEntity::update(result)                   │ background_spawn(blocking)
                │                                              ▼
┌───────────────┴──────────────────────────────────────────────────────────┐
│ GPUI background executor (thread pool)                                   │
│  ├─ fetch_snapshot: CLI invocations (info, ps, images, networks, …)      │
│  ├─ run_task closures: start/stop/remove/pull/rename/prune/create …      │
│  ├─ inspect_container / inspect_image / logs / exec                      │
│  ├─ check_updates: scoped workers (≤ 6) → registry HTTP + tokens         │
│  └─ audit: sequential inspect + offline rules                            │
└──────────────────────────────────────────────────────────────────────────┘
                ▲ read lines (Mutex<Vec<String>>)
┌───────────────┴──────────────────────────────────────────────────────────┐
│ LineStream OS threads (one per active stream, plus 2 reader threads)     │
│  ├─ docker/podman events (follow)                                        │
│  └─ docker/podman logs --follow (at most one container focus)            │
└──────────────────────────────────────────────────────────────────────────┘
```

Key rules:

- **UI state is only mutated on the foreground thread.** Background work returns plain `Send` data (`Snapshot`, `Result<String, String>`, `Vec<UpdateResult>`, `AuditReport`, `ContainerDetail`, etc.). Foreground closures call `WeakEntity::update(cx, |this, cx| …)`.
- **Every foreground closure is fallible and ignored when the entity/window is gone.** The ticker loop stops when `WeakEntity::update` fails.
- **Refreshes use a generation counter.** Each `refresh_all` increments `generation`; a finished snapshot is applied only if its captured generation still equals the current value.
- **Profile-scoped work uses an epoch counter.** `epoch` increments on engine switch. Event prefill, audit, update scans, and single-image rechecks drop their results if the epoch changed. Update results, audit, events, history, and focus are also cleared on switch.
- **Mutation tasks are counted.** `pending_tasks` gates auto-refresh and feeds the top-bar “N 项任务中” indicator.
- **Streams are polled, not pushed through channels.** Reader threads append lines to a shared bounded `Vec<String>`; the 300 ms ticker consumes new lines using per-stream cursor indices (`event_seen`, `focus.log_seen`).

The ticker is started once in `Whaler::boot` (called right after window creation):

```rust
cx.spawn(async move |this, cx| loop {
    cx.background_executor().timer(Duration::from_millis(300)).await;
    let alive = this.update(cx, |this, cx| this.on_tick(cx)).is_ok();
    if !alive { break; }
}).detach();
```

## 4. State model

`Whaler` (in `src/app.rs`) is a single GPUI entity implementing `Render`; every view is a method on `Whaler` or a free helper that builds GPUI elements from `&Whale` + `Context<Whaler>`. There is no separate view-model layer.

### 4.1 `Whaler` fields

| Group | Fields | Notes |
| --- | --- | --- |
| Configuration | `config: AppConfig` | Persisted; includes `active_profile`, `theme`, and `language`. `active()` falls back to first enabled / first profile. |
| Snapshot | `snapshot: Snapshot`, `initial_loaded`, `loading`, `refreshing`, `last_updated`, `generation` | `loading` is true only before the first snapshot; `refreshing` drives top-bar accent. |
| Scheduling | `pending_tasks`, `next_auto_refresh`, `epoch` | See threading rules. `next_auto_refresh` is an `Instant`. |
| History | `cpu_history: VecDeque<f32>`, `mem_history: VecDeque<u64>` | Capacity 48; appended in `apply_snapshot`. |
| Page navigation | `page: Page` | 11 pages; defaults to Dashboard. Settings is a popup, not a `Page`. |
| Search/filter | `query`, `search_input: Entity<TextInput>`, `_search_sub`, `container_filter`, `image_filter`, `events_filter`, `audit_filter` | One shared page search input; query is cleared on navigation, opening a container, and profile switch. |
| Container selection/focus | `selected_containers: HashSet<String>`, `focus: Option<ContainerFocus>`, `terminal_sub: Option<Subscription>` | Focus owns the terminal `Entity<TextInput>` and its subscription. |
| Updates | `updates: HashMap<String, UpdateResult>`, `updates_scanning`, `updates_last_scan` | Key = `"{image.id}|{image.reference()}"`. |
| Audit | `audit: Option<AuditReport>`, `audit_loading`, `audit_errors` | In memory; profile epoch guarded. |
| Events | `events: Vec<EventItem>`, `event_stream: Option<LineStream>`, `event_seen`, `events_following` | Newest first; capped at 500. |
| Cleanup | `cleanup_sel: CleanupSelection` | UI-only; not persisted. |
| Overlays | `engine_menu_open`, `settings_open`, `about_open`, `modal: Modal`, `modal_subs: Vec<Subscription>`, `drawer: Option<Drawer>`, `pending_focus: Option<FocusHandle>` | One modal, one drawer; engine menu, Settings dialog, and About dialog are independent booleans; About stacks above Settings and modals stack above both. |
| Appearance sync | `appearance_sub: Option<Subscription>`, `applied_theme_mode: Option<ThemeMode>` | OS appearance observer (registered on first render) and last mode applied to window chrome. |
| Feedback | `toasts: Vec<Toast>`, `toast_seq`, `activity: Vec<ActivityEntry>` | IDs are monotonically increasing (`u64`). |

`Page` is an enum (`Dashboard`, `Containers`, `Images`, `Volumes`, `Networks`, `Stacks`, `Pods`, `Cleanup`, `Security`, `Updates`, `Events`) with helper methods `title`, `subtitle`, `icon`, `nav_id`, and constants for sidebar groups. `title`/`subtitle` resolve their text through `i18n::t` on every render.

### 4.2 `ContainerFocus`

Owned by `Whaler::focus` while a container detail page is open:

- `id`, `tab` (`Overview | Logs | Terminal | Config`)
- `detail: Option<ContainerDetail>`, `detail_loading`, `detail_error`
- logs: `logs: String`, `log_loading`, `log_loaded`, `log_error`, `follow`, `log_stream: Option<LineStream>`, `log_seen: usize`, `log_scroll: ScrollHandle`
- terminal: `terminal_input: Entity<TextInput>`, `terminal_lines: Vec<TerminalEntry>`, `terminal_running: bool`, `terminal_scroll: ScrollHandle`
- `config_scroll: ScrollHandle`

Scroll handles are retained so stream polling can call `scroll_to_bottom()` and so scroll position survives re-renders. When the focus is closed (`close_focus`), any log stream is stopped (killed and reaped), the terminal subscription is dropped, and the focus is set to `None`.

### 4.3 Modals and subscriptions

`Modal` is a cloned enum of modal payloads:

| Variant | Payload | First focused input |
| --- | --- | --- |
| `Run(RunModal)` | 11 `Entity<TextInput>` fields + restart policy + 4 toggles | Image |
| `Pull(PullModal)` | reference input | Reference |
| `CreateVolume(CreateVolumeModal)` | name, driver, labels inputs | Name |
| `CreateNetwork(CreateNetworkModal)` | name, subnet, gateway inputs; `driver: String`; `internal: bool` | Name |
| `CreatePod(CreatePodModal)` | name, ports, share inputs | Name |
| `AddProfile(AddProfileModal)` | name, binary, args inputs; `kind: EngineKind` | Name |
| `Rename(RenameModal)` | id + name input | Name |
| `TagImage(TagImageModal)` | source + target input | Target |
| `Confirm(ConfirmModal)` | title, message, confirm label, danger flag, `ConfirmAction` | none |
| `Palette(PaletteModal)` | input + selected index | Palette input |

Because modal payloads contain `Entity` handles, rendering clones the modal value and reads live input values through `input.read(cx).value()`. Input subscriptions are stored in `modal_subs`, which is cleared whenever a modal opens or closes:

- `Change` → reset palette selection to 0 and `cx.notify()` so previews and validation update live.
- `Submit` (Enter) → `submit_modal(cx)`.
- `Cancel` (Esc) → `close_modal(cx)`.
- `Up` / `Down` → `palette_move(±1, cx)` (ignored outside the palette because they only mutate a `Palette` modal).

`open_*` helpers construct inputs, assign the modal, register subscriptions, and set `pending_focus`. At the very start of `Render::render` the pending handle is taken and passed to `window.focus(&handle, cx)`. This sidesteps the lack of a `Window` in many state-transition closures (notably palette execution and async task completions) and guarantees consistent autofocus for the first field.

The Settings dialog is **not** a `Modal` variant: it is `settings_open: bool` with its own renderer `render_settings_modal` in `views/settings.rs` (id `settings-panel`). The About dialog is likewise a root-level boolean overlay (`about_open: bool`, `render_about_modal` in `views/about.rs`, ids `about-overlay`/`about-panel`), opened by the clickable **Whaler v0.1** badge in the Settings footer or palette action `act:about`, and rendered above Settings and below `Modal`. `open_settings` closes the engine menu and drawer and clears `about_open`; `close_overlay` closes modal → About → Settings → drawer → engine menu → container focus in that order, so closing About returns to Settings when it was open. Forms launched from Settings (add connection, run container/new template) stack above both and return to the open Settings dialog when closed.

`ConfirmAction` centralizes destructive actions so the generic confirm modal can dispatch them after confirmation:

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

### 4.4 Drawers, menus, and palette

- `Drawer`: `Image { image, detail, loading, error }`, `Volume(Volume)`, `Network(Network)`, `Pod(Pod)`, `Activity`. Image detail loading is an async task started by `open_image_drawer`; other drawers are purely data already in the snapshot.
- Engine menu: `engine_menu_open` is a boolean. The menu is rendered as a root-level overlay (`render_engine_menu`) positioned under the switcher, with a full-window click catcher, so it is not clipped by sidebar scroll containers.
- Palette: commands are generated on demand by `palette_items()` and filtered by `palette_filtered(cx)` using the live input value. With an empty query only the first 8 items are returned; with a query every whitespace-separated term must match the lowercase concatenation of title, subtitle, category, and id. Execution is a static id match (`nav:*`, `act:*`). `act:settings` calls `open_settings`; Settings is also listed under the Settings category alongside `act:add-profile`; `act:about` opens About under the Help category.
- Settings dialog: opened by `open_settings` from the sidebar Preferences item/footer card, engine menu, offline card, or palette. Its overlay catches outside clicks to close; the panel stops propagation; `Esc` closes it via `close_overlay` (or returns to it when a stacked modal closes first).

### 4.5 Search input subscription

`Whaler::new` creates the shared `search_input` and subscribes to its events: `Change` updates `query` when it differs, and `Cancel` clears both. Programmatic resets use `TextInput::set_value_silent` so no `Window` is required; that method still emits `Change` and `notify`, which is harmless because the handler checks for equality.

## 5. Rendering pipeline

### 5.1 Root composition

`impl Render for Whaler`:

1. Calls `sync_theme(window, cx)`: on first render it registers `cx.observe_window_appearance(...)`; on every render it reconciles the persisted `theme` mode (setting/clearing the platform window appearance when the mode changed and reading `window.appearance()` in Follow system mode) and calls `theme::set_variant(...)` when the resolved palette changed. This runs before any element is built so all `theme::*` reads in this frame see the right palette.
2. Consumes `pending_focus` and calls `window.focus`.
3. Updates the native window title: `Whaler · {page title, About, or Settings} — {active profile name}`. `APP_VERSION` (`src/app.rs`) is built from `CARGO_PKG_VERSION_MAJOR` + `CARGO_PKG_VERSION_MINOR`, so the UI displays `v0.1`; `UPSTREAM_URL` in `src/lib.rs` is `https://github.com/whynbnb/whaler`.
4. Builds the root `div` with:
   - `key_context("WhalerRoot")`, action listeners for `OpenPalette`, `RefreshEngine`, `CloseOverlay`;
   - relative positioning, full size, theme background/text/font, hidden overflow;
   - children in order: sidebar, main column (top bar + page), engine menu overlay (when open), drawer overlay (when present), Settings dialog overlay (when `settings_open`), About dialog overlay (when `about_open`), modal overlay (when present), toasts.
5. Overlays use `absolute().inset_0()` and rely on document order for stacking. Full-screen overlays call `.occlude()` so hitboxes behind them (including scrollable containers) no longer receive mouse/scroll events — scrolling the About dialog never scrolls the Settings dialog behind it, and scrolling Settings never scrolls the page. Panels stop click propagation so outside-click handlers on overlays only fire on the dimmed area.

### 5.2 Page dispatch

`views/mod.rs::render_page` gates on onboarding/offline state:

- Before the first snapshot (`!initial_loaded`), a loading page is shown.
- If the engine is offline after loading, an offline card is shown; its **Open connection settings** button opens the Settings dialog (which remains available on every page because it is rendered by the root, not by page dispatch).
- Otherwise dispatch: Dashboard, Containers (list or detail depending on `focus`), Images, Volumes, Networks, Stacks, Pods, Cleanup, Security, Updates, Events.

View methods have the shape `fn render_xxx(&self, cx: &mut Context<Self>) -> AnyElement`. They are `&self` because all interaction happens through `cx.listener` closures that receive `&mut Whaler` at event time. Elements are composed with GPUI’s Tailwind-like `Styled`/`FluentBuilder` API; `AnyElement` is used at module boundaries to keep heterogeneous children simple.

### 5.3 Theme and design tokens

`theme.rs` exposes semantic color functions returning `Rgba` backed by the active runtime palette:

- `ThemeMode` (`System` default, `Dark`, `Light`; serde lowercase) is persisted in `AppConfig.theme`. `ThemeVariant` (`Dark | Light`) is the resolved palette; `resolve_variant(mode, system_dark)` is pure and unit-tested. `apply_mode`/`set_variant`/`variant` update/read a process-global `AtomicU8` (safe because GPUI renders and mutates UI state on the main thread).
- **Deep Ocean** (dark) keeps the original low-glare palette; **Morning Mist** (light) uses near-white surfaces, slate text, and a darker teal accent for contrast. Both define background layers (`bg`, `sidebar`, `surface`, `surface2`, `surface3`, `surface_hover`), borders, text levels, accents and soft variants, plus semantic helpers such as `code_bg`/`code_text`, `overlay`, `nav_active_bg`/`nav_active_border`, `accent_surface`, `hero_bg_start`/`hero_bg_end`/`hero_border`, `brand_end`/`brand_ink`, `error_text`, `engine_color(kind)`, `grade_color(score)`, and `state_color`/`state_soft`.
- `sync_theme` in `Render::render` resolves the mode against `window.appearance()`; Follow system registers `cx.observe_window_appearance` and reacts to OS changes. Explicit Dark/Light call `cx.set_window_appearance(Some(...))` once per mode change; Follow system clears the override with `None`. Switching from Settings calls `set_theme_mode` → persist config → `apply_theme` → `cx.notify()`, so the next render reads the new palette everywhere (including canvas paint closures).
- UI fonts are `IBM Plex Sans`; monospace is `JetBrains Mono`. Hard-coded `rgb(...)` colors are avoided outside `theme.rs`; `input.rs` selection uses `theme::accent().opacity(0.35)`. A small set of shared widgets lives in `widgets.rs`:

- `make_btn` + convenience constructors (`btn_primary`, `btn_secondary`, `btn_ghost`, `btn_soft_sm`, `btn_danger`, `btn_danger_ghost`, small variants)
- `icon_btn`, `icon_btn_disabled`, `pill`, `pill_icon`, `state_pill`, `dot`, `checkbox`, `toggle`
- `input_box(Entity<TextInput>, mono, height)`, `labeled_field`, `info_row`, `kv_row`, `code_block`, `empty_state`, `brand_mark`, `kind_tile`

Clickable elements always carry an explicit `.id(...)` (GPUI requires an id for `on_click`). Page-level lists use formatted ids such as `format!("container-row-{i}")`; static controls use stable string ids so GPUI’s interaction state remains attached across frames.

### 5.4 Assets, fonts, and the SVG tint rule

- **Icons:** `build.rs` scans `assets/icons/*.svg`, sorts them, and writes `$OUT_DIR/embedded_icons.rs` containing a `match` from `"icons/<name>.svg"` to `include_bytes!(<absolute path>)`. `cargo:rerun-if-changed=assets/icons` triggers regeneration when the directory changes. Adding an icon is just dropping an SVG into the folder and rebuilding.
- **Asset source:** `Assets` implements `AssetSource` and returns embedded bytes for icon paths. The `icon(name)` helper prefers `gpui::svg().data(bytes)` (rendering directly from bytes) and falls back to `svg().path(...)`; it also applies `.flex_none().text_color(theme::text())`.
- **Why explicit `text_color` matters:** GPUI’s `Svg` element reads `style.text.color` from its **own** resolved style when painting; icon color is not inherited from a parent `div().text_color(...)` the way text is. `icon()` therefore sets a default color, and call sites use `.text_color(color)` on the `Svg` (or rely on the neutral default for decorative icons). When adding an icon inside a colored tile/button, call `icon(name).size(...).text_color(color)`.
- **Icon format:** Lucide icons in `assets/icons` are generated with `stroke="#000000"` and `fill="none"`, rendered as alpha masks and tinted by GPUI. The whale mark is a Twemoji SVG used the same way (dashboard watermark). Monochrome alpha masks mean only silhouette matters; multi-color SVGs will render as single-color masks.
- **Application icon and identity:** `assets/app-icon-256.png` is embedded as `APP_ICON_ASSET` (`branding/app-icon.png`) for the `img()`-based `brand_mark` and decoded by `assets::window_icon()` into an RGBA buffer passed to `WindowOptions.icon` (X11 `_NET_WM_ICON`). Wayland ignores that field; the compositor maps `app_id = "me.whynbnb.whaler"` to the installed `me.whynbnb.whaler.desktop` and its `hicolor` icons (`me.whynbnb.whaler.png`, 16–512 px). `src/lib.rs` defines `APP_ID = "me.whynbnb.whaler"` and `APP_NAME = "Whaler"`; `main.rs` uses them for `WindowOptions.app_id` and `cx.set_app_identity(APP_ID, APP_NAME)` (Windows AUMID). `assets/app-icon.png` is the 1024 px master; `.ico`, `.icns`, and `assets/linux/icons/hicolor/` are generated from it. `assets/linux/me.whynbnb.whaler.metainfo.xml` provides AppStream metadata (validated with `appstreamcli validate --no-net`).
- **Fonts:** `assets.rs` embeds IBM Plex Sans Regular/SemiBold/Italic and JetBrains Mono Regular using `include_bytes!`. `load_fonts(cx)` calls `cx.text_system().add_fonts(...)` once in `main`. CJK glyphs use the OS fonts, but the root view applies `theme::sans_font()` (IBM Plex Sans plus an explicit `FontFallbacks` chain: Noto Sans CJK SC/TC/JP/KR/HK, Noto Sans SC, Source Han Sans, WenQuanYi Micro Hei, PingFang SC, Hiragino Sans GB, Microsoft YaHei, Noto Sans, DejaVu Sans). The explicit chain prevents cosmic-text from selecting a serif CJK face for Chinese text; no CJK font is bundled.
- **Theme:** two runtime-switchable palettes (“Deep Ocean” dark and “Morning Mist” light) plus Follow system; see [5.3](#53-theme-and-design-tokens).

### 5.5 Custom text input (`input.rs`)

Whaler does not use a platform text field. `TextInput` is a GPUI entity that implements `Focusable`, `EntityInputHandler`, and `Render`; a private `TextElement` implements `Element` to shape, paint, and hit-test the text.

Supported behavior:

- UTF-16 ↔ UTF-8 range conversion for IME composition and selection (verified for multi-byte text); grapheme-aware cursor movement (`unicode-segmentation`).
- Mouse click-to-place, drag selection, shift-click selection, double-click is treated as ordinary clicks (no word selection).
- Actions and bindings: `Backspace`, `Delete`, `Left`, `Right`, `SelectLeft/Right`, `SelectAll`, `Home`, `End`, `Paste`, `Cut`, `Copy`, `ShowCharacterPalette`, `Submit` (Enter), `Cancel` (Esc), `Up`, `Down`.
- Paste replaces line breaks with spaces (single-line field). Cut/copy/paste use GPUI clipboard access.
- Emits `InputEvent::{Change, Submit, Cancel, Up, Down}`.
- Visual styling comes from the wrapper (`input_box` sets font family, size, color); placeholder uses `theme::faint()`, selection uses a translucent accent, and the cursor is accent-colored and only drawn when focused.
- `set_value` (needs `Window`), `set_value_silent` (no `Window`), and `set_placeholder` update content/placeholder programmatically (language switching refreshes persistent input placeholders).

Limitations: single-line values have no horizontal scrolling (the shaped line is clipped by the element bounds); `multiline(true)` renders one shaped line per `\n` with per-line cursor/selection mapping and Enter inserting a newline (used by the Compose YAML editor), but there is no syntax highlighting, line wrapping control, horizontal scrolling for very long lines, undo/redo, or word-wise cursor movement.

Key bindings are registered in `main.rs` under the `"WhalerInput"` context, with both `cmd-*` and `ctrl-*` variants for editing shortcuts so Linux/Windows and macOS work identically. Global bindings (`cmd/ctrl-k`, `cmd/ctrl-r`) use no context; `Esc` maps to `CloseOverlay` in the `"WhalerRoot"` context when focus is not inside an input.

### 5.6 Canvas charts (`charts.rs`)

- `resource_chart(cpu, mem)` paints on a `canvas` sized to its parent: four horizontal grid lines, CPU and memory area fills, two stroke paths, and latest-point markers. CPU is scaled to `max(10, max_value) * 1.15`; memory to its observed max × 1.12. Paths are built with `PathBuilder::fill/stroke` and painted via `window.paint_path`; solid markers use `window.paint_quad(quad(...))`.
- `score_ring(score, color)` draws a 96-segment track and a proportional arc, plus an end tick.
- `sparkline(values, color)` is available for future stat cards (currently used only by shared code paths; the dashboard legend shows numeric values).
- Canvas closures capture copied data (`Vec<f32>`, `Vec<u64>`) so no state is shared with the render thread.

### 5.7 Internationalization (`i18n.rs`, `i18n_en.rs`)

- `LanguageMode` (`System` default, `Zh`, `En`; serde lowercase) is persisted in `AppConfig.language`; `Lang` (`Zh | En`) is the resolved UI language stored in a process-global `AtomicU8`. `resolve_language(mode, system)` is pure and unit-tested. `system_language()` calls `sys_locale::get_locale()` and treats locales starting with `zh` as Chinese, everything else as English.
- **Source strings are the keys:** UI code calls `t("简体中文")` (constant strings), `tf!("模板 {} 个", count)` (positional `{}` formatting; translates the template, then substitutes arguments) or `tr(&runtime_string)` (lookup for persisted/dynamic strings such as built-in preset names) from `crate::i18n`. `t` returns the source string unchanged in Chinese mode and looks it up in `i18n_en::translate` in English mode. `tf!` is a declarative macro exported at the crate root; it evaluates arguments with `format!("{}", arg)` and calls `format_template`, which only supports positional `{}` placeholders (format specs are pre-formatted at the call site).
- `i18n_en.rs` holds a sorted `static EN: &[(&str, &str)]` table of 840+ entries generated from the translation catalogue and looked up by binary search. Unit tests assert the table is sorted, non-empty, has matching `{}` counts per entry, and translates known strings. All user-visible strings across views, modals, backend errors, audit findings, update messages, engine command labels, and placeholder text are wrapped; comments/code identifiers remain English.
- `Whaler::new` calls `i18n::set_language(config.language)` **before** creating the shared `search_input` so its placeholder uses the saved language. `set_language_mode` persists the config, applies the language, updates persistent placeholders (search and container terminal), refreshes the snapshot (regenerating engine error prefixes and prune labels), re-runs an existing security audit, and re-scans an existing update radar so eagerly generated messages use the new language. Existing activity-log entries and toasts keep the language in which they were recorded.
- Built-in presets are stored in canonical Simplified Chinese and translated at render time with `tr(...)`; custom presets and profile names are user data and are never translated.
- Tests for i18n/theme/config live in `i18n.rs`, `i18n_en.rs`, `theme.rs`, and `backend/config.rs` (language resolution, template substitution, sorted table, placeholder parity, theme-mode resolution, legacy-config defaults).

## 6. Backend data model and configuration

### 6.1 Domain types (`backend/models.rs`)

| Type | Key fields | Notes |
| --- | --- | --- |
| `EngineKind` | `Docker`, `Podman` | Serialized lowercase; `binary()`, `display()`, `supports_pods()`, `accent()` |
| `Profile` | `id`, `name`, `kind`, `binary`, `args: Vec<String>`, `enabled` | `exec_args()` trims and drops empty args |
| `RunSpec` | image/name/ports/env/volumes/command/restart/network/working_dir/memory/cpus/privileged/auto_remove/publish_all | `args()` builds argv; `preview(&Profile)` shell-quotes for display |
| `Preset` | `id`, `name`, `description`, `spec: RunSpec`, `builtin` | Four built-ins generated by `Preset::defaults()` in canonical Chinese; display translates built-in names via `tr()` |
| `AppConfig` | `profiles`, `active_profile`, `refresh_secs`, `presets`, `theme: ThemeMode`, `language: LanguageMode` | Serde defaults allow partial/older files; `theme`/`language` default to `system` |
| `Port` | `host_ip`, `host_port`, `container_port`, `protocol` | `short()`, `host_binding()`, `public()` |
| `Container` | id, name, image, image_id, command, state, status, health, created/created_ts, ports, labels, networks, mounts, size, pod | `project()` / `service()` read Compose labels from both engines; `is_running()`, `is_active()`, `state_label()`, `ports_text()` |
| `ContainerDetail` | id/name/image/image_id, command/entrypoint, created, state flags, pid/exit/error/times, health, restart_count, user, working_dir, hostname, env, labels, ports, mounts, networks, `host: HostPolicy`, raw JSON | Built from inspect; see `inspect_container` |
| `HostPolicy` | network/pid/ipc/uts/userns modes, privileged, readonly_rootfs, auto_remove, memory, nano_cpus, pids_limit, cap_add/drop, security_opt, restart policy/max, runtime, log_driver, shm_size, publish_all | Subset used by audit and overview |
| `Image` | id, repo, tag, digest, repo_digests, size_bytes, created/_ts, containers | `reference()`, `is_dangling()`, `local_digest()`, `update_key()` |
| `ImageDetail` | id, repo_tags/digests, created, size, os/arch, author, env, cmd/entrypoint, working_dir, exposed_ports, labels, layers, raw | `inspect_image` |
| `Volume` | name, driver, scope, mountpoint, created, labels, options, raw | |
| `Network` | id, name, driver, scope, subnet, gateway, internal, ipv6, created, labels, containers, raw | |
| `Pod`, `PodContainer` | id, name, status, created, infra_id, containers, networks, labels, raw | Podman only |
| `EngineInfo` | connected, kind, versions, os, arch, cpus, mem_total, kernel, host, driver, cgroup, root_dir, runtime, log_driver, network_backend, rootless, counts, error, warnings | |
| `ContainerStats` | id, name, cpu_percent, mem_usage/limit/percent, net/block I/O, pids | |
| `DiskUsageRow` | kind, label, total_count, active, size/reclaimable bytes + text | |
| `EventItem` | time, nanos, type, action, actor_id, name, image, attributes | Docker/Podman normalized |
| `Snapshot` | info, containers, images, volumes, networks, pods, stats, disk, errors | Helpers `container(id)`, `stats_for(id)` match by full id, prefix, or name |

Helper functions include `short_id` (strips `sha256:`, takes 12 chars), `parse_human_size`, `parse_pair`, `format_bytes`, `parse_timestamp`, `parse_epoch_value`, `humanize_epoch`, `relative_from_epoch`, and `shell_quote`.

**Size parsing nuance:** `parse_human_size` accepts decimal units (`kB/MB/GB/TB`) and binary units (`KiB/MiB/GiB/TiB`), strips suffixes such as ` (42%)`, and treats `N/A`/`-` as zero. `format_bytes` always formats using decimal units. This means values parsed from Docker’s binary `KiB` output and re-formatted by Whaler use decimal labels; sizes are for display, not accounting.

**Relative time:** less than one minute → “刚刚” *(just now)*; under one hour → minutes; under 24 hours → hours; otherwise days. These labels and state labels are resolved through `t()` at call/render time, so they follow the active language.

### 6.2 Configuration lifecycle (`backend/config.rs`)

- `config_dir()` = `dirs::config_dir()/whaler` (fallback `.whaler`); `config_path()` = `config_dir()/config.json`.
- `load_config()` reads and deserializes JSON. On parse failure it prints a warning, copies the raw text to `config.invalid.json`, and returns `AppConfig::default()`.
- `sanitize()` runs on every load: empty profile list → defaults; empty `binary` → engine default; missing active id → first enabled profile or first profile; refresh interval other than `0` or `2..=120` → 5. Missing `theme`/`language` fields are handled by serde defaults (`system`); unknown enum values fail parsing like any invalid JSON.
- Theme and language changes call `save_config` immediately from `set_theme_mode`/`set_language_mode`.
- `save_config()` creates the directory, pretty-prints JSON, and writes the file. Failures are surfaced as toast text at the call site.
- `new_profile()` parses global args with `shell_words::split`, falling back to whitespace splitting; id is `<kind>-<unix millis>`.
- `new_preset()` creates user presets with id `tpl-<unix millis>`, `builtin: false`.

Defaults after a fresh start:

```
profiles        docker-local ("Local Docker", docker, [], true),
                podman-local ("Local Podman", podman, [], true)
active_profile  docker-local
refresh_secs    5
theme           system
language        system
presets         tpl-nginx, tpl-postgres, tpl-redis, tpl-uptime-kuma
```

## 7. Engine CLI matrix

`backend/engine.rs` owns all engine commands. `base_command(profile)` constructs `Command::new(binary)` with global args; on Windows it adds `CREATE_NO_WINDOW`. `run_raw(profile, &args)` captures stdin-null/stdout/stderr and returns trimmed stdout or an error string (stderr preferred, then stdout, then exit code). `run_owned` wraps owned argument vectors.

### 7.1 Commands by operation

| Operation | Docker | Podman | Parsing / notes |
| --- | --- | --- | --- |
| Engine info | `info --format '{{json .}}'` | `info --format json` | Mapped into `EngineInfo` (see User guide 4.5) |
| List containers | `ps -a --no-trunc --size --format '{{json .}}'` | `ps -a --no-trunc --size --format json` | Docker: one JSON object per line; Podman: JSON array. `IsInfra` entries are skipped for Podman. |
| Inspect container | `inspect <id>` | `inspect <id>` | First JSON element parsed; raw JSON pretty-printed. |
| Stats | `stats --no-stream --no-trunc --format '{{json .}}'` | `stats --no-stream --no-trunc --format json` | Only called when at least one container is running. CPU/memory/IO percent and pairs parsed into numbers. |
| Disk usage | `system df --format '{{json .}}'` | `system df --format json` | Missing Build Cache row synthesized as zero. |
| Images | `images --digests --format '{{json .}}'` | `images --digests --format json` | Podman `Digest` normalized from `RepoDigests` when needed. |
| Image inspect | `image inspect <id>` | `image inspect <id>` | First element; raw pretty JSON. |
| Pull image | `pull <ref>` | `pull <ref>` | Output summarized to last few lines for toast. |
| Remove image | `rmi [-f] <target>` | `rmi [-f] <target>` | UI uses `force = false`. |
| Tag image | `tag <source> <target>` | `tag <source> <target>` | |
| Volumes | `volume ls --format '{{json .}}'` + `volume inspect <chunks of 80>` | `volume ls --format json` | Docker: lines then batched inspect for labels/options/created/raw. Podman: array fields + raw item JSON. |
| Create volume | `volume create --driver <d> [--label …] <name>` | same | Labels comma/newline split. |
| Remove volume | `volume rm [-f] <name>` | same | UI uses force=false. |
| Networks | `network ls --format '{{json .}}'` + `network inspect <chunks of 80>` | `network ls --format json` | Docker inspect adds subnet/gateway/created/containers/raw. Podman parses lowercase fields and `subnets[]`. Scope fixed to `local` for Podman. |
| Create network | `network create --driver <d> [--subnet] [--gateway] [--internal] <name>` | same | |
| Remove network | `network rm <name>` | same | |
| Pods | — | `pod ls --format json` | Docker returns empty list without invoking CLI (`supports_pods()` guard). |
| Create Pod | rejected client-side | `pod create --name <n> [--share <s>] [--publish …]` | |
| Pod actions | rejected | `pod start\|stop\|restart <id>` | UI exposes start/stop/restart. |
| Remove Pod | rejected | `pod rm -f <id>` | UI passes force=true. |
| Container action | `start\|stop\|restart\|pause\|unpause\|kill <id>` | same | UI uses start/stop/restart; bulk helper reuses it. |
| Remove container | `rm [-f] <id>` | same | Single/bulk UI use force=true. |
| Rename container | `rename <id> <new>` | same | |
| Run container | `run -d [flags] <image> [cmd…]` | same | Flags per `RunSpec::args()` order. |
| Logs | `logs --tail N <id>` / `logs --tail N --follow <id>` | same | ANSI stripped for static and followed lines. |
| Exec | `exec <id> /bin/sh -c <cmd>` | same | Non-interactive. |
| Events stream | `events --format '{{json .}}' --since <epoch>` | `events --stream --format json --since <epoch>` | LineStream; normalized by `parse_event_line(kind, line)`. |
| Recent events | `events --since <start> --until <now> --format '{{json .}}'` | `events --stream=false --since <start> --until <now> --format json` | Used for 120-minute prefill; sorted newest first. |
| Prune | `container prune -f`, `image prune -f`, `image prune -a -f`, `volume prune -f`, `network prune -f`, `builder prune -f` | same | `PruneKind::args()`. |

### 7.2 Container list normalization

Docker rows (`parse_docker_container`):

- `Names` is a comma-separated string; the first name is used.
- `State` is lowercased (`running`, `exited`, `created`, `paused`, `restarting`, `dead`, `removing`).
- `CreatedAt` is parsed with formats including `%Y-%m-%d %H:%M:%S %z %Z`, `%Y-%m-%d %H:%M:%S %z`, and RFC 3339; relative display falls back to `RunningFor`.
- `Ports` strings such as `0.0.0.0:8080->80/tcp, [::]:8080->80/tcp, 80/tcp` are parsed into `Port` values, deduplicated, and both published and exposed entries are kept.
- `Labels` is split on commas into `k=v` pairs (values containing commas are truncated at the comma; Compose project/service keys are unaffected in practice).
- `HealthStatus` values `none`/empty are discarded.
- `Networks` is split on commas; `Mounts` is kept as a list of strings.

Podman rows (`parse_podman_container`):

- `Names` is an array; `Command` can be an array or string.
- `Created` is an epoch (or ISO-like string in older versions), parsed via `parse_epoch_value`; `CreatedAt` is used as the human string when non-numeric.
- `Ports` is normally an array of `{host_ip, host_port, container_port, protocol, range}`, with support for a Docker-API-style object map. Port ranges are expanded.
- `Size` is formatted from `rwSize` (preferred) or `rootFsSize`.
- `Labels`/`Networks`/`Mounts` may be objects/arrays/strings; all are normalized.
- Infra containers flagged with `IsInfra` are excluded from the container list.

Sorting (`sort_containers`): state rank `running(0), restarting(1), paused(2), created(3), exited(4), dead(5), other(6)`, then creation timestamp descending, then name.

### 7.3 Container inspect normalization

`inspect_container(profile, id, baseline_ports)` runs `inspect <id>`, parses the first element, and fills fields with defensive fallbacks:

- `Config.Env` array → `(key, value)` pairs split at the first `=`.
- `Config.Labels` object → sorted pairs.
- `Mounts[]` → `MountInfo { kind, name, source, destination, mode, rw }`.
- Networks: `NetworkSettings.Networks` map when present; otherwise a single attachment named after `HostConfig.NetworkMode` (this is how Podman’s `pasta` mode appears) using top-level `IPAddress`/`Gateway`/`MacAddress`.
- Ports: `HostConfig.PortBindings` provides published bindings; if none exist, `Config.ExposedPorts` become exposed-only entries. `merge_baseline_ports` then merges the list snapshot: a published baseline mapping replaces an exposed-only entry for the same container port/protocol (or is appended when missing), while an exposed-only baseline entry is added only if no mapping exists for that container port. Exact duplicates are skipped. This keeps Podman published ports visible in the detail view and audit when inspect omits bindings.
- `HostConfig` values are copied into `HostPolicy` with defaults for missing/null fields; restart policy from `RestartPolicy.Name`/`MaximumRetryCount`.
- Empty `Config.User` displays as `root (默认)`.
- Timestamps starting with `0001-01-01` or empty become `—`; other times are parsed to local `YYYY-MM-DD HH:MM:SS`.
- Raw JSON is pretty-printed from the inspect response (unwrapping a single-element array).

### 7.4 Image, volume, and network parsing notes

- **Images:** Docker listing provides 12-char ids and `Digest` directly; Podman ids are full 64-char hex and `Digest` may be an image id, so `RepoDigests` are used to find a `sha256:` digest. Dangling images have repo/tag `<none>` or empty. The image list is sorted dangling-last, then by repo and tag.
- **Volumes:** Podman list entries are already detailed (`CreatedAt` parsed and humanized). Docker list is enriched using batched `volume inspect`; raw JSON comes from the inspect object; if batch inspect fails, the brief row still renders.
- **Networks:** Docker list is enriched using batched `network inspect`; subnets are joined with `, `, first gateway is stored, attached container names come from the `Containers` map. Podman reads lowercase JSON keys (`name`, `id`, `driver`, `created`, `subnets`, `internal`, `ipv6_enabled`, optional `containers`/`labels`).
- **Pods:** `pod ls --format json` gives id, name, status, created, infra id, containers (id, names, status), networks (strings or objects), labels. Raw JSON is the pretty-printed list item.

### 7.5 Engine info mapping

- Docker: `ServerVersion`, `OSType` + `OperatingSystem`, `Architecture`, `NCPU`, `MemTotal`, `KernelVersion`, `Name`, `Driver`, `CgroupVersion`/`CgroupDriver`, `DockerRootDir`, `DefaultRuntime`, `LoggingDriver`, network plugins (prefers non-built-in names, falls back to the first three), `SecurityOptions` for rootless, counts, warnings. `ApiVersion` is left empty.
- Podman: `version.Version`/`APIVersion`, OS from `version.Os` + distribution, `host.arch` normalization, `host.cpus`, `host.memTotal`, `host.kernel`, `host.hostname`, `host.security.rootless`, `store.graphDriverName`/`graphRoot`, cgroup version + manager, `host.ociRuntime.name`, `host.logDriver`, `host.networkBackend`, and `store.containerStore`/`imageStore` counts.
- Errors are trimmed to at most 420 characters (`clean_engine_error`).

### 7.6 Snapshot fetch

`fetch_snapshot(profile)` is sequential and defensive:

1. `engine_info`; if not connected, push the error and return immediately (all lists empty).
2. Containers, images, volumes, networks — each failure is stored as a first-line error in `snapshot.errors` without aborting the rest.
3. Pods only for Podman.
4. Stats only if any container has `state == "running"`.
5. Disk usage.

The Dashboard does not currently surface `snapshot.errors` as a banner; partial failures are visible as missing sections. The offline card handles the primary “engine unreachable” path.

### 7.7 Streams (`backend/stream.rs`)

`LineStream::spawn(profile, args)`:

- Spawns the CLI with piped stdout/stderr and null stdin.
- Starts one reader thread per pipe; each line is pushed to a shared `Vec<String>` capped at `MAX_LINES = 4000` (when the cap is reached, the oldest half is drained).
- `snapshot()` clones the current lines; the consumer keeps its own cursor.
- `is_running()` calls `try_wait()`; `stop()` kills and reaps the child.
- `Drop` stops the child, preventing leaked processes when `Whaler` is dropped or replaced.

Log lines are cleaned with `clean_log_line` (ANSI escape stripping and trailing `\r` removal). Error output written to stderr by the engine is included in the same buffer (for logs, that means engine error text appears in the log view if the process reports one).

## 8. Async workflows

### 8.1 Boot sequence

`main.rs` creates the window and whaler entity, then calls `whaler.update(cx, |w, cx| w.boot(cx))`:

1. `refresh_all(cx)` — increments generation, marks loading, schedules the snapshot on the background executor.
2. `start_events(true, cx)` — stops any existing stream, clears events, attaches the follow stream since “now”, and spawns a background `recent_events(profile, 120)` prefill guarded by `epoch`.
3. `start_ticker(cx)` — starts the 300 ms loop.

### 8.2 Refresh

```
refresh_all(cx)
  profile = active                               (missing → error toast)
  generation += 1; refreshing = true; loading = !initial_loaded
  next_auto_refresh = now + max(secs, 2) or +30s when manual
  cx.spawn:
     snap = background_spawn(fetch_snapshot(profile))
     this.update:
        if this.generation == captured {
            apply_snapshot(snap, cx)
        }
```

`apply_snapshot`:

1. Sets `refreshing=false`, `loading=false`, `initial_loaded=true`, `last_updated=now`, replaces `snapshot`.
2. If this refresh transitioned offline → connected and no event stream/events exist, calls `start_events(true)`.
3. Prunes `selected_containers` to ids still present.
4. Appends total CPU% (sum of stats, normalized to clear `-0.0`) and total memory bytes to history; trims to 48.
5. If connected and a container focus exists and its id/name still exists in the snapshot, triggers `reload_focus_detail`.
6. `cx.notify()`.

`refresh_now` calls `refresh_all` and additionally reloads a static logs snapshot if the Logs tab is open and not following.

### 8.3 Generic task path

```
run_task(title, cx, op: FnOnce(&Profile) -> Result<String, String>)
  pending_tasks += 1
  cx.spawn:
    result = background_spawn(op(&profile))
    this.update: finish_task(title, result, cx)
```

`finish_task` decrements `pending_tasks`, records an activity entry, shows a toast (success or error, first line ellipsized), and calls `refresh_all`. Partial-failure results (for example bulk delete where some items failed) arrive as `Err("成功 N 个，失败 M 个：…")` and are shown as error toasts while still triggering a refresh.

Tasks built on `run_task`: image pull (from modal), create volume/network/Pod, rename container, tag image, delete/remove single and bulk containers, remove image/volume/network/Pod, stop-all, prune-many, single pulls (generic `run_task` only from the Pull modal; update pulls use dedicated tasks). Custom task paths exist where follow-up behavior is needed.

### 8.4 Run container

`start_run(spec)` (custom task):

1. `pending_tasks += 1`, schedule next auto-refresh 8 s out, notify.
2. Background: `engine::run_container(profile, spec)` → `run -d …`, returns the container id (stdout trimmed).
3. Foreground `finish_run`:
   - success: activity + toast, switch to Containers, clear selection/filter/search, `open_container(id, Overview)` (which starts detail inspect and terminal input creation), then `refresh_all`.
   - error: activity + error toast; no navigation.

The UI never streams `docker run` pull progress; long image pulls keep the task counter active.

### 8.5 Update pulls

- `pull_single_update(image)`: removes the image’s map entry only on success, records activity/toast, refreshes.
- `pull_all_updates(refs)`: clears the whole map before starting, pulls sequentially, builds a combined success/partial-failure result, then routes through `finish_task`.
- `recheck_single_update(image)`: runs `check_image_update` for one image, inserts/replaces its map entry under the epoch guard, sets `last_scan` if unset.

### 8.6 Focus, logs, terminal, inspect

- `open_container(id, tab)`: stops any existing log stream; creates a terminal `TextInput` and subscribes to its `Submit` (→ `exec_terminal`); builds `ContainerFocus`; sets page to Containers and clears query; starts `reload_focus_detail`; switches to the requested non-overview tab.
- `reload_focus_detail`: sends `inspect_container` for `focus.id` with baseline ports from the snapshot; result is applied only if `focus.id` is unchanged. Loading state is only shown when no detail exists yet, so auto-refresh reloads are silent.
- `switch_focus_tab`:
  - leaving Logs stops the stream and resets follow/cursor;
  - entering Logs always calls `load_focus_logs` (fresh static snapshot);
  - entering Terminal sets `pending_focus` to the terminal input.
- `load_focus_logs`: stops any stream, sets loading, runs `container_logs(profile, id, 500)`; replaces `logs` with the result plus trailing newline, or records `log_error`.
- `toggle_log_follow`: if following → `load_focus_logs`; otherwise stops the previous stream, spawns `LineStream` for `logs --tail 500 --follow <id>`, clears logs/cursor, and sets `follow=true`. Spawn failure records an error and a toast.
- `on_tick` log handling consumes new lines, appends cleaned lines, trims the buffer from the front when it exceeds 260,000 characters down to roughly 200,000 at the next newline, scrolls to bottom, and marks follow off if the process exited.
- `exec_terminal`: ignores empty commands and submissions while `terminal_running`; appends a `Command` entry, clears the input silently, scrolls, and launches `exec_in_container`. Output empty → “（命令执行成功，无输出）”; errors are appended as `Error`. Lines are trimmed to the newest 200 once they exceed 240.

### 8.7 Events lifecycle

- `stop_events` takes the stream, stops it, clears `events_following` and `event_seen`.
- `attach_event_stream(profile)` spawns the follow process since now.
- `start_events(prefill, cx)` stops and clears, attaches if the engine is not known-offline, and optionally spawns the 120-minute prefill. Prefill events are appended, sorted newest-first, deduplicated by `(time, timeNano, actorId, action)` (only identical adjacent entries after sorting), and truncated to 500.
- `toggle_events_follow`: if following → stop (keep events); else → `start_events(true)` (restart and replace).
- Live events arrive in `on_tick`: parsed with `parse_event_line(kind, line)` and inserted at index 0, capped at 500. When the process exits, the stream is dropped and follow is turned off.
- Because the dashboard card shows paused status when not following, pausing is visible outside the Events page.

### 8.8 Other async flows

- Image drawer: `image inspect` via `inspect_image`; results apply only if the drawer still shows the same image id.
- Audit: described in [section 10](#10-security-audit-engine).
- Update scan: `scan_updates` → `registry::check_updates(images)` on background; results mapped by key under epoch guard; toast summarizes counts.
- Events after reconnect: `apply_snapshot` starts events only if the previous snapshot was disconnected, no stream exists, and the event list is empty.

## 9. Registry update radar design

Detailed protocol behavior is documented in [Security audit & update radar](security-and-updates.md#part-2--image-update-radar). Architectural summary:

- Pure functions in `registry.rs`: `parse_image_ref`, `fetch_remote_digest`, `check_image_update`, `check_updates`, plus small helpers for percent encoding, Bearer challenge parsing, token retrieval, and error shortening.
- No shared HTTP agent across checks: `make_agent()` configures a 7 s global timeout and non-error HTTP statuses per image, isolating slow registries and token flows.
- `check_updates` uses `std::thread::scope`, an `AtomicUsize` index, and a `Mutex<Vec<Option<UpdateResult>>>` to keep input order with at most 6 workers.
- The UI stores results keyed by `image.id|reference`; it never stores raw tokens or HTTP responses, and nothing is cached between scans or across restarts.
- Network I/O is blocking and runs exclusively on background tasks (`scan_updates`, `recheck_single_update`); images are cloned into the background closure so the snapshot can change independently.

## 10. Security audit engine

`backend/audit.rs` contains pure data transformations:

```
audit_containers(&[ContainerDetail]) -> AuditReport {
    score, grade, grade_label(), grade_color(), containers: Vec<ContainerAudit>,
    findings: Vec<Finding>, high, medium, low, scanned_at
}
```

- Each container is evaluated independently into a `Vec<Finding>`; penalty is summed and clamped at 100.
- Findings carry severity, category, title, detail, recommendation, and penalty; they clone `container_id` and `container_name` so the report is self-contained and survives without the live snapshot.
- Containers are sorted by ascending score; findings by severity, penalty descending, then container name; the global list is a flattened, sorted copy of per-container findings.
- The overall score is the rounded mean of container scores (100 for zero containers). Grades A–E follow the thresholds documented in the feature guide.
- The UI computes staleness itself by comparing report container ids/count with the current snapshot. The report does not store a configuration hash.
- Unit tests cover a clean container (score 100/A), a deliberately risky container (multiple high findings, score < 30, secrets not leaked into detail strings), and sensitive path boundary behavior.
- Findings are generated in the active UI language (all titles/details/recommendations go through `t`/`tf!`); switching language re-runs an existing audit report so its stored strings match the new language.

## 11. Extension recipes

### 11.1 Add a page

1. Add a variant to `Page` in `app.rs`, implement `title`, `subtitle`, `icon`, `nav_id` (translate text with `t(...)`), and add it to `Page::PRIMARY_NAV` or `INSIGHT_NAV`.
2. Add sidebar badge logic in `views/chrome.rs::render_sidebar` if needed.
3. Optionally add top-bar actions in `chrome.rs::topbar_actions` (use the `Page::…` match arm).
4. Create `views/<page>.rs` with `impl Whaler { pub(crate) fn render_<page>(&self, cx: &mut Context<Self>) -> AnyElement }` and register the module in `views/mod.rs`; add a dispatch arm in `render_page`.
5. Add a palette entry: `Page::nav_id` makes the page appear in `palette_items` automatically once it is in one of the navigation slices; add execution handling for its `nav_id` in `palette_execute`.
6. If the page needs shared page search, use `self.render_search_box(cx)` and filter with `self.query`; clear behavior is already handled by `navigate`.
7. Add tests for any backend helper and update the bilingual user guide.

### 11.2 Add a top-bar action or palette command

- **Button:** add `btn_primary(...)`/`btn_secondary(...)` with a unique id and an `on_click(cx.listener(|this, _, _, cx| this.some_method(cx)))` in `topbar_actions`.
- **Palette command:** add a `PaletteItem { id, title, subtitle, icon, category }` in `palette_items` (wrap every visible string in `t(...)`), then match the same id in `palette_execute`. Use `nav:<page>` or `act:<name>` naming. Keep the most useful commands early because the empty-query view shows only the first 8 items.

### 11.3 Add a modal

1. Define a `#[derive(Clone)] struct XModal { … Entity<TextInput> fields }` and a `Modal::X(XModal)` variant.
2. Add an `open_x_modal` helper that calls `begin_modal()`, creates inputs with `make_input`, sets `self.modal`, calls `track_modal_inputs`, sets `pending_focus`, and notifies.
3. Add a `submit_modal` arm that reads inputs, validates, calls `close_modal`, and launches a `run_task` (or a custom task when follow-up behavior is needed).
4. Add a `render_x_modal` method in `views/overlays.rs` and a match arm in `render_modal`. Use `modal_shell` with an icon, title, subtitle, body, and footer (or `modal_footer` for standard Cancel/Confirm buttons).
5. Actions tied to a destructive operation should add a `ConfirmAction` variant and handle it in `execute_confirm`.

### 11.4 Add an engine operation / task

- Add a function in `backend/engine.rs` that builds an owned argument vector and calls `run_owned`, returning `Result<String, String>`.
- In `actions.rs`, call `self.run_task(title, cx, move |profile| engine::op(profile, …))`. Use unique string/ElementId values for any UI buttons.
- For operations requiring navigation, post-processing, or progress: write a custom `cx.spawn` task, increment/decrement `pending_tasks` manually, guard with `epoch` if profile-scoped, then call `refresh_all`.
- If the operation affects the open container, close or reload the focus appropriately (see `RemoveContainer` in `execute_confirm`).

### 11.5 Add or adjust a Docker/Podman command

- Locate the operation in `engine.rs`; keep Docker and Podman branches explicit when output formats differ. Prefer JSON output; use Go templates only for Docker where needed.
- Extend parsing helpers (`vstr`, `vstr_any`, `vi64`, `vu64`, `vbool`, `parse_json_stream`) and add a unit test with a realistic sample line.
- Update the CLI matrix in this document and the user guide if user-visible behavior changes.

### 11.6 Add an audit rule

1. Add the check inside `audit_containers` after existing rules, using the `push(severity, category, title, detail, recommendation, penalty)` closure. Keep penalty choices consistent with the scoring table.
2. Never include secret values in titles/details.
3. Add or update unit tests in `audit.rs` and update the rule table in [Security audit & update radar](security-and-updates.md) plus the Chinese translation.
4. If the rule needs data not currently parsed into `ContainerDetail`/`HostPolicy`, extend `parse_container_detail` defensively and keep defaults for missing fields.

### 11.7 Add an icon

1. Drop an SVG into `assets/icons/<name>.svg`. Lucide-style outline icons with `stroke="#000000"`/`fill="none"` or any solid black silhouette work (tinted as alpha mask). The whale mark shows that colored SVGs are rendered as silhouettes. (The full-color app icon is separate: replace `assets/app-icon*.png` and regenerate the `.ico`, `.icns`, and hicolor sizes.)
2. Rebuild; `build.rs` regenerates the embedded match arms.
3. Use `icon("name").size(px(…)).text_color(color)`; remember GPUI does not inherit text color into SVGs.

### 11.8 Add a font

1. Place the font file under `assets/fonts/` (check its license).
2. Add an `include_bytes!` constant and append it to the `fonts` vector in `assets.rs::load_fonts`.
3. Reference the font’s family name in `theme.rs` or in a widget.

### 11.9 Supporting a new registry

`parse_image_ref` and `fetch_remote_digest` cover standard Registry v2 / OCI Distribution endpoints with Bearer/Basic auth, reusing direct `auths` entries from Docker/Podman auth files when present. For a non-standard registry, extend `parse_image_ref` (host/port detection, scheme rules) and the challenge handling in `fetch_remote_digest_with`/`obtain_token`; add unit tests for reference parsing and auth-file parsing, and, if network is available, an ignored live test.

### 11.10 Add or change UI text (i18n)

1. Wrap every user-visible Simplified Chinese string with `t("…")` (static) or `tf!("… {} …", arg)` (positional); for persisted/runtime strings use `tr(...)` at render time. Do not leave bare Chinese literals in UI/backend messages outside `Preset::defaults()` canonical data and test fixtures.
2. Add the Simplified Chinese source string and its English translation to `src/i18n_en.rs` (the table must stay sorted by key; the unit test enforces this). Keep the same number/order of `{}` placeholders.
3. Use distinct Chinese source strings when one English word cannot fit multiple contexts (for example field labels vs. page titles).
4. Do not put format specs or named placeholders in `tf!` templates — pre-format the value at the call site (e.g. `format!("{:.1}", x)`).
5. If text is produced eagerly and stored in state, plan for language switches (re-run/re-fetch as `set_language_mode` does) or use `tr(...)` at render time.

### 11.11 Add or change a theme color

1. Add the token to both `DARK` and `LIGHT` `Palette` structs in `theme.rs` and expose a semantic accessor function.
2. Replace any hard-coded `rgb(...)`/`rgba(...)` at the call site with the accessor; the only allowed literals are inside `theme.rs`.
3. Check the color in both themes (the light palette needs darker accents/text for contrast) and run `cargo test --lib` (theme-mode resolution test).

## 12. Trade-offs and future evolution

- **CLI-first backend vs. Engine API:** CLI calls work uniformly across Docker and Podman versions and inherit engine context/credential setup, at the cost of per-call process spawn, a 1-second-or-more `stats --no-stream` latency, text parsing quirks, and no streaming stats/pull progress. A future `engine` module could add an HTTP API or event-driven stats backend behind the same domain types.
- **Single root entity:** all state in `Whaler` keeps data flow obvious and avoids prop drilling, but `app.rs`, `actions.rs`, and view files are large. Further growth would benefit from extracting controllers per domain or adopting smaller GPUI entities per page.
- **Polling streams via ticker:** simple and robust, with up to 300 ms latency on logs/events. A channel-driven foreground task could reduce latency at the cost of more complex cancellation.
- **Global palette and source-string translation table:** theme colors are functions over a process-global `AtomicU8`, and translations are `t()`/`tf!` lookups into a static sorted table keyed by the Simplified Chinese source string. This keeps call sites terse and requires no key management, but assumes single-threaded rendering, requires every new user-visible string to be wrapped and added to the table, and cannot express plural rules or context-dependent variants of the same source string (distinct Chinese source strings are used where needed). Activity/toast entries and other eagerly generated in-memory strings are not retroactively retranslated on a language switch.
- **In-memory derived data:** audit reports, update results, events, activity, and history are intentionally ephemeral. Persisting them would require schema/versioning and privacy decisions.
- **Blocking HTTP with a small pool:** the registry scanner favors simplicity over advanced features (no caching, conditional requests, pagination, credential helpers, or proxy/mirror configuration). Direct auth-file credentials are supported; these remaining items are natural next steps.
- **Testing mix:** pure logic is unit-tested and live engine smoke tests are opt-in; UI interaction testing is manual in v0.1.0, with a checklist in the [Development guide](development.md#5-manual-smoke-checklist).

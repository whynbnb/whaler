use crate::app::*;
use crate::backend::audit::audit_containers;
use crate::backend::config as cfg;
use crate::backend::engine::{self, PruneKind};
use crate::backend::models::*;
use crate::backend::registry::{self, UpdateStatus};
use crate::backend::stream::LineStream;
use crate::i18n::{self, t};
use crate::input::{InputEvent, TextInput};
use crate::tf;
use gpui::prelude::*;
use gpui::{Context, Entity, Focusable, ScrollHandle};
use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

pub fn ellipsize(s: &str, max: usize) -> String {
    let line = s
        .lines()
        .map(|l| l.trim())
        .find(|l| !l.is_empty())
        .unwrap_or("");
    if line.chars().count() <= max {
        line.to_string()
    } else {
        let mut out: String = line.chars().take(max).collect();
        out.push('…');
        out
    }
}

impl Whaler {
    // ─────────────────────────────────────────────────────────────────────────
    // Notifications
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn toast(
        &mut self,
        kind: ToastKind,
        title: impl Into<String>,
        message: impl Into<String>,
        cx: &mut Context<Self>,
    ) {
        self.toast_seq = self.toast_seq.wrapping_add(1);
        self.toasts.push(Toast {
            id: self.toast_seq,
            kind,
            title: title.into(),
            message: message.into(),
            born: Instant::now(),
        });
        if self.toasts.len() > 5 {
            let drop = self.toasts.len() - 5;
            self.toasts.drain(0..drop);
        }
        cx.notify();
    }

    pub(crate) fn dismiss_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        self.toasts.retain(|t| t.id != id);
        cx.notify();
    }

    pub(crate) fn push_activity(
        &mut self,
        title: impl Into<String>,
        ok: bool,
        detail: impl Into<String>,
    ) {
        self.activity.push(ActivityEntry {
            time: chrono::Utc::now().timestamp(),
            title: title.into(),
            ok,
            detail: detail.into(),
        });
        if self.activity.len() > 150 {
            let drop = self.activity.len() - 150;
            self.activity.drain(0..drop);
        }
        self.save_activity();
    }

    pub(crate) fn save_activity(&self) {
        let path = Whaler::activity_file();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(&self.activity) {
            let _ = std::fs::write(path, text);
        }
    }

    pub(crate) fn clear_activity(&mut self, cx: &mut Context<Self>) {
        self.activity.clear();
        self.save_activity();
        cx.notify();
    }

    pub(crate) fn finish_task(
        &mut self,
        title: String,
        result: Result<String, String>,
        cx: &mut Context<Self>,
    ) {
        self.pending_tasks = self.pending_tasks.saturating_sub(1);
        match result {
            Ok(msg) => {
                self.push_activity(title.clone(), true, msg.clone());
                self.toast(ToastKind::Success, title, ellipsize(&msg, 160), cx);
            }
            Err(e) => {
                self.push_activity(title.clone(), false, e.clone());
                self.toast(ToastKind::Error, title, ellipsize(&e, 200), cx);
            }
        }
        self.refresh_all(cx);
    }

    pub(crate) fn run_task<F>(&mut self, title: impl Into<String>, cx: &mut Context<Self>, op: F)
    where
        F: FnOnce(&Profile) -> Result<String, String> + Send + 'static,
    {
        let Some(profile) = self.profile() else {
            self.toast(
                ToastKind::Error,
                t("未选择引擎"),
                t("请先在设置中添加一个 Docker 或 Podman 连接"),
                cx,
            );
            return;
        };
        let title = title.into();
        self.pending_tasks += 1;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { op(&profile) }).await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                this.finish_task(title, result, cx);
            });
        })
        .detach();
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Snapshot refresh
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn refresh_all(&mut self, cx: &mut Context<Self>) {
        let Some(profile) = self.profile() else {
            self.toast(
                ToastKind::Error,
                t("未选择引擎"),
                t("请先在设置中添加一个 Docker 或 Podman 连接"),
                cx,
            );
            return;
        };
        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        self.refreshing = true;
        if !self.initial_loaded {
            self.loading = true;
        }
        let secs = if self.config.refresh_secs == 0 {
            30
        } else {
            self.config.refresh_secs.max(2)
        };
        self.next_auto_refresh = Instant::now() + Duration::from_secs(secs);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let snap = cx
                .background_spawn(async move { engine::fetch_snapshot(&profile) })
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                if this.generation == generation {
                    this.apply_snapshot(snap, cx);
                }
            });
        })
        .detach();
    }

    pub(crate) fn refresh_now(&mut self, cx: &mut Context<Self>) {
        self.refresh_all(cx);
        if let Some(focus) = &self.focus {
            if focus.tab == ContainerTab::Logs && !focus.follow && !focus.log_loading {
                self.load_focus_logs(cx);
            }
        }
    }

    fn apply_snapshot(&mut self, snap: Snapshot, cx: &mut Context<Self>) {
        let was_connected = self.snapshot.info.connected;
        let now_connected = snap.info.connected;
        self.refreshing = false;
        self.loading = false;
        self.initial_loaded = true;
        self.last_updated = Some(chrono::Utc::now().timestamp());
        self.snapshot = snap;
        if now_connected && !was_connected && self.event_stream.is_none() && self.events.is_empty()
        {
            self.start_events(true, cx);
        }

        // prune selection
        let valid: HashSet<String> = self
            .snapshot
            .containers
            .iter()
            .map(|c| c.id.clone())
            .collect();
        self.selected_containers.retain(|id| valid.contains(id));

        // resource history
        let mut total_cpu: f32 = self
            .snapshot
            .stats
            .iter()
            .map(|s| s.cpu_percent as f32)
            .sum();
        if total_cpu == 0.0 {
            total_cpu = 0.0;
        }
        let total_mem: u64 = self.snapshot.stats.iter().map(|s| s.mem_usage).sum();
        self.cpu_history.push_back(total_cpu);
        self.mem_history.push_back(total_mem);
        while self.cpu_history.len() > HISTORY_LEN {
            self.cpu_history.pop_front();
        }
        while self.mem_history.len() > HISTORY_LEN {
            self.mem_history.pop_front();
        }

        // Per-container resource history for the open container detail.
        if self.snapshot.info.connected {
            let sample = self
                .focus
                .as_ref()
                .and_then(|f| self.snapshot.stats_for(&f.id))
                .map(|s| (s.cpu_percent as f32, s.mem_usage));
            if let Some(focus) = &mut self.focus {
                let (cpu, mem) = sample.unwrap_or((0.0, 0));
                focus.cpu_history.push_back(cpu);
                focus.mem_history.push_back(mem);
                while focus.cpu_history.len() > HISTORY_LEN {
                    focus.cpu_history.pop_front();
                }
                while focus.mem_history.len() > HISTORY_LEN {
                    focus.mem_history.pop_front();
                }
            }
        }

        // Keep open drawers in sync with refreshed snapshot data.
        let updated_drawer = match &self.drawer {
            Some(Drawer::Network(n)) => self
                .snapshot
                .networks
                .iter()
                .find(|x| x.name == n.name)
                .cloned()
                .map(Drawer::Network),
            Some(Drawer::Volume(v)) => self
                .snapshot
                .volumes
                .iter()
                .find(|x| x.name == v.name)
                .cloned()
                .map(Drawer::Volume),
            Some(Drawer::Pod(p)) => self
                .snapshot
                .pods
                .iter()
                .find(|x| x.id == p.id || x.name == p.name)
                .cloned()
                .map(Drawer::Pod),
            _ => None,
        };
        if let Some(drawer) = updated_drawer {
            self.drawer = Some(drawer);
        }

        if self.snapshot.info.connected && self.focus.is_some() {
            let focus_id = self
                .focus
                .as_ref()
                .map(|f| f.id.clone())
                .unwrap_or_default();
            let exists = self
                .snapshot
                .containers
                .iter()
                .any(|c| c.id == focus_id || c.id.starts_with(&focus_id) || c.name == focus_id);
            if exists {
                self.reload_focus_detail(cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn start_ticker(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(300))
                    .await;
                let alive = this
                    .update(cx, |this: &mut Whaler, cx| this.on_tick(cx))
                    .is_ok();
                if !alive {
                    break;
                }
            }
        })
        .detach();
    }

    fn on_tick(&mut self, cx: &mut Context<Self>) {
        let mut changed = false;
        let kind = self.config.active().map(|p| p.kind);

        // ── Events stream ──
        let mut new_lines: Vec<String> = vec![];
        let mut ended = false;
        if let Some(stream) = &self.event_stream {
            let snap = stream.snapshot();
            if snap.len() > self.event_seen {
                new_lines.extend_from_slice(&snap[self.event_seen..]);
                self.event_seen = snap.len();
            }
            ended = !stream.is_running();
        }
        if !new_lines.is_empty() {
            if let Some(kind) = kind {
                for line in &new_lines {
                    if let Some(ev) = engine::parse_event_line(kind, line) {
                        if self.config.event_notifications {
                            self.notify_container_event(&ev);
                        }
                        self.events.insert(0, ev);
                        changed = true;
                    }
                }
                if self.events.len() > 500 {
                    self.events.truncate(500);
                }
            }
        }
        if ended && self.event_stream.is_some() {
            // Consume any lines the reader threads pushed after the snapshot above.
            if let Some(stream) = &self.event_stream {
                let snap = stream.snapshot();
                if snap.len() > self.event_seen {
                    if let Some(kind) = kind {
                        for line in &snap[self.event_seen..] {
                            if let Some(ev) = engine::parse_event_line(kind, line) {
                                self.events.insert(0, ev);
                            }
                        }
                    }
                    self.event_seen = snap.len();
                }
            }
            self.event_stream = None;
            self.event_seen = 0;
            self.events_following = false;
            changed = true;
        }

        // ── Container log stream ──
        if let Some(focus) = &mut self.focus {
            let mut fresh: Vec<String> = vec![];
            let mut log_ended = false;
            if let Some(stream) = &focus.log_stream {
                let snap = stream.snapshot();
                if snap.len() > focus.log_seen {
                    fresh.extend_from_slice(&snap[focus.log_seen..]);
                    focus.log_seen = snap.len();
                }
                log_ended = !stream.is_running();
            }
            if !fresh.is_empty() {
                for line in &fresh {
                    focus.logs.push_str(&engine::clean_log_line(line));
                    focus.logs.push('\n');
                }
                if focus.logs.len() > 260_000 {
                    let cut = focus.logs.len() - 200_000;
                    let cut = focus.logs[cut..]
                        .find('\n')
                        .map(|i| cut + i + 1)
                        .unwrap_or(cut);
                    focus.logs.drain(0..cut.min(focus.logs.len()));
                }
                focus.log_scroll.scroll_to_bottom();
                changed = true;
            }
            if log_ended && focus.log_stream.is_some() {
                focus.log_stream = None;
                focus.follow = false;
                focus.log_seen = 0;
                changed = true;
            }
        }

        // ── Toast expiry ──
        let now = Instant::now();
        let before = self.toasts.len();
        self.toasts.retain(|t| {
            let ttl = match t.kind {
                ToastKind::Error => Duration::from_millis(9000),
                _ => Duration::from_millis(5200),
            };
            now.duration_since(t.born) < ttl
        });
        if self.toasts.len() != before {
            changed = true;
        }

        // ── Auto refresh ──
        if self.initial_loaded
            && self.config.refresh_secs > 0
            && self.pending_tasks == 0
            && !self.refreshing
            && now >= self.next_auto_refresh
        {
            self.refresh_all(cx);
        }
        if changed {
            cx.notify();
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Profiles
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn next_profile_id(&self) -> Option<String> {
        let enabled: Vec<&Profile> = self
            .config
            .profiles
            .iter()
            .filter(|p| p.enabled && p.id != self.active_profile_id())
            .collect();
        enabled.first().map(|p| p.id.clone())
    }

    pub(crate) fn switch_profile(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(profile) = self.config.profiles.iter().find(|p| p.id == id).cloned() else {
            return;
        };
        let same = self.config.active_profile == profile.id;
        self.engine_menu_open = false;
        if same && self.initial_loaded && !self.refreshing {
            cx.notify();
            return;
        }
        self.stop_events();
        self.stop_focus_log();
        self.terminal_sub = None;
        self.files_sub = None;
        self.focus = None;
        self.config.active_profile = profile.id.clone();
        let _ = cfg::save_config(&self.config);
        self.epoch = self.epoch.wrapping_add(1);
        self.snapshot = Snapshot::default();
        self.initial_loaded = false;
        self.loading = true;
        self.refreshing = false;
        self.last_updated = None;
        self.selected_containers.clear();
        self.container_filter = ContainerFilter::All;
        self.image_filter = ImageFilter::All;
        self.query.clear();
        self.search_input
            .update(cx, |input, cx| input.set_value_silent("", cx));
        self.updates.clear();
        self.updates_scanning = false;
        self.updates_last_scan = None;
        self.audit = None;
        self.audit_loading = false;
        self.audit_filter = AuditFilter::All;
        self.audit_errors = 0;
        self.events.clear();
        self.events_filter = EventsFilter::All;
        self.cpu_history.clear();
        self.mem_history.clear();
        self.modal = Modal::None;
        self.modal_subs.clear();
        self.drawer = None;
        self.pending_focus = None;
        self.refresh_all(cx);
        self.start_events(true, cx);
        cx.notify();
    }

    pub(crate) fn remove_profile(&mut self, id: String, cx: &mut Context<Self>) {
        if self.config.profiles.len() <= 1 {
            self.toast(
                ToastKind::Error,
                t("无法删除"),
                t("至少需要保留一个引擎连接"),
                cx,
            );
            return;
        }
        let was_active = self.config.active_profile == id;
        let name = self
            .config
            .profiles
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.name.clone())
            .unwrap_or_default();
        self.config.profiles.retain(|p| p.id != id);
        if was_active {
            let next = self.config.profiles[0].id.clone();
            // Keep the (now dangling) active id so switch_profile performs the full reset.
            self.config.active_profile = id;
            self.switch_profile(next, cx);
        } else {
            let _ = cfg::save_config(&self.config);
            cx.notify();
        }
        self.toast(ToastKind::Info, t("已删除连接"), name, cx);
    }

    pub(crate) fn set_refresh_secs(&mut self, secs: u64, cx: &mut Context<Self>) {
        self.config.refresh_secs = secs;
        let _ = cfg::save_config(&self.config);
        let wait = if secs == 0 { 30 } else { secs.max(2) };
        self.next_auto_refresh = Instant::now() + Duration::from_secs(wait);
        cx.notify();
    }

    pub(crate) fn set_event_notifications(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.config.event_notifications = enabled;
        let _ = cfg::save_config(&self.config);
        self.toast(
            ToastKind::Info,
            if enabled {
                t("已开启容器事件桌面通知")
            } else {
                t("已关闭容器事件桌面通知")
            },
            if enabled {
                t("容器异常退出、OOM 或健康检查失败时会发送系统通知")
            } else {
                t("不再发送系统桌面通知")
            },
            cx,
        );
        cx.notify();
    }

    fn notify_container_event(&self, ev: &EventItem) {
        let action = ev.action.to_ascii_lowercase();
        let exit_code = ev
            .attributes
            .iter()
            .find(|(k, _)| k == "exitCode" || k == "exit_code")
            .map(|(_, v)| v.clone());
        let (title, detail) = if action == "oom" {
            (
                t("容器内存溢出（OOM）").to_string(),
                t("容器因内存不足被内核终止").to_string(),
            )
        } else if action == "die" && exit_code.as_deref() != Some("0") {
            (
                t("容器异常退出").to_string(),
                exit_code
                    .map(|code| tf!("退出码 {}", code))
                    .unwrap_or_else(|| t("容器已停止运行").to_string()),
            )
        } else if action.contains("health_status") && action.contains("unhealthy") {
            (
                t("容器健康检查失败").to_string(),
                t("健康检查状态变为 unhealthy").to_string(),
            )
        } else {
            return;
        };
        let name = if ev.name.is_empty() {
            crate::backend::models::short_id(&ev.actor_id)
        } else {
            ev.name.clone()
        };
        let body = format!("{} · {}", name, detail);
        #[cfg(target_os = "linux")]
        {
            let _ = std::process::Command::new("notify-send")
                .args(["-a", "Whaler", "-i", crate::APP_ID, &title, &body])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn();
        }
        let _ = (title, body);
    }

    pub(crate) fn remove_preset(&mut self, id: &str, cx: &mut Context<Self>) {
        let before = self.config.presets.len();
        self.config.presets.retain(|p| p.id != id);
        if self.config.presets.len() != before {
            let _ = cfg::save_config(&self.config);
            cx.notify();
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Navigation & overlays
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page == Page::Containers && page != Page::Containers {
            self.close_focus(cx);
            self.selected_containers.clear();
        }
        self.page = page;
        self.engine_menu_open = false;
        self.settings_open = false;
        self.about_open = false;
        self.drawer = None;
        self.query.clear();
        self.search_input
            .update(cx, |input, cx| input.set_value_silent("", cx));
        if page == Page::Security && self.audit.is_none() && !self.audit_loading {
            self.run_audit(cx);
        }
        cx.notify();
    }

    pub(crate) fn close_overlay(&mut self, cx: &mut Context<Self>) {
        if !self.modal.is_none() {
            self.close_modal(cx);
        } else if self.about_open {
            self.close_about(cx);
        } else if self.settings_open {
            self.close_settings(cx);
        } else if self.drawer.is_some() {
            self.close_drawer(cx);
        } else if self.engine_menu_open {
            self.engine_menu_open = false;
            cx.notify();
        } else if self.focus.is_some() {
            self.close_focus(cx);
        }
    }

    pub(crate) fn close_modal(&mut self, cx: &mut Context<Self>) {
        self.modal = Modal::None;
        self.modal_subs.clear();
        self.pending_focus = None;
        cx.notify();
    }

    pub(crate) fn close_drawer(&mut self, cx: &mut Context<Self>) {
        self.drawer = None;
        cx.notify();
    }

    pub(crate) fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.engine_menu_open = false;
        self.drawer = None;
        self.about_open = false;
        self.settings_open = true;
        cx.notify();
    }

    pub(crate) fn close_settings(&mut self, cx: &mut Context<Self>) {
        self.settings_open = false;
        self.about_open = false;
        cx.notify();
    }

    pub(crate) fn open_about(&mut self, cx: &mut Context<Self>) {
        self.about_open = true;
        cx.notify();
    }

    pub(crate) fn close_about(&mut self, cx: &mut Context<Self>) {
        self.about_open = false;
        cx.notify();
    }

    pub(crate) fn set_theme_mode(
        &mut self,
        mode: crate::theme::ThemeMode,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        self.config.theme = mode;
        let _ = cfg::save_config(&self.config);
        self.apply_theme(window, cx);
        cx.notify();
    }

    pub(crate) fn set_language_mode(&mut self, mode: i18n::LanguageMode, cx: &mut Context<Self>) {
        let previous = i18n::language();
        let resolved = i18n::resolve_language(mode, i18n::system_language());
        if self.config.language == mode && resolved == previous {
            return;
        }
        let changed = resolved != previous;
        self.config.language = mode;
        let _ = cfg::save_config(&self.config);
        i18n::set_language(mode);
        if !changed {
            // Same resolved language (for example System -> Zh on a Chinese system):
            // persist the preference without regenerating data.
            cx.notify();
            return;
        }
        let placeholder = t("按名称、镜像、端口或 ID 筛选…");
        self.search_input
            .update(cx, |input, cx| input.set_placeholder(placeholder, cx));
        if let Some(focus) = &self.focus {
            focus.terminal_input.update(cx, |input, cx| {
                input.set_placeholder(t("输入命令后回车执行，例如 uname -a"), cx)
            });
        }
        // Generated strings (snapshot error labels, audit findings, update details) are
        // produced eagerly in the active language, so regenerate them on language switch.
        if self.initial_loaded {
            self.refresh_all(cx);
        }
        if self.audit.is_some() && self.snapshot.info.connected && !self.audit_loading {
            self.run_audit(cx);
        }
        if self.updates_last_scan.is_some()
            && self.snapshot.info.connected
            && !self.updates_scanning
        {
            self.scan_updates(cx);
        }
        cx.notify();
    }

    pub(crate) fn close_focus(&mut self, cx: &mut Context<Self>) {
        self.stop_focus_log();
        self.terminal_sub = None;
        self.files_sub = None;
        self.focus = None;
        cx.notify();
    }

    fn stop_focus_log(&mut self) {
        if let Some(focus) = &mut self.focus {
            if let Some(stream) = focus.log_stream.take() {
                stream.stop();
            }
            focus.follow = false;
            focus.log_seen = 0;
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Modal plumbing
    // ─────────────────────────────────────────────────────────────────────────

    fn begin_modal(&mut self) {
        self.modal_subs.clear();
        self.drawer = None;
        self.engine_menu_open = false;
        self.modal = Modal::None;
        self.pending_focus = None;
    }

    fn make_input(
        &mut self,
        cx: &mut Context<Self>,
        placeholder: &'static str,
        initial: &str,
        mono: bool,
    ) -> Entity<TextInput> {
        let initial = initial.to_string();
        cx.new(|cx| TextInput::new(cx, placeholder, initial).monospace(mono))
    }

    fn track_modal_inputs(&mut self, cx: &mut Context<Self>, inputs: &[Entity<TextInput>]) {
        for input in inputs {
            let sub = cx.subscribe(
                input,
                |this: &mut Whaler, _input, ev: &InputEvent, cx| match ev {
                    InputEvent::Change(_) => {
                        if let Modal::Palette(p) = &mut this.modal {
                            p.selected = 0;
                        }
                        cx.notify();
                    }
                    InputEvent::Submit(_) => this.submit_modal(cx),
                    InputEvent::Cancel => this.close_modal(cx),
                    InputEvent::Up => this.palette_move(-1, cx),
                    InputEvent::Down => this.palette_move(1, cx),
                },
            );
            self.modal_subs.push(sub);
        }
    }

    fn focus_input(&mut self, input: &Entity<TextInput>, cx: &Context<Self>) {
        self.pending_focus = Some(input.read(cx).focus_handle(cx));
    }

    pub(crate) fn open_run_modal(&mut self, prefill: Option<RunSpec>, cx: &mut Context<Self>) {
        let spec = prefill.unwrap_or_default();
        self.begin_modal();
        let image = self.make_input(cx, "nginx:alpine", &spec.image, false);
        let name = self.make_input(cx, t("可选，例如 web"), &spec.name, false);
        let ports = self.make_input(
            cx,
            "8080:80, 127.0.0.1:5432:5432",
            &spec.ports.join(", "),
            true,
        );
        let env = self.make_input(
            cx,
            "KEY=VALUE, POSTGRES_PASSWORD=secret",
            &spec.env.join(", "),
            true,
        );
        let volumes = self.make_input(
            cx,
            "my-data:/var/lib/data, /host/path:/app:ro",
            &spec.volumes.join(", "),
            true,
        );
        let command = self.make_input(
            cx,
            t("留空使用镜像默认命令，例如 nginx -g 'daemon off;'"),
            &spec.command,
            true,
        );
        let network = self.make_input(cx, t("留空使用默认网络"), &spec.network, false);
        let workdir = self.make_input(cx, "/app", &spec.working_dir, false);
        let memory = self.make_input(cx, "512m", &spec.memory, false);
        let cpus = self.make_input(cx, "1.5", &spec.cpus, false);
        let pod = self.make_input(cx, t("留空不加入 Pod（Podman 专属）"), &spec.pod, false);
        let template_name = self.make_input(cx, t("模板名称（可选）"), "", false);
        let restart = if spec.restart.trim().is_empty() {
            "unless-stopped".to_string()
        } else {
            spec.restart.clone()
        };
        self.modal = Modal::Run(RunModal {
            image: image.clone(),
            name: name.clone(),
            ports: ports.clone(),
            env: env.clone(),
            volumes: volumes.clone(),
            command: command.clone(),
            network: network.clone(),
            workdir: workdir.clone(),
            memory: memory.clone(),
            cpus: cpus.clone(),
            pod: pod.clone(),
            template_name: template_name.clone(),
            restart,
            privileged: spec.privileged,
            auto_remove: spec.auto_remove,
            publish_all: spec.publish_all,
            create_only: !spec.start,
            save_template: false,
        });
        self.track_modal_inputs(
            cx,
            &[
                image.clone(),
                name,
                ports,
                env,
                volumes,
                command,
                network,
                workdir,
                memory,
                cpus,
                pod,
                template_name,
            ],
        );
        self.focus_input(&image, cx);
        cx.notify();
    }

    pub(crate) fn open_pull_modal(&mut self, prefill: Option<&str>, cx: &mut Context<Self>) {
        self.begin_modal();
        let reference = self.make_input(
            cx,
            t("例如 nginx:alpine 或 ghcr.io/owner/app:1.2"),
            prefill.unwrap_or(""),
            true,
        );
        self.modal = Modal::Pull(PullModal {
            reference: reference.clone(),
        });
        self.track_modal_inputs(cx, &[reference.clone()]);
        self.focus_input(&reference, cx);
        cx.notify();
    }

    pub(crate) fn open_create_volume_modal(&mut self, cx: &mut Context<Self>) {
        self.begin_modal();
        let name = self.make_input(cx, t("例如 app-data"), "", true);
        let driver = self.make_input(cx, "local", "local", false);
        let labels = self.make_input(cx, t("env=dev, team=platform（可选）"), "", true);
        self.modal = Modal::CreateVolume(CreateVolumeModal {
            name: name.clone(),
            driver: driver.clone(),
            labels: labels.clone(),
        });
        self.track_modal_inputs(cx, &[name.clone(), driver, labels]);
        self.focus_input(&name, cx);
        cx.notify();
    }

    pub(crate) fn open_create_network_modal(&mut self, cx: &mut Context<Self>) {
        self.begin_modal();
        let name = self.make_input(cx, t("例如 web-net"), "", true);
        let subnet = self.make_input(cx, t("172.30.0.0/16（可选）"), "", true);
        let gateway = self.make_input(cx, t("172.30.0.1（可选）"), "", true);
        self.modal = Modal::CreateNetwork(CreateNetworkModal {
            name: name.clone(),
            subnet: subnet.clone(),
            gateway: gateway.clone(),
            driver: "bridge".into(),
            internal: false,
        });
        self.track_modal_inputs(cx, &[name.clone(), subnet, gateway]);
        self.focus_input(&name, cx);
        cx.notify();
    }

    pub(crate) fn open_create_pod_modal(&mut self, cx: &mut Context<Self>) {
        self.begin_modal();
        let name = self.make_input(cx, t("例如 media-pod"), "", true);
        let ports = self.make_input(cx, t("8080:80, 8443:443（可选）"), "", true);
        let share = self.make_input(cx, "net,uts,ipc,pid", "net,uts,ipc,pid", true);
        self.modal = Modal::CreatePod(CreatePodModal {
            name: name.clone(),
            ports: ports.clone(),
            share: share.clone(),
        });
        self.track_modal_inputs(cx, &[name.clone(), ports, share]);
        self.focus_input(&name, cx);
        cx.notify();
    }

    pub(crate) fn open_add_profile_modal(&mut self, cx: &mut Context<Self>) {
        self.begin_modal();
        let name = self.make_input(cx, t("例如 生产 Docker"), "", false);
        let binary = self.make_input(cx, t("docker 或 /usr/local/bin/podman"), "", true);
        let args = self.make_input(cx, t("--context prod 或 --host ssh://user@host"), "", true);
        self.modal = Modal::AddProfile(AddProfileModal {
            name: name.clone(),
            binary: binary.clone(),
            args: args.clone(),
            kind: EngineKind::Docker,
        });
        self.track_modal_inputs(cx, &[name.clone(), binary, args]);
        self.focus_input(&name, cx);
        cx.notify();
    }

    pub(crate) fn open_rename_modal(
        &mut self,
        id: String,
        current: String,
        cx: &mut Context<Self>,
    ) {
        self.begin_modal();
        let name = self.make_input(cx, t("新的容器名称"), &current, false);
        self.modal = Modal::Rename(RenameModal {
            id,
            name: name.clone(),
        });
        self.track_modal_inputs(cx, &[name.clone()]);
        self.focus_input(&name, cx);
        cx.notify();
    }

    pub(crate) fn open_tag_modal(
        &mut self,
        source: String,
        current: String,
        cx: &mut Context<Self>,
    ) {
        self.begin_modal();
        let target = self.make_input(cx, t("例如 myapp:v1.2"), &current, true);
        self.modal = Modal::TagImage(TagImageModal {
            source,
            target: target.clone(),
        });
        self.track_modal_inputs(cx, &[target.clone()]);
        self.focus_input(&target, cx);
        cx.notify();
    }

    pub(crate) fn open_volume_backup_modal(
        &mut self,
        volume: String,
        restore: bool,
        cx: &mut Context<Self>,
    ) {
        self.begin_modal();
        let suggestion = format!(
            "/tmp/{}.tar.gz",
            volume
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() || "-_.".contains(c) {
                    c
                } else {
                    '_'
                })
                .collect::<String>()
        );
        let path = self.make_input(
            cx,
            t("宿主机绝对路径，例如 /home/user/volume.tar.gz"),
            if restore { "" } else { &suggestion },
            true,
        );
        let helper = self.make_input(cx, t("辅助镜像，默认 alpine:latest"), "alpine:latest", true);
        self.modal = Modal::VolumeBackup(VolumeBackupModal {
            volume,
            path: path.clone(),
            helper: helper.clone(),
            restore,
        });
        self.track_modal_inputs(cx, &[path.clone(), helper]);
        self.focus_input(&path, cx);
        cx.notify();
    }

    pub(crate) fn open_new_stack_modal(&mut self, cx: &mut Context<Self>) {
        const DEFAULT_YAML: &str = "services:\n  web:\n    image: nginx:alpine\n    ports:\n      - \"8080:80\"\n    restart: unless-stopped\n";
        self.open_stack_deploy_modal(None, DEFAULT_YAML, None, false, cx);
    }

    pub(crate) fn open_stack_deploy_modal(
        &mut self,
        project: Option<&str>,
        yaml: &str,
        write_file: Option<String>,
        locked_project: bool,
        cx: &mut Context<Self>,
    ) {
        self.begin_modal();
        let project_input = self.make_input(
            cx,
            t("例如 myapp（字母、数字、- 与 _）"),
            project.unwrap_or(""),
            true,
        );
        let yaml_input = cx.new(|cx| {
            TextInput::new(
                cx,
                "services:\n  web:\n    image: nginx:alpine",
                yaml.to_string(),
            )
            .monospace(true)
            .multiline(true)
        });
        self.modal = Modal::StackDeploy(StackDeployModal {
            project: project_input.clone(),
            yaml: yaml_input.clone(),
            write_file,
            locked_project,
        });
        self.track_modal_inputs(cx, &[project_input.clone(), yaml_input.clone()]);
        if locked_project {
            self.focus_input(&yaml_input, cx);
        } else {
            self.focus_input(&project_input, cx);
        }
        cx.notify();
    }

    pub(crate) fn open_stack_edit_modal(
        &mut self,
        name: String,
        file: std::path::PathBuf,
        cx: &mut Context<Self>,
    ) {
        match std::fs::read_to_string(&file) {
            Ok(text) => {
                let path = file.to_string_lossy().to_string();
                self.open_stack_deploy_modal(Some(&name), &text, Some(path), true, cx);
            }
            Err(e) => {
                self.toast(
                    ToastKind::Error,
                    t("无法读取 Compose 文件"),
                    tf!("{}：{}", file.display(), e),
                    cx,
                );
            }
        }
    }

    pub(crate) fn open_templates_modal(&mut self, cx: &mut Context<Self>) {
        self.begin_modal();
        self.modal = Modal::Templates(TemplatesModal);
        cx.notify();
    }

    pub(crate) fn use_app_template(
        &mut self,
        template: crate::backend::templates::AppTemplate,
        cx: &mut Context<Self>,
    ) {
        self.open_stack_deploy_modal(Some(template.id), template.compose, None, false, cx);
    }

    pub(crate) fn connect_container_to_network(
        &mut self,
        network: String,
        container: String,
        cx: &mut Context<Self>,
    ) {
        let title = tf!("连接容器 {} 到网络 {}", container, network);
        self.run_task(title, cx, move |p| {
            engine::network_connect(p, &network, &container, "")
        });
    }

    pub(crate) fn disconnect_container_from_network(
        &mut self,
        network: String,
        container: String,
        cx: &mut Context<Self>,
    ) {
        let title = tf!("从网络 {} 断开容器 {}", network, container);
        self.run_task(title, cx, move |p| {
            engine::network_disconnect(p, &network, &container)
        });
    }

    pub(crate) fn ask_compose_down(
        &mut self,
        project: String,
        file: String,
        cx: &mut Context<Self>,
    ) {
        self.open_confirm(
            ConfirmModal {
                title: tf!("移除应用栈 {}", project),
                message: tf!(
                    "将执行 compose down，停止并删除应用栈「{}」的容器和网络（命名数据卷会保留）。Compose 文件不会被删除。",
                    project
                ),
                confirm_label: t("停止并移除").into(),
                danger: true,
                action: ConfirmAction::ComposeDown { project, file },
            },
            cx,
        );
    }

    pub(crate) fn open_build_image_modal(
        &mut self,
        prefill_tag: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        self.begin_modal();
        let context = self.make_input(cx, t("构建上下文目录，例如 . 或 /home/user/app"), ".", true);
        let dockerfile = self.make_input(cx, t("Dockerfile（可选，相对于上下文目录）"), "", true);
        let tags = self.make_input(cx, "myapp:latest", prefill_tag.unwrap_or(""), true);
        let build_args = self.make_input(cx, t("KEY=VALUE，逗号分隔（可选）"), "", true);
        let target = self.make_input(cx, t("多阶段构建目标阶段（可选）"), "", false);
        self.modal = Modal::BuildImage(BuildImageModal {
            context: context.clone(),
            dockerfile: dockerfile.clone(),
            tags: tags.clone(),
            build_args: build_args.clone(),
            target: target.clone(),
            no_cache: false,
            pull: false,
        });
        self.track_modal_inputs(cx, &[context, dockerfile, tags.clone(), build_args, target]);
        self.focus_input(&tags, cx);
        cx.notify();
    }

    pub(crate) fn open_container_update_modal(
        &mut self,
        id: String,
        name: String,
        cx: &mut Context<Self>,
    ) {
        let current = self
            .focus
            .as_ref()
            .and_then(|f| f.detail.as_ref())
            .map(|d| {
                let mem = if d.host.memory > 0 {
                    crate::backend::models::format_bytes(d.host.memory as u64)
                } else {
                    t("不限").to_string()
                };
                let cpu = if d.host.nano_cpus > 0 {
                    format!("{:.2} 核", d.host.nano_cpus as f64 / 1_000_000_000.0)
                } else {
                    t("不限").to_string()
                };
                let restart = if d.host.restart_policy.is_empty() {
                    "no".to_string()
                } else {
                    d.host.restart_policy.clone()
                };
                tf!("当前：内存 {} · CPU {} · 重启策略 {}", mem, cpu, restart)
            })
            .unwrap_or_default();
        self.begin_modal();
        let memory = self.make_input(cx, t("例如 512m 或 2g（留空不修改）"), "", false);
        let cpus = self.make_input(cx, t("例如 1.5（留空不修改）"), "", false);
        self.modal = Modal::UpdateContainer(UpdateContainerModal {
            id,
            name,
            current,
            memory: memory.clone(),
            cpus: cpus.clone(),
            restart: String::new(),
        });
        self.track_modal_inputs(cx, &[memory.clone(), cpus]);
        self.focus_input(&memory, cx);
        cx.notify();
    }

    pub(crate) fn open_image_search_modal(&mut self, prefill: &str, cx: &mut Context<Self>) {
        self.begin_modal();
        let query = self.make_input(
            cx,
            t("搜索镜像，例如 nginx、postgres、redis"),
            prefill,
            true,
        );
        self.modal = Modal::ImageSearch(ImageSearchModal {
            query: query.clone(),
            results: vec![],
            loading: false,
            error: None,
            searched: false,
        });
        self.track_modal_inputs(cx, &[query.clone()]);
        self.focus_input(&query, cx);
        cx.notify();
    }

    pub(crate) fn search_images(&mut self, cx: &mut Context<Self>) {
        let Some(profile) = self.profile() else {
            return;
        };
        let term = match &self.modal {
            Modal::ImageSearch(m) => m.query.read(cx).value().trim().to_string(),
            _ => return,
        };
        if term.is_empty() {
            self.toast(
                ToastKind::Error,
                t("请输入搜索关键词"),
                t("例如 nginx、postgres 或 redis"),
                cx,
            );
            return;
        }
        if let Modal::ImageSearch(m) = &mut self.modal {
            if m.loading {
                return;
            }
            m.loading = true;
            m.error = None;
            m.searched = true;
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { engine::search_images(&profile, &term) })
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                if let Modal::ImageSearch(m) = &mut this.modal {
                    m.loading = false;
                    match res {
                        Ok(results) => {
                            m.results = results;
                            m.error = None;
                        }
                        Err(e) => {
                            m.results.clear();
                            m.error = Some(e);
                        }
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn open_push_image_modal(&mut self, reference: String, cx: &mut Context<Self>) {
        self.begin_modal();
        let reference = self.make_input(cx, "registry.example.com/owner/app:tag", &reference, true);
        self.modal = Modal::PushImage(PushImageModal {
            reference: reference.clone(),
        });
        self.track_modal_inputs(cx, &[reference.clone()]);
        self.focus_input(&reference, cx);
        cx.notify();
    }

    pub(crate) fn open_save_image_modal(&mut self, reference: String, cx: &mut Context<Self>) {
        self.begin_modal();
        let references = self.make_input(cx, t("镜像引用，多个用逗号分隔"), &reference, true);
        let safe = reference
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || "-_.".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .collect::<String>();
        let suggestion = format!("{}.tar", if safe.is_empty() { "image" } else { &safe });
        let path = self.make_input(
            cx,
            t("宿主机 .tar 路径，例如 /home/user/image.tar"),
            &suggestion,
            true,
        );
        self.modal = Modal::SaveImage(SaveImageModal {
            references: references.clone(),
            path: path.clone(),
        });
        self.track_modal_inputs(cx, &[references, path.clone()]);
        self.focus_input(&path, cx);
        cx.notify();
    }

    pub(crate) fn open_load_image_modal(&mut self, cx: &mut Context<Self>) {
        self.begin_modal();
        let path = self.make_input(
            cx,
            t("宿主机 .tar 文件路径，例如 /home/user/image.tar"),
            "",
            true,
        );
        self.modal = Modal::LoadImage(LoadImageModal { path: path.clone() });
        self.track_modal_inputs(cx, &[path.clone()]);
        self.focus_input(&path, cx);
        cx.notify();
    }

    pub(crate) fn open_registry_auth_modal(&mut self, cx: &mut Context<Self>) {
        self.begin_modal();
        let server = self.make_input(
            cx,
            t("仓库地址，例如 docker.io / ghcr.io / registry.example.com"),
            "",
            true,
        );
        let username = self.make_input(cx, t("用户名"), "", true);
        let password = cx.new(|cx| {
            TextInput::new(cx, t("密码或访问令牌"), "")
                .monospace(true)
                .masked(true)
        });
        self.modal = Modal::RegistryAuth(RegistryAuthModal {
            server: server.clone(),
            username: username.clone(),
            password: password.clone(),
            logout: false,
        });
        self.track_modal_inputs(cx, &[server.clone(), username, password]);
        self.focus_input(&server, cx);
        cx.notify();
    }

    pub(crate) fn open_commit_container_modal(
        &mut self,
        id: String,
        name: String,
        image: String,
        cx: &mut Context<Self>,
    ) {
        self.begin_modal();
        let base = image
            .split('@')
            .next()
            .unwrap_or(&image)
            .rsplit('/')
            .next()
            .unwrap_or("container");
        let base = base.split(':').next().unwrap_or("container");
        let suggestion = format!(
            "{}:snapshot",
            if base.is_empty() { "container" } else { base }
        );
        let reference = self.make_input(cx, t("例如 myapp:backup"), &suggestion, true);
        let message = self.make_input(cx, t("提交说明（可选）"), "", false);
        self.modal = Modal::CommitContainer(CommitContainerModal {
            id,
            name,
            reference: reference.clone(),
            message: message.clone(),
            pause: true,
        });
        self.track_modal_inputs(cx, &[reference.clone(), message]);
        self.focus_input(&reference, cx);
        cx.notify();
    }

    pub(crate) fn open_export_container_modal(
        &mut self,
        id: String,
        name: String,
        cx: &mut Context<Self>,
    ) {
        self.begin_modal();
        let safe: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || "-_.".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let suggestion = format!("{}.tar", if safe.is_empty() { "container" } else { &safe });
        let path = self.make_input(
            cx,
            t("宿主机路径，例如 /home/user/backup.tar"),
            &suggestion,
            true,
        );
        self.modal = Modal::ExportContainer(ExportContainerModal {
            id,
            name,
            path: path.clone(),
        });
        self.track_modal_inputs(cx, &[path.clone()]);
        self.focus_input(&path, cx);
        cx.notify();
    }

    pub(crate) fn open_confirm(&mut self, confirm: ConfirmModal, cx: &mut Context<Self>) {
        self.begin_modal();
        self.modal = Modal::Confirm(confirm);
        cx.notify();
    }

    pub(crate) fn open_palette(&mut self, cx: &mut Context<Self>) {
        if matches!(self.modal, Modal::Palette(_)) {
            self.close_modal(cx);
            return;
        }
        self.begin_modal();
        let input = self.make_input(cx, t("输入命令或页面名称…"), "", false);
        self.modal = Modal::Palette(PaletteModal {
            input: input.clone(),
            selected: 0,
        });
        self.track_modal_inputs(cx, &[input.clone()]);
        self.focus_input(&input, cx);
        cx.notify();
    }

    pub(crate) fn submit_modal(&mut self, cx: &mut Context<Self>) {
        let modal = self.modal.clone();
        match modal {
            Modal::None => {}
            Modal::Palette(_) => self.palette_execute(cx),
            Modal::Run(m) => {
                let spec = m.spec(cx);
                if spec.image.trim().is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请填写镜像名称"),
                        t("例如 nginx:alpine 或 redis:7-alpine"),
                        cx,
                    );
                    self.focus_input(&m.image, cx);
                    return;
                }
                let save = m.save_template;
                let tpl_name = m.template_name.read(cx).value().trim().to_string();
                self.close_modal(cx);
                if save {
                    let display_name = if tpl_name.is_empty() {
                        if spec.name.is_empty() {
                            spec.image.clone()
                        } else {
                            spec.name.clone()
                        }
                    } else {
                        tpl_name
                    };
                    let description = tf!("{} · 自定义模板", spec.image);
                    let preset = cfg::new_preset(&display_name, &description, spec.clone());
                    self.config.presets.push(preset);
                    match cfg::save_config(&self.config) {
                        Ok(()) => {
                            self.toast(ToastKind::Info, t("已保存启动模板"), display_name, cx)
                        }
                        Err(e) => self.toast(ToastKind::Error, t("模板保存失败"), e, cx),
                    }
                }
                self.start_run(spec, cx);
            }
            Modal::Pull(m) => {
                let reference = m.reference.read(cx).value().trim().to_string();
                if reference.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请输入镜像名称"),
                        t("例如 nginx:alpine"),
                        cx,
                    );
                    self.focus_input(&m.reference, cx);
                    return;
                }
                self.close_modal(cx);
                let title = tf!("拉取镜像 {}", reference);
                let reference_clone = reference.clone();
                self.run_task(title, cx, move |p| engine::pull_image(p, &reference_clone));
            }
            Modal::CreateVolume(m) => {
                let name = m.name.read(cx).value().trim().to_string();
                if name.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请填写数据卷名称"),
                        t("名称只能包含字母、数字、下划线和连字符"),
                        cx,
                    );
                    self.focus_input(&m.name, cx);
                    return;
                }
                let driver = m.driver.read(cx).value().trim().to_string();
                let labels = m.labels.read(cx).value();
                self.close_modal(cx);
                let title = tf!("创建数据卷 {}", name);
                self.run_task(title, cx, move |p| {
                    engine::create_volume(p, &name, &driver, &labels)
                });
            }
            Modal::CreateNetwork(m) => {
                let name = m.name.read(cx).value().trim().to_string();
                if name.is_empty() {
                    self.toast(ToastKind::Error, t("请填写网络名称"), t("例如 web-net"), cx);
                    self.focus_input(&m.name, cx);
                    return;
                }
                let subnet = m.subnet.read(cx).value().trim().to_string();
                let gateway = m.gateway.read(cx).value().trim().to_string();
                let driver = m.driver.clone();
                let internal = m.internal;
                self.close_modal(cx);
                let title = tf!("创建网络 {}", name);
                self.run_task(title, cx, move |p| {
                    engine::create_network(p, &name, &driver, &subnet, &gateway, internal)
                });
            }
            Modal::CreatePod(m) => {
                let name = m.name.read(cx).value().trim().to_string();
                if name.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请填写 Pod 名称"),
                        t("例如 media-pod"),
                        cx,
                    );
                    self.focus_input(&m.name, cx);
                    return;
                }
                let ports = split_list(&m.ports.read(cx).value());
                let share = m.share.read(cx).value().trim().to_string();
                if self
                    .profile()
                    .map(|p| !p.kind.supports_pods())
                    .unwrap_or(true)
                {
                    self.toast(
                        ToastKind::Error,
                        t("当前引擎不支持 Pod"),
                        t("请切换到 Podman 连接后再创建 Pod"),
                        cx,
                    );
                    return;
                }
                self.close_modal(cx);
                let title = tf!("创建 Pod {}", name);
                self.run_task(title, cx, move |p| {
                    engine::create_pod(p, &name, &ports, &share)
                });
            }
            Modal::AddProfile(m) => {
                let name = m.name.read(cx).value();
                let binary = m.binary.read(cx).value();
                let args = m.args.read(cx).value();
                let kind = m.kind;
                let profile = cfg::new_profile(&name, kind, &binary, &args);
                let id = profile.id.clone();
                let label = profile.name.clone();
                self.config.profiles.push(profile);
                self.close_modal(cx);
                match cfg::save_config(&self.config) {
                    Ok(()) => self.toast(ToastKind::Info, t("已添加引擎连接"), label, cx),
                    Err(e) => self.toast(ToastKind::Error, t("配置保存失败"), e, cx),
                }
                self.switch_profile(id, cx);
            }
            Modal::Rename(m) => {
                let name = m.name.read(cx).value().trim().to_string();
                if name.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("名称不能为空"),
                        t("请输入新的容器名称"),
                        cx,
                    );
                    self.focus_input(&m.name, cx);
                    return;
                }
                self.close_modal(cx);
                let id = m.id;
                let title = tf!("重命名容器为 {}", name);
                let new_id = id.clone();
                let new_name = name.clone();
                self.run_task(title, cx, move |p| {
                    engine::rename_container(p, &id, &new_name)
                });
                if let Some(focus) = &mut self.focus {
                    if focus.id == new_id {
                        // keep focus; detail reload resolves by ID
                    }
                }
            }
            Modal::TagImage(m) => {
                let target = m.target.read(cx).value().trim().to_string();
                if target.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请输入新的镜像标签"),
                        t("例如 myapp:v1.2"),
                        cx,
                    );
                    self.focus_input(&m.target, cx);
                    return;
                }
                self.close_modal(cx);
                let source = m.source;
                let title = tf!("标记镜像为 {}", target);
                self.run_task(title, cx, move |p| engine::tag_image(p, &source, &target));
            }
            Modal::BuildImage(m) => {
                let context = m.context.read(cx).value().trim().to_string();
                if context.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请填写构建上下文目录"),
                        t("例如 . 或 /home/user/app"),
                        cx,
                    );
                    self.focus_input(&m.context, cx);
                    return;
                }
                let tags = split_list(&m.tags.read(cx).value());
                if tags.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请填写镜像标签"),
                        t("例如 myapp:latest，多个标签用逗号分隔"),
                        cx,
                    );
                    self.focus_input(&m.tags, cx);
                    return;
                }
                let dockerfile = m.dockerfile.read(cx).value().trim().to_string();
                let build_args = split_list(&m.build_args.read(cx).value());
                let target = m.target.read(cx).value().trim().to_string();
                let no_cache = m.no_cache;
                let pull = m.pull;
                self.close_modal(cx);
                let title = tf!("构建镜像 {}", tags.join(", "));
                self.run_task(title, cx, move |p| {
                    engine::build_image(
                        p,
                        &context,
                        &dockerfile,
                        &tags,
                        &build_args,
                        no_cache,
                        pull,
                        &target,
                    )
                });
            }
            Modal::PushImage(m) => {
                let reference = m.reference.read(cx).value().trim().to_string();
                if reference.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请填写镜像引用"),
                        t("例如 registry.example.com/owner/app:tag"),
                        cx,
                    );
                    self.focus_input(&m.reference, cx);
                    return;
                }
                self.close_modal(cx);
                let title = tf!("推送镜像 {}", reference);
                self.run_task(title, cx, move |p| engine::push_image(p, &reference));
            }
            Modal::SaveImage(m) => {
                let references = split_list(&m.references.read(cx).value());
                let path = m.path.read(cx).value().trim().to_string();
                if references.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请填写镜像引用"),
                        t("例如 nginx:alpine"),
                        cx,
                    );
                    self.focus_input(&m.references, cx);
                    return;
                }
                if path.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请填写保存路径"),
                        t("例如 /home/user/image.tar"),
                        cx,
                    );
                    self.focus_input(&m.path, cx);
                    return;
                }
                self.close_modal(cx);
                let title = tf!("保存镜像到 {}", path);
                self.run_task(title, cx, move |p| {
                    engine::save_image(p, &references, &path)
                });
            }
            Modal::LoadImage(m) => {
                let path = m.path.read(cx).value().trim().to_string();
                if path.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请填写 tar 文件路径"),
                        t("例如 /home/user/image.tar"),
                        cx,
                    );
                    self.focus_input(&m.path, cx);
                    return;
                }
                self.close_modal(cx);
                let title = tf!("加载镜像 {}", path);
                self.run_task(title, cx, move |p| engine::load_image(p, &path));
            }
            Modal::RegistryAuth(m) => {
                let server = m.server.read(cx).value().trim().to_string();
                let label = if server.is_empty() {
                    t("默认仓库").to_string()
                } else {
                    server.clone()
                };
                if m.logout {
                    self.close_modal(cx);
                    let title = tf!("退出仓库 {}", label);
                    self.run_task(title, cx, move |p| engine::registry_logout(p, &server));
                } else {
                    let username = m.username.read(cx).value().trim().to_string();
                    let password = m.password.read(cx).value();
                    if username.is_empty() {
                        self.toast(
                            ToastKind::Error,
                            t("请填写仓库用户名"),
                            t("用户名会明文传输给仓库用于登录"),
                            cx,
                        );
                        self.focus_input(&m.username, cx);
                        return;
                    }
                    if password.is_empty() {
                        self.toast(
                            ToastKind::Error,
                            t("请填写仓库密码或访问令牌"),
                            t("密码仅通过标准输入传给引擎，不会保存到配置"),
                            cx,
                        );
                        self.focus_input(&m.password, cx);
                        return;
                    }
                    self.close_modal(cx);
                    let title = tf!("登录仓库 {}", label);
                    self.run_task(title, cx, move |p| {
                        engine::registry_login(p, &server, &username, &password)
                    });
                }
            }
            Modal::UpdateContainer(m) => {
                let memory = m.memory.read(cx).value().trim().to_string();
                let cpus = m.cpus.read(cx).value().trim().to_string();
                let restart = m.restart.clone();
                if memory.is_empty() && cpus.is_empty() && restart.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请至少修改一项"),
                        t("填写内存、CPU 限制或选择新的重启策略"),
                        cx,
                    );
                    self.focus_input(&m.memory, cx);
                    return;
                }
                let id = m.id;
                let name = m.name;
                self.close_modal(cx);
                let title = tf!("更新容器 {} 资源", name);
                self.run_task(title, cx, move |p| {
                    engine::update_container(p, &id, &memory, &cpus, &restart)
                });
            }
            Modal::ImageSearch(_) => {
                self.search_images(cx);
            }
            Modal::ContainerCopy(m) => {
                let container_path = m.container_path.read(cx).value().trim().to_string();
                let host_path = m.host_path.read(cx).value().trim().to_string();
                if container_path.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请填写容器内路径"),
                        t("例如 /app/config.yaml"),
                        cx,
                    );
                    self.focus_input(&m.container_path, cx);
                    return;
                }
                if host_path.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        if m.to_container {
                            t("请填写宿主机源路径")
                        } else {
                            t("请填写宿主机目标路径")
                        },
                        t("例如 /home/user/file.txt"),
                        cx,
                    );
                    self.focus_input(&m.host_path, cx);
                    return;
                }
                let id = m.id;
                let name = m.name;
                let to_container = m.to_container;
                self.close_modal(cx);
                let title = if to_container {
                    tf!("上传文件到容器 {}", name)
                } else {
                    tf!("从容器 {} 下载文件", name)
                };
                self.run_task(title, cx, move |p| {
                    if to_container {
                        engine::copy_to_container(p, &id, &host_path, &container_path)
                    } else {
                        engine::copy_from_container(p, &id, &container_path, &host_path)
                    }
                });
            }
            Modal::VolumeBackup(m) => {
                let path = m.path.read(cx).value().trim().to_string();
                if path.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请填写归档文件路径"),
                        t("例如 /home/user/volume.tar.gz"),
                        cx,
                    );
                    self.focus_input(&m.path, cx);
                    return;
                }
                let helper = m.helper.read(cx).value().trim().to_string();
                let volume = m.volume;
                let restore = m.restore;
                self.close_modal(cx);
                let title = if restore {
                    tf!("恢复数据卷 {}", volume)
                } else {
                    tf!("备份数据卷 {}", volume)
                };
                self.run_task(title, cx, move |p| {
                    if restore {
                        engine::restore_volume(p, &volume, &path, &helper)
                    } else {
                        engine::backup_volume(p, &volume, &path, &helper)
                    }
                });
            }
            Modal::StackDeploy(m) => {
                let yaml = m.yaml.read(cx).value();
                if yaml.trim().is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("Compose 内容不能为空"),
                        t("请至少定义一个 services 服务"),
                        cx,
                    );
                    self.focus_input(&m.yaml, cx);
                    return;
                }
                let project = m.project.read(cx).value().trim().to_string();
                let file_path = if let Some(path) = m.write_file.clone() {
                    if let Err(e) = std::fs::write(&path, &yaml) {
                        self.toast(
                            ToastKind::Error,
                            t("无法写入 Compose 文件"),
                            format!("{}：{}", path, e),
                            cx,
                        );
                        return;
                    }
                    path
                } else {
                    if let Err(e) = cfg::validate_stack_name(&project) {
                        self.toast(ToastKind::Error, t("应用栈名称无效"), e, cx);
                        self.focus_input(&m.project, cx);
                        return;
                    }
                    match cfg::write_stack_file(&project, &yaml) {
                        Ok(path) => path.to_string_lossy().to_string(),
                        Err(e) => {
                            self.toast(ToastKind::Error, t("无法保存 Compose 文件"), e, cx);
                            return;
                        }
                    }
                };
                self.close_modal(cx);
                let title = tf!("部署应用栈 {}", project);
                let project_bg = project.clone();
                self.run_task(title, cx, move |p| {
                    engine::compose_up(p, &project_bg, &file_path)
                });
            }
            Modal::Templates(_) => {}
            Modal::CommitContainer(m) => {
                let reference = m.reference.read(cx).value().trim().to_string();
                if reference.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请填写新镜像名称"),
                        t("例如 myapp:snapshot"),
                        cx,
                    );
                    self.focus_input(&m.reference, cx);
                    return;
                }
                let message = m.message.read(cx).value().trim().to_string();
                let pause = m.pause;
                let id = m.id;
                let name = m.name;
                self.close_modal(cx);
                let title = tf!("提交容器 {} 为镜像", name);
                let target = reference.clone();
                self.run_task(title, cx, move |p| {
                    engine::commit_container(p, &id, &target, &message, pause)
                });
            }
            Modal::ExportContainer(m) => {
                let path = m.path.read(cx).value().trim().to_string();
                if path.is_empty() {
                    self.toast(
                        ToastKind::Error,
                        t("请填写导出路径"),
                        t("例如 /home/user/backup.tar"),
                        cx,
                    );
                    self.focus_input(&m.path, cx);
                    return;
                }
                let id = m.id;
                let name = m.name;
                self.close_modal(cx);
                let title = tf!("导出容器 {}", name);
                self.run_task(title, cx, move |p| engine::export_container(p, &id, &path));
            }
            Modal::Confirm(m) => {
                self.close_modal(cx);
                self.execute_confirm(m.action, cx);
            }
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Command palette
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn palette_items(&self) -> Vec<PaletteItem> {
        let supports_pods = self
            .config
            .active()
            .map(|p| p.kind.supports_pods())
            .unwrap_or(false);
        let mut items = vec![
            PaletteItem {
                id: "act:run",
                title: t("运行容器"),
                subtitle: t("从镜像创建并启动新容器"),
                icon: "rocket",
                category: t("操作"),
            },
            PaletteItem {
                id: "act:pull",
                title: t("拉取镜像"),
                subtitle: t("从远程仓库下载镜像"),
                icon: "download",
                category: t("操作"),
            },
            PaletteItem {
                id: "act:build-image",
                title: t("构建镜像"),
                subtitle: t("从 Dockerfile / Containerfile 构建新镜像"),
                icon: "package",
                category: t("操作"),
            },
            PaletteItem {
                id: "act:search-image",
                title: t("搜索镜像"),
                subtitle: t("在远程镜像仓库中搜索可用镜像"),
                icon: "search",
                category: t("操作"),
            },
            PaletteItem {
                id: "act:load-image",
                title: t("加载镜像 tar"),
                subtitle: t("从宿主机 tar 归档导入镜像"),
                icon: "upload",
                category: t("操作"),
            },
            PaletteItem {
                id: "act:registry-login",
                title: t("镜像仓库登录"),
                subtitle: t("登录或退出 Docker / Podman 镜像仓库"),
                icon: "lock",
                category: t("设置"),
            },
            PaletteItem {
                id: "act:audit",
                title: t("安全巡检"),
                subtitle: t("运行离线静态配置检查并生成评分"),
                icon: "shield-check",
                category: t("洞察"),
            },
            PaletteItem {
                id: "act:refresh",
                title: t("刷新当前引擎"),
                subtitle: t("立即重新获取容器、镜像与资源统计"),
                icon: "rotate-cw",
                category: t("操作"),
            },
            PaletteItem {
                id: "act:events",
                title: t("暂停 / 恢复事件流"),
                subtitle: t("切换实时引擎事件监听"),
                icon: "activity",
                category: t("洞察"),
            },
        ];
        if self.config.profiles.len() > 1 {
            items.push(PaletteItem {
                id: "act:switch-engine",
                title: t("切换引擎"),
                subtitle: t("在 Docker 与 Podman 连接之间切换"),
                icon: "zap",
                category: t("操作"),
            });
        }
        items.push(PaletteItem {
            id: "act:add-profile",
            title: t("添加引擎连接"),
            subtitle: t("连接本地或远程 Docker / Podman"),
            icon: "server",
            category: t("设置"),
        });
        items.push(PaletteItem {
            id: "act:new-stack",
            title: t("部署应用栈"),
            subtitle: t("使用 Compose YAML 创建或更新多容器应用"),
            icon: "boxes",
            category: t("操作"),
        });
        items.push(PaletteItem {
            id: "act:templates",
            title: t("应用模板"),
            subtitle: t("一键部署 Nginx、PostgreSQL、Redis、Gitea 等常用应用"),
            icon: "package",
            category: t("操作"),
        });
        items.push(PaletteItem {
            id: "act:settings",
            title: t("设置"),
            subtitle: t("引擎连接、外观语言、刷新策略与启动模板"),
            icon: "settings",
            category: t("设置"),
        });
        items.push(PaletteItem {
            id: "act:about",
            title: t("关于 Whaler"),
            subtitle: t("版本信息、项目地址与第三方许可"),
            icon: "info",
            category: t("帮助"),
        });
        for page in Page::PRIMARY_NAV.iter().chain(Page::INSIGHT_NAV.iter()) {
            items.push(PaletteItem {
                id: page.nav_id(),
                title: page.title(),
                subtitle: page.subtitle(),
                icon: page.icon(),
                category: t("跳转"),
            });
        }
        items.extend([
            PaletteItem {
                id: "act:scan-updates",
                title: t("检查镜像更新"),
                subtitle: t("对比本地与远程仓库摘要"),
                icon: "refresh-cw",
                category: t("洞察"),
            },
            PaletteItem {
                id: "act:create-volume",
                title: t("新建数据卷"),
                subtitle: t("创建命名数据卷"),
                icon: "database",
                category: t("操作"),
            },
            PaletteItem {
                id: "act:create-network",
                title: t("新建网络"),
                subtitle: t("创建自定义容器网络"),
                icon: "network",
                category: t("操作"),
            },
            PaletteItem {
                id: "act:activity",
                title: t("打开活动日志"),
                subtitle: t("查看本次会话中的变更操作与结果"),
                icon: "history",
                category: t("洞察"),
            },
            PaletteItem {
                id: "act:clear-filter",
                title: t("清除当前筛选"),
                subtitle: t("清空搜索框与筛选条件"),
                icon: "filter",
                category: t("操作"),
            },
        ]);
        if supports_pods {
            items.push(PaletteItem {
                id: "act:create-pod",
                title: t("创建 Pod"),
                subtitle: t("Podman 专属：创建共享命名空间的容器组"),
                icon: "component",
                category: t("操作"),
            });
        }
        items
    }

    pub(crate) fn palette_filtered(&self, cx: &Context<Self>) -> Vec<PaletteItem> {
        let query = match &self.modal {
            Modal::Palette(p) => p.input.read(cx).value().trim().to_lowercase(),
            _ => String::new(),
        };
        let all = self.palette_items();
        if query.is_empty() {
            return all.into_iter().take(PALETTE_EMPTY_LIMIT).collect();
        }
        let terms: Vec<&str> = query.split_whitespace().collect();
        all.into_iter()
            .filter(|it| {
                let hay = format!("{} {} {} {}", it.title, it.subtitle, it.category, it.id)
                    .to_lowercase();
                terms.iter().all(|t| hay.contains(t))
            })
            .collect()
    }

    pub(crate) fn palette_move(&mut self, delta: isize, cx: &mut Context<Self>) {
        let len = self.palette_filtered(cx).len();
        if len == 0 {
            return;
        }
        if let Modal::Palette(p) = &mut self.modal {
            let cur = p.selected as isize;
            p.selected = (cur + delta).rem_euclid(len as isize) as usize;
            cx.notify();
        }
    }

    pub(crate) fn palette_execute(&mut self, cx: &mut Context<Self>) {
        let items = self.palette_filtered(cx);
        let selected = match &self.modal {
            Modal::Palette(p) => p.selected,
            _ => return,
        };
        let Some(item) = items
            .get(selected.min(items.len().saturating_sub(1)))
            .cloned()
        else {
            return;
        };
        self.close_modal(cx);
        match item.id {
            "nav:dashboard" => self.navigate(Page::Dashboard, cx),
            "nav:containers" => self.navigate(Page::Containers, cx),
            "nav:images" => self.navigate(Page::Images, cx),
            "nav:volumes" => self.navigate(Page::Volumes, cx),
            "nav:networks" => self.navigate(Page::Networks, cx),
            "nav:stacks" => self.navigate(Page::Stacks, cx),
            "nav:pods" => self.navigate(Page::Pods, cx),
            "nav:cleanup" => self.navigate(Page::Cleanup, cx),
            "nav:security" => self.navigate(Page::Security, cx),
            "nav:updates" => self.navigate(Page::Updates, cx),
            "nav:events" => self.navigate(Page::Events, cx),
            "act:settings" => self.open_settings(cx),
            "act:about" => self.open_about(cx),
            "act:run" => self.open_run_modal(None, cx),
            "act:pull" => self.open_pull_modal(None, cx),
            "act:build-image" => self.open_build_image_modal(None, cx),
            "act:search-image" => self.open_image_search_modal("", cx),
            "act:load-image" => self.open_load_image_modal(cx),
            "act:registry-login" => self.open_registry_auth_modal(cx),
            "act:audit" => {
                self.navigate(Page::Security, cx);
                self.run_audit(cx);
            }
            "act:refresh" => self.refresh_now(cx),
            "act:events" => self.toggle_events_follow(cx),
            "act:switch-engine" => {
                if let Some(next) = self.next_profile_id() {
                    self.switch_profile(next, cx);
                }
            }
            "act:add-profile" => self.open_add_profile_modal(cx),
            "act:new-stack" => self.open_new_stack_modal(cx),
            "act:templates" => self.open_templates_modal(cx),
            "act:scan-updates" => {
                self.navigate(Page::Updates, cx);
                self.scan_updates(cx);
            }
            "act:create-volume" => self.open_create_volume_modal(cx),
            "act:create-network" => self.open_create_network_modal(cx),
            "act:create-pod" => self.open_create_pod_modal(cx),
            "act:activity" => {
                self.drawer = Some(Drawer::Activity);
                cx.notify();
            }
            "act:clear-filter" => self.clear_query(cx),
            _ => {}
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Drawers
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn open_image_drawer(&mut self, image: Image, cx: &mut Context<Self>) {
        self.modal = Modal::None;
        self.settings_open = false;
        self.about_open = false;
        self.modal_subs.clear();
        self.engine_menu_open = false;
        self.pending_focus = None;
        let id = image.id.clone();
        self.drawer = Some(Drawer::Image {
            image,
            detail: None,
            loading: true,
            error: None,
        });
        cx.notify();
        let Some(profile) = self.profile() else {
            return;
        };
        let id_bg = id.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { engine::inspect_image(&profile, &id_bg) })
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                if let Some(Drawer::Image {
                    image,
                    detail,
                    loading,
                    error,
                }) = &mut this.drawer
                {
                    if image.id == id {
                        *loading = false;
                        match res {
                            Ok(d) => {
                                *detail = Some(d);
                                *error = None;
                            }
                            Err(e) => *error = Some(e),
                        }
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub(crate) fn open_volume_drawer(&mut self, volume: Volume, cx: &mut Context<Self>) {
        self.modal = Modal::None;
        self.settings_open = false;
        self.about_open = false;
        self.modal_subs.clear();
        self.engine_menu_open = false;
        self.pending_focus = None;
        self.drawer = Some(Drawer::Volume(volume));
        cx.notify();
    }

    pub(crate) fn open_network_drawer(&mut self, network: Network, cx: &mut Context<Self>) {
        self.modal = Modal::None;
        self.settings_open = false;
        self.about_open = false;
        self.modal_subs.clear();
        self.engine_menu_open = false;
        self.pending_focus = None;
        self.drawer = Some(Drawer::Network(network));
        cx.notify();
    }

    pub(crate) fn open_pod_drawer(&mut self, pod: Pod, cx: &mut Context<Self>) {
        self.modal = Modal::None;
        self.settings_open = false;
        self.about_open = false;
        self.modal_subs.clear();
        self.engine_menu_open = false;
        self.pending_focus = None;
        self.drawer = Some(Drawer::Pod(pod));
        cx.notify();
    }

    pub(crate) fn open_stack_logs_drawer(
        &mut self,
        name: String,
        file: Option<String>,
        containers: Vec<(String, String)>,
        cx: &mut Context<Self>,
    ) {
        self.modal = Modal::None;
        self.settings_open = false;
        self.about_open = false;
        self.modal_subs.clear();
        self.engine_menu_open = false;
        self.pending_focus = None;
        self.drawer = Some(Drawer::StackLogs {
            name,
            file,
            containers,
            logs: String::new(),
            loading: true,
            error: None,
        });
        cx.notify();
        self.reload_stack_logs(cx);
    }

    pub(crate) fn reload_stack_logs(&mut self, cx: &mut Context<Self>) {
        let Some(profile) = self.profile() else {
            return;
        };
        let Some(Drawer::StackLogs {
            name,
            file,
            containers,
            logs,
            loading,
            error,
        }) = &mut self.drawer
        else {
            return;
        };
        let name = name.clone();
        let file = file.clone();
        let containers = containers.clone();
        *loading = true;
        *error = None;
        if logs.is_empty() {
            // keep previous logs visible while refreshing, if any
        }
        cx.notify();
        let name_bg = name.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move {
                    engine::stack_logs(&profile, &name_bg, file.as_deref(), &containers)
                })
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                if let Some(Drawer::StackLogs {
                    name: current,
                    logs,
                    loading,
                    error,
                    ..
                }) = &mut this.drawer
                {
                    if current == &name {
                        *loading = false;
                        match res {
                            Ok(text) => {
                                *logs = text;
                                *error = None;
                            }
                            Err(e) => {
                                *error = Some(e);
                            }
                        }
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub(crate) fn open_activity_drawer(&mut self, cx: &mut Context<Self>) {
        self.modal = Modal::None;
        self.settings_open = false;
        self.about_open = false;
        self.modal_subs.clear();
        self.engine_menu_open = false;
        self.pending_focus = None;
        self.drawer = Some(Drawer::Activity);
        cx.notify();
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Container focus / details / logs / terminal
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn open_container(&mut self, id: String, tab: ContainerTab, cx: &mut Context<Self>) {
        self.settings_open = false;
        self.about_open = false;
        self.stop_focus_log();
        let terminal_input = cx.new(|cx| {
            TextInput::new(cx, t("输入命令后回车执行，例如 uname -a"), "").monospace(true)
        });
        let sub = cx.subscribe(
            &terminal_input,
            |this: &mut Whaler, _input, ev: &InputEvent, cx| {
                if let InputEvent::Submit(cmd) = ev {
                    this.exec_terminal(cmd.clone(), cx);
                }
            },
        );
        self.terminal_sub = Some(sub);
        let files_input = cx
            .new(|cx| TextInput::new(cx, t("容器内路径，例如 /etc 或 /app"), "/").monospace(true));
        let files_sub = cx.subscribe(
            &files_input,
            |this: &mut Whaler, _input, ev: &InputEvent, cx| {
                if let InputEvent::Submit(path) = ev {
                    let path = path.trim().to_string();
                    this.load_container_files(if path.is_empty() { "/".into() } else { path }, cx);
                }
            },
        );
        self.files_sub = Some(files_sub);
        self.focus = Some(ContainerFocus {
            id,
            tab: ContainerTab::Overview,
            detail: None,
            detail_loading: true,
            detail_error: None,
            logs: String::new(),
            log_loading: false,
            log_error: None,
            log_loaded: false,
            follow: false,
            log_stream: None,
            log_seen: 0,
            log_scroll: ScrollHandle::new(),
            terminal_input,
            terminal_lines: vec![],
            terminal_running: false,
            terminal_scroll: ScrollHandle::new(),
            files_input,
            files_listing: String::new(),
            files_loading: false,
            files_error: None,
            files_loaded: false,
            files_scroll: ScrollHandle::new(),
            config_scroll: ScrollHandle::new(),
            cpu_history: VecDeque::with_capacity(HISTORY_LEN),
            mem_history: VecDeque::with_capacity(HISTORY_LEN),
        });
        self.page = Page::Containers;
        self.query.clear();
        self.search_input
            .update(cx, |input, cx| input.set_value_silent("", cx));
        self.reload_focus_detail(cx);
        if tab != ContainerTab::Overview {
            self.switch_focus_tab(tab, cx);
        }
        cx.notify();
    }

    pub(crate) fn reload_focus_detail(&mut self, cx: &mut Context<Self>) {
        let Some(profile) = self.profile() else {
            return;
        };
        let Some(focus) = self.focus.as_mut() else {
            return;
        };
        let id = focus.id.clone();
        if focus.detail.is_none() {
            focus.detail_loading = true;
            focus.detail_error = None;
        }
        let ports = self
            .snapshot
            .container(&id)
            .map(|c| c.ports.clone())
            .unwrap_or_default();
        cx.notify();
        let id_bg = id.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(
                    async move { engine::inspect_container(&profile, &id_bg, &ports) },
                )
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                if let Some(focus) = &mut this.focus {
                    if focus.id == id {
                        match res {
                            Ok(d) => {
                                focus.detail = Some(d);
                                focus.detail_error = None;
                            }
                            Err(e) => {
                                focus.detail_error = Some(e);
                            }
                        }
                        focus.detail_loading = false;
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub(crate) fn switch_focus_tab(&mut self, tab: ContainerTab, cx: &mut Context<Self>) {
        if let Some(focus) = &mut self.focus {
            if focus.tab == ContainerTab::Logs && tab != ContainerTab::Logs {
                if let Some(stream) = focus.log_stream.take() {
                    stream.stop();
                }
                focus.follow = false;
                focus.log_seen = 0;
            }
            focus.tab = tab;
        } else {
            return;
        }
        match tab {
            ContainerTab::Logs => {
                // Always refresh the static snapshot when entering the Logs tab.
                self.load_focus_logs(cx);
            }
            ContainerTab::Terminal => {
                if let Some(focus) = &self.focus {
                    let input = focus.terminal_input.clone();
                    self.focus_input(&input, cx);
                }
            }
            ContainerTab::Files => {
                let should_load = self
                    .focus
                    .as_ref()
                    .map(|f| !f.files_loaded && !f.files_loading)
                    .unwrap_or(false);
                if should_load {
                    self.load_container_files("/".into(), cx);
                }
            }
            _ => {}
        }
        cx.notify();
    }

    pub(crate) fn load_container_files(&mut self, path: String, cx: &mut Context<Self>) {
        let Some(profile) = self.profile() else {
            return;
        };
        let Some(focus) = self.focus.as_mut() else {
            return;
        };
        let id = focus.id.clone();
        let input = focus.files_input.clone();
        let path = if path.trim().is_empty() {
            "/".to_string()
        } else {
            path.trim().to_string()
        };
        input.update(cx, |inp, cx| inp.set_value_silent(path.clone(), cx));
        focus.files_loading = true;
        focus.files_error = None;
        cx.notify();
        let id_bg = id.clone();
        let path_bg = path.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move {
                    engine::list_container_files(&profile, &id_bg, &path_bg)
                })
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                if let Some(focus) = &mut this.focus {
                    if focus.id == id {
                        focus.files_loading = false;
                        focus.files_loaded = true;
                        match res {
                            Ok(text) => {
                                focus.files_listing = text;
                                focus.files_error = None;
                            }
                            Err(e) => {
                                focus.files_listing.clear();
                                focus.files_error = Some(e);
                            }
                        }
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub(crate) fn open_container_copy_modal(
        &mut self,
        id: String,
        name: String,
        to_container: bool,
        current_path: String,
        cx: &mut Context<Self>,
    ) {
        self.begin_modal();
        let container_path = self.make_input(
            cx,
            t("容器内路径，例如 /app/config.yaml"),
            &current_path,
            true,
        );
        let host_path = self.make_input(
            cx,
            if to_container {
                t("宿主机源路径，例如 /home/user/file.txt")
            } else {
                t("宿主机目标路径，例如 /home/user/downloads/")
            },
            "",
            true,
        );
        self.modal = Modal::ContainerCopy(ContainerCopyModal {
            id,
            name,
            container_path: container_path.clone(),
            host_path: host_path.clone(),
            to_container,
        });
        self.track_modal_inputs(cx, &[container_path, host_path.clone()]);
        self.focus_input(&host_path, cx);
        cx.notify();
    }

    pub(crate) fn load_focus_logs(&mut self, cx: &mut Context<Self>) {
        let Some(profile) = self.profile() else {
            return;
        };
        let Some(focus) = self.focus.as_mut() else {
            return;
        };
        if let Some(stream) = focus.log_stream.take() {
            stream.stop();
        }
        let id = focus.id.clone();
        focus.follow = false;
        focus.log_seen = 0;
        focus.log_loading = true;
        focus.log_error = None;
        cx.notify();
        let id_bg = id.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { engine::container_logs(&profile, &id_bg, 500) })
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                if let Some(focus) = &mut this.focus {
                    if focus.id == id {
                        focus.log_loading = false;
                        focus.log_loaded = true;
                        focus.follow = false;
                        match res {
                            Ok(text) => {
                                focus.logs = if text.is_empty() {
                                    String::new()
                                } else {
                                    format!("{text}\n")
                                };
                                focus.log_error = None;
                                focus.log_scroll.scroll_to_bottom();
                            }
                            Err(e) => {
                                focus.log_error = Some(e);
                            }
                        }
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub(crate) fn toggle_log_follow(&mut self, cx: &mut Context<Self>) {
        let Some(profile) = self.profile() else {
            return;
        };
        let is_following = self.focus.as_ref().map(|f| f.follow).unwrap_or(false);
        if is_following {
            self.load_focus_logs(cx);
            return;
        }
        let Some(focus) = self.focus.as_mut() else {
            return;
        };
        if let Some(stream) = focus.log_stream.take() {
            stream.stop();
        }
        let id = focus.id.clone();
        let args = vec![
            "logs".to_string(),
            "--tail".to_string(),
            "500".to_string(),
            "--follow".to_string(),
            id.clone(),
        ];
        match LineStream::spawn(&profile, args) {
            Ok(stream) => {
                focus.log_stream = Some(stream);
                focus.logs.clear();
                focus.log_seen = 0;
                focus.follow = true;
                focus.log_loaded = true;
                focus.log_loading = false;
                focus.log_error = None;
                cx.notify();
            }
            Err(e) => {
                focus.follow = false;
                focus.log_error = Some(e.clone());
                self.toast(ToastKind::Error, t("无法跟随日志"), e, cx);
            }
        }
    }

    pub(crate) fn exec_terminal(&mut self, command: String, cx: &mut Context<Self>) {
        let cmd = command.trim().to_string();
        if cmd.is_empty() {
            return;
        }
        let Some(profile) = self.profile() else {
            return;
        };
        let Some(focus) = self.focus.as_mut() else {
            return;
        };
        if focus.terminal_running {
            return;
        }
        let id = focus.id.clone();
        focus
            .terminal_lines
            .push(TerminalEntry::Command(cmd.clone()));
        focus.terminal_running = true;
        let input = focus.terminal_input.clone();
        input.update(cx, |i, cx| i.set_value_silent("", cx));
        focus.terminal_scroll.scroll_to_bottom();
        if focus.terminal_lines.len() > 240 {
            let drop = focus.terminal_lines.len() - 200;
            focus.terminal_lines.drain(0..drop);
        }
        cx.notify();
        let id_bg = id.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { engine::exec_in_container(&profile, &id_bg, &cmd) })
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                if let Some(focus) = &mut this.focus {
                    if focus.id == id {
                        focus.terminal_running = false;
                        match res {
                            Ok(out) => {
                                if out.trim().is_empty() {
                                    focus.terminal_lines.push(TerminalEntry::Output(
                                        "（命令执行成功，无输出）".into(),
                                    ));
                                } else {
                                    focus.terminal_lines.push(TerminalEntry::Output(out));
                                }
                            }
                            Err(e) => focus.terminal_lines.push(TerminalEntry::Error(e)),
                        }
                        focus.terminal_scroll.scroll_to_bottom();
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Container actions
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn do_container_action(
        &mut self,
        id: String,
        name: String,
        verb: &'static str,
        cx: &mut Context<Self>,
    ) {
        let title = tf!("{}容器 {}", engine::verb_label(verb), name);
        self.run_task(title, cx, move |p| engine::container_action(p, &id, verb));
    }

    pub(crate) fn do_bulk_action(
        &mut self,
        ids: Vec<String>,
        verb: &'static str,
        force: bool,
        cx: &mut Context<Self>,
    ) {
        if ids.is_empty() {
            return;
        }
        let title = tf!("批量{} {} 个容器", engine::verb_label(verb), ids.len());
        self.run_task(title, cx, move |p| {
            engine::bulk_container_action(p, &ids, verb, force)
        });
    }

    pub(crate) fn ask_remove_container(
        &mut self,
        id: String,
        name: String,
        cx: &mut Context<Self>,
    ) {
        self.open_confirm(
            ConfirmModal {
                title: t("删除容器").into(),
                message: tf!(
                    "确定要强制删除容器「{}」吗？容器内未持久化的数据将丢失，此操作不可恢复。",
                    name
                ),
                confirm_label: t("删除容器").into(),
                danger: true,
                action: ConfirmAction::RemoveContainer { id, name },
            },
            cx,
        );
    }

    pub(crate) fn ask_remove_selected(&mut self, cx: &mut Context<Self>) {
        let mut items: Vec<(String, String)> = self
            .snapshot
            .containers
            .iter()
            .filter(|c| self.selected_containers.contains(&c.id))
            .map(|c| (c.id.clone(), c.name.clone()))
            .collect();
        if items.is_empty() {
            self.toast(
                ToastKind::Info,
                t("未选择容器"),
                t("请先勾选要删除的容器"),
                cx,
            );
            return;
        }
        items.sort_by(|a, b| a.1.cmp(&b.1));
        let names: Vec<String> = items.iter().take(4).map(|(_, n)| n.clone()).collect();
        let more = if items.len() > 4 {
            tf!(" 等 {} 个", items.len())
        } else {
            String::new()
        };
        self.open_confirm(
            ConfirmModal {
                title: tf!("删除 {} 个容器", items.len()),
                message: tf!(
                    "将强制删除：{}{}。未持久化的数据会丢失，此操作不可恢复。",
                    names.join(t("、")),
                    more
                ),
                confirm_label: t("全部删除").into(),
                danger: true,
                action: ConfirmAction::RemoveContainers(items),
            },
            cx,
        );
    }

    pub(crate) fn toggle_container_selected(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.selected_containers.remove(id) {
            self.selected_containers.insert(id.to_string());
        }
        cx.notify();
    }

    pub(crate) fn visible_container_ids(&self) -> Vec<String> {
        let q = self.query.trim().to_lowercase();
        self.snapshot
            .containers
            .iter()
            .filter(|c| self.container_filter.matches(c))
            .filter(|c| container_matches(c, &q))
            .map(|c| c.id.clone())
            .collect()
    }

    pub(crate) fn toggle_select_all_visible(&mut self, cx: &mut Context<Self>) {
        let ids = self.visible_container_ids();
        let all_selected =
            !ids.is_empty() && ids.iter().all(|id| self.selected_containers.contains(id));
        if all_selected {
            for id in ids {
                self.selected_containers.remove(&id);
            }
        } else {
            for id in ids {
                self.selected_containers.insert(id);
            }
        }
        cx.notify();
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Running containers / pull
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn clone_focus_container(&mut self, cx: &mut Context<Self>) {
        let Some(detail) = self.focus.as_ref().and_then(|f| f.detail.clone()) else {
            self.toast(
                ToastKind::Info,
                t("容器详情尚未加载"),
                t("请稍候片刻，等待 inspect 数据完成后再克隆"),
                cx,
            );
            return;
        };
        let mut ports = vec![];
        for p in &detail.ports {
            if p.host_port == 0 {
                continue;
            }
            let mut s = String::new();
            if !p.host_ip.is_empty() && p.host_ip != "0.0.0.0" && p.host_ip != "::" {
                if p.host_ip.contains(':') {
                    s.push_str(&format!("[{}]:", p.host_ip));
                } else {
                    s.push_str(&format!("{}:", p.host_ip));
                }
            }
            s.push_str(&format!("{}:{}", p.host_port, p.container_port));
            if !p.protocol.is_empty() && p.protocol != "tcp" {
                s.push_str(&format!("/{}", p.protocol));
            }
            ports.push(s);
        }
        let env: Vec<String> = detail
            .env
            .iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect();
        let volumes: Vec<String> = detail
            .mounts
            .iter()
            .filter_map(|m| {
                let src = if m.kind.eq_ignore_ascii_case("volume") {
                    if m.name.is_empty() {
                        return None;
                    }
                    m.name.clone()
                } else if m.kind.eq_ignore_ascii_case("bind") {
                    if m.source.is_empty() {
                        return None;
                    }
                    m.source.clone()
                } else {
                    return None;
                };
                let mut s = format!("{}:{}", src, m.destination);
                if !m.rw {
                    s.push_str(":ro");
                }
                Some(s)
            })
            .collect();
        let (command, entrypoint) = (detail.command.trim(), detail.entrypoint.trim());
        let full_command = if entrypoint.is_empty() {
            command.to_string()
        } else if command.is_empty() || command == entrypoint {
            entrypoint.to_string()
        } else {
            format!("{} {}", entrypoint, command)
        };
        let restart = if detail.host.restart_policy.trim().is_empty() {
            "no".to_string()
        } else {
            detail.host.restart_policy.clone()
        };
        let cpus = if detail.host.nano_cpus > 0 {
            let value = detail.host.nano_cpus as f64 / 1_000_000_000.0;
            let text = format!("{:.3}", value);
            text.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            String::new()
        };
        let spec = RunSpec {
            image: detail.image.clone(),
            name: format!("{}-copy", detail.name),
            ports,
            env,
            volumes,
            command: full_command,
            restart,
            network: detail
                .networks
                .first()
                .map(|n| n.name.clone())
                .unwrap_or_default(),
            working_dir: detail.working_dir.clone(),
            memory: if detail.host.memory > 0 {
                detail.host.memory.to_string()
            } else {
                String::new()
            },
            cpus,
            privileged: detail.host.privileged,
            auto_remove: detail.host.auto_remove,
            publish_all: detail.host.publish_all,
            start: true,
            pod: String::new(),
        };
        self.open_run_modal(Some(spec), cx);
    }

    pub(crate) fn start_run(&mut self, spec: RunSpec, cx: &mut Context<Self>) {
        let Some(profile) = self.profile() else {
            self.toast(
                ToastKind::Error,
                t("未选择引擎"),
                t("请先选择一个引擎连接"),
                cx,
            );
            return;
        };
        let label = if spec.name.trim().is_empty() {
            spec.image.clone()
        } else {
            spec.name.clone()
        };
        let started = spec.start;
        let title = if started {
            tf!("启动容器 {}", label)
        } else {
            tf!("创建容器 {}", label)
        };
        self.pending_tasks += 1;
        self.next_auto_refresh = Instant::now() + Duration::from_secs(8);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { engine::run_container(&profile, &spec) })
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                this.finish_run(title, started, res, cx);
            });
        })
        .detach();
    }

    fn finish_run(
        &mut self,
        title: String,
        started: bool,
        result: Result<String, String>,
        cx: &mut Context<Self>,
    ) {
        self.pending_tasks = self.pending_tasks.saturating_sub(1);
        match result {
            Ok(id) => {
                let id = id.trim().to_string();
                if started {
                    self.push_activity(title.clone(), true, tf!("容器已启动 · ID {}", id));
                    self.toast(ToastKind::Success, title, t("容器已启动"), cx);
                } else {
                    self.push_activity(title.clone(), true, tf!("容器已创建 · ID {}", id));
                    self.toast(
                        ToastKind::Success,
                        title,
                        t("容器已创建，可在列表中手动启动"),
                        cx,
                    );
                }
                self.page = Page::Containers;
                self.selected_containers.clear();
                self.container_filter = ContainerFilter::All;
                self.query.clear();
                self.search_input
                    .update(cx, |i, cx| i.set_value_silent("", cx));
                if !id.is_empty() {
                    self.open_container(id, ContainerTab::Overview, cx);
                }
                self.refresh_all(cx);
            }
            Err(e) => {
                self.push_activity(title.clone(), false, e.clone());
                self.toast(ToastKind::Error, title, ellipsize(&e, 220), cx);
            }
        }
    }

    pub(crate) fn pull_single_update(&mut self, image: &Image, cx: &mut Context<Self>) {
        let Some(profile) = self.profile() else {
            return;
        };
        let reference = image.reference();
        let key = image.update_key();
        let title = tf!("拉取更新 {}", reference);
        self.pending_tasks += 1;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { engine::pull_image(&profile, &reference) })
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                this.pending_tasks = this.pending_tasks.saturating_sub(1);
                match res {
                    Ok(msg) => {
                        this.updates.remove(&key);
                        this.push_activity(title.clone(), true, msg.clone());
                        this.toast(
                            ToastKind::Success,
                            title,
                            t("镜像已更新，重新创建容器后生效"),
                            cx,
                        );
                    }
                    Err(e) => {
                        this.push_activity(title.clone(), false, e.clone());
                        this.toast(ToastKind::Error, title, ellipsize(&e, 200), cx);
                    }
                }
                this.refresh_all(cx);
            });
        })
        .detach();
    }

    fn pull_all_updates(&mut self, refs: Vec<String>, cx: &mut Context<Self>) {
        if refs.is_empty() {
            return;
        }
        let Some(profile) = self.profile() else {
            return;
        };
        let count = refs.len();
        let title = tf!("批量拉取 {} 个镜像更新", count);
        self.pending_tasks += 1;
        self.updates.clear();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move {
                    let mut ok = 0;
                    let mut fails: Vec<String> = vec![];
                    for r in refs {
                        match engine::pull_image(&profile, &r) {
                            Ok(_) => ok += 1,
                            Err(e) => fails.push(format!("{}: {}", r, engine::first_line(&e))),
                        }
                    }
                    if fails.is_empty() {
                        Ok(tf!("成功拉取 {} 个镜像，重新创建容器后生效", ok))
                    } else if ok == 0 {
                        Err(tf!("全部失败：{}", fails.join(t("；"))))
                    } else {
                        Err(tf!(
                            "成功 {} 个，失败 {} 个：{}",
                            ok,
                            fails.len(),
                            fails.join(t("；"))
                        ))
                    }
                })
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                this.finish_task(title, res, cx);
            });
        })
        .detach();
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Confirmation execution
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn ask_prune(&mut self, kinds: Vec<PruneKind>, cx: &mut Context<Self>) {
        if kinds.is_empty() {
            self.toast(
                ToastKind::Info,
                t("未选择清理项"),
                t("请至少勾选一项要清理的资源"),
                cx,
            );
            return;
        }
        let labels: Vec<&str> = kinds.iter().map(|k| k.label()).collect();
        self.open_confirm(
            ConfirmModal {
                title: t("执行资源清理").into(),
                message: tf!(
                    "将永久清理：{}。未使用的数据一旦删除无法恢复，请确认没有仍需保留的内容。",
                    labels.join(t("、"))
                ),
                confirm_label: t("开始清理").into(),
                danger: true,
                action: ConfirmAction::Prune(kinds),
            },
            cx,
        );
    }

    pub(crate) fn ask_stop_all(&mut self, cx: &mut Context<Self>) {
        let running: Vec<String> = self
            .snapshot
            .containers
            .iter()
            .filter(|c| matches!(c.state.as_str(), "running" | "restarting" | "paused"))
            .map(|c| c.id.clone())
            .collect();
        if running.is_empty() {
            self.toast(
                ToastKind::Info,
                t("没有运行中的容器"),
                t("当前所有容器都已停止"),
                cx,
            );
            return;
        }
        self.open_confirm(
            ConfirmModal {
                title: t("停止全部容器").into(),
                message: tf!(
                    "将停止当前引擎上 {} 个正在运行的容器，正在处理的请求会被中断。",
                    running.len()
                ),
                confirm_label: t("全部停止").into(),
                danger: true,
                action: ConfirmAction::StopAll,
            },
            cx,
        );
    }

    fn execute_confirm(&mut self, action: ConfirmAction, cx: &mut Context<Self>) {
        match action {
            ConfirmAction::RemoveContainer { id, name } => {
                if let Some(focus) = &self.focus {
                    if focus.id == id || id.starts_with(&focus.id) || focus.id.starts_with(&id) {
                        self.close_focus(cx);
                    }
                }
                self.selected_containers.remove(&id);
                let title = tf!("删除容器 {}", name);
                let rm_id = id;
                self.run_task(title, cx, move |p| {
                    engine::remove_container(p, &rm_id, true)
                });
            }
            ConfirmAction::RemoveContainers(items) => {
                let ids: Vec<String> = items.iter().map(|(id, _)| id.clone()).collect();
                let focus_removed = self
                    .focus
                    .as_ref()
                    .map(|f| {
                        ids.iter()
                            .any(|id| *id == f.id || id.starts_with(&f.id) || f.id.starts_with(id))
                    })
                    .unwrap_or(false);
                if focus_removed {
                    self.close_focus(cx);
                }
                self.selected_containers.clear();
                let count = ids.len();
                let title = tf!("删除 {} 个容器", count);
                self.run_task(title, cx, move |p| {
                    engine::bulk_container_action(p, &ids, "remove", true)
                });
            }
            ConfirmAction::RemoveImage { target, label } => {
                let title = tf!("删除镜像 {}", label);
                self.run_task(title, cx, move |p| engine::remove_image(p, &target, false));
            }
            ConfirmAction::RemoveVolume { name } => {
                let title = tf!("删除数据卷 {}", name);
                self.run_task(title, cx, move |p| engine::remove_volume(p, &name, false));
            }
            ConfirmAction::RemoveNetwork { name } => {
                let title = tf!("删除网络 {}", name);
                self.run_task(title, cx, move |p| engine::remove_network(p, &name));
            }
            ConfirmAction::RemovePod { name } => {
                let title = tf!("删除 Pod {}", name);
                self.run_task(title, cx, move |p| engine::remove_pod(p, &name, true));
            }
            ConfirmAction::Prune(kinds) => {
                let title = t("清理引擎资源").to_string();
                self.run_task(title, cx, move |p| engine::prune_many(p, &kinds));
            }
            ConfirmAction::StopAll => {
                let ids: Vec<String> = self
                    .snapshot
                    .containers
                    .iter()
                    .filter(|c| matches!(c.state.as_str(), "running" | "restarting" | "paused"))
                    .map(|c| c.id.clone())
                    .collect();
                self.do_bulk_action(ids, "stop", false, cx);
            }
            ConfirmAction::PullAllUpdates(refs) => {
                self.pull_all_updates(refs, cx);
            }
            ConfirmAction::ComposeDown { project, file } => {
                let title = tf!("移除应用栈 {}", project);
                self.run_task(title, cx, move |p| engine::compose_down(p, &project, &file));
            }
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Security audit
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn run_audit(&mut self, cx: &mut Context<Self>) {
        if self.audit_loading {
            return;
        }
        let Some(profile) = self.profile() else {
            return;
        };
        let epoch = self.epoch;
        let items: Vec<(String, Vec<Port>)> = self
            .snapshot
            .containers
            .iter()
            .map(|c| (c.id.clone(), c.ports.clone()))
            .collect();
        self.audit_loading = true;
        self.audit_errors = 0;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (report, errors) = cx
                .background_spawn(async move {
                    let mut details = vec![];
                    let mut errors = 0usize;
                    for (id, ports) in items {
                        match engine::inspect_container(&profile, &id, &ports) {
                            Ok(d) => details.push(d),
                            Err(_) => errors += 1,
                        }
                    }
                    (audit_containers(&details), errors)
                })
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                this.audit_loading = false;
                if this.epoch == epoch {
                    let count = report.containers.len();
                    let high = report.high;
                    this.audit = Some(report);
                    this.audit_errors = errors;
                    this.audit_filter = AuditFilter::All;
                    cx.notify();
                    if errors > 0 {
                        this.toast(
                            ToastKind::Info,
                            t("安全巡检完成（部分容器未检查）"),
                            tf!("已检查 {} 个容器，{} 个容器 inspect 失败", count, errors),
                            cx,
                        );
                    } else if count > 0 && high > 0 {
                        this.toast(
                            ToastKind::Info,
                            t("安全巡检完成"),
                            tf!("发现 {} 项高危问题，建议尽快处理", high),
                            cx,
                        );
                    }
                }
            });
        })
        .detach();
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Image update radar
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn scan_updates(&mut self, cx: &mut Context<Self>) {
        if self.updates_scanning {
            return;
        }
        let images = self.snapshot.images.clone();
        if images.is_empty() {
            self.toast(
                ToastKind::Info,
                t("没有可检查的镜像"),
                t("先拉取或构建一个镜像"),
                cx,
            );
            return;
        }
        let epoch = self.epoch;
        self.updates_scanning = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let results = cx
                .background_spawn(async move { registry::check_updates(&images) })
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                this.updates_scanning = false;
                if this.epoch != epoch {
                    return;
                }
                let mut map = HashMap::new();
                for r in results {
                    map.insert(format!("{}|{}", r.image_id, r.image), r);
                }
                let available = map
                    .values()
                    .filter(|r| r.status == UpdateStatus::UpdateAvailable)
                    .count();
                let up_to_date = map
                    .values()
                    .filter(|r| r.status == UpdateStatus::UpToDate)
                    .count();
                let failed = map
                    .values()
                    .filter(|r| r.status == UpdateStatus::Error)
                    .count();
                let local = map
                    .values()
                    .filter(|r| r.status == UpdateStatus::LocalOnly)
                    .count();
                this.updates = map;
                this.updates_last_scan = Some(chrono::Utc::now().timestamp());
                cx.notify();
                let msg = tf!(
                    "{} 个可更新 · {} 个最新 · {} 个仅本地 · {} 个失败",
                    available,
                    up_to_date,
                    local,
                    failed
                );
                let kind = if available > 0 {
                    ToastKind::Info
                } else {
                    ToastKind::Success
                };
                this.toast(kind, t("镜像更新检查完成"), msg, cx);
            });
        })
        .detach();
    }

    pub(crate) fn recheck_single_update(&mut self, image: &Image, cx: &mut Context<Self>) {
        let epoch = self.epoch;
        let img = image.clone();
        self.pending_tasks += 1;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { registry::check_image_update(&img) })
                .await;
            let _ = this.update(cx, |this: &mut Whaler, cx| {
                this.pending_tasks = this.pending_tasks.saturating_sub(1);
                if this.epoch == epoch {
                    let key = format!("{}|{}", res.image_id, res.image);
                    this.updates.insert(key, res);
                    if this.updates_last_scan.is_none() {
                        this.updates_last_scan = Some(chrono::Utc::now().timestamp());
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn ask_pull_all_updates(&mut self, cx: &mut Context<Self>) {
        let refs: Vec<String> = self
            .snapshot
            .images
            .iter()
            .filter(|img| {
                self.updates
                    .get(&img.update_key())
                    .map(|r| r.status == UpdateStatus::UpdateAvailable)
                    .unwrap_or(false)
            })
            .map(|img| img.reference())
            .collect();
        if refs.is_empty() {
            self.toast(
                ToastKind::Info,
                t("没有可更新的镜像"),
                t("先运行一次更新检查"),
                cx,
            );
            return;
        }
        self.open_confirm(
            ConfirmModal {
                title: tf!("拉取 {} 个镜像更新", refs.len()),
                message: tf!(
                    "将依次重新拉取：{}。已有容器不会自动重建，更新后请重新创建容器以应用新版本。",
                    refs.join(t("、"))
                ),
                confirm_label: t("全部拉取").into(),
                danger: false,
                action: ConfirmAction::PullAllUpdates(refs),
            },
            cx,
        );
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Events
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn stop_events(&mut self) {
        if let Some(stream) = self.event_stream.take() {
            stream.stop();
        }
        self.events_following = false;
        self.event_seen = 0;
    }

    fn attach_event_stream(&mut self, profile: &Profile) -> Result<(), String> {
        let since = chrono::Utc::now().timestamp();
        let args = engine::events_args(profile, since);
        let stream = LineStream::spawn(profile, args)?;
        self.event_stream = Some(stream);
        self.event_seen = 0;
        self.events_following = true;
        Ok(())
    }

    pub(crate) fn start_events(&mut self, prefill: bool, cx: &mut Context<Self>) {
        self.stop_events();
        self.events.clear();
        let Some(profile) = self.profile() else {
            return;
        };
        if !self.snapshot.info.connected && self.initial_loaded {
            // Engine is offline; avoid spawning a noisy failing stream.
            return;
        }
        if let Err(e) = self.attach_event_stream(&profile) {
            self.events_following = false;
            self.toast(
                ToastKind::Error,
                t("事件流启动失败"),
                ellipsize(&e, 160),
                cx,
            );
        }
        if prefill {
            let epoch = self.epoch;
            cx.spawn(async move |this, cx| {
                let res = cx
                    .background_spawn(async move { engine::recent_events(&profile, 120) })
                    .await;
                let _ = this.update(cx, |this: &mut Whaler, cx| {
                    if this.epoch != epoch {
                        return;
                    }
                    if let Ok(evs) = res {
                        if !evs.is_empty() {
                            this.events.extend(evs);
                            this.events.sort_by(|a, b| {
                                b.time.cmp(&a.time).then_with(|| b.nanos.cmp(&a.nanos))
                            });
                            this.events.dedup_by(|a, b| {
                                a.time == b.time
                                    && a.nanos == b.nanos
                                    && a.actor_id == b.actor_id
                                    && a.action == b.action
                            });
                            this.events.truncate(500);
                            cx.notify();
                        }
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    pub(crate) fn toggle_events_follow(&mut self, cx: &mut Context<Self>) {
        if self.events_following {
            self.stop_events();
            cx.notify();
        } else {
            self.start_events(true, cx);
        }
    }

    pub(crate) fn events_counts(&self, filter: EventsFilter) -> usize {
        self.events.iter().filter(|e| filter.matches(e)).count()
    }
}

pub fn container_matches(c: &Container, q: &str) -> bool {
    if q.is_empty() {
        return true;
    }
    let hay = format!(
        "{} {} {} {} {} {} {} {} {}",
        c.name,
        c.id,
        c.image,
        c.ports_text(),
        c.state,
        c.state_label(),
        c.project().unwrap_or(""),
        c.service().unwrap_or(""),
        c.labels
            .get("com.docker.compose.service")
            .cloned()
            .unwrap_or_default(),
    )
    .to_lowercase();
    q.split_whitespace().all(|t| hay.contains(t))
}

pub fn container_by_id<'a>(snapshot: &'a Snapshot, id: &str) -> Option<&'a Container> {
    snapshot
        .containers
        .iter()
        .find(|c| c.id == id || c.id.starts_with(id) || c.name == id)
}

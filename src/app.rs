use crate::backend::audit::AuditReport;
use crate::backend::config as cfg;
use crate::backend::engine::PruneKind;
use crate::backend::models::*;
use crate::backend::registry::UpdateResult;
use crate::backend::stream::LineStream;
use crate::i18n::t;
use crate::input::{InputEvent, TextInput};
use crate::theme::{self, ThemeMode, ThemeVariant, resolve_variant};
use gpui::{
    App, ClipboardItem, Context, Entity, FocusHandle, Render, ScrollHandle, Subscription, Window,
    WindowAppearance, actions, div, prelude::*, px,
};
use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

actions!(whaler, [OpenPalette, RefreshEngine, CloseOverlay]);

pub const APP_VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION_MAJOR"),
    ".",
    env!("CARGO_PKG_VERSION_MINOR")
);
pub const APP_VERSION_FULL: &str = env!("CARGO_PKG_VERSION");
pub const HISTORY_LEN: usize = 48;
pub const PALETTE_EMPTY_LIMIT: usize = 8;

// ─────────────────────────────────────────────────────────────────────────────
// Navigation
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Containers,
    Images,
    Volumes,
    Networks,
    Stacks,
    Pods,
    Cleanup,
    Security,
    Updates,
    Events,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Page::Dashboard => t("工作台"),
            Page::Containers => t("容器"),
            Page::Images => t("镜像"),
            Page::Volumes => t("数据卷"),
            Page::Networks => t("网络"),
            Page::Stacks => t("应用栈"),
            Page::Pods => "Pods",
            Page::Cleanup => t("资源清理"),
            Page::Security => t("安全巡检"),
            Page::Updates => t("镜像更新"),
            Page::Events => t("事件流"),
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Page::Dashboard => t("引擎总览、资源趋势与快捷操作"),
            Page::Containers => t("生命周期管理、实时日志与容器内终端"),
            Page::Images => t("本地镜像、标签、拉取与更新雷达"),
            Page::Volumes => t("持久化数据卷与挂载信息"),
            Page::Networks => t("容器网络、子网与网关配置"),
            Page::Stacks => t("自动识别 Compose 项目并批量管理"),
            Page::Pods => t("Podman 专属的容器组（Pod）管理"),
            Page::Cleanup => t("磁盘占用分析与安全的一键清理"),
            Page::Security => t("离线静态配置巡检与风险评分"),
            Page::Updates => t("对比远程仓库摘要，发现可拉取的镜像更新"),
            Page::Events => t("引擎实时事件时间线"),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Page::Dashboard => "layout-dashboard",
            Page::Containers => "container",
            Page::Images => "layers",
            Page::Volumes => "database",
            Page::Networks => "network",
            Page::Stacks => "boxes",
            Page::Pods => "component",
            Page::Cleanup => "sparkles",
            Page::Security => "shield-check",
            Page::Updates => "refresh-cw",
            Page::Events => "activity",
        }
    }

    pub fn nav_id(self) -> &'static str {
        match self {
            Page::Dashboard => "nav:dashboard",
            Page::Containers => "nav:containers",
            Page::Images => "nav:images",
            Page::Volumes => "nav:volumes",
            Page::Networks => "nav:networks",
            Page::Stacks => "nav:stacks",
            Page::Pods => "nav:pods",
            Page::Cleanup => "nav:cleanup",
            Page::Security => "nav:security",
            Page::Updates => "nav:updates",
            Page::Events => "nav:events",
        }
    }

    pub const PRIMARY_NAV: [Page; 7] = [
        Page::Dashboard,
        Page::Containers,
        Page::Images,
        Page::Volumes,
        Page::Networks,
        Page::Stacks,
        Page::Pods,
    ];
    pub const INSIGHT_NAV: [Page; 4] = [Page::Cleanup, Page::Security, Page::Updates, Page::Events];
}

// ─────────────────────────────────────────────────────────────────────────────
// Page-local UI state
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainerFilter {
    All,
    Running,
    Stopped,
    Issues,
}

impl ContainerFilter {
    pub fn label(self) -> &'static str {
        match self {
            ContainerFilter::All => t("全部"),
            ContainerFilter::Running => t("运行中"),
            ContainerFilter::Stopped => t("已停止"),
            ContainerFilter::Issues => t("需关注"),
        }
    }
    pub fn matches(self, c: &Container) -> bool {
        match self {
            ContainerFilter::All => true,
            ContainerFilter::Running => matches!(c.state.as_str(), "running" | "restarting"),
            ContainerFilter::Stopped => matches!(c.state.as_str(), "exited" | "created"),
            ContainerFilter::Issues => {
                matches!(c.state.as_str(), "paused" | "restarting" | "dead")
                    || c.health.eq_ignore_ascii_case("unhealthy")
                    || c.health.eq_ignore_ascii_case("starting")
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFilter {
    All,
    UpdatesAvailable,
    Dangling,
}

impl ImageFilter {
    pub fn label(self) -> &'static str {
        match self {
            ImageFilter::All => t("全部镜像"),
            ImageFilter::UpdatesAvailable => t("可更新"),
            ImageFilter::Dangling => t("悬空镜像"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuditFilter {
    All,
    High,
    Medium,
    Low,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventsFilter {
    All,
    Container,
    Image,
    Network,
    Volume,
    Other,
}

impl EventsFilter {
    pub fn label(self) -> &'static str {
        match self {
            EventsFilter::All => t("全部"),
            EventsFilter::Container => t("容器"),
            EventsFilter::Image => t("镜像"),
            EventsFilter::Network => t("网络"),
            EventsFilter::Volume => t("数据卷"),
            EventsFilter::Other => t("其他"),
        }
    }
    pub fn matches(self, ev: &EventItem) -> bool {
        let t = ev.type_.to_ascii_lowercase();
        match self {
            EventsFilter::All => true,
            EventsFilter::Container => t == "container",
            EventsFilter::Image => t == "image",
            EventsFilter::Network => t == "network",
            EventsFilter::Volume => t == "volume",
            EventsFilter::Other => {
                !matches!(t.as_str(), "container" | "image" | "network" | "volume")
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CleanupSelection {
    pub containers: bool,
    pub images_dangling: bool,
    pub images_unused: bool,
    pub volumes: bool,
    pub networks: bool,
    pub build_cache: bool,
}

impl Default for CleanupSelection {
    fn default() -> Self {
        Self {
            containers: true,
            images_dangling: true,
            images_unused: false,
            volumes: false,
            networks: true,
            build_cache: true,
        }
    }
}

impl CleanupSelection {
    pub fn kinds(&self) -> Vec<PruneKind> {
        let mut v = vec![];
        if self.containers {
            v.push(PruneKind::Containers);
        }
        if self.images_dangling {
            v.push(PruneKind::ImagesDangling);
        }
        if self.images_unused {
            v.push(PruneKind::ImagesUnused);
        }
        if self.volumes {
            v.push(PruneKind::Volumes);
        }
        if self.networks {
            v.push(PruneKind::Networks);
        }
        if self.build_cache {
            v.push(PruneKind::BuildCache);
        }
        v
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Toasts, activity, focus
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

impl ToastKind {
    pub fn icon(self) -> &'static str {
        match self {
            ToastKind::Success => "circle-check",
            ToastKind::Error => "circle-x",
            ToastKind::Info => "info",
        }
    }
    pub fn color(self) -> gpui::Rgba {
        match self {
            ToastKind::Success => theme::green(),
            ToastKind::Error => theme::red(),
            ToastKind::Info => theme::blue(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub title: String,
    pub message: String,
    pub born: Instant,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ActivityEntry {
    pub time: i64,
    pub title: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainerTab {
    Overview,
    Logs,
    Terminal,
    Files,
    Config,
}

impl ContainerTab {
    pub fn label(self) -> &'static str {
        match self {
            ContainerTab::Overview => t("概览"),
            ContainerTab::Logs => t("日志"),
            ContainerTab::Terminal => t("终端"),
            ContainerTab::Files => t("文件"),
            ContainerTab::Config => t("配置"),
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            ContainerTab::Overview => "info",
            ContainerTab::Logs => "scroll-text",
            ContainerTab::Terminal => "square-terminal",
            ContainerTab::Files => "folder",
            ContainerTab::Config => "file-text",
        }
    }
}

#[derive(Clone, Debug)]
pub enum TerminalEntry {
    Command(String),
    Output(String),
    Error(String),
}

pub struct ContainerFocus {
    pub id: String,
    pub tab: ContainerTab,
    pub detail: Option<ContainerDetail>,
    pub detail_loading: bool,
    pub detail_error: Option<String>,
    pub logs: String,
    pub log_loading: bool,
    pub log_error: Option<String>,
    pub log_loaded: bool,
    pub follow: bool,
    pub log_stream: Option<LineStream>,
    pub log_seen: usize,
    pub log_scroll: ScrollHandle,
    pub terminal_input: Entity<TextInput>,
    pub terminal_lines: Vec<TerminalEntry>,
    pub terminal_running: bool,
    pub terminal_scroll: ScrollHandle,
    pub files_input: Entity<TextInput>,
    pub files_listing: String,
    pub files_loading: bool,
    pub files_error: Option<String>,
    pub files_loaded: bool,
    pub files_scroll: ScrollHandle,
    pub config_scroll: ScrollHandle,
    pub cpu_history: VecDeque<f32>,
    pub mem_history: VecDeque<u64>,
}

// ─────────────────────────────────────────────────────────────────────────────
// Drawers
// ─────────────────────────────────────────────────────────────────────────────

pub enum Drawer {
    Image {
        image: Image,
        detail: Option<ImageDetail>,
        loading: bool,
        error: Option<String>,
    },
    Volume(Volume),
    Network(Network),
    Pod(Pod),
    Activity,
    StackLogs {
        name: String,
        file: Option<String>,
        containers: Vec<(String, String)>,
        logs: String,
        loading: bool,
        error: Option<String>,
    },
}

// ─────────────────────────────────────────────────────────────────────────────
// Modals
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct RunModal {
    pub image: Entity<TextInput>,
    pub name: Entity<TextInput>,
    pub ports: Entity<TextInput>,
    pub env: Entity<TextInput>,
    pub volumes: Entity<TextInput>,
    pub command: Entity<TextInput>,
    pub network: Entity<TextInput>,
    pub workdir: Entity<TextInput>,
    pub memory: Entity<TextInput>,
    pub cpus: Entity<TextInput>,
    pub pod: Entity<TextInput>,
    pub template_name: Entity<TextInput>,
    pub restart: String,
    pub privileged: bool,
    pub auto_remove: bool,
    pub publish_all: bool,
    pub create_only: bool,
    pub save_template: bool,
}

impl RunModal {
    pub fn spec(&self, cx: &App) -> RunSpec {
        RunSpec {
            image: self.image.read(cx).value().trim().to_string(),
            name: self.name.read(cx).value().trim().to_string(),
            ports: split_list(&self.ports.read(cx).value()),
            env: split_list(&self.env.read(cx).value()),
            volumes: split_list(&self.volumes.read(cx).value()),
            command: self.command.read(cx).value().trim().to_string(),
            restart: self.restart.clone(),
            network: self.network.read(cx).value().trim().to_string(),
            working_dir: self.workdir.read(cx).value().trim().to_string(),
            memory: self.memory.read(cx).value().trim().to_string(),
            cpus: self.cpus.read(cx).value().trim().to_string(),
            privileged: self.privileged,
            auto_remove: self.auto_remove,
            publish_all: self.publish_all,
            start: !self.create_only,
            pod: self.pod.read(cx).value().trim().to_string(),
        }
    }
}

pub fn split_list(raw: &str) -> Vec<String> {
    raw.split([',', '\n'])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

#[derive(Clone)]
pub struct PullModal {
    pub reference: Entity<TextInput>,
}

#[derive(Clone)]
pub struct CreateVolumeModal {
    pub name: Entity<TextInput>,
    pub driver: Entity<TextInput>,
    pub labels: Entity<TextInput>,
}

#[derive(Clone)]
pub struct CreateNetworkModal {
    pub name: Entity<TextInput>,
    pub subnet: Entity<TextInput>,
    pub gateway: Entity<TextInput>,
    pub driver: String,
    pub internal: bool,
}

#[derive(Clone)]
pub struct CreatePodModal {
    pub name: Entity<TextInput>,
    pub ports: Entity<TextInput>,
    pub share: Entity<TextInput>,
}

#[derive(Clone)]
pub struct AddProfileModal {
    pub name: Entity<TextInput>,
    pub binary: Entity<TextInput>,
    pub args: Entity<TextInput>,
    pub kind: EngineKind,
}

#[derive(Clone)]
pub struct RenameModal {
    pub id: String,
    pub name: Entity<TextInput>,
}

#[derive(Clone)]
pub struct TagImageModal {
    pub source: String,
    pub target: Entity<TextInput>,
}

#[derive(Clone)]
pub struct UpdateContainerModal {
    pub id: String,
    pub name: String,
    pub current: String,
    pub memory: Entity<TextInput>,
    pub cpus: Entity<TextInput>,
    pub restart: String,
}

#[derive(Clone)]
pub struct ImageSearchModal {
    pub query: Entity<TextInput>,
    pub results: Vec<ImageSearchResult>,
    pub loading: bool,
    pub error: Option<String>,
    pub searched: bool,
}

#[derive(Clone)]
pub struct ContainerCopyModal {
    pub id: String,
    pub name: String,
    pub container_path: Entity<TextInput>,
    pub host_path: Entity<TextInput>,
    pub to_container: bool,
}

#[derive(Clone)]
pub struct VolumeBackupModal {
    pub volume: String,
    pub path: Entity<TextInput>,
    pub helper: Entity<TextInput>,
    pub restore: bool,
}

#[derive(Clone)]
pub struct StackDeployModal {
    pub project: Entity<TextInput>,
    pub yaml: Entity<TextInput>,
    pub write_file: Option<String>,
    pub locked_project: bool,
}

#[derive(Clone)]
pub struct TemplatesModal;

#[derive(Clone)]
pub struct BuildImageModal {
    pub context: Entity<TextInput>,
    pub dockerfile: Entity<TextInput>,
    pub tags: Entity<TextInput>,
    pub build_args: Entity<TextInput>,
    pub target: Entity<TextInput>,
    pub no_cache: bool,
    pub pull: bool,
}

#[derive(Clone)]
pub struct PushImageModal {
    pub reference: Entity<TextInput>,
}

#[derive(Clone)]
pub struct SaveImageModal {
    pub references: Entity<TextInput>,
    pub path: Entity<TextInput>,
}

#[derive(Clone)]
pub struct LoadImageModal {
    pub path: Entity<TextInput>,
}

#[derive(Clone)]
pub struct RegistryAuthModal {
    pub server: Entity<TextInput>,
    pub username: Entity<TextInput>,
    pub password: Entity<TextInput>,
    pub logout: bool,
}

#[derive(Clone)]
pub struct CommitContainerModal {
    pub id: String,
    pub name: String,
    pub reference: Entity<TextInput>,
    pub message: Entity<TextInput>,
    pub pause: bool,
}

#[derive(Clone)]
pub struct ExportContainerModal {
    pub id: String,
    pub name: String,
    pub path: Entity<TextInput>,
}

#[derive(Clone)]
pub struct ConfirmModal {
    pub title: String,
    pub message: String,
    pub confirm_label: String,
    pub danger: bool,
    pub action: ConfirmAction,
}

#[derive(Clone)]
pub enum ConfirmAction {
    RemoveContainer { id: String, name: String },
    RemoveContainers(Vec<(String, String)>),
    RemoveImage { target: String, label: String },
    RemoveVolume { name: String },
    RemoveNetwork { name: String },
    RemovePod { name: String },
    Prune(Vec<PruneKind>),
    StopAll,
    PullAllUpdates(Vec<String>),
    ComposeDown { project: String, file: String },
}

#[derive(Clone)]
pub struct PaletteModal {
    pub input: Entity<TextInput>,
    pub selected: usize,
}

#[derive(Clone, Default)]
pub enum Modal {
    #[default]
    None,
    Run(RunModal),
    Pull(PullModal),
    CreateVolume(CreateVolumeModal),
    CreateNetwork(CreateNetworkModal),
    CreatePod(CreatePodModal),
    AddProfile(AddProfileModal),
    Rename(RenameModal),
    TagImage(TagImageModal),
    BuildImage(BuildImageModal),
    PushImage(PushImageModal),
    SaveImage(SaveImageModal),
    LoadImage(LoadImageModal),
    RegistryAuth(RegistryAuthModal),
    StackDeploy(StackDeployModal),
    Templates(TemplatesModal),
    VolumeBackup(VolumeBackupModal),
    ContainerCopy(ContainerCopyModal),
    ImageSearch(ImageSearchModal),
    UpdateContainer(UpdateContainerModal),
    CommitContainer(CommitContainerModal),
    ExportContainer(ExportContainerModal),
    Confirm(ConfirmModal),
    Palette(PaletteModal),
}

impl Modal {
    pub fn is_none(&self) -> bool {
        matches!(self, Modal::None)
    }
}

#[derive(Clone, Debug)]
pub struct PaletteItem {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub icon: &'static str,
    pub category: &'static str,
}

// ─────────────────────────────────────────────────────────────────────────────
// Application state
// ─────────────────────────────────────────────────────────────────────────────

pub struct Whaler {
    pub(crate) config: AppConfig,
    pub(crate) page: Page,
    pub(crate) snapshot: Snapshot,
    pub(crate) loading: bool,
    pub(crate) refreshing: bool,
    pub(crate) initial_loaded: bool,
    pub(crate) last_updated: Option<i64>,
    pub(crate) generation: u64,
    pub(crate) epoch: u64,
    pub(crate) pending_tasks: usize,
    pub(crate) next_auto_refresh: Instant,

    pub(crate) cpu_history: VecDeque<f32>,
    pub(crate) mem_history: VecDeque<u64>,

    pub(crate) query: String,
    pub(crate) search_input: Entity<TextInput>,
    pub(crate) _search_sub: Subscription,

    pub(crate) container_filter: ContainerFilter,
    pub(crate) selected_containers: HashSet<String>,
    pub(crate) focus: Option<ContainerFocus>,
    pub(crate) terminal_sub: Option<Subscription>,
    pub(crate) files_sub: Option<Subscription>,

    pub(crate) image_filter: ImageFilter,
    pub(crate) updates: HashMap<String, UpdateResult>,
    pub(crate) updates_scanning: bool,
    pub(crate) updates_last_scan: Option<i64>,

    pub(crate) audit: Option<AuditReport>,
    pub(crate) audit_loading: bool,
    pub(crate) audit_filter: AuditFilter,
    pub(crate) audit_errors: usize,

    pub(crate) events: Vec<EventItem>,
    pub(crate) event_stream: Option<LineStream>,
    pub(crate) event_seen: usize,
    pub(crate) events_following: bool,
    pub(crate) events_filter: EventsFilter,

    pub(crate) cleanup_sel: CleanupSelection,

    pub(crate) engine_menu_open: bool,
    pub(crate) settings_open: bool,
    pub(crate) about_open: bool,
    pub(crate) appearance_sub: Option<Subscription>,
    pub(crate) applied_theme_mode: Option<ThemeMode>,
    pub(crate) modal: Modal,
    pub(crate) modal_subs: Vec<Subscription>,
    pub(crate) drawer: Option<Drawer>,
    pub(crate) pending_focus: Option<FocusHandle>,

    pub(crate) toasts: Vec<Toast>,
    pub(crate) toast_seq: u64,
    pub(crate) activity: Vec<ActivityEntry>,
}

impl Whaler {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let config = cfg::load_config();
        crate::i18n::set_language(config.language);
        theme::apply_mode(config.theme, false);
        let search_input = cx.new(|cx| TextInput::new(cx, t("按名称、镜像、端口或 ID 筛选…"), ""));
        let search_sub = cx.subscribe(
            &search_input,
            |this: &mut Whaler, _input, ev: &InputEvent, cx| match ev {
                InputEvent::Change(s) => {
                    if this.query != *s {
                        this.query = s.clone();
                        cx.notify();
                    }
                }
                InputEvent::Cancel => {
                    this.query.clear();
                    this.search_input
                        .update(cx, |input, cx| input.set_value_silent("", cx));
                    cx.notify();
                }
                _ => {}
            },
        );
        Self {
            config,
            page: Page::Dashboard,
            snapshot: Snapshot::default(),
            loading: false,
            refreshing: false,
            initial_loaded: false,
            last_updated: None,
            generation: 0,
            epoch: 0,
            pending_tasks: 0,
            next_auto_refresh: Instant::now() + Duration::from_secs(5),
            cpu_history: VecDeque::with_capacity(HISTORY_LEN),
            mem_history: VecDeque::with_capacity(HISTORY_LEN),
            query: String::new(),
            search_input,
            _search_sub: search_sub,
            container_filter: ContainerFilter::All,
            selected_containers: HashSet::new(),
            focus: None,
            terminal_sub: None,
            files_sub: None,
            image_filter: ImageFilter::All,
            updates: HashMap::new(),
            updates_scanning: false,
            updates_last_scan: None,
            audit: None,
            audit_loading: false,
            audit_filter: AuditFilter::All,
            audit_errors: 0,
            events: vec![],
            event_stream: None,
            event_seen: 0,
            events_following: false,
            events_filter: EventsFilter::All,
            cleanup_sel: CleanupSelection::default(),
            engine_menu_open: false,
            settings_open: false,
            about_open: false,
            appearance_sub: None,
            applied_theme_mode: None,
            modal: Modal::None,
            modal_subs: vec![],
            drawer: None,
            pending_focus: None,
            toasts: vec![],
            toast_seq: 0,
            activity: Self::load_activity(),
        }
    }

    pub(crate) fn activity_file() -> std::path::PathBuf {
        cfg::config_dir().join("activity.json")
    }

    fn load_activity() -> Vec<ActivityEntry> {
        let path = Self::activity_file();
        let Ok(text) = std::fs::read_to_string(path) else {
            return vec![];
        };
        let mut list: Vec<ActivityEntry> = serde_json::from_str(&text).unwrap_or_default();
        if list.len() > 150 {
            let drop = list.len() - 150;
            list.drain(0..drop);
        }
        list
    }

    pub fn boot(&mut self, cx: &mut Context<Self>) {
        self.refresh_all(cx);
        self.start_events(true, cx);
        self.start_ticker(cx);
    }

    /// Resolve and apply the persisted theme preference for the current window.
    /// Also registers the OS appearance observer the first time the window is available.
    pub(crate) fn sync_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.appearance_sub.is_none() {
            self.appearance_sub = Some(cx.observe_window_appearance(window, |this, window, cx| {
                if this.config.theme == ThemeMode::System {
                    this.apply_theme(window, cx);
                    cx.notify();
                }
            }));
        }
        self.apply_theme(window, cx);
    }

    /// Apply the theme mode to the window chrome and color palette. Returns true if the
    /// resolved palette changed.
    pub(crate) fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let mode = self.config.theme;
        if self.applied_theme_mode != Some(mode) {
            match mode {
                ThemeMode::System => cx.set_window_appearance(None),
                ThemeMode::Dark => cx.set_window_appearance(Some(WindowAppearance::Dark)),
                ThemeMode::Light => cx.set_window_appearance(Some(WindowAppearance::Light)),
            }
            self.applied_theme_mode = Some(mode);
        }
        let variant = match mode {
            ThemeMode::Dark => ThemeVariant::Dark,
            ThemeMode::Light => ThemeVariant::Light,
            ThemeMode::System => {
                let system_dark = matches!(
                    window.appearance(),
                    WindowAppearance::Dark | WindowAppearance::VibrantDark
                );
                resolve_variant(mode, system_dark)
            }
        };
        if theme::variant() != variant {
            theme::set_variant(variant);
            true
        } else {
            false
        }
    }

    pub(crate) fn profile(&self) -> Option<Profile> {
        self.config.active().cloned()
    }

    pub(crate) fn active_profile_id(&self) -> String {
        self.config
            .active()
            .map(|p| p.id.clone())
            .unwrap_or_default()
    }

    pub(crate) fn copy_text(
        &mut self,
        text: impl Into<String>,
        label: &str,
        cx: &mut Context<Self>,
    ) {
        let text = text.into();
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.toast(ToastKind::Info, t("已复制到剪贴板"), label.to_string(), cx);
    }

    fn set_query(&mut self, value: &str, cx: &mut Context<Self>) {
        self.query = value.to_string();
        self.search_input
            .update(cx, |input, cx| input.set_value_silent(value, cx));
        cx.notify();
    }

    pub(crate) fn clear_query(&mut self, cx: &mut Context<Self>) {
        self.set_query("", cx);
    }

    // Global keyboard actions
    pub(crate) fn on_open_palette(
        &mut self,
        _: &OpenPalette,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_palette(cx);
    }

    pub(crate) fn on_refresh_action(
        &mut self,
        _: &RefreshEngine,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.refresh_now(cx);
    }

    pub(crate) fn on_close_overlay(
        &mut self,
        _: &CloseOverlay,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_overlay(cx);
    }
}

impl Render for Whaler {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_theme(window, cx);
        if let Some(handle) = self.pending_focus.take() {
            window.focus(&handle, cx);
        }
        let page_title = if self.about_open {
            t("关于")
        } else if self.settings_open {
            t("设置")
        } else {
            self.page.title()
        };
        let title = page_title;
        window.set_window_title(&format!(
            "Whaler · {} — {}",
            title,
            self.config
                .active()
                .map(|p| p.name.clone())
                .unwrap_or_else(|| t("未连接").into())
        ));

        let drawer_open = self.drawer.is_some();
        let modal_open = !self.modal.is_none();

        div()
            .key_context("WhalerRoot")
            .on_action(cx.listener(Self::on_open_palette))
            .on_action(cx.listener(Self::on_refresh_action))
            .on_action(cx.listener(Self::on_close_overlay))
            .relative()
            .flex()
            .size_full()
            .bg(theme::bg())
            .text_color(theme::text())
            .font(theme::sans_font())
            .overflow_hidden()
            .child(self.render_sidebar(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .h_full()
                    .bg(linear_background())
                    .child(self.render_topbar(cx))
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_h(px(0.))
                            .w_full()
                            .overflow_hidden()
                            .child(self.render_page(cx)),
                    ),
            )
            .when(self.engine_menu_open, |d| {
                d.child(self.render_engine_menu(cx))
            })
            .when(drawer_open, |d| d.child(self.render_drawer(cx)))
            .when(self.settings_open, |d| {
                d.child(self.render_settings_modal(cx))
            })
            .when(self.about_open, |d| d.child(self.render_about_modal(cx)))
            .when(modal_open, |d| d.child(self.render_modal(cx)))
            .child(self.render_toasts(cx))
    }
}

fn linear_background() -> gpui::Rgba {
    theme::bg()
}

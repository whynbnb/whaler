use crate::i18n::t;
use crate::tf;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ─────────────────────────────────────────────────────────────────────────────
// Engine profiles & configuration
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EngineKind {
    Docker,
    Podman,
}

impl EngineKind {
    pub fn binary(self) -> &'static str {
        match self {
            EngineKind::Docker => "docker",
            EngineKind::Podman => "podman",
        }
    }

    pub fn display(self) -> &'static str {
        match self {
            EngineKind::Docker => "Docker",
            EngineKind::Podman => "Podman",
        }
    }

    pub fn supports_pods(self) -> bool {
        matches!(self, EngineKind::Podman)
    }

    pub fn accent(self) -> u32 {
        match self {
            EngineKind::Docker => 0x3B9EFF,
            EngineKind::Podman => 0xA78BFA,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub kind: EngineKind,
    /// Executable name or absolute path. Defaults to `docker` or `podman`.
    pub binary: String,
    /// Global arguments inserted before the sub-command, e.g. `--context prod`.
    pub args: Vec<String>,
    pub enabled: bool,
}

impl Profile {
    pub fn local(kind: EngineKind) -> Self {
        match kind {
            EngineKind::Docker => Self {
                id: "docker-local".into(),
                name: "Local Docker".into(),
                kind,
                binary: "docker".into(),
                args: vec![],
                enabled: true,
            },
            EngineKind::Podman => Self {
                id: "podman-local".into(),
                name: "Local Podman".into(),
                kind,
                binary: "podman".into(),
                args: vec![],
                enabled: true,
            },
        }
    }

    pub fn exec_args(&self) -> Vec<String> {
        let mut v = self.args.clone();
        v.retain(|a| !a.trim().is_empty());
        v
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RunSpec {
    pub image: String,
    pub name: String,
    /// Each entry is passed to `--publish`, e.g. `8080:80` or `127.0.0.1:5432:5432`.
    pub ports: Vec<String>,
    /// Each entry is passed to `--env`, e.g. `POSTGRES_PASSWORD=secret`.
    pub env: Vec<String>,
    /// Each entry is passed to `--volume`, e.g. `my-data:/var/lib/postgresql/data`.
    pub volumes: Vec<String>,
    /// Optional command appended after the image name.
    pub command: String,
    /// no | on-failure | always | unless-stopped
    pub restart: String,
    pub network: String,
    pub working_dir: String,
    pub memory: String,
    pub cpus: String,
    pub privileged: bool,
    pub auto_remove: bool,
    pub publish_all: bool,
    /// Create the container without starting it (uses `create` instead of `run -d`).
    #[serde(default = "default_start")]
    pub start: bool,
    /// Optional Podman Pod name or ID to join (`--pod`).
    #[serde(default)]
    pub pod: String,
}

fn default_start() -> bool {
    true
}

impl Default for RunSpec {
    fn default() -> Self {
        Self {
            image: String::new(),
            name: String::new(),
            ports: vec![],
            env: vec![],
            volumes: vec![],
            command: String::new(),
            restart: "unless-stopped".into(),
            network: String::new(),
            working_dir: String::new(),
            memory: String::new(),
            cpus: String::new(),
            privileged: false,
            auto_remove: false,
            publish_all: false,
            start: true,
            pod: String::new(),
        }
    }
}

impl RunSpec {
    pub fn args(&self) -> Vec<String> {
        let mut a: Vec<String> = if self.start {
            vec!["run".into(), "-d".into()]
        } else {
            vec!["create".into()]
        };
        if self.auto_remove {
            a.push("--rm".into());
        }
        let name = self.name.trim();
        if !name.is_empty() {
            a.push("--name".into());
            a.push(name.to_string());
        }
        for p in self
            .ports
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            a.push("--publish".into());
            a.push(p.to_string());
        }
        for e in self.env.iter().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            a.push("--env".into());
            a.push(e.to_string());
        }
        for v in self
            .volumes
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            a.push("--volume".into());
            a.push(v.to_string());
        }
        let restart = self.restart.trim();
        if !restart.is_empty() {
            a.push("--restart".into());
            a.push(restart.to_string());
        }
        let network = self.network.trim();
        if !network.is_empty() {
            a.push("--network".into());
            a.push(network.to_string());
        }
        let wd = self.working_dir.trim();
        if !wd.is_empty() {
            a.push("--workdir".into());
            a.push(wd.to_string());
        }
        let mem = self.memory.trim();
        if !mem.is_empty() {
            a.push("--memory".into());
            a.push(mem.to_string());
        }
        let cpus = self.cpus.trim();
        if !cpus.is_empty() {
            a.push("--cpus".into());
            a.push(cpus.to_string());
        }
        if self.privileged {
            a.push("--privileged".into());
        }
        if self.publish_all {
            a.push("--publish-all".into());
        }
        let pod = self.pod.trim();
        if !pod.is_empty() {
            a.push("--pod".into());
            a.push(pod.to_string());
        }
        a.push(self.image.trim().to_string());
        if let Ok(parts) = shell_words::split(self.command.trim()) {
            a.extend(parts);
        } else {
            a.extend(self.command.split_whitespace().map(|s| s.to_string()));
        }
        a
    }

    pub fn preview(&self, profile: &Profile) -> String {
        let mut parts: Vec<String> = vec![profile.binary.clone()];
        parts.extend(profile.exec_args());
        parts.extend(self.args().into_iter().map(|p| shell_quote(&p)));
        parts.join(" ")
    }
}

pub fn shell_quote(s: &str) -> String {
    if !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./:=@,+".contains(c))
    {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub spec: RunSpec,
    #[serde(default)]
    pub builtin: bool,
}

impl Preset {
    pub fn defaults() -> Vec<Preset> {
        vec![
            Preset {
                id: "tpl-nginx".into(),
                name: "Nginx 静态站点".into(),
                description: "nginx:alpine · 8080 → 80".into(),
                builtin: true,
                spec: RunSpec {
                    image: "nginx:alpine".into(),
                    name: "whaler-nginx".into(),
                    ports: vec!["8080:80".into()],
                    ..Default::default()
                },
            },
            Preset {
                id: "tpl-postgres".into(),
                name: "PostgreSQL 16".into(),
                description: "postgres:16 · 持久化数据卷".into(),
                builtin: true,
                spec: RunSpec {
                    image: "postgres:16-alpine".into(),
                    name: "whaler-postgres".into(),
                    ports: vec!["5432:5432".into()],
                    env: vec!["POSTGRES_PASSWORD=whaler".into(), "POSTGRES_DB=app".into()],
                    volumes: vec!["whaler-pgdata:/var/lib/postgresql/data".into()],
                    ..Default::default()
                },
            },
            Preset {
                id: "tpl-redis".into(),
                name: "Redis 7".into(),
                description: "redis:7-alpine · 6379 → 6379".into(),
                builtin: true,
                spec: RunSpec {
                    image: "redis:7-alpine".into(),
                    name: "whaler-redis".into(),
                    ports: vec!["6379:6379".into()],
                    ..Default::default()
                },
            },
            Preset {
                id: "tpl-uptime-kuma".into(),
                name: "Uptime Kuma".into(),
                description: "自托管监控 · 3001 → 3001".into(),
                builtin: true,
                spec: RunSpec {
                    image: "louislam/uptime-kuma:1".into(),
                    name: "whaler-uptime-kuma".into(),
                    ports: vec!["3001:3001".into()],
                    volumes: vec!["whaler-uptime-kuma:/app/data".into()],
                    ..Default::default()
                },
            },
        ]
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_profiles")]
    pub profiles: Vec<Profile>,
    #[serde(default = "default_active")]
    pub active_profile: String,
    #[serde(default = "default_refresh")]
    pub refresh_secs: u64,
    #[serde(default = "Preset::defaults")]
    pub presets: Vec<Preset>,
    #[serde(default)]
    pub theme: crate::theme::ThemeMode,
    #[serde(default)]
    pub language: crate::i18n::LanguageMode,
    #[serde(default)]
    pub event_notifications: bool,
}

fn default_profiles() -> Vec<Profile> {
    vec![
        Profile::local(EngineKind::Docker),
        Profile::local(EngineKind::Podman),
    ]
}

fn default_active() -> String {
    "docker-local".into()
}

fn default_refresh() -> u64 {
    5
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            profiles: default_profiles(),
            active_profile: default_active(),
            refresh_secs: default_refresh(),
            presets: Preset::defaults(),
            theme: crate::theme::ThemeMode::default(),
            language: crate::i18n::LanguageMode::default(),
            event_notifications: false,
        }
    }
}

impl AppConfig {
    pub fn active(&self) -> Option<&Profile> {
        self.profiles
            .iter()
            .find(|p| p.id == self.active_profile)
            .or_else(|| self.profiles.iter().find(|p| p.enabled))
            .or_else(|| self.profiles.first())
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Engine snapshot models
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct Port {
    pub host_ip: String,
    pub host_port: u32,
    pub container_port: u32,
    pub protocol: String,
}

impl Port {
    pub fn public(&self) -> bool {
        self.host_port > 0
    }

    pub fn short(&self) -> String {
        if self.host_port > 0 {
            format!(
                "{}→{}/{}",
                self.host_port, self.container_port, self.protocol
            )
        } else {
            format!("{}/{}", self.container_port, self.protocol)
        }
    }

    pub fn host_binding(&self) -> String {
        if self.host_ip.is_empty() || self.host_ip == "0.0.0.0" || self.host_ip == "::" {
            format!(
                "0.0.0.0:{} → {}/{}",
                self.host_port, self.container_port, self.protocol
            )
        } else if self.host_ip.contains(':') {
            format!(
                "[{}]:{} → {}/{}",
                self.host_ip, self.host_port, self.container_port, self.protocol
            )
        } else {
            format!(
                "{}:{} → {}/{}",
                self.host_ip, self.host_port, self.container_port, self.protocol
            )
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Container {
    pub id: String,
    pub name: String,
    pub image: String,
    pub image_id: String,
    pub command: String,
    pub state: String,
    pub status: String,
    pub health: String,
    pub created: String,
    pub created_ts: Option<i64>,
    pub ports: Vec<Port>,
    pub labels: BTreeMap<String, String>,
    pub networks: Vec<String>,
    pub mounts: Vec<String>,
    pub size: String,
    pub pod: String,
}

impl Container {
    pub fn short_id(&self) -> String {
        short_id(&self.id)
    }

    pub fn is_running(&self) -> bool {
        self.state == "running"
    }

    pub fn is_active(&self) -> bool {
        matches!(self.state.as_str(), "running" | "paused" | "restarting")
    }

    pub fn state_label(&self) -> &'static str {
        match self.state.as_str() {
            "running" => t("运行中"),
            "exited" => t("已停止"),
            "paused" => t("已暂停"),
            "created" => t("已创建"),
            "restarting" => t("重启中"),
            "removing" => t("删除中"),
            "dead" => t("异常"),
            _ => t("未知"),
        }
    }

    pub fn project(&self) -> Option<&str> {
        self.labels
            .get("com.docker.compose.project")
            .or_else(|| self.labels.get("io.podman.compose.project"))
            .or_else(|| self.labels.get("com.docker.compose.project.name"))
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
    }

    pub fn service(&self) -> Option<&str> {
        self.labels
            .get("com.docker.compose.service")
            .or_else(|| self.labels.get("io.podman.compose.service"))
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
    }

    pub fn ports_text(&self) -> String {
        if self.ports.is_empty() {
            return "—".into();
        }
        let mut seen: Vec<String> = vec![];
        for p in &self.ports {
            let s = if p.public() {
                format!("{}→{}/{}", p.host_port, p.container_port, p.protocol)
            } else {
                format!("{}/{}", p.container_port, p.protocol)
            };
            if !seen.contains(&s) {
                seen.push(s);
            }
        }
        seen.join(", ")
    }
}

#[derive(Clone, Debug, Default)]
pub struct MountInfo {
    pub kind: String,
    pub name: String,
    pub source: String,
    pub destination: String,
    pub mode: String,
    pub rw: bool,
}

#[derive(Clone, Debug, Default)]
pub struct NetworkAttachment {
    pub name: String,
    pub ip: String,
    pub gateway: String,
    pub mac: String,
    pub aliases: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct HostPolicy {
    pub network_mode: String,
    pub pid_mode: String,
    pub ipc_mode: String,
    pub uts_mode: String,
    pub userns_mode: String,
    pub privileged: bool,
    pub readonly_rootfs: bool,
    pub auto_remove: bool,
    pub memory: i64,
    pub nano_cpus: i64,
    pub pids_limit: i64,
    pub cap_add: Vec<String>,
    pub cap_drop: Vec<String>,
    pub security_opt: Vec<String>,
    pub restart_policy: String,
    pub restart_max: i64,
    pub runtime: String,
    pub log_driver: String,
    pub shm_size: i64,
    pub publish_all: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ContainerDetail {
    pub id: String,
    pub name: String,
    pub image: String,
    pub image_id: String,
    pub command: String,
    pub entrypoint: String,
    pub created: String,
    pub state: String,
    pub status: String,
    pub running: bool,
    pub paused: bool,
    pub restarting: bool,
    pub dead: bool,
    pub oom_killed: bool,
    pub pid: i64,
    pub exit_code: i64,
    pub error: String,
    pub started_at: String,
    pub finished_at: String,
    pub health: String,
    pub restart_count: i64,
    pub user: String,
    pub working_dir: String,
    pub hostname: String,
    pub env: Vec<(String, String)>,
    pub labels: Vec<(String, String)>,
    pub ports: Vec<Port>,
    pub mounts: Vec<MountInfo>,
    pub networks: Vec<NetworkAttachment>,
    pub host: HostPolicy,
    pub raw: String,
}

impl ContainerDetail {
    pub fn short_id(&self) -> String {
        short_id(&self.id)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Image {
    pub id: String,
    pub repo: String,
    pub tag: String,
    pub digest: String,
    pub repo_digests: Vec<String>,
    pub size_bytes: u64,
    pub created: String,
    pub created_ts: Option<i64>,
    pub containers: u64,
}

impl Image {
    pub fn short_id(&self) -> String {
        short_id(&self.id)
    }

    pub fn reference(&self) -> String {
        let repo = if self.repo.is_empty() {
            "<none>"
        } else {
            &self.repo
        };
        let tag = if self.tag.is_empty() {
            "<none>"
        } else {
            &self.tag
        };
        format!("{repo}:{tag}")
    }

    pub fn is_dangling(&self) -> bool {
        self.repo == "<none>" || self.repo.is_empty() || self.tag == "<none>" || self.tag.is_empty()
    }

    pub fn display_repo(&self) -> &str {
        if self.repo.is_empty() {
            "<none>"
        } else {
            &self.repo
        }
    }

    /// Stable key used by the update radar (image ID + reference).
    pub fn update_key(&self) -> String {
        format!("{}|{}", self.id, self.reference())
    }

    /// Digest used for update checks. Prefers the listing digest, then RepoDigests.
    pub fn local_digest(&self) -> Option<String> {
        if self.digest.starts_with("sha256:") {
            return Some(self.digest.clone());
        }
        for rd in &self.repo_digests {
            if let Some((_, d)) = rd.split_once('@') {
                if d.starts_with("sha256:") {
                    return Some(d.to_string());
                }
            }
        }
        None
    }
}

#[derive(Clone, Debug, Default)]
pub struct ImageDetail {
    pub id: String,
    pub repo_tags: Vec<String>,
    pub repo_digests: Vec<String>,
    pub created: String,
    pub size_bytes: u64,
    pub architecture: String,
    pub os: String,
    pub author: String,
    pub env: Vec<String>,
    pub cmd: String,
    pub entrypoint: String,
    pub working_dir: String,
    pub exposed_ports: Vec<String>,
    pub labels: Vec<(String, String)>,
    pub layers: usize,
    pub raw: String,
}

#[derive(Clone, Debug, Default)]
pub struct ImageSearchResult {
    pub name: String,
    pub description: String,
    pub stars: String,
    pub official: bool,
    pub automated: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Volume {
    pub name: String,
    pub driver: String,
    pub scope: String,
    pub mountpoint: String,
    pub created: String,
    pub labels: BTreeMap<String, String>,
    pub options: BTreeMap<String, String>,
    pub raw: String,
}

#[derive(Clone, Debug, Default)]
pub struct Network {
    pub id: String,
    pub name: String,
    pub driver: String,
    pub scope: String,
    pub subnet: String,
    pub gateway: String,
    pub internal: bool,
    pub ipv6: bool,
    pub created: String,
    pub labels: BTreeMap<String, String>,
    pub containers: Vec<String>,
    pub raw: String,
}

impl Network {
    pub fn short_id(&self) -> String {
        short_id(&self.id)
    }
}

#[derive(Clone, Debug, Default)]
pub struct PodContainer {
    pub id: String,
    pub name: String,
    pub status: String,
}

#[derive(Clone, Debug, Default)]
pub struct Pod {
    pub id: String,
    pub name: String,
    pub status: String,
    pub created: String,
    pub infra_id: String,
    pub containers: Vec<PodContainer>,
    pub networks: Vec<String>,
    pub labels: BTreeMap<String, String>,
    pub raw: String,
}

impl Pod {
    pub fn short_id(&self) -> String {
        short_id(&self.id)
    }

    pub fn running(&self) -> bool {
        self.status.eq_ignore_ascii_case("running") || self.status.eq_ignore_ascii_case("degraded")
    }

    pub fn state_label(&self) -> &'static str {
        match self.status.to_ascii_lowercase().as_str() {
            "running" => t("运行中"),
            "degraded" => t("降级"),
            "created" => t("已创建"),
            "exited" | "stopped" => t("已停止"),
            "paused" => t("已暂停"),
            _ => t("未知"),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct EngineInfo {
    pub connected: bool,
    pub kind: Option<EngineKind>,
    pub version: String,
    pub api_version: String,
    pub os: String,
    pub arch: String,
    pub cpus: u32,
    pub mem_total: u64,
    pub kernel: String,
    pub hostname: String,
    pub driver: String,
    pub cgroup: String,
    pub root_dir: String,
    pub runtime: String,
    pub log_driver: String,
    pub network_backend: String,
    pub rootless: bool,
    pub containers_running: u64,
    pub containers_total: u64,
    pub images: u64,
    pub error: Option<String>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ContainerStats {
    pub id: String,
    pub name: String,
    pub cpu_percent: f64,
    pub mem_usage: u64,
    pub mem_limit: u64,
    pub mem_percent: f64,
    pub net_in: u64,
    pub net_out: u64,
    pub block_read: u64,
    pub block_write: u64,
    pub pids: u64,
}

#[derive(Clone, Debug, Default)]
pub struct DiskUsageRow {
    pub kind: String,
    pub label: String,
    pub total_count: u64,
    pub active: u64,
    pub size_bytes: u64,
    pub reclaimable_bytes: u64,
    pub size_text: String,
    pub reclaimable_text: String,
}

#[derive(Clone, Debug, Default)]
pub struct LogLine {
    pub text: String,
}

#[derive(Clone, Debug, Default)]
pub struct EventItem {
    pub time: i64,
    pub nanos: i64,
    pub type_: String,
    pub action: String,
    pub actor_id: String,
    pub name: String,
    pub image: String,
    pub attributes: Vec<(String, String)>,
}

impl EventItem {
    pub fn timestamp_text(&self) -> String {
        use chrono::TimeZone;
        chrono::Local
            .timestamp_opt(self.time, 0)
            .single()
            .map(|d| d.format("%H:%M:%S").to_string())
            .unwrap_or_else(|| "--:--:--".into())
    }
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub info: EngineInfo,
    pub containers: Vec<Container>,
    pub images: Vec<Image>,
    pub volumes: Vec<Volume>,
    pub networks: Vec<Network>,
    pub pods: Vec<Pod>,
    pub stats: Vec<ContainerStats>,
    pub disk: Vec<DiskUsageRow>,
    pub errors: Vec<String>,
}

impl Snapshot {
    pub fn container(&self, id: &str) -> Option<&Container> {
        self.containers
            .iter()
            .find(|c| c.id == id || c.id.starts_with(id) || c.name == id)
    }

    pub fn stats_for(&self, id: &str) -> Option<&ContainerStats> {
        self.stats
            .iter()
            .find(|s| s.id == id || s.id.starts_with(id) || s.name == id)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Shared helpers
// ─────────────────────────────────────────────────────────────────────────────

pub fn short_id(id: &str) -> String {
    let s = id.strip_prefix("sha256:").unwrap_or(id);
    s.chars().take(12).collect()
}

/// Parse human readable sizes produced by Docker/Podman, e.g. `1.166GB`, `1016KiB`,
/// `374.6MB (42%)`, `78.2MB`, `0B`.
pub fn parse_human_size(input: &str) -> u64 {
    let s = input.trim();
    let s = s.split(" (").next().unwrap_or(s).trim();
    if s.is_empty() || s == "N/A" || s == "-" {
        return 0;
    }
    let split_at = s
        .char_indices()
        .find(|(_, c)| c.is_ascii_alphabetic())
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    let (num, unit) = s.split_at(split_at);
    let Ok(value) = num.trim().parse::<f64>() else {
        return 0;
    };
    let mult: f64 = match unit.trim().to_ascii_lowercase().as_str() {
        "b" | "" => 1.0,
        "k" | "kb" => 1_000.0,
        "m" | "mb" => 1_000_000.0,
        "g" | "gb" => 1_000_000_000.0,
        "t" | "tb" => 1_000_000_000_000.0,
        "ki" | "kib" => 1024.0,
        "mi" | "mib" => 1024.0 * 1024.0,
        "gi" | "gib" => 1024.0 * 1024.0 * 1024.0,
        "ti" | "tib" => 1024.0f64.powi(4),
        _ => 1.0,
    };
    (value * mult).max(0.0).round() as u64
}

/// Parse `"12.3MB / 1.2GB"` into `(used, limit)`.
pub fn parse_pair(input: &str) -> (u64, u64) {
    let mut it = input.split('/');
    let a = parse_human_size(it.next().unwrap_or(""));
    let b = parse_human_size(it.next().unwrap_or(""));
    (a, b)
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut idx = 0;
    while v >= 1000.0 && idx < UNITS.len() - 1 {
        v /= 1000.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{} B", bytes)
    } else if v >= 100.0 {
        format!("{:.0} {}", v, UNITS[idx])
    } else if v >= 10.0 {
        format!("{:.1} {}", v, UNITS[idx])
    } else {
        format!("{:.2} {}", v, UNITS[idx])
    }
}

/// Parse Docker's `CreatedAt` format (`2026-12-12 17:07:54 +0800 CST`) or RFC3339.
pub fn parse_timestamp(input: &str) -> Option<i64> {
    use chrono::{DateTime, Local, NaiveDateTime, TimeZone};
    let s = input.trim();
    if s.is_empty() {
        return None;
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Some(dt.timestamp());
    }
    // Format with numeric offset then optional zone abbreviation.
    if let Ok(dt) = DateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S %z %Z") {
        return Some(dt.timestamp());
    }
    if let Ok(dt) = DateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S %z") {
        return Some(dt.timestamp());
    }
    // Trim to the first 25 chars (`YYYY-MM-DD HH:MM:SS +ZZZZ`).
    if s.len() >= 25 {
        if let Ok(dt) = DateTime::parse_from_str(&s[..25], "%Y-%m-%d %H:%M:%S %z") {
            return Some(dt.timestamp());
        }
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S") {
        return Local
            .from_local_datetime(&dt)
            .single()
            .map(|d| d.timestamp());
    }
    None
}

pub fn parse_epoch_value(v: &serde_json::Value) -> Option<i64> {
    if let Some(n) = v.as_i64() {
        return Some(n);
    }
    if let Some(n) = v.as_u64() {
        return Some(n as i64);
    }
    if let Some(s) = v.as_str() {
        if let Ok(n) = s.parse::<i64>() {
            return Some(n);
        }
        return parse_timestamp(s);
    }
    None
}

pub fn humanize_epoch(ts: i64) -> String {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "—".into())
}

pub fn relative_from_epoch(ts: i64) -> String {
    let now = chrono::Utc::now().timestamp();
    let diff = now - ts;
    if diff < 0 {
        return t("刚刚").into();
    }
    let mins = diff / 60;
    if mins < 1 {
        t("刚刚").into()
    } else if mins < 60 {
        tf!("{} 分钟前", mins)
    } else if mins < 1_440 {
        tf!("{} 小时前", mins / 60)
    } else {
        tf!("{} 天前", mins / 1_440)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_parse_and_format() {
        assert_eq!(parse_human_size("1.166GB"), 1_166_000_000);
        assert_eq!(parse_human_size("374.6MB (42%)"), 374_600_000);
        assert_eq!(parse_human_size("1016KiB"), 1_040_384);
        assert_eq!(parse_human_size("0B"), 0);
        assert_eq!(parse_human_size("N/A"), 0);
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1_166_000_000), "1.17 GB");
        assert_eq!(format_bytes(78_200_000), "78.2 MB");
    }

    #[test]
    fn run_spec_builds_args() {
        let mut spec = RunSpec {
            image: "nginx:alpine".into(),
            name: "web".into(),
            ports: vec!["8080:80".into()],
            env: vec!["A=1".into()],
            ..Default::default()
        };
        spec.command = "nginx -g 'daemon off;'".into();
        let args = spec.args();
        assert_eq!(args[0], "run");
        assert!(args.contains(&"--name".to_string()));
        assert!(args.contains(&"8080:80".to_string()));
        assert!(args.contains(&"daemon off;".to_string()));
        assert_eq!(*args.last().unwrap(), "daemon off;".to_string());
        let preview = spec.preview(&Profile::local(EngineKind::Docker));
        assert!(preview.starts_with("docker run -d --name web"));
        assert!(preview.ends_with("nginx:alpine nginx -g 'daemon off;'"));

        spec.start = false;
        spec.pod = "media-pod".into();
        let args = spec.args();
        assert_eq!(args[0], "create");
        assert!(!args.contains(&"-d".to_string()));
        let pos = args.iter().position(|a| a == "--pod").unwrap();
        assert_eq!(args[pos + 1], "media-pod");
        assert_eq!(args.last().unwrap(), "daemon off;");
    }

    #[test]
    fn timestamp_formats() {
        assert!(parse_timestamp("2026-12-12 17:07:54 +0800 CST").is_some());
        assert!(parse_timestamp("2026-12-27T08:50:30.302078213Z").is_some());
        assert!(parse_timestamp("garbage").is_none());
    }
}

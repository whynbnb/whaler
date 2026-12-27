use super::models::ContainerDetail;
use crate::i18n::t;
use crate::tf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    High,
    Medium,
    Low,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Severity::High => t("高危"),
            Severity::Medium => t("中危"),
            Severity::Low => t("低危"),
        }
    }

    pub fn color(self) -> u32 {
        match self {
            Severity::High => 0xFF6B6B,
            Severity::Medium => 0xF5B74F,
            Severity::Low => 0x58A6FF,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub container_id: String,
    pub container_name: String,
    pub severity: Severity,
    pub category: String,
    pub title: String,
    pub detail: String,
    pub recommendation: String,
    pub penalty: u32,
}

#[derive(Clone, Debug)]
pub struct ContainerAudit {
    pub container_id: String,
    pub container_name: String,
    pub image: String,
    pub score: u32,
    pub findings: Vec<Finding>,
}

#[derive(Clone, Debug)]
pub struct AuditReport {
    pub score: u32,
    pub grade: String,
    pub containers: Vec<ContainerAudit>,
    pub findings: Vec<Finding>,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
    pub scanned_at: i64,
}

impl AuditReport {
    /// Serialize the report as pretty JSON for archiving or sharing.
    pub fn to_json(&self) -> String {
        let containers: Vec<serde_json::Value> = self
            .containers
            .iter()
            .map(|c| {
                serde_json::json!({
                    "container_id": c.container_id,
                    "container_name": c.container_name,
                    "image": c.image,
                    "score": c.score,
                    "findings": c.findings.iter().map(finding_json).collect::<Vec<_>>(),
                })
            })
            .collect();
        serde_json::to_string_pretty(&serde_json::json!({
            "score": self.score,
            "grade": self.grade,
            "grade_label": self.grade_label(),
            "scanned_at": self.scanned_at,
            "counts": {
                "high": self.high,
                "medium": self.medium,
                "low": self.low,
                "containers": self.containers.len(),
            },
            "findings": self.findings.iter().map(finding_json).collect::<Vec<_>>(),
            "containers": containers,
        }))
        .unwrap_or_else(|_| "{}".into())
    }

    /// Build a human-readable Markdown audit report.
    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str(&tf!("# Whaler 安全巡检报告

"));
        out.push_str(&tf!(
            "- 安全评分：**{}**（等级 {} · {}）
",
            self.score,
            self.grade,
            self.grade_label()
        ));
        out.push_str(&tf!(
            "- 风险项：高危 {} · 中危 {} · 低危 {}
",
            self.high,
            self.medium,
            self.low
        ));
        out.push_str(&tf!(
            "- 已检查容器：{}
",
            self.containers.len()
        ));
        out.push_str(&tf!(
            "- 巡检时间：{}

",
            crate::backend::models::humanize_epoch(self.scanned_at)
        ));
        out.push_str(&tf!("## 容器评分

"));
        out.push_str(&tf!("| 容器 | 镜像 | 评分 | 问题数 |
| --- | --- | --- | --- |
"));
        for c in &self.containers {
            out.push_str(&format!(
                "| {} | {} | {} | {} |
",
                md_escape(&c.container_name),
                md_escape(&c.image),
                c.score,
                c.findings.len()
            ));
        }
        out.push_str(&tf!("
## 发现明细

"));
        if self.findings.is_empty() {
            out.push_str(&tf!("未发现风险项。
"));
        }
        for f in &self.findings {
            out.push_str(&tf!(
                "### [{}] {} — {}

",
                f.severity.label(),
                f.container_name,
                f.title
            ));
            out.push_str(&tf!(
                "- 分类：{}
",
                f.category
            ));
            out.push_str(&tf!(
                "- 详情：{}
",
                f.detail
            ));
            out.push_str(&tf!(
                "- 建议：{}
",
                f.recommendation
            ));
            out.push_str(&tf!(
                "- 扣分：{}

",
                f.penalty
            ));
        }
        out
    }

    pub fn grade_color(&self) -> u32 {
        match self.score {
            90..=100 => 0x3DDCB4,
            75..=89 => 0x7DD3FC,
            55..=74 => 0xF5B74F,
            35..=54 => 0xFB923C,
            _ => 0xFF6B6B,
        }
    }

    pub fn grade_label(&self) -> &'static str {
        match self.score {
            90..=100 => t("防护优秀"),
            75..=89 => t("总体良好"),
            55..=74 => t("需要关注"),
            35..=54 => t("风险较高"),
            _ => t("高风险"),
        }
    }
}

fn finding_json(f: &Finding) -> serde_json::Value {
    serde_json::json!({
        "container_id": f.container_id,
        "container_name": f.container_name,
        "severity": f.severity.label(),
        "category": f.category,
        "title": f.title,
        "detail": f.detail,
        "recommendation": f.recommendation,
        "penalty": f.penalty,
    })
}

fn md_escape(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

const SENSITIVE_PATHS: &[&str] = &[
    "/", "/etc", "/root", "/home", "/boot", "/dev", "/proc", "/sys", "/var/run", "/run", "/usr",
    "/bin", "/sbin", "/lib", "/var/lib",
];

fn is_sensitive_path(path: &str) -> bool {
    let p = path.trim_end_matches('/');
    let p = if p.is_empty() { "/" } else { p };
    SENSITIVE_PATHS.iter().any(|s| {
        let s_norm = s.trim_end_matches('/');
        let s_norm = if s_norm.is_empty() { "/" } else { s_norm };
        p == s_norm || p.starts_with(&format!("{s_norm}/"))
    })
}

fn looks_like_secret_key(key: &str) -> bool {
    let k = key.to_ascii_uppercase();
    const NEEDLES: &[&str] = &[
        "PASSWORD",
        "PASSWD",
        "SECRET",
        "TOKEN",
        "API_KEY",
        "APIKEY",
        "PRIVATE_KEY",
        "ACCESS_KEY",
        "CREDENTIAL",
        "AUTH_KEY",
    ];
    NEEDLES.iter().any(|n| k.contains(n))
}

fn is_root_user(user: &str) -> bool {
    let u = user.trim();
    u.is_empty() || u.starts_with("root") || u == "0" || u.starts_with("0:") || u.starts_with("0(")
}

fn is_unpinned_tag(image: &str) -> bool {
    let image = image.trim();
    if image.is_empty() {
        return false;
    }
    if image.contains('@') {
        return false;
    }
    let last_segment = image.rsplit('/').next().unwrap_or(image);
    match last_segment.rsplit_once(':') {
        Some((_, tag)) => tag == "latest",
        None => true,
    }
}

pub fn audit_containers(details: &[ContainerDetail]) -> AuditReport {
    use chrono::Utc;
    let mut containers = vec![];
    let mut all_findings = vec![];
    for d in details {
        let mut findings: Vec<Finding> = vec![];
        let mut push = |severity: Severity,
                        category: &str,
                        title: String,
                        detail: String,
                        recommendation: &str,
                        penalty: u32| {
            findings.push(Finding {
                container_id: d.id.clone(),
                container_name: if d.name.is_empty() {
                    d.short_id()
                } else {
                    d.name.clone()
                },
                severity,
                category: category.to_string(),
                title,
                detail,
                recommendation: recommendation.to_string(),
                penalty,
            });
        };

        if d.host.privileged {
            push(
                Severity::High,
                t("权限"),
                t("特权模式运行").into(),
                t("容器以 --privileged 启动，几乎拥有宿主机的全部设备与内核能力。").into(),
                t("移除 --privileged，仅按需添加必要的 --cap-add 与设备映射。"),
                25,
            );
        }

        let nm = d.host.network_mode.to_ascii_lowercase();
        if nm == "host" {
            push(
                Severity::High,
                t("隔离"),
                t("共享宿主机网络命名空间").into(),
                t("network_mode=host，容器可直接访问宿主机所有网络接口与本地服务。").into(),
                t("改用桥接网络，并通过 -p 127.0.0.1:端口:容器端口 精确发布端口。"),
                15,
            );
        }
        if d.host.pid_mode.eq_ignore_ascii_case("host") {
            push(
                Severity::High,
                t("隔离"),
                t("共享宿主机 PID 命名空间").into(),
                t("pid_mode=host，容器内可以查看甚至影响宿主机进程。").into(),
                t("移除 --pid=host，除非用于明确的排障场景。"),
                15,
            );
        }
        if d.host.ipc_mode.eq_ignore_ascii_case("host") {
            push(
                Severity::Medium,
                t("隔离"),
                t("共享宿主机 IPC 命名空间").into(),
                t("ipc_mode=host，容器可访问宿主机的共享内存。").into(),
                t("移除 --ipc=host，使用独立的 IPC 命名空间。"),
                8,
            );
        }

        // Sensitive bind mounts
        let mut socket_reported = false;
        let mut sensitive_paths: Vec<String> = vec![];
        for m in &d.mounts {
            if !m.kind.eq_ignore_ascii_case("bind") {
                continue;
            }
            let src = m.source.as_str();
            let dest = m.destination.as_str();
            let socket = src.contains("docker.sock")
                || src.contains("podman.sock")
                || src.contains("containerd.sock")
                || src.contains("crio.sock");
            if socket {
                if !socket_reported {
                    socket_reported = true;
                    push(
                        Severity::High,
                        t("挂载"),
                        t("挂载了容器运行时套接字").into(),
                        tf!(
                            "{} → {}。容器内进程可借此完全控制宿主机上的容器运行时。",
                            src,
                            dest
                        ),
                        t("不要将运行时套接字挂载进普通业务容器；如确有需要，使用只读的受限代理。"),
                        20,
                    );
                }
                continue;
            }
            if is_sensitive_path(src) || is_sensitive_path(dest) {
                let target = if is_sensitive_path(src) { src } else { dest };
                if !sensitive_paths.iter().any(|p| p == target) {
                    sensitive_paths.push(target.to_string());
                }
            }
        }
        for p in &sensitive_paths {
            push(
                Severity::Medium,
                t("挂载"),
                tf!("挂载了敏感路径 {}", p),
                tf!(
                    "宿主机敏感路径 {} 以{}模式挂载进容器。",
                    p,
                    if d.mounts
                        .iter()
                        .any(|m| (m.source == *p || m.destination == *p) && !m.rw)
                    {
                        t("只读")
                    } else {
                        t("可写")
                    }
                ),
                t("只挂载业务所需的最小目录，优先使用命名数据卷，并尽量以 :ro 只读挂载。"),
                8,
            );
        }

        // Dangerous capabilities
        let dangerous: Vec<String> = d
            .host
            .cap_add
            .iter()
            .map(|c| c.to_ascii_uppercase())
            .filter(|c| {
                matches!(
                    c.as_str(),
                    "ALL"
                        | "SYS_ADMIN"
                        | "SYS_PTRACE"
                        | "NET_ADMIN"
                        | "SYS_MODULE"
                        | "DAC_OVERRIDE"
                        | "SYS_RAWIO"
                        | "BPF"
                        | "PERFMON"
                )
            })
            .collect();
        if !dangerous.is_empty() {
            let is_high = dangerous
                .iter()
                .any(|c| matches!(c.as_str(), "ALL" | "SYS_ADMIN" | "SYS_MODULE" | "SYS_RAWIO"));
            let penalty =
                if is_high { 14 } else { 7 } + 2 * dangerous.len().saturating_sub(1) as u32;
            push(
                if is_high {
                    Severity::High
                } else {
                    Severity::Medium
                },
                t("权限"),
                t("添加了高危 Linux Capabilities").into(),
                format!("CapAdd = {}", dangerous.join(", ")),
                t("遵循最小权限原则，仅保留容器实际需要的 capability，并考虑使用 --cap-drop=ALL。"),
                penalty.min(20),
            );
        }

        // Root user
        if is_root_user(&d.user) {
            push(
                Severity::Medium,
                t("权限"),
                t("以 root 用户运行").into(),
                t("容器进程默认以 root（UID 0）身份运行，逃逸后可直接获得宿主机 root 权限。")
                    .into(),
                t("在镜像或运行参数中通过 --user 指定非特权 UID/GID，例如 --user 1000:1000。"),
                6,
            );
        }

        // Secrets in env
        let secret_keys: Vec<String> = d
            .env
            .iter()
            .filter(|(k, v)| looks_like_secret_key(k) && !v.trim().is_empty())
            .map(|(k, _)| k.clone())
            .collect();
        if !secret_keys.is_empty() {
            push(
                Severity::Medium,
                t("凭据"),
                t("环境变量中可能包含明文凭据").into(),
                tf!(
                    "检测到敏感变量：{}。任何能执行 inspect 的用户都可以读到这些值。",
                    secret_keys.join(", ")
                ),
                t("使用 Docker/Podman secrets 或外部密钥管理服务注入凭据，避免明文写入环境变量。"),
                10,
            );
        }

        // Resource limits
        if d.host.memory == 0 && d.host.nano_cpus == 0 {
            push(
                Severity::Low,
                t("稳定性"),
                t("未设置 CPU / 内存限制").into(),
                t("容器可无限制占用宿主机资源，异常时可能拖垮同机其他服务。").into(),
                t("为容器设置 --memory 与 --cpus，并视情况配置 --pids-limit。"),
                4,
            );
        }

        // Unpinned tag
        if is_unpinned_tag(&d.image) {
            push(
                Severity::Low,
                t("供应链"),
                t("使用 latest 或未固定标签").into(),
                tf!(
                    "镜像 `{}` 未固定到具体版本或摘要，重建时可能引入不兼容变更。",
                    d.image
                ),
                t("固定到明确的版本标签（如 nginx:1.27-alpine），生产环境建议使用 @sha256 摘要。"),
                4,
            );
        }

        // Published on all interfaces
        let open_ports: Vec<String> = d
            .ports
            .iter()
            .filter(|p| {
                p.host_port > 0
                    && (p.host_ip.is_empty() || p.host_ip == "0.0.0.0" || p.host_ip == "::")
            })
            .map(|p| p.short())
            .collect();
        if !open_ports.is_empty() {
            push(
                Severity::Low,
                t("网络"),
                t("端口监听所有网卡").into(),
                tf!(
                    "以下端口绑定在 0.0.0.0：{}，局域网内其他主机均可访问。",
                    open_ports.join(", ")
                ),
                t("本地开发服务建议绑定 127.0.0.1，例如 -p 127.0.0.1:8080:80。"),
                3,
            );
        }

        // Writable rootfs
        if !d.host.readonly_rootfs {
            push(
                Severity::Low,
                t("加固"),
                t("根文件系统可写").into(),
                t("容器根文件系统保持可写，攻击者落地恶意文件更容易。").into(),
                t("对无状态服务启用 --read-only，并为必要目录挂载 tmpfs 或数据卷。"),
                2,
            );
        }

        findings.sort_by(|a, b| {
            a.severity
                .cmp(&b.severity)
                .then_with(|| b.penalty.cmp(&a.penalty))
        });
        let penalty: u32 = findings.iter().map(|f| f.penalty).sum();
        let score = 100u32.saturating_sub(penalty);
        all_findings.extend(findings.iter().cloned());
        containers.push(ContainerAudit {
            container_id: d.id.clone(),
            container_name: if d.name.is_empty() {
                d.short_id()
            } else {
                d.name.clone()
            },
            image: d.image.clone(),
            score,
            findings,
        });
    }

    containers.sort_by(|a, b| {
        a.score
            .cmp(&b.score)
            .then_with(|| a.container_name.cmp(&b.container_name))
    });
    all_findings.sort_by(|a, b| {
        a.severity
            .cmp(&b.severity)
            .then_with(|| b.penalty.cmp(&a.penalty))
            .then_with(|| a.container_name.cmp(&b.container_name))
    });

    let overall = if containers.is_empty() {
        100
    } else {
        (containers.iter().map(|c| c.score as u32).sum::<u32>() as f64 / containers.len() as f64)
            .round() as u32
    };
    let grade = match overall {
        90..=100 => "A",
        75..=89 => "B",
        55..=74 => "C",
        35..=54 => "D",
        _ => "E",
    }
    .to_string();
    let high = all_findings
        .iter()
        .filter(|f| f.severity == Severity::High)
        .count();
    let medium = all_findings
        .iter()
        .filter(|f| f.severity == Severity::Medium)
        .count();
    let low = all_findings
        .iter()
        .filter(|f| f.severity == Severity::Low)
        .count();

    AuditReport {
        score: overall,
        grade,
        containers,
        findings: all_findings,
        high,
        medium,
        low,
        scanned_at: Utc::now().timestamp(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::models::{ContainerDetail, HostPolicy, MountInfo, Port};

    fn base() -> ContainerDetail {
        ContainerDetail {
            id: "abc123456789".into(),
            name: "demo".into(),
            image: "nginx:1.27-alpine".into(),
            user: "1000:1000".into(),
            host: HostPolicy {
                memory: 512_000_000,
                nano_cpus: 1_000_000_000,
                readonly_rootfs: true,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn clean_container_scores_100() {
        let report = audit_containers(&[base()]);
        assert_eq!(report.score, 100);
        assert_eq!(report.grade, "A");
        assert!(report.findings.is_empty());
    }

    #[test]
    fn risky_container_has_findings() {
        let mut d = base();
        d.image = "nginx:latest".into();
        d.user = "root".into();
        d.host.privileged = true;
        d.host.network_mode = "host".into();
        d.host.readonly_rootfs = false;
        d.host.memory = 0;
        d.host.nano_cpus = 0;
        d.env.push(("DB_PASSWORD".into(), "hunter2".into()));
        d.mounts.push(MountInfo {
            kind: "bind".into(),
            source: "/var/run/docker.sock".into(),
            destination: "/var/run/docker.sock".into(),
            rw: true,
            ..Default::default()
        });
        d.ports.push(Port {
            host_ip: "0.0.0.0".into(),
            host_port: 8080,
            container_port: 80,
            protocol: "tcp".into(),
        });
        let report = audit_containers(&[d]);
        assert!(report.score < 30, "score was {}", report.score);
        assert!(report.high >= 3);
        assert!(!report.findings.is_empty());
        // Secret values must never leak into findings.
        assert!(
            report
                .findings
                .iter()
                .all(|f| !f.detail.contains("hunter2"))
        );
    }

    #[test]
    fn sensitive_path_matching() {
        assert!(is_sensitive_path("/etc"));
        assert!(is_sensitive_path("/etc/"));
        assert!(is_sensitive_path("/etc/nginx"));
        assert!(is_sensitive_path("/"));
        assert!(!is_sensitive_path("/etcetera"));
        assert!(!is_sensitive_path("/data/app"));
    }
}

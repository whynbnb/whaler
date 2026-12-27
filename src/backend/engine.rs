use super::models::*;
use crate::i18n::t;
use crate::tf;
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

// ─────────────────────────────────────────────────────────────────────────────
// Low level process runner
// ─────────────────────────────────────────────────────────────────────────────

pub fn base_command(profile: &Profile) -> Command {
    let mut cmd = Command::new(&profile.binary);
    cmd.args(profile.exec_args());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Run an engine CLI command, returning stdout on success and a readable error otherwise.
pub fn run_raw(profile: &Profile, args: &[String]) -> Result<String, String> {
    let output = base_command(profile)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| {
            tf!(
                "无法执行 `{}`：{}。请确认已安装并在 PATH 中，或在「设置」中修改引擎路径。",
                profile.binary,
                e
            )
        })?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        Err(if msg.is_empty() {
            tf!(
                "命令执行失败（退出码 {}）",
                format!("{:?}", output.status.code())
            )
        } else {
            msg
        })
    }
}

/// Run a command, optionally feeding `stdin_text`, and capture both stdout and
/// stderr (some engine commands such as `build`/`push` write progress to stderr).
fn run_combined(
    profile: &Profile,
    args: &[String],
    stdin_text: Option<&str>,
) -> Result<String, String> {
    let mut cmd = base_command(profile);
    cmd.args(args).stdout(Stdio::piped()).stderr(Stdio::piped());
    if stdin_text.is_some() {
        cmd.stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }
    let mut child = cmd.spawn().map_err(|e| {
        tf!(
            "无法执行 `{}`：{}。请确认已安装并在 PATH 中，或在「设置」中修改引擎路径。",
            profile.binary,
            e
        )
    })?;
    if let Some(input) = stdin_text {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(input.as_bytes());
            let _ = stdin.write_all(b"\n");
        }
    }
    let output = child
        .wait_with_output()
        .map_err(|e| tf!("等待命令结束失败：{}", e))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if output.status.success() {
        if stdout.is_empty() {
            Ok(stderr)
        } else if stderr.is_empty() {
            Ok(stdout)
        } else {
            Ok(format!("{stdout}\n{stderr}"))
        }
    } else {
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        Err(if msg.is_empty() {
            tf!(
                "命令执行失败（退出码 {}）",
                format!("{:?}", output.status.code())
            )
        } else {
            msg
        })
    }
}

fn output_tail(text: &str, max_lines: usize) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(|l| l.trim_end())
        .filter(|l| !l.trim().is_empty())
        .collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..]
        .iter()
        .map(|l| strip_ansi(l))
        .collect::<Vec<_>>()
        .join("\n")
}

fn s(v: impl Into<String>) -> String {
    v.into()
}

fn arg(v: &str) -> String {
    v.to_string()
}

fn run_owned(profile: &Profile, args: Vec<String>) -> Result<String, String> {
    run_raw(profile, &args)
}

// ─────────────────────────────────────────────────────────────────────────────
// JSON helpers
// ─────────────────────────────────────────────────────────────────────────────

fn vstr(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

fn vstr_any(v: &Value, keys: &[&str]) -> String {
    for k in keys {
        let x = vstr(v, k);
        if !x.is_empty() {
            return x;
        }
    }
    String::new()
}

fn vi64(v: &Value, key: &str) -> i64 {
    match v.get(key) {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(x)) => x.parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

fn vu64(v: &Value, key: &str) -> u64 {
    vi64(v, key).max(0) as u64
}

fn vbool(v: &Value, key: &str) -> bool {
    match v.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(x)) => x == "true",
        _ => false,
    }
}

/// Parse either a JSON array, an NDJSON stream, or a single JSON value.
fn parse_json_stream(text: &str) -> Vec<Value> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return vec![];
    }
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        return match v {
            Value::Array(a) => a,
            Value::Null => vec![],
            other => vec![other],
        };
    }
    let mut out = vec![];
    for line in trimmed.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Ok(v) = serde_json::from_str::<Value>(line) {
            out.push(v);
        }
    }
    out
}

fn parse_json_object(text: &str) -> Option<Value> {
    serde_json::from_str::<Value>(text.trim()).ok()
}

fn parse_labels_string(raw: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for part in raw.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if let Some((k, v)) = part.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        } else {
            map.insert(part.to_string(), String::new());
        }
    }
    map
}

fn parse_labels_value(v: Option<&Value>) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    match v {
        Some(Value::Object(o)) => {
            for (k, val) in o {
                let s = match val {
                    Value::String(x) => x.clone(),
                    Value::Null => String::new(),
                    other => other.to_string(),
                };
                map.insert(k.clone(), s);
            }
        }
        Some(Value::String(x)) => return parse_labels_string(x),
        _ => {}
    }
    map
}

fn sorted_pairs(map: &BTreeMap<String, String>) -> Vec<(String, String)> {
    map.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for n in chars.by_ref() {
                    if ('@'..='~').contains(&n) {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

// ─────────────────────────────────────────────────────────────────────────────
// Parsing: engine info
// ─────────────────────────────────────────────────────────────────────────────

pub fn engine_info(profile: &Profile) -> EngineInfo {
    let mut info = EngineInfo {
        kind: Some(profile.kind),
        ..Default::default()
    };
    let result = match profile.kind {
        EngineKind::Docker => run_owned(profile, vec![s("info"), s("--format"), s("{{json .}}")])
            .and_then(|out| {
                parse_json_object(&out).ok_or_else(|| t("无法解析 `docker info` 输出").to_string())
            })
            .map(|v| parse_docker_info(&v, &mut info)),
        EngineKind::Podman => run_owned(profile, vec![s("info"), s("--format"), s("json")])
            .and_then(|out| {
                parse_json_object(&out).ok_or_else(|| t("无法解析 `podman info` 输出").to_string())
            })
            .map(|v| parse_podman_info(&v, &mut info)),
    };
    match result {
        Ok(()) => {
            info.connected = true;
            info.error = None;
        }
        Err(e) => {
            info.connected = false;
            info.error = Some(clean_engine_error(&e));
        }
    }
    info
}

fn clean_engine_error(err: &str) -> String {
    let t = err.trim();
    if t.len() > 420 {
        format!("{}…", &t[..420])
    } else {
        t.to_string()
    }
}

fn parse_docker_info(v: &Value, info: &mut EngineInfo) {
    info.version = vstr(v, "ServerVersion");
    info.os = format!("{} {}", vstr(v, "OSType"), vstr(v, "OperatingSystem"))
        .trim()
        .to_string();
    info.arch = vstr(v, "Architecture");
    info.cpus = vu64(v, "NCPU") as u32;
    info.mem_total = vu64(v, "MemTotal");
    info.kernel = vstr(v, "KernelVersion");
    info.hostname = vstr(v, "Name");
    info.driver = vstr(v, "Driver");
    let cg_ver = vstr(v, "CgroupVersion");
    let cg_driver = vstr(v, "CgroupDriver");
    info.cgroup = match (cg_ver.is_empty(), cg_driver.is_empty()) {
        (false, false) => format!("v{cg_ver} · {cg_driver}"),
        (false, true) => format!("v{cg_ver}"),
        _ => cg_driver,
    };
    info.root_dir = vstr(v, "DockerRootDir");
    info.runtime = vstr(v, "DefaultRuntime");
    info.log_driver = vstr(v, "LoggingDriver");
    if let Some(plugins) = v
        .get("Plugins")
        .and_then(|p| p.get("Network"))
        .and_then(|n| n.as_array())
    {
        let names: Vec<String> = plugins
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_string()))
            .filter(|x| {
                !matches!(
                    x.as_str(),
                    "bridge" | "host" | "null" | "overlay" | "macvlan" | "ipvlan"
                )
            })
            .collect();
        if !names.is_empty() {
            info.network_backend = names.join(", ");
        }
    }
    if info.network_backend.is_empty() {
        if let Some(net) = v
            .get("Plugins")
            .and_then(|p| p.get("Network"))
            .and_then(|n| n.as_array())
        {
            info.network_backend = net
                .iter()
                .filter_map(|x| x.as_str())
                .take(3)
                .collect::<Vec<_>>()
                .join(", ");
        }
    }
    if let Some(sec) = v.get("SecurityOptions").and_then(|x| x.as_array()) {
        info.rootless = sec.iter().any(|x| {
            x.as_str()
                .map(|s| s.to_ascii_lowercase().contains("rootless"))
                .unwrap_or(false)
        });
    }
    info.containers_running = vu64(v, "ContainersRunning");
    info.containers_total = vu64(v, "Containers");
    info.images = vu64(v, "Images");
    if let Some(w) = v.get("Warnings").and_then(|w| w.as_array()) {
        info.warnings = w
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_string()))
            .collect();
    }
    info.api_version = String::new();
}

fn parse_podman_info(v: &Value, info: &mut EngineInfo) {
    let host = v.get("host").cloned().unwrap_or(Value::Null);
    let version = v.get("version").cloned().unwrap_or(Value::Null);
    let store = v.get("store").cloned().unwrap_or(Value::Null);
    info.version = vstr(&version, "Version");
    info.api_version = vstr(&version, "APIVersion");
    let arch = vstr(&host, "arch");
    info.arch = match arch.as_str() {
        "amd64" => "x86_64".into(),
        "arm64" => "aarch64".into(),
        other => other.to_string(),
    };
    let distro = host
        .get("distribution")
        .map(|d| vstr(d, "distribution"))
        .unwrap_or_default();
    let os = if distro.is_empty() {
        vstr(&version, "Os")
    } else {
        distro
    };
    info.os = format!("linux {os}").trim().to_string();
    info.cpus = vu64(&host, "cpus") as u32;
    info.mem_total = vu64(&host, "memTotal");
    info.kernel = vstr(&host, "kernel");
    info.hostname = vstr(&host, "hostname");
    info.rootless = host
        .get("security")
        .map(|s| vbool(s, "rootless"))
        .unwrap_or(false);
    info.driver = vstr(&store, "graphDriverName");
    let cg_ver = vstr(&host, "cgroupVersion");
    let cg_mgr = vstr(&host, "cgroupManager");
    info.cgroup = match (cg_ver.is_empty(), cg_mgr.is_empty()) {
        (false, false) => format!("{cg_ver} · {cg_mgr}"),
        (false, true) => cg_ver,
        _ => cg_mgr,
    };
    info.root_dir = vstr(&store, "graphRoot");
    info.runtime = host
        .get("ociRuntime")
        .map(|r| vstr(r, "name"))
        .unwrap_or_default();
    info.log_driver = vstr(&host, "logDriver");
    info.network_backend = vstr(&host, "networkBackend");
    if let Some(cs) = store.get("containerStore") {
        info.containers_running = vu64(cs, "running");
        info.containers_total = vu64(cs, "number");
    }
    if let Some(is) = store.get("imageStore") {
        info.images = vu64(is, "number");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Ports & misc parsers
// ─────────────────────────────────────────────────────────────────────────────

fn parse_port_proto(raw: &str) -> (u32, String) {
    let raw = raw.trim();
    if let Some((p, proto)) = raw.split_once('/') {
        (
            p.trim().parse::<u32>().unwrap_or(0),
            proto.trim().to_ascii_lowercase(),
        )
    } else {
        (raw.parse::<u32>().unwrap_or(0), "tcp".into())
    }
}

fn split_host_port(left: &str) -> (String, u32) {
    let left = left.trim();
    if let Some(rest) = left.strip_prefix('[') {
        if let Some((ip, port)) = rest.split_once("]:") {
            return (ip.to_string(), port.trim().parse().unwrap_or(0));
        }
        if let Some((ip, _)) = rest.split_once(']') {
            return (ip.to_string(), 0);
        }
    }
    if let Some((ip, port)) = left.rsplit_once(':') {
        (ip.trim().to_string(), port.trim().parse().unwrap_or(0))
    } else {
        (String::new(), left.parse().unwrap_or(0))
    }
}

fn dedupe_ports(ports: Vec<Port>) -> Vec<Port> {
    let mut out: Vec<Port> = vec![];
    for p in ports {
        if p.container_port == 0 && p.host_port == 0 {
            continue;
        }
        if !out.iter().any(|x| {
            x.container_port == p.container_port
                && x.host_port == p.host_port
                && x.protocol == p.protocol
                && x.host_ip == p.host_ip
        }) {
            out.push(p);
        }
    }
    out
}

/// Parse Docker's formatted `Ports` column, e.g.
/// `0.0.0.0:8080->80/tcp, [::]:8080->80/tcp, 127.0.0.1:5432->5432/tcp`.
fn parse_docker_ports(raw: &str) -> Vec<Port> {
    let mut out = vec![];
    for item in raw.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        if let Some((left, right)) = item.split_once("->") {
            let (cport, protocol) = parse_port_proto(right);
            let (host_ip, host_port) = split_host_port(left);
            out.push(Port {
                host_ip,
                host_port,
                container_port: cport,
                protocol,
            });
        } else {
            let (cport, protocol) = parse_port_proto(item);
            if cport > 0 {
                out.push(Port {
                    host_ip: String::new(),
                    host_port: 0,
                    container_port: cport,
                    protocol,
                });
            }
        }
    }
    dedupe_ports(out)
}

fn parse_podman_ports(v: Option<&Value>) -> Vec<Port> {
    let mut out = vec![];
    match v {
        Some(Value::Array(items)) => {
            for item in items {
                let host_ip = vstr_any(item, &["host_ip", "HostIp", "hostIp"]);
                let host_port = vi64(item, "host_port").max(vi64(item, "HostPort")) as u32;
                let container_port =
                    vi64(item, "container_port").max(vi64(item, "ContainerPort")) as u32;
                let mut protocol = vstr_any(item, &["protocol", "Protocol"]);
                if protocol.is_empty() {
                    protocol = "tcp".into();
                }
                let range = vi64(item, "range").max(1) as u32;
                if range <= 1 {
                    out.push(Port {
                        host_ip,
                        host_port,
                        container_port,
                        protocol,
                    });
                } else {
                    for i in 0..range {
                        out.push(Port {
                            host_ip: host_ip.clone(),
                            host_port: host_port + i,
                            container_port: container_port + i,
                            protocol: protocol.clone(),
                        });
                    }
                }
            }
        }
        Some(Value::Object(map)) => {
            // Docker-API style: "80/tcp": [{HostIp, HostPort}]
            for (key, val) in map {
                let (cport, proto) = parse_port_proto(key);
                if let Some(arr) = val.as_array() {
                    for b in arr {
                        let hp = vstr(b, "HostPort").parse::<u32>().unwrap_or(0);
                        out.push(Port {
                            host_ip: vstr(b, "HostIp"),
                            host_port: hp,
                            container_port: cport,
                            protocol: proto.clone(),
                        });
                    }
                }
            }
        }
        _ => {}
    }
    dedupe_ports(out)
}

fn value_to_command(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Array(items)) => items
            .iter()
            .map(|x| match x {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            })
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Containers
// ─────────────────────────────────────────────────────────────────────────────

pub fn list_containers(profile: &Profile) -> Result<Vec<Container>, String> {
    match profile.kind {
        EngineKind::Docker => {
            let out = run_owned(
                profile,
                vec![
                    s("ps"),
                    s("-a"),
                    s("--no-trunc"),
                    s("--size"),
                    s("--format"),
                    s("{{json .}}"),
                ],
            )?;
            let mut list = vec![];
            for line in out.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                if let Ok(v) = serde_json::from_str::<Value>(line) {
                    list.push(parse_docker_container(&v));
                }
            }
            sort_containers(&mut list);
            Ok(list)
        }
        EngineKind::Podman => {
            let out = run_owned(
                profile,
                vec![
                    s("ps"),
                    s("-a"),
                    s("--no-trunc"),
                    s("--size"),
                    s("--format"),
                    s("json"),
                ],
            )?;
            let mut list = vec![];
            for v in parse_json_stream(&out) {
                if vbool(&v, "IsInfra") {
                    continue;
                }
                list.push(parse_podman_container(&v));
            }
            sort_containers(&mut list);
            Ok(list)
        }
    }
}

fn sort_containers(list: &mut [Container]) {
    fn rank(c: &Container) -> u8 {
        match c.state.as_str() {
            "running" => 0,
            "restarting" => 1,
            "paused" => 2,
            "created" => 3,
            "exited" => 4,
            "dead" => 5,
            _ => 6,
        }
    }
    list.sort_by(|a, b| {
        rank(a)
            .cmp(&rank(b))
            .then_with(|| b.created_ts.unwrap_or(0).cmp(&a.created_ts.unwrap_or(0)))
            .then_with(|| a.name.cmp(&b.name))
    });
}

fn parse_docker_container(v: &Value) -> Container {
    let id = vstr(v, "ID");
    let mut name = vstr(v, "Names");
    if let Some((first, _)) = name.split_once(',') {
        name = first.to_string();
    }
    let health = vstr(v, "HealthStatus");
    let created_raw = vstr(v, "CreatedAt");
    let created_ts = parse_timestamp(&created_raw);
    let mut created = vstr(v, "RunningFor");
    if created.is_empty() {
        created = created_ts
            .map(relative_from_epoch)
            .unwrap_or_else(|| created_raw.clone());
    }
    let mut networks: Vec<String> = vstr(v, "Networks")
        .split(',')
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect();
    networks.sort();
    networks.dedup();
    Container {
        id,
        name,
        image: vstr(v, "Image"),
        image_id: String::new(),
        command: vstr(v, "Command"),
        state: vstr(v, "State").to_ascii_lowercase(),
        status: vstr(v, "Status"),
        health: if health == "none" {
            String::new()
        } else {
            health
        },
        created,
        created_ts,
        ports: parse_docker_ports(&vstr(v, "Ports")),
        labels: parse_labels_string(&vstr(v, "Labels")),
        networks,
        mounts: vstr(v, "Mounts")
            .split(',')
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        size: vstr(v, "Size"),
        pod: String::new(),
    }
}

fn parse_podman_container(v: &Value) -> Container {
    let id = vstr_any(v, &["Id", "ID"]);
    let name = match v.get("Names") {
        Some(Value::Array(a)) => a.first().and_then(|x| x.as_str()).unwrap_or("").to_string(),
        Some(Value::String(x)) => x.clone(),
        _ => String::new(),
    };
    let state = vstr(v, "State").to_ascii_lowercase();
    let created_val = v.get("Created");
    let created_ts = created_val.and_then(parse_epoch_value);
    let mut created = vstr(v, "CreatedAt");
    if created.is_empty() || created.chars().all(|c| c.is_ascii_digit()) {
        created = created_ts
            .map(relative_from_epoch)
            .unwrap_or_else(|| "—".into());
    } else if let Some(ts) = created_ts {
        // Podman's `CreatedAt` is already human friendly ("2 seconds ago"); keep it.
        let _ = ts;
    }
    let status = vstr(v, "Status");
    let size = v
        .get("Size")
        .map(|sz| {
            let rw = vu64(sz, "rwSize");
            let root = vu64(sz, "rootFsSize");
            let bytes = if rw > 0 { rw } else { root };
            if bytes > 0 {
                format_bytes(bytes)
            } else {
                String::new()
            }
        })
        .unwrap_or_default();
    let mounts = match v.get("Mounts") {
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| match x {
                Value::String(s) => s.clone(),
                other => other
                    .get("Source")
                    .and_then(|s| s.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| other.to_string()),
            })
            .collect(),
        Some(Value::String(x)) => x
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        _ => vec![],
    };
    let networks = match v.get("Networks") {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| match x {
                Value::String(s) => Some(s.clone()),
                Value::Object(o) => o
                    .get("name")
                    .or_else(|| o.get("Name"))
                    .and_then(|n| n.as_str())
                    .map(|s| s.to_string()),
                _ => None,
            })
            .collect(),
        _ => vec![],
    };
    Container {
        id,
        name,
        image: vstr_any(v, &["Image", "ImageName"]),
        image_id: vstr(v, "ImageID"),
        command: value_to_command(v.get("Command")),
        state,
        status,
        health: String::new(),
        created,
        created_ts,
        ports: parse_podman_ports(v.get("Ports")),
        labels: parse_labels_value(v.get("Labels")),
        networks,
        mounts,
        size,
        pod: vstr_any(v, &["PodName", "Pod"]),
    }
}

pub fn inspect_container(
    profile: &Profile,
    id: &str,
    baseline_ports: &[Port],
) -> Result<ContainerDetail, String> {
    let out = run_owned(profile, vec![s("inspect"), s(id)])?;
    let v = parse_json_stream(&out)
        .into_iter()
        .next()
        .ok_or_else(|| t("inspect 未返回数据").to_string())?;
    let mut d = parse_container_detail(&v, &out);
    d.ports = merge_baseline_ports(d.ports, baseline_ports);
    Ok(d)
}

/// Merge port mappings from the list snapshot into inspect-derived ports.
///
/// Inspect is authoritative for published bindings (e.g. Docker `PortBindings`),
/// but Podman inspect can omit published bindings or only list exposed ports.
/// Then the list snapshot (from `ps`) fills the gaps.
fn merge_baseline_ports(mut ports: Vec<Port>, baseline: &[Port]) -> Vec<Port> {
    for bp in baseline {
        let exact = ports.iter().any(|p| {
            p.container_port == bp.container_port
                && p.host_port == bp.host_port
                && p.protocol == bp.protocol
                && p.host_ip == bp.host_ip
        });
        if exact {
            continue;
        }
        if bp.host_port > 0 {
            // Replace an exposed-only entry for the same container port.
            if let Some(existing) = ports.iter_mut().find(|p| {
                p.container_port == bp.container_port
                    && p.protocol == bp.protocol
                    && p.host_port == 0
            }) {
                *existing = bp.clone();
                continue;
            }
            // Avoid duplicate published mappings that differ only by host IP notation.
            let same_mapping = ports.iter().any(|p| {
                p.container_port == bp.container_port
                    && p.protocol == bp.protocol
                    && p.host_port == bp.host_port
            });
            if !same_mapping {
                ports.push(bp.clone());
            }
        } else if !ports
            .iter()
            .any(|p| p.container_port == bp.container_port && p.protocol == bp.protocol)
        {
            ports.push(bp.clone());
        }
    }
    dedupe_ports(ports)
}

fn parse_container_detail(v: &Value, raw_out: &str) -> ContainerDetail {
    let raw_value: Value = serde_json::from_str(raw_out).unwrap_or_else(|_| v.clone());
    let raw = match &raw_value {
        Value::Array(a) if a.len() == 1 => {
            serde_json::to_string_pretty(&a[0]).unwrap_or_else(|_| raw_out.to_string())
        }
        other => serde_json::to_string_pretty(other).unwrap_or_else(|_| raw_out.to_string()),
    };
    let config = v.get("Config").cloned().unwrap_or(Value::Null);
    let host = v.get("HostConfig").cloned().unwrap_or(Value::Null);
    let state = v.get("State").cloned().unwrap_or(Value::Null);
    let ns = v.get("NetworkSettings").cloned().unwrap_or(Value::Null);

    let mut name = vstr(v, "Name");
    if let Some(stripped) = name.strip_prefix('/') {
        name = stripped.to_string();
    }
    let cmd = value_to_command(config.get("Cmd"));
    let entrypoint = value_to_command(config.get("Entrypoint"));
    let created_raw = vstr(v, "Created");
    let created = parse_timestamp(&created_raw)
        .map(humanize_epoch)
        .unwrap_or(created_raw);

    let mut env = vec![];
    if let Some(arr) = config.get("Env").and_then(|x| x.as_array()) {
        for item in arr {
            if let Some(line) = item.as_str() {
                if let Some((k, val)) = line.split_once('=') {
                    env.push((k.to_string(), val.to_string()));
                } else {
                    env.push((line.to_string(), String::new()));
                }
            }
        }
    }
    let labels = parse_labels_value(config.get("Labels"));

    // Mounts
    let mut mounts = vec![];
    if let Some(arr) = v.get("Mounts").and_then(|x| x.as_array()) {
        for m in arr {
            mounts.push(MountInfo {
                kind: vstr(m, "Type"),
                name: vstr(m, "Name"),
                source: vstr(m, "Source"),
                destination: vstr(m, "Destination"),
                mode: vstr(m, "Mode"),
                rw: m
                    .get("RW")
                    .map(|x| x.as_bool().unwrap_or(true))
                    .unwrap_or(true),
            });
        }
    }

    // Networks
    let mut networks = vec![];
    let mut net_seen = std::collections::HashSet::new();
    if let Some(obj) = ns.get("Networks").and_then(|x| x.as_object()) {
        for (net_name, n) in obj {
            let aliases = n
                .get("Aliases")
                .and_then(|a| a.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            networks.push(NetworkAttachment {
                name: net_name.clone(),
                ip: vstr(n, "IPAddress"),
                gateway: vstr(n, "Gateway"),
                mac: vstr(n, "MacAddress"),
                aliases,
            });
            net_seen.insert(net_name.clone());
        }
    }
    let mode = vstr(&host, "NetworkMode");
    if networks.is_empty() && !mode.is_empty() && mode != "default" {
        networks.push(NetworkAttachment {
            name: mode.clone(),
            ip: vstr(&ns, "IPAddress"),
            gateway: vstr(&ns, "Gateway"),
            mac: vstr(&ns, "MacAddress"),
            aliases: vec![],
        });
    }

    // Ports from HostConfig.PortBindings + Config.ExposedPorts
    let mut ports = vec![];
    if let Some(obj) = host.get("PortBindings").and_then(|x| x.as_object()) {
        for (key, val) in obj {
            let (cport, proto) = parse_port_proto(key);
            if let Some(arr) = val.as_array() {
                for b in arr {
                    let hp = vstr(b, "HostPort").parse::<u32>().unwrap_or(0);
                    ports.push(Port {
                        host_ip: vstr(b, "HostIp"),
                        host_port: hp,
                        container_port: cport,
                        protocol: proto.clone(),
                    });
                }
            }
        }
    }
    ports = dedupe_ports(ports);
    if ports.is_empty() {
        if let Some(obj) = config.get("ExposedPorts").and_then(|x| x.as_object()) {
            for key in obj.keys() {
                let (cport, proto) = parse_port_proto(key);
                if cport > 0 {
                    ports.push(Port {
                        host_ip: String::new(),
                        host_port: 0,
                        container_port: cport,
                        protocol: proto,
                    });
                }
            }
        }
    }

    let restart = host.get("RestartPolicy").cloned().unwrap_or(Value::Null);
    let host_policy = HostPolicy {
        network_mode: mode,
        pid_mode: vstr(&host, "PidMode"),
        ipc_mode: vstr(&host, "IpcMode"),
        uts_mode: vstr(&host, "UTSMode"),
        userns_mode: vstr(&host, "UsernsMode"),
        privileged: vbool(&host, "Privileged"),
        readonly_rootfs: vbool(&host, "ReadonlyRootfs"),
        auto_remove: vbool(&host, "AutoRemove"),
        memory: vi64(&host, "Memory"),
        nano_cpus: vi64(&host, "NanoCpus"),
        pids_limit: vi64(&host, "PidsLimit"),
        cap_add: string_array(host.get("CapAdd")),
        cap_drop: string_array(host.get("CapDrop")),
        security_opt: string_array(host.get("SecurityOpt")),
        restart_policy: vstr(&restart, "Name"),
        restart_max: vi64(&restart, "MaximumRetryCount"),
        runtime: vstr(&host, "Runtime"),
        log_driver: host
            .get("LogConfig")
            .map(|l| vstr(l, "Type"))
            .unwrap_or_default(),
        shm_size: vi64(&host, "ShmSize"),
        publish_all: vbool(&host, "PublishAllPorts"),
    };

    let health = state
        .get("Health")
        .map(|h| vstr(h, "Status"))
        .unwrap_or_default();
    let health = if health == "<nil>" {
        String::new()
    } else {
        health
    };

    ContainerDetail {
        id: vstr_any(v, &["Id", "ID"]),
        name,
        image: vstr(&config, "Image").or_else_nonempty(|| vstr_any(v, &["ImageName", "Image"])),
        image_id: vstr(v, "Image"),
        command: cmd,
        entrypoint,
        created,
        state: vstr(&state, "Status").to_ascii_lowercase(),
        status: vstr(&state, "Status"),
        running: vbool(&state, "Running"),
        paused: vbool(&state, "Paused"),
        restarting: vbool(&state, "Restarting"),
        dead: vbool(&state, "Dead"),
        oom_killed: vbool(&state, "OOMKilled"),
        pid: vi64(&state, "Pid"),
        exit_code: vi64(&state, "ExitCode"),
        error: vstr(&state, "Error"),
        started_at: normalize_time(vstr(&state, "StartedAt")),
        finished_at: normalize_time(vstr(&state, "FinishedAt")),
        health,
        restart_count: vi64(v, "RestartCount"),
        user: {
            let u = vstr(&config, "User");
            if u.is_empty() {
                t("root (默认)").into()
            } else {
                u
            }
        },
        working_dir: vstr(&config, "WorkingDir"),
        hostname: vstr(&config, "Hostname"),
        env,
        labels: sorted_pairs(&labels),
        ports,
        mounts,
        networks,
        host: host_policy,
        raw,
    }
}

trait OrElseNonEmpty {
    fn or_else_nonempty(self, f: impl FnOnce() -> String) -> String;
}

impl OrElseNonEmpty for String {
    fn or_else_nonempty(self, f: impl FnOnce() -> String) -> String {
        if self.is_empty() { f() } else { self }
    }
}

fn string_array(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_string()))
            .collect(),
        _ => vec![],
    }
}

fn normalize_time(s: String) -> String {
    if s.starts_with("0001-01-01") || s.is_empty() {
        return "—".into();
    }
    parse_timestamp(&s)
        .map(|ts| {
            use chrono::TimeZone;
            chrono::Local
                .timestamp_opt(ts, 0)
                .single()
                .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or(s.clone())
        })
        .unwrap_or(s)
}

// ─────────────────────────────────────────────────────────────────────────────
// Stats
// ─────────────────────────────────────────────────────────────────────────────

pub fn list_stats(profile: &Profile) -> Result<Vec<ContainerStats>, String> {
    match profile.kind {
        EngineKind::Docker => {
            let out = run_owned(
                profile,
                vec![
                    s("stats"),
                    s("--no-stream"),
                    s("--no-trunc"),
                    s("--format"),
                    s("{{json .}}"),
                ],
            )?;
            let mut list = vec![];
            for line in out.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                if let Ok(v) = serde_json::from_str::<Value>(line) {
                    let (mem_usage, mem_limit) = parse_pair(&vstr(&v, "MemUsage"));
                    let (net_in, net_out) = parse_pair(&vstr(&v, "NetIO"));
                    let (block_read, block_write) = parse_pair(&vstr(&v, "BlockIO"));
                    list.push(ContainerStats {
                        id: vstr(&v, "ID").or_else_nonempty(|| vstr(&v, "Container")),
                        name: vstr(&v, "Name"),
                        cpu_percent: percent(&vstr(&v, "CPUPerc")),
                        mem_usage,
                        mem_limit,
                        mem_percent: percent(&vstr(&v, "MemPerc")),
                        net_in,
                        net_out,
                        block_read,
                        block_write,
                        pids: vstr(&v, "PIDs").parse().unwrap_or(0),
                    });
                }
            }
            Ok(list)
        }
        EngineKind::Podman => {
            let out = run_owned(
                profile,
                vec![
                    s("stats"),
                    s("--no-stream"),
                    s("--no-trunc"),
                    s("--format"),
                    s("json"),
                ],
            )?;
            let mut list = vec![];
            for v in parse_json_stream(&out) {
                let (mem_usage, mem_limit) = parse_pair(&vstr_any(&v, &["mem_usage", "MemUsage"]));
                let (net_in, net_out) = parse_pair(&vstr_any(&v, &["net_io", "NetIO"]));
                let (block_read, block_write) = parse_pair(&vstr_any(&v, &["block_io", "BlockIO"]));
                list.push(ContainerStats {
                    id: vstr_any(&v, &["id", "ID", "Container"]),
                    name: vstr_any(&v, &["name", "Name"]),
                    cpu_percent: percent(&vstr_any(&v, &["cpu_percent", "CPUPerc"])),
                    mem_usage,
                    mem_limit,
                    mem_percent: percent(&vstr_any(&v, &["mem_percent", "MemPerc"])),
                    net_in,
                    net_out,
                    block_read,
                    block_write,
                    pids: vstr_any(&v, &["pids", "PIDs"]).parse().unwrap_or(0),
                });
            }
            Ok(list)
        }
    }
}

fn percent(s: &str) -> f64 {
    s.trim()
        .trim_end_matches('%')
        .trim()
        .parse::<f64>()
        .unwrap_or(0.0)
}

// ─────────────────────────────────────────────────────────────────────────────
// Disk usage
// ─────────────────────────────────────────────────────────────────────────────

pub fn disk_usage(profile: &Profile) -> Result<Vec<DiskUsageRow>, String> {
    let mut rows = vec![];
    match profile.kind {
        EngineKind::Docker => {
            let out = run_owned(
                profile,
                vec![s("system"), s("df"), s("--format"), s("{{json .}}")],
            )?;
            for line in out.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                if let Ok(v) = serde_json::from_str::<Value>(line) {
                    rows.push(row_from_df(&v));
                }
            }
            if !rows.iter().any(|r| r.kind == "Build Cache") {
                rows.push(DiskUsageRow {
                    kind: "Build Cache".into(),
                    label: t("构建缓存").into(),
                    ..Default::default()
                });
            }
        }
        EngineKind::Podman => {
            let out = run_owned(
                profile,
                vec![s("system"), s("df"), s("--format"), s("json")],
            )?;
            for v in parse_json_stream(&out) {
                let mut row = row_from_df(&v);
                row.size_bytes = row.size_bytes.max(vu64(&v, "RawSize"));
                row.reclaimable_bytes = row.reclaimable_bytes.max(vu64(&v, "RawReclaimable"));
                rows.push(row);
            }
            if !rows.iter().any(|r| r.kind == "Build Cache") {
                rows.push(DiskUsageRow {
                    kind: "Build Cache".into(),
                    label: t("构建缓存").into(),
                    ..Default::default()
                });
            }
        }
    }
    Ok(rows)
}

fn row_from_df(v: &Value) -> DiskUsageRow {
    let kind = vstr(v, "Type");
    let label = match kind.as_str() {
        "Images" => t("镜像"),
        "Containers" => t("容器"),
        "Local Volumes" => t("数据卷"),
        "Build Cache" => t("构建缓存"),
        other => other,
    }
    .to_string();
    let size_text = vstr(v, "Size");
    let reclaim_text = vstr(v, "Reclaimable");
    let mut size_bytes = vu64(v, "RawSize");
    let mut reclaim_bytes = vu64(v, "RawReclaimable");
    if size_bytes == 0 {
        size_bytes = parse_human_size(&size_text);
    }
    if reclaim_bytes == 0 {
        reclaim_bytes = parse_human_size(&reclaim_text);
    }
    DiskUsageRow {
        kind,
        label,
        total_count: vu64(v, "TotalCount"),
        active: vu64(v, "Active"),
        size_bytes,
        reclaimable_bytes: reclaim_bytes,
        size_text: if size_text.is_empty() {
            format_bytes(size_bytes)
        } else {
            size_text
        },
        reclaimable_text: reclaim_text,
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Images
// ─────────────────────────────────────────────────────────────────────────────

pub fn list_images(profile: &Profile) -> Result<Vec<Image>, String> {
    let mut list = vec![];
    match profile.kind {
        EngineKind::Docker => {
            let out = run_owned(
                profile,
                vec![s("images"), s("--digests"), s("--format"), s("{{json .}}")],
            )?;
            for line in out.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                if let Ok(v) = serde_json::from_str::<Value>(line) {
                    let created_raw = vstr(&v, "CreatedAt");
                    let created_ts = parse_timestamp(&created_raw);
                    list.push(Image {
                        id: vstr(&v, "ID"),
                        repo: vstr(&v, "Repository"),
                        tag: vstr(&v, "Tag"),
                        digest: vstr(&v, "Digest"),
                        repo_digests: vec![],
                        size_bytes: parse_human_size(&vstr(&v, "Size")),
                        created: vstr(&v, "CreatedSince").or_else_nonempty(|| {
                            created_ts.map(relative_from_epoch).unwrap_or_default()
                        }),
                        created_ts,
                        containers: vstr(&v, "Containers").parse().unwrap_or(0),
                    });
                }
            }
        }
        EngineKind::Podman => {
            let out = run_owned(
                profile,
                vec![s("images"), s("--digests"), s("--format"), s("json")],
            )?;
            for v in parse_json_stream(&out) {
                let repo = vstr_any(&v, &["repository", "Repository"]);
                let tag = vstr_any(&v, &["tag", "Tag"]);
                let id = vstr_any(&v, &["Id", "ID"]);
                let mut created_ts = v.get("Created").and_then(parse_epoch_value);
                if created_ts.is_none() {
                    created_ts = v
                        .get("CreatedAt")
                        .or_else(|| v.get("CreatedSince"))
                        .and_then(parse_epoch_value);
                }
                let created = created_ts
                    .map(relative_from_epoch)
                    .or_else(|| {
                        let x = vstr_any(&v, &["CreatedSince", "CreatedAt"]);
                        if x.chars().all(|c| c.is_ascii_digit()) || x.is_empty() {
                            None
                        } else {
                            Some(x)
                        }
                    })
                    .unwrap_or_else(|| "—".into());
                let repo_digests = match v.get("RepoDigests") {
                    Some(Value::Array(a)) => a
                        .iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect(),
                    _ => vec![],
                };
                let mut digest = vstr_any(&v, &["Digest"]);
                if !digest.starts_with("sha256:") {
                    if let Some(first) = repo_digests.first() {
                        if let Some((_, d)) = first.split_once('@') {
                            digest = d.to_string();
                        }
                    }
                }
                let containers = v
                    .get("Containers")
                    .and_then(|c| c.as_u64().or_else(|| c.as_i64().map(|n| n.max(0) as u64)))
                    .unwrap_or(0);
                list.push(Image {
                    id,
                    repo,
                    tag,
                    digest,
                    repo_digests,
                    size_bytes: vu64(&v, "Size"),
                    created,
                    created_ts,
                    containers,
                });
            }
        }
    }
    list.sort_by(|a, b| {
        a.is_dangling()
            .cmp(&b.is_dangling())
            .then_with(|| a.repo.to_lowercase().cmp(&b.repo.to_lowercase()))
            .then_with(|| a.tag.cmp(&b.tag))
    });
    Ok(list)
}

pub fn inspect_image(profile: &Profile, id: &str) -> Result<ImageDetail, String> {
    let out = run_owned(profile, vec![s("image"), s("inspect"), s(id)])?;
    let v = parse_json_stream(&out)
        .into_iter()
        .next()
        .ok_or_else(|| t("image inspect 未返回数据").to_string())?;
    let config = v.get("Config").cloned().unwrap_or(Value::Null);
    let exposure = config
        .get("ExposedPorts")
        .and_then(|x| x.as_object())
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default();
    let labels = parse_labels_value(config.get("Labels"));
    let layers = v
        .get("RootFS")
        .and_then(|r| r.get("Layers"))
        .and_then(|l| l.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let raw = match serde_json::from_str::<Value>(&out) {
        Ok(Value::Array(a)) if a.len() == 1 => {
            serde_json::to_string_pretty(&a[0]).unwrap_or(out.clone())
        }
        _ => out.clone(),
    };
    Ok(ImageDetail {
        id: vstr_any(&v, &["Id", "ID"]),
        repo_tags: string_array(v.get("RepoTags")),
        repo_digests: string_array(v.get("RepoDigests")),
        created: vstr(&v, "Created"),
        size_bytes: vu64(&v, "Size"),
        architecture: vstr(&v, "Architecture"),
        os: vstr(&v, "Os"),
        author: vstr(&v, "Author"),
        env: string_array(config.get("Env")),
        cmd: value_to_command(config.get("Cmd")),
        entrypoint: value_to_command(config.get("Entrypoint")),
        working_dir: vstr(&config, "WorkingDir"),
        exposed_ports: exposure,
        labels: sorted_pairs(&labels),
        layers,
        raw,
    })
}

pub fn pull_image(profile: &Profile, reference: &str) -> Result<String, String> {
    let out = run_owned(profile, vec![s("pull"), arg(reference.trim())])?;
    Ok(summarize_lines(&out, 4))
}

pub fn remove_image(profile: &Profile, target: &str, force: bool) -> Result<String, String> {
    let mut args = vec![s("rmi")];
    if force {
        args.push(s("-f"));
    }
    args.push(arg(target));
    let out = run_owned(profile, args)?;
    Ok(if out.trim().is_empty() {
        t("镜像已删除").into()
    } else {
        summarize_lines(&out, 3)
    })
}

pub fn tag_image(profile: &Profile, source: &str, new_ref: &str) -> Result<String, String> {
    run_owned(profile, vec![s("tag"), arg(source), arg(new_ref.trim())])?;
    Ok(tf!("已标记为 {}", new_ref))
}

/// Build an image from a Dockerfile/Containerfile using the engine CLI.
pub fn build_image(
    profile: &Profile,
    context: &str,
    dockerfile: &str,
    tags: &[String],
    build_args: &[String],
    no_cache: bool,
    pull: bool,
    target: &str,
) -> Result<String, String> {
    let context = context.trim();
    if context.is_empty() {
        return Err(t("请填写构建上下文目录").into());
    }
    let tags: Vec<&str> = tags
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if tags.is_empty() {
        return Err(t("请至少填写一个镜像标签，例如 myapp:latest").into());
    }
    let mut args = vec![s("build")];
    for tag in &tags {
        args.push(s("-t"));
        args.push(arg(tag));
    }
    let dockerfile = dockerfile.trim();
    if !dockerfile.is_empty() {
        args.push(s("-f"));
        args.push(arg(dockerfile));
    }
    for pair in build_args
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        args.push(s("--build-arg"));
        args.push(arg(pair));
    }
    let target = target.trim();
    if !target.is_empty() {
        args.push(s("--target"));
        args.push(arg(target));
    }
    if no_cache {
        args.push(s("--no-cache"));
    }
    if pull {
        args.push(s("--pull"));
    }
    args.push(arg(context));
    let out = run_combined(profile, &args, None)?;
    let tail = output_tail(&out, 5);
    if tail.is_empty() {
        Ok(tf!("镜像构建完成：{}", tags.join(", ")))
    } else {
        Ok(tf!("镜像构建完成：{}\n{}", tags.join(", "), tail))
    }
}

pub fn push_image(profile: &Profile, reference: &str) -> Result<String, String> {
    let reference = reference.trim();
    if reference.is_empty() {
        return Err(t("请填写要推送的镜像引用").into());
    }
    let out = run_combined(profile, &[s("push"), arg(reference)], None)?;
    let tail = output_tail(&out, 3);
    if tail.is_empty() {
        Ok(tf!("镜像已推送 {}", reference))
    } else {
        Ok(tf!("镜像已推送 {}\n{}", reference, tail))
    }
}

pub fn save_image(profile: &Profile, references: &[String], path: &str) -> Result<String, String> {
    let path = path.trim();
    if path.is_empty() {
        return Err(t("请填写保存 tar 的宿主机路径").into());
    }
    let refs: Vec<&str> = references
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if refs.is_empty() {
        return Err(t("请至少填写一个镜像引用").into());
    }
    let mut args = vec![s("save"), s("-o"), arg(path)];
    if refs.len() > 1 && profile.kind == EngineKind::Podman {
        args.push(s("-m"));
    }
    for r in &refs {
        args.push(arg(r));
    }
    run_owned(profile, args)?;
    Ok(tf!("已导出 {} 个镜像到 {}", refs.len(), path))
}

pub fn load_image(profile: &Profile, path: &str) -> Result<String, String> {
    let path = path.trim();
    if path.is_empty() {
        return Err(t("请填写要加载的 tar 文件路径").into());
    }
    let out = run_combined(profile, &[s("load"), s("-i"), arg(path)], None)?;
    let tail = output_tail(&out, 3);
    if tail.is_empty() {
        Ok(tf!("已从 {} 加载镜像", path))
    } else {
        Ok(tail)
    }
}

/// Log in to a container registry. The password is passed via stdin, never argv.
pub fn registry_login(
    profile: &Profile,
    server: &str,
    username: &str,
    password: &str,
) -> Result<String, String> {
    let username = username.trim();
    if username.is_empty() {
        return Err(t("请填写仓库用户名").into());
    }
    if password.is_empty() {
        return Err(t("请填写仓库密码或访问令牌").into());
    }
    let mut args = vec![s("login"), s("-u"), arg(username), s("--password-stdin")];
    let server = server.trim();
    if !server.is_empty() {
        args.push(arg(server));
    }
    run_combined(profile, &args, Some(password))?;
    let label = if server.is_empty() {
        t("默认仓库").to_string()
    } else {
        server.to_string()
    };
    Ok(tf!("已登录仓库 {}", label))
}

pub fn registry_logout(profile: &Profile, server: &str) -> Result<String, String> {
    let server = server.trim();
    let mut args = vec![s("logout")];
    if !server.is_empty() {
        args.push(arg(server));
    }
    run_owned(profile, args)?;
    let label = if server.is_empty() {
        t("默认仓库").to_string()
    } else {
        server.to_string()
    };
    Ok(tf!("已退出仓库 {}", label))
}

/// Search a remote registry for images (`docker search` / `podman search`).
pub fn search_images(profile: &Profile, term: &str) -> Result<Vec<ImageSearchResult>, String> {
    let term = term.trim();
    if term.is_empty() {
        return Err(t("请输入要搜索的镜像关键词").into());
    }
    let args = match profile.kind {
        EngineKind::Docker => vec![
            s("search"),
            s("--limit"),
            s("25"),
            s("--format"),
            s("{{json .}}"),
            arg(term),
        ],
        EngineKind::Podman => vec![
            s("search"),
            s("--limit"),
            s("25"),
            s("--format"),
            s("json"),
            arg(term),
        ],
    };
    let out = run_owned(profile, args)?;
    let mut results = vec![];
    for v in parse_json_stream(&out) {
        let name = vstr_any(&v, &["Name", "name"]);
        if name.is_empty() {
            continue;
        }
        let official_raw = vstr_any(&v, &["IsOfficial", "Official", "official"]);
        let automated_raw = vstr_any(&v, &["IsAutomated", "Automated", "automated"]);
        results.push(ImageSearchResult {
            name,
            description: vstr_any(&v, &["Description", "description"]),
            stars: vstr_any(&v, &["StarCount", "Stars", "stars"]),
            official: matches!(official_raw.as_str(), "true" | "True" | "[OK]" | "1"),
            automated: matches!(automated_raw.as_str(), "true" | "True" | "[OK]" | "1"),
        });
    }
    Ok(results)
}

fn summarize_lines(text: &str, max: usize) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with("Digest:") && !l.starts_with("Status:"))
        .collect();
    if lines.is_empty() {
        return t("完成").into();
    }
    let take = lines.len().min(max);
    let mut out = lines[lines.len() - take..].join("\n");
    if lines.len() > take {
        out = format!("…\n{out}");
    }
    out
}

// ─────────────────────────────────────────────────────────────────────────────
// Volumes
// ─────────────────────────────────────────────────────────────────────────────

pub fn list_volumes(profile: &Profile) -> Result<Vec<Volume>, String> {
    let mut list = vec![];
    match profile.kind {
        EngineKind::Docker => {
            let out = run_owned(
                profile,
                vec![s("volume"), s("ls"), s("--format"), s("{{json .}}")],
            )?;
            let mut briefs: Vec<Volume> = vec![];
            for line in out.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                if let Ok(v) = serde_json::from_str::<Value>(line) {
                    briefs.push(Volume {
                        name: vstr(&v, "Name"),
                        driver: vstr(&v, "Driver"),
                        scope: vstr(&v, "Scope"),
                        mountpoint: vstr(&v, "Mountpoint"),
                        labels: parse_labels_string(&vstr(&v, "Labels")),
                        ..Default::default()
                    });
                }
            }
            // Enrich with `volume inspect` in batches of 80 names.
            let mut inspected: std::collections::HashMap<String, Value> =
                std::collections::HashMap::new();
            let names: Vec<String> = briefs
                .iter()
                .map(|v| v.name.clone())
                .filter(|n| !n.is_empty())
                .collect();
            for chunk in names.chunks(80) {
                let mut args = vec![s("volume"), s("inspect")];
                args.extend(chunk.iter().cloned());
                if let Ok(out) = run_owned(profile, args) {
                    for item in parse_json_stream(&out) {
                        inspected.insert(vstr(&item, "Name"), item);
                    }
                }
            }
            for mut vol in briefs {
                if let Some(info) = inspected.get(&vol.name) {
                    vol.labels = parse_labels_value(info.get("Labels"));
                    vol.options = parse_labels_value(info.get("Options"));
                    vol.mountpoint =
                        vstr(info, "Mountpoint").or_else_nonempty(|| vol.mountpoint.clone());
                    let created = vstr(info, "CreatedAt");
                    vol.created = parse_timestamp(&created)
                        .map(humanize_epoch)
                        .unwrap_or(created);
                    vol.raw = serde_json::to_string_pretty(info).unwrap_or_default();
                }
                list.push(vol);
            }
        }
        EngineKind::Podman => {
            let out = run_owned(
                profile,
                vec![s("volume"), s("ls"), s("--format"), s("json")],
            )?;
            for v in parse_json_stream(&out) {
                let created_raw = vstr_any(&v, &["CreatedAt", "Created"]);
                let created = parse_timestamp(&created_raw)
                    .map(humanize_epoch)
                    .unwrap_or(created_raw);
                list.push(Volume {
                    name: vstr(&v, "Name"),
                    driver: vstr(&v, "Driver"),
                    scope: vstr_any(&v, &["Scope"]),
                    mountpoint: vstr(&v, "Mountpoint"),
                    created,
                    labels: parse_labels_value(v.get("Labels")),
                    options: parse_labels_value(v.get("Options")),
                    raw: serde_json::to_string_pretty(&v).unwrap_or_default(),
                });
            }
        }
    }
    list.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(list)
}

pub fn create_volume(
    profile: &Profile,
    name: &str,
    driver: &str,
    labels: &str,
) -> Result<String, String> {
    let mut args = vec![s("volume"), s("create")];
    args.push(s("--driver"));
    args.push(arg(if driver.trim().is_empty() {
        "local"
    } else {
        driver.trim()
    }));
    for l in labels
        .split([',', '\n'])
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
    {
        args.push(s("--label"));
        args.push(arg(l));
    }
    args.push(arg(name.trim()));
    let out = run_owned(profile, args)?;
    Ok(tf!("已创建数据卷 {}", out.trim()))
}

fn split_host_archive(path: &str) -> Result<(String, String), String> {
    let path = path.trim();
    if path.is_empty() {
        return Err(t("请填写归档文件的宿主机绝对路径，例如 /home/user/volume.tar.gz").into());
    }
    let p = Path::new(path);
    if !p.is_absolute() {
        return Err(t("请填写宿主机绝对路径，例如 /home/user/volume.tar.gz").into());
    }
    let file = p
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| t("归档路径缺少文件名").to_string())?
        .to_string();
    let dir = p
        .parent()
        .map(|d| d.to_string_lossy().to_string())
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| "/".into());
    Ok((dir, file))
}

fn helper_image(image: &str) -> &str {
    let image = image.trim();
    if image.is_empty() {
        "alpine:latest"
    } else {
        image
    }
}

/// Back up a named volume into a host tar.gz archive using a disposable helper container.
pub fn backup_volume(
    profile: &Profile,
    volume: &str,
    archive_path: &str,
    helper: &str,
) -> Result<String, String> {
    let (dir, file) = split_host_archive(archive_path)?;
    let args = vec![
        s("run"),
        s("--rm"),
        s("-v"),
        s(format!("{}:/data:ro", volume.trim())),
        s("-v"),
        s(format!("{}:/backup", dir)),
        arg(helper_image(helper)),
        s("tar"),
        s("czf"),
        s(format!("/backup/{}", file)),
        s("-C"),
        s("/data"),
        s("."),
    ];
    let out = run_combined(profile, &args, None)?;
    let tail = output_tail(&out, 2);
    if tail.is_empty() {
        Ok(tf!("已备份数据卷 {} 到 {}", volume, archive_path.trim()))
    } else {
        Ok(tf!(
            "已备份数据卷 {} 到 {}\n{}",
            volume,
            archive_path.trim(),
            tail
        ))
    }
}

/// Restore a host tar.gz archive into a named volume, overwriting conflicting files.
pub fn restore_volume(
    profile: &Profile,
    volume: &str,
    archive_path: &str,
    helper: &str,
) -> Result<String, String> {
    let (dir, file) = split_host_archive(archive_path)?;
    let args = vec![
        s("run"),
        s("--rm"),
        s("-v"),
        s(format!("{}:/data", volume.trim())),
        s("-v"),
        s(format!("{}:/backup:ro", dir)),
        arg(helper_image(helper)),
        s("tar"),
        s("xzf"),
        s(format!("/backup/{}", file)),
        s("-C"),
        s("/data"),
    ];
    let out = run_combined(profile, &args, None)?;
    let tail = output_tail(&out, 2);
    if tail.is_empty() {
        Ok(tf!("已从 {} 恢复数据卷 {}", archive_path.trim(), volume))
    } else {
        Ok(tf!(
            "已从 {} 恢复数据卷 {}\n{}",
            archive_path.trim(),
            volume,
            tail
        ))
    }
}

pub fn remove_volume(profile: &Profile, name: &str, force: bool) -> Result<String, String> {
    let mut args = vec![s("volume"), s("rm")];
    if force {
        args.push(s("-f"));
    }
    args.push(arg(name));
    let out = run_owned(profile, args)?;
    Ok(if out.trim().is_empty() {
        t("数据卷已删除").into()
    } else {
        out.trim().to_string()
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// Networks
// ─────────────────────────────────────────────────────────────────────────────

pub fn list_networks(profile: &Profile) -> Result<Vec<Network>, String> {
    let mut list = vec![];
    match profile.kind {
        EngineKind::Docker => {
            let out = run_owned(
                profile,
                vec![s("network"), s("ls"), s("--format"), s("{{json .}}")],
            )?;
            let mut briefs: Vec<Network> = vec![];
            for line in out.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                if let Ok(v) = serde_json::from_str::<Value>(line) {
                    briefs.push(Network {
                        id: vstr(&v, "ID"),
                        name: vstr(&v, "Name"),
                        driver: vstr(&v, "Driver"),
                        scope: vstr(&v, "Scope"),
                        internal: vstr(&v, "Internal") == "true",
                        ipv6: vstr(&v, "IPv6") == "true",
                        labels: parse_labels_string(&vstr(&v, "Labels")),
                        ..Default::default()
                    });
                }
            }
            let names: Vec<String> = briefs
                .iter()
                .map(|n| n.name.clone())
                .filter(|n| !n.is_empty())
                .collect();
            let mut inspected: std::collections::HashMap<String, Value> =
                std::collections::HashMap::new();
            for chunk in names.chunks(80) {
                let mut args = vec![s("network"), s("inspect")];
                args.extend(chunk.iter().cloned());
                if let Ok(out) = run_owned(profile, args) {
                    for item in parse_json_stream(&out) {
                        inspected.insert(vstr(&item, "Name"), item);
                    }
                }
            }
            for mut net in briefs {
                if let Some(info) = inspected.get(&net.name) {
                    net.id = vstr_any(info, &["Id", "ID"]).or_else_nonempty(|| net.id.clone());
                    net.driver = vstr(info, "Driver").or_else_nonempty(|| net.driver.clone());
                    net.scope = vstr(info, "Scope").or_else_nonempty(|| net.scope.clone());
                    net.internal = vbool(info, "Internal");
                    net.ipv6 = vbool(info, "EnableIPv6");
                    let created = vstr(info, "Created");
                    net.created = parse_timestamp(&created)
                        .map(humanize_epoch)
                        .unwrap_or(created);
                    net.labels = parse_labels_value(info.get("Labels"));
                    if let Some(cfg) = info
                        .get("IPAM")
                        .and_then(|i| i.get("Config"))
                        .and_then(|c| c.as_array())
                    {
                        for c in cfg {
                            let subnet = vstr(c, "Subnet");
                            if !subnet.is_empty() && !net.subnet.contains(&subnet) {
                                if !net.subnet.is_empty() {
                                    net.subnet.push_str(", ");
                                }
                                net.subnet.push_str(&subnet);
                            }
                            let gw = vstr(c, "Gateway");
                            if !gw.is_empty() && net.gateway.is_empty() {
                                net.gateway = gw;
                            }
                        }
                    }
                    if let Some(containers) = info.get("Containers").and_then(|c| c.as_object()) {
                        for c in containers.values() {
                            let name = vstr(c, "Name");
                            if !name.is_empty() {
                                net.containers.push(name);
                            }
                        }
                    }
                    net.containers.sort();
                    net.raw = serde_json::to_string_pretty(info).unwrap_or_default();
                }
                list.push(net);
            }
        }
        EngineKind::Podman => {
            let out = run_owned(
                profile,
                vec![s("network"), s("ls"), s("--format"), s("json")],
            )?;
            for v in parse_json_stream(&out) {
                let created_raw = vstr(&v, "created");
                let created = parse_timestamp(&created_raw)
                    .map(humanize_epoch)
                    .unwrap_or(created_raw);
                let mut subnets = vec![];
                let mut gateways = vec![];
                if let Some(arr) = v.get("subnets").and_then(|x| x.as_array()) {
                    for sn in arr {
                        let subnet = vstr(sn, "subnet");
                        if !subnet.is_empty() {
                            subnets.push(subnet);
                        }
                        let gw = vstr(sn, "gateway");
                        if !gw.is_empty() {
                            gateways.push(gw);
                        }
                    }
                }
                let mut containers = vec![];
                if let Some(arr) = v.get("containers").and_then(|x| x.as_array()) {
                    for c in arr {
                        let name = vstr_any(c, &["name", "Name"]);
                        if !name.is_empty() {
                            containers.push(name);
                        }
                    }
                }
                list.push(Network {
                    id: vstr_any(&v, &["id", "Id"]),
                    name: vstr_any(&v, &["name", "Name"]),
                    driver: vstr(&v, "driver"),
                    scope: "local".into(),
                    subnet: subnets.join(", "),
                    gateway: gateways.join(", "),
                    internal: vbool(&v, "internal"),
                    ipv6: vbool(&v, "ipv6_enabled"),
                    created,
                    labels: parse_labels_value(v.get("labels")),
                    containers,
                    raw: serde_json::to_string_pretty(&v).unwrap_or_default(),
                });
            }
        }
    }
    list.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(list)
}

pub fn create_network(
    profile: &Profile,
    name: &str,
    driver: &str,
    subnet: &str,
    gateway: &str,
    internal: bool,
) -> Result<String, String> {
    let mut args = vec![s("network"), s("create")];
    let driver = if driver.trim().is_empty() {
        "bridge"
    } else {
        driver.trim()
    };
    args.push(s("--driver"));
    args.push(arg(driver));
    if !subnet.trim().is_empty() {
        args.push(s("--subnet"));
        args.push(arg(subnet.trim()));
    }
    if !gateway.trim().is_empty() {
        args.push(s("--gateway"));
        args.push(arg(gateway.trim()));
    }
    if internal {
        args.push(s("--internal"));
    }
    args.push(arg(name.trim()));
    let out = run_owned(profile, args)?;
    Ok(tf!("已创建网络 {}", out.trim()))
}

/// Attach a running container to a network, optionally with a network alias.
pub fn network_connect(
    profile: &Profile,
    network: &str,
    container: &str,
    alias: &str,
) -> Result<String, String> {
    let mut args = vec![s("network"), s("connect")];
    let alias = alias.trim();
    if !alias.is_empty() {
        args.push(s("--alias"));
        args.push(arg(alias));
    }
    args.push(arg(network.trim()));
    args.push(arg(container.trim()));
    run_owned(profile, args)?;
    Ok(tf!("已将容器 {} 连接到网络 {}", container, network))
}

pub fn network_disconnect(
    profile: &Profile,
    network: &str,
    container: &str,
) -> Result<String, String> {
    run_owned(
        profile,
        vec![
            s("network"),
            s("disconnect"),
            arg(network.trim()),
            arg(container.trim()),
        ],
    )?;
    Ok(tf!("已从网络 {} 断开容器 {}", network, container))
}

pub fn remove_network(profile: &Profile, name: &str) -> Result<String, String> {
    let out = run_owned(profile, vec![s("network"), s("rm"), arg(name)])?;
    Ok(if out.trim().is_empty() {
        t("网络已删除").into()
    } else {
        out.trim().to_string()
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// Pods (Podman only)
// ─────────────────────────────────────────────────────────────────────────────

pub fn list_pods(profile: &Profile) -> Result<Vec<Pod>, String> {
    if !profile.kind.supports_pods() {
        return Ok(vec![]);
    }
    let out = run_owned(profile, vec![s("pod"), s("ls"), s("--format"), s("json")])?;
    let mut list = vec![];
    for v in parse_json_stream(&out) {
        let mut containers = vec![];
        if let Some(arr) = v.get("Containers").and_then(|x| x.as_array()) {
            for c in arr {
                containers.push(PodContainer {
                    id: vstr_any(c, &["Id", "ID"]),
                    name: vstr(c, "Names").or_else_nonempty(|| vstr(c, "Name")),
                    status: vstr(c, "Status"),
                });
            }
        }
        let networks = match v.get("Networks") {
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(|x| match x {
                    Value::String(s) => Some(s.clone()),
                    Value::Object(o) => o
                        .get("name")
                        .and_then(|n| n.as_str())
                        .map(|s| s.to_string()),
                    _ => None,
                })
                .collect(),
            _ => vec![],
        };
        let created_raw = vstr(&v, "Created");
        let created = parse_timestamp(&created_raw)
            .map(humanize_epoch)
            .unwrap_or(created_raw);
        list.push(Pod {
            id: vstr_any(&v, &["Id", "ID"]),
            name: vstr(&v, "Name"),
            status: vstr(&v, "Status").to_ascii_lowercase(),
            created,
            infra_id: vstr(&v, "InfraId"),
            containers,
            networks,
            labels: parse_labels_value(v.get("Labels")),
            raw: serde_json::to_string_pretty(&v).unwrap_or_default(),
        });
    }
    list.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(list)
}

pub fn create_pod(
    profile: &Profile,
    name: &str,
    ports: &[String],
    share: &str,
) -> Result<String, String> {
    if !profile.kind.supports_pods() {
        return Err(t("Docker 引擎不支持 Pod，Pod 功能仅适用于 Podman。").into());
    }
    let mut args = vec![s("pod"), s("create"), s("--name"), arg(name.trim())];
    if !share.trim().is_empty() {
        args.push(s("--share"));
        args.push(arg(share.trim()));
    }
    for p in ports.iter().map(|p| p.trim()).filter(|p| !p.is_empty()) {
        args.push(s("--publish"));
        args.push(arg(p));
    }
    let out = run_owned(profile, args)?;
    Ok(tf!("已创建 Pod {}", out.trim()))
}

pub fn pod_action(profile: &Profile, id: &str, verb: &str) -> Result<String, String> {
    if !profile.kind.supports_pods() {
        return Err(t("Docker 引擎不支持 Pod。").into());
    }
    run_owned(profile, vec![s("pod"), arg(verb), arg(id)])?;
    Ok(tf!("Pod 已{}", verb_done_label(verb)))
}

pub fn remove_pod(profile: &Profile, id: &str, force: bool) -> Result<String, String> {
    if !profile.kind.supports_pods() {
        return Err(t("Docker 引擎不支持 Pod。").into());
    }
    let mut args = vec![s("pod"), s("rm")];
    if force {
        args.push(s("-f"));
    }
    args.push(arg(id));
    run_owned(profile, args)?;
    Ok(t("Pod 已删除").into())
}

// ─────────────────────────────────────────────────────────────────────────────
// Container actions
// ─────────────────────────────────────────────────────────────────────────────

pub fn container_action(profile: &Profile, id: &str, verb: &str) -> Result<String, String> {
    if !matches!(
        verb,
        "start" | "stop" | "restart" | "pause" | "unpause" | "kill"
    ) {
        return Err(tf!("不支持的容器操作：{}", verb));
    }
    run_owned(profile, vec![arg(verb), arg(id)])?;
    Ok(tf!("容器已{}", verb_done_label(verb)))
}

pub fn remove_container(profile: &Profile, id: &str, force: bool) -> Result<String, String> {
    let mut args = vec![s("rm")];
    if force {
        args.push(s("-f"));
    }
    args.push(arg(id));
    run_owned(profile, args)?;
    Ok(t("容器已删除").into())
}

/// Update resource limits or restart policy on an existing container.
pub fn update_container(
    profile: &Profile,
    id: &str,
    memory: &str,
    cpus: &str,
    restart: &str,
) -> Result<String, String> {
    let memory = memory.trim();
    let cpus = cpus.trim();
    let restart = restart.trim();
    if memory.is_empty() && cpus.is_empty() && restart.is_empty() {
        return Err(t("请至少填写一项要更新的资源或重启策略").into());
    }
    let mut args = vec![s("update")];
    if !memory.is_empty() {
        args.push(s("--memory"));
        args.push(arg(memory));
    }
    if !cpus.is_empty() {
        args.push(s("--cpus"));
        args.push(arg(cpus));
    }
    if !restart.is_empty() {
        args.push(s("--restart"));
        args.push(arg(restart));
    }
    args.push(arg(id));
    let out = run_owned(profile, args)?;
    let summary = first_line(&out);
    if summary.is_empty() {
        Ok(tf!("已更新容器 {}", id))
    } else {
        Ok(summary)
    }
}

pub fn rename_container(profile: &Profile, id: &str, new_name: &str) -> Result<String, String> {
    run_owned(profile, vec![s("rename"), arg(id), arg(new_name.trim())])?;
    Ok(tf!("容器已重命名为 {}", new_name))
}

/// Commit a container's current filesystem as a new image.
pub fn commit_container(
    profile: &Profile,
    id: &str,
    reference: &str,
    message: &str,
    pause: bool,
) -> Result<String, String> {
    let reference = reference.trim();
    if reference.is_empty() {
        return Err(t("请填写新镜像名称，例如 myapp:snapshot").into());
    }
    let mut args = vec![s("commit")];
    if !pause {
        args.push(s("--pause=false"));
    }
    let message = message.trim();
    if !message.is_empty() {
        args.push(s("-m"));
        args.push(arg(message));
    }
    args.push(arg(id));
    args.push(arg(reference));
    let out = run_owned(profile, args)?;
    let created = out.trim();
    if created.is_empty() {
        Ok(tf!("已提交容器为新镜像 {}", reference))
    } else {
        Ok(tf!("已提交镜像 {} · {}", reference, short_id(created)))
    }
}

/// Export a container's filesystem as a tar archive on the host.
pub fn export_container(profile: &Profile, id: &str, path: &str) -> Result<String, String> {
    let path = path.trim();
    if path.is_empty() {
        return Err(t("请填写导出的宿主机文件路径").into());
    }
    run_owned(profile, vec![s("export"), s("-o"), arg(path), arg(id)])?;
    Ok(tf!("容器文件系统已导出到 {}", path))
}

/// Run an action over many containers, collecting per-item failures.
pub fn bulk_container_action(
    profile: &Profile,
    ids: &[String],
    verb: &str,
    force: bool,
) -> Result<String, String> {
    let mut ok = 0;
    let mut errors = vec![];
    for id in ids {
        let res = if verb == "remove" {
            remove_container(profile, id, force)
        } else {
            container_action(profile, id, verb)
        };
        match res {
            Ok(_) => ok += 1,
            Err(e) => errors.push(format!("{}: {}", short_id(id), first_line(&e))),
        }
    }
    if errors.is_empty() {
        Ok(tf!("已对 {} 个容器执行「{}」", ok, verb_label(verb)))
    } else if ok == 0 {
        Err(tf!("全部失败：{}", errors.join(t("；"))))
    } else {
        Err(tf!(
            "成功 {} 个，失败 {} 个：{}",
            ok,
            errors.len(),
            errors.join(t("；"))
        ))
    }
}

pub fn verb_label(verb: &str) -> &'static str {
    match verb {
        "start" => t("启动"),
        "stop" => t("停止"),
        "restart" => t("重启"),
        "pause" => t("暂停"),
        "unpause" => t("恢复"),
        "kill" => t("强制终止"),
        "remove" | "rm" => t("删除"),
        _ => t("操作"),
    }
}

/// Past-tense label used in completion messages such as "Container Started".
pub fn verb_done_label(verb: &str) -> &'static str {
    match verb {
        "start" => t("已启动"),
        "stop" => t("已停止"),
        "restart" => t("已重启"),
        "pause" => t("已暂停"),
        "unpause" => t("已恢复"),
        "kill" => t("已强制终止"),
        "remove" | "rm" => t("已删除"),
        _ => t("已操作"),
    }
}

pub fn first_line(s: &str) -> String {
    s.lines()
        .map(|l| l.trim())
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .to_string()
}

pub fn run_container(profile: &Profile, spec: &RunSpec) -> Result<String, String> {
    if spec.image.trim().is_empty() {
        return Err(t("请填写镜像名称，例如 nginx:alpine").into());
    }
    let out = run_owned(profile, spec.args())?;
    Ok(out.trim().to_string())
}

// ─────────────────────────────────────────────────────────────────────────────
// Logs / exec / top
// ─────────────────────────────────────────────────────────────────────────────

pub fn container_logs(profile: &Profile, id: &str, tail: u32) -> Result<String, String> {
    let out = run_owned(
        profile,
        vec![s("logs"), s("--tail"), tail.to_string(), arg(id)],
    )?;
    Ok(strip_ansi(&out))
}

pub fn container_top(profile: &Profile, id: &str) -> Result<String, String> {
    let out = run_owned(profile, vec![s("top"), arg(id)])?;
    Ok(strip_ansi(&out))
}

/// List a container directory using a non-interactive `ls -la` inside the container.
pub fn list_container_files(profile: &Profile, id: &str, path: &str) -> Result<String, String> {
    let path = path.trim();
    let path = if path.is_empty() { "/" } else { path };
    let out = run_owned(
        profile,
        vec![
            s("exec"),
            arg(id),
            s("sh"),
            s("-c"),
            s("ls -la \"$1\""),
            s("_"),
            arg(path),
        ],
    )?;
    Ok(strip_ansi(&out))
}

/// Copy a file or directory from a container to the host (`docker cp`).
pub fn copy_from_container(
    profile: &Profile,
    id: &str,
    container_path: &str,
    host_path: &str,
) -> Result<String, String> {
    let container_path = container_path.trim();
    let host_path = host_path.trim();
    if container_path.is_empty() {
        return Err(t("请填写容器内路径").into());
    }
    if host_path.is_empty() {
        return Err(t("请填写宿主机目标路径").into());
    }
    run_owned(
        profile,
        vec![
            s("cp"),
            s(format!("{}:{}", id, container_path)),
            arg(host_path),
        ],
    )?;
    Ok(tf!("已下载 {} 到 {}", container_path, host_path))
}

/// Copy a host file or directory into a container (`docker cp`).
pub fn copy_to_container(
    profile: &Profile,
    id: &str,
    host_path: &str,
    container_path: &str,
) -> Result<String, String> {
    let container_path = container_path.trim();
    let host_path = host_path.trim();
    if container_path.is_empty() {
        return Err(t("请填写容器内路径").into());
    }
    if host_path.is_empty() {
        return Err(t("请填写宿主机源路径").into());
    }
    run_owned(
        profile,
        vec![
            s("cp"),
            arg(host_path),
            s(format!("{}:{}", id, container_path)),
        ],
    )?;
    Ok(tf!("已上传 {} 到 {}", host_path, container_path))
}

pub fn exec_in_container(profile: &Profile, id: &str, command: &str) -> Result<String, String> {
    let command = command.trim();
    if command.is_empty() {
        return Err(t("请输入要执行的命令").into());
    }
    let out = run_owned(
        profile,
        vec![s("exec"), arg(id), s("/bin/sh"), s("-c"), arg(command)],
    )?;
    Ok(strip_ansi(&out))
}

// ─────────────────────────────────────────────────────────────────────────────
// Compose stacks
// ─────────────────────────────────────────────────────────────────────────────

fn compose_args(project: &str, file: &str, tail: &[&str]) -> Vec<String> {
    let mut args = vec![s("compose")];
    let project = project.trim();
    if !project.is_empty() {
        args.push(s("-p"));
        args.push(arg(project));
    }
    let file = file.trim();
    if !file.is_empty() {
        args.push(s("-f"));
        args.push(arg(file));
    }
    args.extend(tail.iter().map(|a| s(*a)));
    args
}

/// Create or update a Compose stack from a YAML file.
pub fn compose_up(profile: &Profile, project: &str, file: &str) -> Result<String, String> {
    let args = compose_args(project, file, &["up", "-d", "--remove-orphans"]);
    let out = run_combined(profile, &args, None)?;
    let tail = output_tail(&out, 5);
    if tail.is_empty() {
        Ok(tf!("应用栈 {} 已部署", project))
    } else {
        Ok(tf!("应用栈 {} 已部署\n{}", project, tail))
    }
}

/// Read recent logs for a Compose stack, falling back to per-container logs when
/// no Compose file is available.
pub fn stack_logs(
    profile: &Profile,
    project: &str,
    file: Option<&str>,
    containers: &[(String, String)],
) -> Result<String, String> {
    if let Some(file) = file.filter(|f| !f.trim().is_empty()) {
        let args = compose_args(project, file, &["logs", "--no-color", "--tail", "300"]);
        let out = run_combined(profile, &args, None)?;
        return Ok(strip_ansi(&out));
    }
    if containers.is_empty() {
        return Err(t("该应用栈没有可读取日志的容器").into());
    }
    let mut out = vec![];
    let mut errors = vec![];
    for (id, name) in containers {
        match container_logs(profile, id, 120) {
            Ok(logs) => {
                let label = if name.is_empty() {
                    short_id(id)
                } else {
                    name.clone()
                };
                out.push(format!("==> {} <==\n{}", label, logs.trim_end()));
            }
            Err(e) => errors.push(format!("{}: {}", name, first_line(&e))),
        }
    }
    if out.is_empty() {
        Err(tf!("读取应用栈日志失败：{}", errors.join(t("；"))))
    } else if errors.is_empty() {
        Ok(out.join("\n\n"))
    } else {
        out.push(format!(
            "{}: {}",
            t("部分容器读取失败"),
            errors.join(t("；"))
        ));
        Ok(out.join("\n\n"))
    }
}

/// Stop and remove all containers and networks belonging to a Compose stack.
pub fn compose_down(profile: &Profile, project: &str, file: &str) -> Result<String, String> {
    let args = compose_args(project, file, &["down", "--remove-orphans"]);
    let out = run_combined(profile, &args, None)?;
    let tail = output_tail(&out, 4);
    if tail.is_empty() {
        Ok(tf!("应用栈 {} 已停止并移除", project))
    } else {
        Ok(tf!("应用栈 {} 已停止并移除\n{}", project, tail))
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Prune
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PruneKind {
    Containers,
    ImagesDangling,
    ImagesUnused,
    Volumes,
    Networks,
    BuildCache,
}

impl PruneKind {
    pub fn args(self) -> Vec<String> {
        match self {
            PruneKind::Containers => vec![s("container"), s("prune"), s("-f")],
            PruneKind::ImagesDangling => vec![s("image"), s("prune"), s("-f")],
            PruneKind::ImagesUnused => vec![s("image"), s("prune"), s("-a"), s("-f")],
            PruneKind::Volumes => vec![s("volume"), s("prune"), s("-f")],
            PruneKind::Networks => vec![s("network"), s("prune"), s("-f")],
            PruneKind::BuildCache => vec![s("builder"), s("prune"), s("-f")],
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PruneKind::Containers => t("已停止容器"),
            PruneKind::ImagesDangling => t("悬空镜像"),
            PruneKind::ImagesUnused => t("未使用镜像"),
            PruneKind::Volumes => t("未使用数据卷"),
            PruneKind::Networks => t("未使用网络"),
            PruneKind::BuildCache => t("构建缓存"),
        }
    }
}

pub fn prune(profile: &Profile, kind: PruneKind) -> Result<String, String> {
    let out = run_owned(profile, kind.args())?;
    let reclaimed: Vec<&str> = out
        .lines()
        .map(|l| l.trim())
        .filter(|l| {
            l.starts_with("Total reclaimed space")
                || l.starts_with("Deleted")
                || l.starts_with(" reclaimed")
        })
        .collect();
    if reclaimed.is_empty() {
        Ok(if out.trim().is_empty() {
            t("清理完成").into()
        } else {
            summarize_lines(&out, 3)
        })
    } else {
        Ok(summarize_lines(&out, 4))
    }
}

pub fn prune_many(profile: &Profile, kinds: &[PruneKind]) -> Result<String, String> {
    let mut summary = vec![];
    let mut errors = vec![];
    for kind in kinds {
        match prune(profile, *kind) {
            Ok(msg) => summary.push(tf!("{}：{}", kind.label(), first_line(&msg))),
            Err(e) => errors.push(tf!("{}：{}", kind.label(), first_line(&e))),
        }
    }
    if errors.is_empty() {
        Ok(summary.join("\n"))
    } else if summary.is_empty() {
        Err(errors.join("\n"))
    } else {
        Err(tf!(
            "{}\n失败：{}",
            summary.join("\n"),
            errors.join(t("；"))
        ))
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Snapshot
// ─────────────────────────────────────────────────────────────────────────────

pub fn fetch_snapshot(profile: &Profile) -> Snapshot {
    let mut snap = Snapshot::default();
    snap.info = engine_info(profile);
    if !snap.info.connected {
        snap.errors.push(
            snap.info
                .error
                .clone()
                .unwrap_or_else(|| t("引擎未连接").into()),
        );
        return snap;
    }

    match list_containers(profile) {
        Ok(c) => snap.containers = c,
        Err(e) => snap.errors.push(tf!("容器：{}", first_line(&e))),
    }
    match list_images(profile) {
        Ok(i) => snap.images = i,
        Err(e) => snap.errors.push(tf!("镜像：{}", first_line(&e))),
    }
    match list_volumes(profile) {
        Ok(v) => snap.volumes = v,
        Err(e) => snap.errors.push(tf!("数据卷：{}", first_line(&e))),
    }
    match list_networks(profile) {
        Ok(n) => snap.networks = n,
        Err(e) => snap.errors.push(tf!("网络：{}", first_line(&e))),
    }
    if profile.kind.supports_pods() {
        match list_pods(profile) {
            Ok(p) => snap.pods = p,
            Err(e) => snap.errors.push(tf!("Pod：{}", first_line(&e))),
        }
    }
    if snap.containers.iter().any(|c| c.is_running()) {
        match list_stats(profile) {
            Ok(st) => snap.stats = st,
            Err(e) => snap.errors.push(tf!("资源统计：{}", first_line(&e))),
        }
    }
    match disk_usage(profile) {
        Ok(d) => snap.disk = d,
        Err(e) => snap.errors.push(tf!("磁盘占用：{}", first_line(&e))),
    }
    snap
}

// ─────────────────────────────────────────────────────────────────────────────
// Events parsing
// ─────────────────────────────────────────────────────────────────────────────

pub fn events_args(profile: &Profile, since: i64) -> Vec<String> {
    match profile.kind {
        EngineKind::Docker => vec![
            s("events"),
            s("--format"),
            s("{{json .}}"),
            s("--since"),
            since.to_string(),
        ],
        EngineKind::Podman => vec![
            s("events"),
            s("--stream"),
            s("--format"),
            s("json"),
            s("--since"),
            since.to_string(),
        ],
    }
}

pub fn parse_event_line(kind: EngineKind, line: &str) -> Option<EventItem> {
    let v: Value = serde_json::from_str(line.trim()).ok()?;
    let mut ev = EventItem::default();
    ev.time = v.get("time").and_then(parse_epoch_value).unwrap_or(0);
    ev.nanos = v.get("timeNano").and_then(parse_epoch_value).unwrap_or(0);
    ev.type_ = vstr_any(&v, &["Type", "type"]);
    match kind {
        EngineKind::Docker => {
            ev.action = vstr(&v, "Action");
            let actor = v.get("Actor").cloned().unwrap_or(Value::Null);
            ev.actor_id = vstr(&actor, "ID");
            let attrs = actor.get("Attributes").cloned().unwrap_or(Value::Null);
            ev.name = vstr(&attrs, "name");
            ev.image = vstr(&attrs, "image");
            if let Some(obj) = attrs.as_object() {
                for (k, val) in obj {
                    let sval = match val {
                        Value::String(x) => x.clone(),
                        other => other.to_string(),
                    };
                    ev.attributes.push((k.clone(), sval));
                }
            }
        }
        EngineKind::Podman => {
            ev.action = vstr_any(&v, &["Status", "Action"]);
            ev.actor_id = vstr_any(&v, &["ID", "Id"]);
            ev.name = vstr(&v, "Name");
            ev.image = vstr(&v, "Image");
            let attrs = v.get("Attributes").cloned().unwrap_or(Value::Null);
            if let Some(obj) = attrs.as_object() {
                for (k, val) in obj {
                    let sval = match val {
                        Value::String(x) => x.clone(),
                        other => other.to_string(),
                    };
                    ev.attributes.push((k.clone(), sval));
                }
            }
        }
    }
    // Older Docker events may omit attributes.name; fall back to actor ID.
    if ev.name.is_empty() && ev.type_ == "container" {
        ev.name = short_id(&ev.actor_id);
    }
    Some(ev)
}

/// Fetch historical events from the last `minutes` minutes (non-streaming).
pub fn recent_events(profile: &Profile, minutes: i64) -> Result<Vec<EventItem>, String> {
    let now = chrono::Utc::now().timestamp();
    let start = now - minutes.max(1) * 60;
    let args = match profile.kind {
        EngineKind::Docker => vec![
            s("events"),
            s("--since"),
            start.to_string(),
            s("--until"),
            now.to_string(),
            s("--format"),
            s("{{json .}}"),
        ],
        EngineKind::Podman => vec![
            s("events"),
            s("--stream=false"),
            s("--since"),
            start.to_string(),
            s("--until"),
            now.to_string(),
            s("--format"),
            s("json"),
        ],
    };
    let out = run_owned(profile, args)?;
    let mut events = vec![];
    for line in out.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(ev) = parse_event_line(profile.kind, line) {
            events.push(ev);
        }
    }
    events.sort_by(|a, b| b.time.cmp(&a.time).then_with(|| b.nanos.cmp(&a.nanos)));
    Ok(events)
}

/// Parse `podman/docker logs -f` output lines. ANSI escapes are stripped.
pub fn clean_log_line(line: &str) -> String {
    strip_ansi(line).trim_end_matches('\r').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docker_ports_parse() {
        let ports = parse_docker_ports(
            "0.0.0.0:18082->80/udp, [::]:18082->80/udp, 127.0.0.1:18081->8080/tcp",
        );
        assert_eq!(ports.len(), 3);
        assert_eq!(ports[2].host_ip, "127.0.0.1");
        assert_eq!(ports[2].host_port, 18081);
        assert_eq!(ports[2].container_port, 8080);
        let bare = parse_docker_ports("80/tcp, 443/tcp");
        assert_eq!(bare.len(), 2);
        assert_eq!(bare[0].host_port, 0);
    }

    #[test]
    fn baseline_ports_merge() {
        let published = Port {
            host_ip: "127.0.0.1".into(),
            host_port: 18091,
            container_port: 80,
            protocol: "tcp".into(),
        };
        // Podman-style exposed-only entry is upgraded by the list snapshot.
        let exposed = Port {
            host_ip: String::new(),
            host_port: 0,
            container_port: 80,
            protocol: "tcp".into(),
        };
        let merged = merge_baseline_ports(vec![exposed.clone()], &[published.clone()]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].host_port, 18091);
        assert_eq!(merged[0].host_ip, "127.0.0.1");
        // No duplicate when inspect already has the published mapping.
        let merged = merge_baseline_ports(vec![published.clone()], &[published.clone()]);
        assert_eq!(merged.len(), 1);
        // Exposed-only baseline does not add noise when a published mapping exists.
        let merged = merge_baseline_ports(vec![published], &[exposed]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].host_port, 18091);
    }

    #[test]
    fn docker_container_parse() {
        let line = r#"{"Command":"\"/bin/sh\"","CreatedAt":"2026-12-12 17:07:54 +0800 CST","HealthStatus":"none","ID":"e35ca6af49e95d15fa8ef8cbcc499f45851346d03df35dc01b622a2daf3406a8","Image":"debian13-ssh:latest","Labels":"com.docker.compose.project=demo,com.docker.compose.service=ssh","Mounts":"","Names":"debian13-ssh","Networks":"bridge","Ports":"127.0.0.1:2222->22/tcp","RunningFor":"2 weeks ago","Size":"1.17GB (virtual 1.41GB)","State":"exited","Status":"Exited (0) 13 days ago"}"#;
        let v: Value = serde_json::from_str(line).unwrap();
        let c = parse_docker_container(&v);
        assert_eq!(c.name, "debian13-ssh");
        assert_eq!(c.state, "exited");
        assert_eq!(c.project(), Some("demo"));
        assert_eq!(c.service(), Some("ssh"));
        assert_eq!(c.ports[0].host_port, 2222);
        assert!(c.created_ts.is_some());
    }

    #[test]
    fn podman_stats_parse_shape() {
        let raw = r#"[
          {"id":"abc123","name":"web","cpu_percent":"0.66%","mem_usage":"1.147MB / 29.11GB","mem_percent":"0.00%","net_io":"490B / 866B","block_io":"0B / 0B","pids":"1"}
        ]"#;
        let vals = parse_json_stream(raw);
        assert_eq!(vals.len(), 1);
        assert_eq!(vstr(&vals[0], "cpu_percent"), "0.66%");
    }

    #[test]
    fn events_parse_both_engines() {
        let docker = r#"{"Type":"container","Action":"start","Actor":{"ID":"439035a5d619","Attributes":{"image":"ubuntu:24.04","name":"whaler-probe"}},"scope":"local","time":1798361430,"timeNano":1798361430693}"#;
        let ev = parse_event_line(EngineKind::Docker, docker).unwrap();
        assert_eq!(ev.action, "start");
        assert_eq!(ev.name, "whaler-probe");
        assert_eq!(ev.actor_id, "439035a5d619");
        let podman = r#"{"ID":"a4c5d9df","Image":"docker.io/library/ubuntu:latest","Name":"probe","Status":"start","time":1798361427,"timeNano":1798361427007,"Type":"container","Attributes":{}}"#;
        let ev = parse_event_line(EngineKind::Podman, podman).unwrap();
        assert_eq!(ev.action, "start");
        assert_eq!(ev.name, "probe");
        assert_eq!(ev.time, 1798361427);
    }

    #[test]
    fn ansi_strip_works() {
        assert_eq!(strip_ansi("\u{1b}[31mred\u{1b}[0m text"), "red text");
    }
}

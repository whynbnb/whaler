use super::models::Image;
use crate::i18n::t;
use crate::tf;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const ACCEPT_MANIFEST: &str = "application/vnd.oci.image.index.v1+json, application/vnd.docker.distribution.manifest.list.v2+json, application/vnd.oci.image.manifest.v1+json, application/vnd.docker.distribution.manifest.v2+json, */*;q=0.5";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageRef {
    pub registry: String,
    pub repository: String,
    pub tag: String,
}

impl ImageRef {
    pub fn display(&self) -> String {
        format!("{}/{}:{}", self.registry, self.repository, self.tag)
    }

    fn api_host(&self) -> String {
        match self.registry.as_str() {
            "docker.io" | "index.docker.io" | "registry-1.docker.io" => {
                "registry-1.docker.io".to_string()
            }
            other => other.to_string(),
        }
    }

    fn scheme(&self) -> &'static str {
        let h = self.api_host();
        if h.starts_with("localhost") || h.starts_with("127.0.0.1") || h.starts_with("[::1]") {
            "http"
        } else {
            "https"
        }
    }
}

/// Normalize an image's repository and tag into a registry reference.
/// Handles Docker (`nginx`, `myuser/app`) and Podman (`docker.io/library/nginx`) styles.
pub fn parse_image_ref(repo: &str, tag: &str) -> Option<ImageRef> {
    let mut repo = repo.trim();
    if repo.is_empty() || repo == "<none>" {
        return None;
    }
    if let Some((before, _)) = repo.split_once('@') {
        repo = before;
    }
    // Strip a tag embedded in the repository if the dedicated tag is missing.
    let mut tag = tag.trim();
    if tag.is_empty() || tag == "<none>" {
        let last = repo.rsplit('/').next().unwrap_or(repo);
        if let Some((_, t)) = last.rsplit_once(':') {
            tag = t;
        }
    }
    if tag.is_empty() || tag == "<none>" {
        tag = "latest";
    }
    let mut parts: Vec<&str> = repo.split('/').filter(|p| !p.is_empty()).collect();
    if parts.is_empty() {
        return None;
    }
    // Remove any embedded :tag from the last segment.
    if let Some(last) = parts.last_mut() {
        if let Some((name, _)) = last.rsplit_once(':') {
            *last = name;
        }
    }
    if parts.is_empty() {
        return None;
    }
    let first = parts[0];
    let (registry, rest): (String, Vec<&str>) = if parts.len() > 1
        && (first.contains('.') || first.contains(':') || first == "localhost")
    {
        let norm = match first {
            "index.docker.io" | "registry-1.docker.io" => "docker.io",
            other => other,
        };
        (norm.to_string(), parts[1..].to_vec())
    } else {
        ("docker.io".to_string(), parts.clone())
    };
    let mut repository = rest.join("/");
    if registry == "docker.io" && !repository.contains('/') {
        repository = format!("library/{repository}");
    }
    if repository.is_empty() {
        return None;
    }
    Some(ImageRef {
        registry,
        repository,
        tag: tag.to_string(),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateStatus {
    UpToDate,
    UpdateAvailable,
    LocalOnly,
    Error,
}

impl UpdateStatus {
    pub fn label(&self) -> &'static str {
        match self {
            UpdateStatus::UpToDate => t("已是最新"),
            UpdateStatus::UpdateAvailable => t("有可用更新"),
            UpdateStatus::LocalOnly => t("仅本地"),
            UpdateStatus::Error => t("检查失败"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct UpdateResult {
    pub image_id: String,
    pub image: String,
    pub local_digest: String,
    pub remote_digest: Option<String>,
    pub status: UpdateStatus,
    pub message: String,
    pub checked_at: i64,
}

#[derive(Clone, Debug)]
pub struct RegistryCreds {
    pub username: String,
    pub password: String,
}

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn b64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_TABLE[((n >> 18) & 63) as usize] as char);
        out.push(B64_TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_TABLE[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn b64_decode(input: &str) -> Option<Vec<u8>> {
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut out = vec![];
    let mut buf = 0u32;
    let mut bits = 0u32;
    for b in clean {
        if b == b'=' {
            break;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32;
        buf = (buf << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Some(out)
}

fn normalize_registry_key(key: &str) -> String {
    let mut k = key.trim();
    for prefix in ["https://", "http://"] {
        if let Some(rest) = k.strip_prefix(prefix) {
            k = rest;
            break;
        }
    }
    let k = k
        .split('/')
        .next()
        .unwrap_or(k)
        .trim_end_matches('/')
        .to_ascii_lowercase();
    match k.as_str() {
        "index.docker.io" | "registry-1.docker.io" | "docker.io" => "docker.io".into(),
        _ => k,
    }
}

fn parse_auth_file(text: &str) -> Vec<(String, RegistryCreds)> {
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return vec![];
    };
    let Some(auths) = v.get("auths").and_then(|a| a.as_object()) else {
        return vec![];
    };
    let mut out = vec![];
    for (server, entry) in auths {
        let mut username = entry
            .get("username")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let mut password = entry
            .get("password")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        if let Some(auth) = entry.get("auth").and_then(|x| x.as_str()) {
            if let Some(bytes) = b64_decode(auth) {
                if let Ok(decoded) = String::from_utf8(bytes) {
                    if let Some((u, p)) = decoded.split_once(':') {
                        username = u.to_string();
                        password = p.to_string();
                    }
                }
            }
        }
        if !username.is_empty() && !password.is_empty() {
            out.push((
                normalize_registry_key(server),
                RegistryCreds { username, password },
            ));
        }
    }
    out
}

fn credential_paths() -> Vec<PathBuf> {
    let mut paths = vec![];
    if let Some(dir) = std::env::var_os("DOCKER_CONFIG") {
        paths.push(PathBuf::from(dir).join("config.json"));
    }
    if let Some(dir) = dirs::home_dir() {
        paths.push(dir.join(".docker").join("config.json"));
    }
    if let Some(file) = std::env::var_os("REGISTRY_AUTH_FILE") {
        paths.push(PathBuf::from(file));
    }
    if let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR") {
        paths.push(PathBuf::from(dir).join("containers").join("auth.json"));
    }
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME") {
        paths.push(PathBuf::from(dir).join("containers").join("auth.json"));
    }
    if let Some(dir) = dirs::config_dir() {
        paths.push(dir.join("containers").join("auth.json"));
    }
    paths
}

/// Load registry credentials saved by docker / podman login into an auth file.
pub fn load_credentials() -> HashMap<String, RegistryCreds> {
    let mut map = HashMap::new();
    for path in credential_paths() {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for (server, creds) in parse_auth_file(&text) {
            map.entry(server).or_insert(creds);
        }
    }
    map
}

fn creds_for<'a>(
    r: &ImageRef,
    creds: &'a HashMap<String, RegistryCreds>,
) -> Option<&'a RegistryCreds> {
    let reg = normalize_registry_key(&r.registry);
    let api = normalize_registry_key(&r.api_host());
    creds.get(&reg).or_else(|| creds.get(&api))
}

fn basic_auth_header(creds: &RegistryCreds) -> String {
    format!(
        "Basic {}",
        b64_encode(format!("{}:{}", creds.username, creds.password).as_bytes())
    )
}

fn unauthorized_message(had_creds: bool) -> String {
    if had_creds {
        t("未授权（私有仓库凭据无效或缺少权限）").to_string()
    } else {
        t("未授权（私有仓库需要先登录）").to_string()
    }
}

pub fn check_image_update(image: &Image) -> UpdateResult {
    let creds = load_credentials();
    check_image_update_with(image, &creds)
}

pub fn check_image_update_with(
    image: &Image,
    creds: &HashMap<String, RegistryCreds>,
) -> UpdateResult {
    let now = chrono::Utc::now().timestamp();
    let reference = image.reference();
    let local_digest = image.local_digest().unwrap_or_default();
    let mut result = UpdateResult {
        image_id: image.id.clone(),
        image: reference.clone(),
        local_digest: local_digest.clone(),
        remote_digest: None,
        status: UpdateStatus::LocalOnly,
        message: String::new(),
        checked_at: now,
    };
    if image.is_dangling() {
        result.message = t("悬空镜像，没有可比较的远程标签").into();
        return result;
    }
    let Some(parsed) = parse_image_ref(&image.repo, &image.tag) else {
        result.message = t("无法解析镜像引用").into();
        result.status = UpdateStatus::Error;
        return result;
    };
    if local_digest.is_empty() {
        result.message = t("本地镜像没有仓库摘要，可能是本地构建产物").into();
        return result;
    }
    let creds_opt = creds_for(&parsed, creds);
    match fetch_remote_digest_with(&parsed, creds_opt) {
        Ok(remote) => {
            result.remote_digest = Some(remote.clone());
            if remote.eq_ignore_ascii_case(&local_digest) {
                result.status = UpdateStatus::UpToDate;
                result.message = t("本地摘要与远程仓库一致").into();
            } else {
                result.status = UpdateStatus::UpdateAvailable;
                result.message = t("远程仓库摘要已变化，建议拉取最新镜像").into();
            }
        }
        Err(e) => {
            result.status = UpdateStatus::Error;
            result.message = e;
        }
    }
    result
}

/// Check many images concurrently (bounded concurrency) while preserving input order.
pub fn check_updates(images: &[Image]) -> Vec<UpdateResult> {
    let n = images.len();
    if n == 0 {
        return vec![];
    }
    let workers = n.min(6);
    let creds = load_credentials();
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<UpdateResult>>> = Mutex::new((0..n).map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    if i >= n {
                        break;
                    }
                    let res = check_image_update_with(&images[i], &creds);
                    if let Ok(mut guard) = results.lock() {
                        guard[i] = Some(res);
                    }
                }
            });
        }
    });
    results
        .into_inner()
        .unwrap_or_default()
        .into_iter()
        .flatten()
        .collect()
}

fn make_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(7)))
        .http_status_as_error(false)
        .build()
        .into()
}

fn percent_encode(input: &str) -> String {
    let mut out = String::new();
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

pub fn fetch_remote_digest(r: &ImageRef) -> Result<String, String> {
    let creds = load_credentials();
    let creds_opt = creds_for(r, &creds);
    fetch_remote_digest_with(r, creds_opt)
}

pub fn fetch_remote_digest_with(
    r: &ImageRef,
    creds: Option<&RegistryCreds>,
) -> Result<String, String> {
    let agent = make_agent();
    let host = r.api_host();
    let scheme = r.scheme();
    let repo_path = r
        .repository
        .split('/')
        .map(percent_encode)
        .collect::<Vec<_>>()
        .join("/");
    let url = format!(
        "{scheme}://{host}/v2/{repo_path}/manifests/{}",
        percent_encode(&r.tag)
    );

    let mut resp = agent
        .get(&url)
        .header("Accept", ACCEPT_MANIFEST)
        .header("User-Agent", "Whaler/0.1 (container cockpit)")
        .call()
        .map_err(|e| tf!("网络错误：{}", short_error(&e.to_string())))?;
    let mut status = resp.status().as_u16();

    if status == 401 {
        let challenge = resp
            .headers()
            .get("www-authenticate")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let lower = challenge.trim().to_ascii_lowercase();
        if lower.starts_with("basic") {
            let Some(c) = creds else {
                return Err(unauthorized_message(false));
            };
            resp = agent
                .get(&url)
                .header("Accept", ACCEPT_MANIFEST)
                .header("User-Agent", "Whaler/0.1 (container cockpit)")
                .header("Authorization", basic_auth_header(c))
                .call()
                .map_err(|e| tf!("网络错误：{}", short_error(&e.to_string())))?;
            status = resp.status().as_u16();
        } else {
            let token = obtain_token(&agent, &challenge, &r.repository, creds)?;
            resp = agent
                .get(&url)
                .header("Accept", ACCEPT_MANIFEST)
                .header("User-Agent", "Whaler/0.1 (container cockpit)")
                .header("Authorization", format!("Bearer {token}"))
                .call()
                .map_err(|e| tf!("网络错误：{}", short_error(&e.to_string())))?;
            status = resp.status().as_u16();
        }
    }

    if status == 200 {
        if let Some(digest) = resp
            .headers()
            .get("docker-content-digest")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.trim().to_string())
        {
            if digest.starts_with("sha256:") {
                return Ok(digest);
            }
        }
        return Err(t("远程仓库响应缺少 Docker-Content-Digest 摘要").into());
    }

    let reason = match status {
        401 | 403 => unauthorized_message(creds.is_some()),
        404 => tf!("远程仓库不存在 {}:{}", r.repository, r.tag),
        429 => t("触发仓库速率限制，请稍后重试").to_string(),
        500..=599 => tf!("远程仓库暂时不可用（HTTP {}）", status),
        _ => tf!("远程仓库返回 HTTP {}", status),
    };
    Err(reason)
}

fn short_error(s: &str) -> String {
    let line = s.lines().next().unwrap_or(s);
    let lower = line.to_lowercase();
    if lower.contains("timeout") || lower.contains("timed out") {
        return t("连接超时，当前网络无法访问该镜像仓库").to_string();
    }
    if lower.contains("dns")
        || lower.contains("name or service not known")
        || lower.contains("failed to lookup")
    {
        return t("域名解析失败，请检查网络或 DNS 设置").to_string();
    }
    if lower.contains("connection refused") {
        return t("连接被拒绝，仓库可能不可达").to_string();
    }
    if line.len() > 140 {
        format!("{}…", &line[..140])
    } else {
        line.to_string()
    }
}

fn parse_bearer_challenge(header: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let rest = header
        .trim()
        .strip_prefix("Bearer ")
        .or_else(|| header.trim().strip_prefix("bearer "))
        .unwrap_or(header);
    let mut chars = rest.chars().peekable();
    let mut current = String::new();
    let mut parts: Vec<String> = vec![];
    let mut in_quotes = false;
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
                current.push(c);
            }
            ',' if !in_quotes => {
                parts.push(std::mem::take(&mut current));
            }
            _ => current.push(c),
        }
    }
    if !current.trim().is_empty() {
        parts.push(current);
    }
    for part in parts {
        if let Some((k, v)) = part.split_once('=') {
            map.insert(
                k.trim().to_ascii_lowercase(),
                v.trim().trim_matches('"').to_string(),
            );
        }
    }
    map
}

fn obtain_token(
    agent: &ureq::Agent,
    challenge: &str,
    repository: &str,
    creds: Option<&RegistryCreds>,
) -> Result<String, String> {
    let params = parse_bearer_challenge(challenge);
    let Some(realm) = params.get("realm") else {
        return Err(t("远程仓库要求认证，但未提供 Bearer 认证地址").into());
    };
    let service = params.get("service").cloned().unwrap_or_default();
    let scope = params
        .get("scope")
        .cloned()
        .unwrap_or_else(|| format!("repository:{repository}:pull"));
    let mut url = format!(
        "{}?service={}&scope={}",
        realm,
        percent_encode(&service),
        percent_encode(&scope)
    );
    if let Some(account) = params.get("account") {
        if !account.is_empty() {
            url.push_str(&format!("&account={}", percent_encode(account)));
        }
    }
    let mut req = agent
        .get(&url)
        .header("Accept", "application/json")
        .header("User-Agent", "Whaler/0.1 (container cockpit)");
    if let Some(c) = creds {
        req = req.header("Authorization", basic_auth_header(c));
    }
    let mut resp = req
        .call()
        .map_err(|e| tf!("获取仓库令牌失败：{}", short_error(&e.to_string())))?;
    let status = resp.status().as_u16();
    let body = resp.body_mut().read_to_string().unwrap_or_default();
    if status != 200 {
        if status == 401 || status == 403 {
            return Err(unauthorized_message(creds.is_some()));
        }
        return Err(tf!("获取仓库令牌失败（HTTP {}）", status));
    }
    let v: Value =
        serde_json::from_str(&body).map_err(|_| t("令牌响应不是合法 JSON").to_string())?;
    let token = v
        .get("token")
        .and_then(|t| t.as_str())
        .or_else(|| v.get("access_token").and_then(|t| t.as_str()))
        .unwrap_or("");
    if token.is_empty() {
        return Err(t("远程仓库返回了空令牌").into());
    }
    Ok(token.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_docker_official() {
        let r = parse_image_ref("nginx", "1.27-alpine").unwrap();
        assert_eq!(r.registry, "docker.io");
        assert_eq!(r.repository, "library/nginx");
        assert_eq!(r.tag, "1.27-alpine");
    }

    #[test]
    fn parse_podman_style() {
        let r = parse_image_ref("docker.io/library/ubuntu", "24.04").unwrap();
        assert_eq!(r.registry, "docker.io");
        assert_eq!(r.repository, "library/ubuntu");
        assert_eq!(r.tag, "24.04");
        assert_eq!(r.api_host(), "registry-1.docker.io");
    }

    #[test]
    fn parse_ghcr_and_quay() {
        let r = parse_image_ref("ghcr.io/dockur/windows", "5.07").unwrap();
        assert_eq!(r.registry, "ghcr.io");
        assert_eq!(r.repository, "dockur/windows");
        let r = parse_image_ref("quay.io/toolbx/ubuntu-toolbox", "22.04").unwrap();
        assert_eq!(r.registry, "quay.io");
        assert_eq!(r.repository, "toolbx/ubuntu-toolbox");
    }

    #[test]
    fn parse_dangling_returns_none() {
        assert!(parse_image_ref("<none>", "<none>").is_none());
        assert!(parse_image_ref("", "").is_none());
    }

    #[test]
    fn bearer_challenge_parse() {
        let h = r#"Bearer realm="https://auth.docker.io/token",service="registry.docker.io",scope="repository:library/nginx:pull""#;
        let m = parse_bearer_challenge(h);
        assert_eq!(m.get("realm").unwrap(), "https://auth.docker.io/token");
        assert_eq!(m.get("service").unwrap(), "registry.docker.io");
        assert_eq!(m.get("scope").unwrap(), "repository:library/nginx:pull");
    }

    #[test]
    fn base64_roundtrip() {
        for input in [b"".as_slice(), b"a", b"ab", b"abc", b"user:secret"] {
            let encoded = b64_encode(input);
            assert_eq!(b64_decode(&encoded).unwrap(), input);
        }
        assert_eq!(b64_encode(b"user:pass"), "dXNlcjpwYXNz");
    }

    #[test]
    fn parse_auth_config_entries() {
        let json = r#"{"auths":{"https://index.docker.io/v1/":{"auth":"dXNlcjpwYXNz"},"registry.example.com:5000":{"username":"u","password":"p"}}}"#;
        let entries = parse_auth_file(json);
        let map: HashMap<String, RegistryCreds> = entries.into_iter().collect();
        assert_eq!(map.get("docker.io").unwrap().username, "user");
        assert_eq!(map.get("docker.io").unwrap().password, "pass");
        assert_eq!(map.get("registry.example.com:5000").unwrap().username, "u");
        assert_eq!(
            normalize_registry_key("https://index.docker.io/v1/"),
            "docker.io"
        );
    }

    #[test]
    fn local_digest_selection() {
        let img = Image {
            id: "abc".into(),
            repo: "nginx".into(),
            tag: "latest".into(),
            digest: "<none>".into(),
            repo_digests: vec!["nginx@sha256:deadbeef".into()],
            ..Default::default()
        };
        assert_eq!(img.local_digest().as_deref(), Some("sha256:deadbeef"));
    }

    #[test]
    #[ignore = "requires network access"]
    fn live_registry_lookup() {
        let r = parse_image_ref("ghcr.io/dockur/windows", "5.07").unwrap();
        let digest = fetch_remote_digest(&r).unwrap();
        assert!(digest.starts_with("sha256:"));
    }
}

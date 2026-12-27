# Security Audit and Image Update Radar

**English** | [简体中文](../zh-CN/security-and-updates.md)

This document is the reference for two of Whaler’s differentiating features:

1. **Security audit** — an offline, heuristic review of container runtime configuration with a 0–100 score.
2. **Image update radar** — a read-only Registry v2 digest comparison across local images and their remote tags.

It also summarizes Whaler’s own privacy and security posture. For a task-oriented tour, see the [User guide](user-guide.md#13-security-audit-and-image-update-radar).

**Contents**

- [Part 1 — Security audit](#part-1--security-audit)
  - [1. When and how it runs](#1-when-and-how-it-runs)
  - [2. Scoring and grading](#2-scoring-and-grading)
  - [3. Rule reference](#3-rule-reference)
  - [4. Data sources and edge cases](#4-data-sources-and-edge-cases)
  - [5. Interpreting results and limitations](#5-interpreting-results-and-limitations)
- [Part 2 — Image update radar](#part-2--image-update-radar)
  - [6. Overview and data model](#6-overview-and-data-model)
  - [7. Image reference normalization](#7-image-reference-normalization)
  - [8. Registry v2 request flow](#8-registry-v2-request-flow)
  - [9. Concurrent scanning](#9-concurrent-scanning)
  - [10. Status classification and failure mapping](#10-status-classification-and-failure-mapping)
  - [11. Pulling updates](#11-pulling-updates)
  - [12. Tested behavior and known limits](#12-tested-behavior-and-known-limits)
- [Part 3 — Whaler’s own security posture](#part-3--whalers-own-security-posture)
- [Appendix — Quick verification checklist](#appendix--quick-verification-checklist)

---

# Part 1 — Security audit

## 1. When and how it runs

- **Trigger points:** navigating to **安全巡检** (*Security*) when no report exists for the active profile and no audit is already running; the top-bar **重新巡检** button; the palette command **安全巡检**; the stale-report banner’s **重新巡检**; the Dashboard hero’s **安全巡检** button (navigates first, which starts an audit if needed).
- **Scope:** every container in the current snapshot, regardless of running or stopped state. The work is done in a background task:
  1. For each container (sequentially), run `inspect <id>` with the ports from the list snapshot as fallback.
  2. Parse the inspect JSON into `ContainerDetail`.
  3. Run the offline rule engine on all successfully inspected details.
- **Coverage errors:** if an inspect fails, the container is counted in `audit_errors` and skipped. The page shows an amber “N 个未检查” pill and a toast after the scan. If every inspect fails, the report is empty (score 100, grade A) with the error count visible; treat this as incomplete rather than clean.
- **Loading behavior:** clicking **重新巡检** keeps the previous report visible with a “正在重新巡检…” banner and updates it when the scan finishes. Results are guarded by the active profile epoch, so switching engines discards in-flight results.
- **Persistence and export:** reports live in memory only. Switching profiles clears the report. Automatic refreshes keep the report; the stale banner compares only container count and ids. The Security page can copy the full report as Markdown or JSON to the clipboard.
- **Empty engine:** with zero containers, the report has score 100, grade A, no findings, and no containers.

## 2. Scoring and grading

### 2.1 Per-container score

Each container starts at **100 points**. Every finding for that container subtracts its penalty:

```
container_score = max(0, 100 - Σ penalties of the container's findings)
```

Multiple findings from different rules are independent and all apply. Some rules are aggregated per container (runtime socket mount, capabilities); sensitive mount paths generate one finding per unique path.

### 2.2 Overall score and grade

```
overall_score = round(mean(container_score for every scanned container))   // 100 if none
```

| Overall score | Grade | Grade label shown in UI | Ring color |
| --- | --- | --- | --- |
| 90–100 | A | 防护优秀 *(excellent)* | Teal / green |
| 75–89 | B | 总体良好 *(good)* | Light blue |
| 55–74 | C | 需要关注 *(needs attention)* | Amber |
| 35–54 | D | 风险较高 *(high risk)* | Orange |
| 0–34 | E | 高风险 *(critical)* | Red |

Because the overall score is an average, a single very risky container can be masked by several clean ones. Always check the **容器风险排行** (*container risk ranking*) column, which sorts containers by ascending score.

### 2.3 Stale-report detection

A report is marked stale when:

- the number of scanned containers differs from the current snapshot, **or**
- any scanned container id is no longer present in the snapshot.

The check is intentionally lightweight and id-based. Changes to a container’s configuration (for example `docker update --memory` on the same container) are not detected until you rescan; restarting the same container id keeps the report “fresh” even though its effective configuration may have changed. When in doubt, run **重新巡检**.

## 3. Rule reference

Findings have a severity (`高危` High, `中危` Medium, `低危` Low), a category, a title, a detail message, and a recommendation. All finding text is localized (Simplified Chinese / English); the tables below list the Simplified Chinese source strings with English glosses, and English mode shows the corresponding English text. Switching language in Settings re-runs an existing audit report in the new language.

| # | Category | Rule / UI title | Severity | Penalty | Trigger | Recommendation shown |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 权限 | 特权模式运行 *(privileged mode)* | High | 25 | `HostConfig.Privileged == true` | Remove `--privileged`; add only required `--cap-add` and device mappings |
| 2 | 隔离 | 共享宿主机网络命名空间 *(host network)* | High | 15 | `HostConfig.NetworkMode` equals `host` (case-insensitive) | Use a bridge network with explicit `-p 127.0.0.1:port:port` publishing |
| 3 | 隔离 | 共享宿主机 PID 命名空间 *(host PID)* | High | 15 | `HostConfig.PidMode` equals `host` | Remove `--pid=host` unless strictly needed for troubleshooting |
| 4 | 隔离 | 共享宿主机 IPC 命名空间 *(host IPC)* | Medium | 8 | `HostConfig.IpcMode` equals `host` | Remove `--ipc=host` and use an isolated IPC namespace |
| 5 | 挂载 | 挂载了容器运行时套接字 *(runtime socket mount)* | High | 20 (at most once per container) | A **bind** mount whose source contains `docker.sock`, `podman.sock`, `containerd.sock`, or `crio.sock` | Do not mount runtime sockets into regular containers; use a restricted read-only proxy if unavoidable |
| 6 | 挂载 | 挂载了敏感路径 `<path>` *(sensitive bind path)* | Medium | 8 per unique path | A **bind** mount where either source or destination is a sensitive path; the path flagged is the source if sensitive, otherwise the destination | Mount only the minimum required business directory, prefer named volumes, mount `:ro` when possible |
| 7 | 权限 | 添加了高危 Linux Capabilities *(dangerous capabilities)* | High if any of `ALL`, `SYS_ADMIN`, `SYS_MODULE`, `SYS_RAWIO` is added; otherwise Medium | Base 14 (high) or 7 (medium) + 2 for each additional dangerous capability, capped at 20 | `HostConfig.CapAdd` contains one or more of: `ALL`, `SYS_ADMIN`, `SYS_PTRACE`, `NET_ADMIN`, `SYS_MODULE`, `DAC_OVERRIDE`, `SYS_RAWIO`, `BPF`, `PERFMON` (case-insensitive) | Follow least privilege; add only required capabilities and consider `--cap-drop=ALL` |
| 8 | 权限 | 以 root 用户运行 *(running as root)* | Medium | 6 | `Config.User` is empty, starts with `root`, equals `0`, or starts with `0:` / `0(`. Whaler displays an empty user as “root (默认)” | Set a non-privileged UID/GID via image or `--user`, e.g. `1000:1000` |
| 9 | 凭据 | 环境变量中可能包含明文凭据 *(possible plaintext credentials in env)* | Medium | 10 | Any non-empty environment value whose **key** contains (case-insensitive) `PASSWORD`, `PASSWD`, `SECRET`, `TOKEN`, `API_KEY`, `APIKEY`, `PRIVATE_KEY`, `ACCESS_KEY`, `CREDENTIAL`, or `AUTH_KEY`. Only key names are listed in the finding | Use Docker/Podman secrets or an external secret manager instead of plaintext env values |
| 10 | 稳定性 | 未设置 CPU / 内存限制 *(no CPU/memory limits)* | Low | 4 | `HostConfig.Memory == 0` **and** `HostConfig.NanoCpus == 0` | Set `--memory`, `--cpus`, and optionally `--pids-limit` |
| 11 | 供应链 | 使用 latest 或未固定标签 *(latest or unpinned tag)* | Low | 4 | Image reference has no `@` digest, and its final path segment has no tag or has tag `latest`. Other tags (e.g. `24.04`, `alpine`) pass | Pin an explicit version tag; production should prefer `@sha256` digests |
| 12 | 网络 | 端口监听所有网卡 *(ports exposed on all interfaces)* | Low | 3 (aggregated per container) | At least one published port with `HostPort > 0` and host IP empty, `0.0.0.0`, or `::` | Bind local services to `127.0.0.1`, e.g. `-p 127.0.0.1:8080:80` |
| 13 | 加固 | 根文件系统可写 *(writable root filesystem)* | Low | 2 | `HostConfig.ReadonlyRootfs == false` | Enable `--read-only` for stateless services and mount tmpfs/volumes where writes are needed |

### 3.1 Sensitive path matching (rule 6)

The sensitive path set is:

```
/, /etc, /root, /home, /boot, /dev, /proc, /sys, /var/run, /run, /usr,
/bin, /sbin, /lib, /var/lib
```

Matching normalizes trailing slashes and flags a path if it equals a sensitive path or is nested beneath it. Examples:

| Path | Flagged? | Why |
| --- | --- | --- |
| `/etc` | Yes | Exact match |
| `/etc/nginx` | Yes | Under `/etc/` |
| `/home/alice/project` | Yes | Under `/home/` |
| `/` | Yes | Root itself |
| `/etcetera` | No | Not a path boundary match |
| `/data/app` | No | Not in the sensitive set |
| `/var/lib/data` | Yes | Under `/var/lib/` |

Notes and edge cases:

- Only mounts with type `bind` are evaluated. Named volumes and tmpfs are ignored by rules 5 and 6.
- Rule 5 wins for runtime sockets: a socket mount is reported once (first matching socket encountered) and does not also produce a sensitive-path finding for that same mount.
- Both source and destination are checked. A harmless host directory mounted onto `/etc` is flagged, with `/etc` reported as the sensitive path.
- The detail text labels a path as read-only when a matching mount has `RW == false`; the penalty is the same regardless of writable/read-only mode.
- Because `/home` and `/var/lib` are considered sensitive, development setups that bind-mount project directories or data directories will be flagged at Medium severity. This is intentional conservatism for the heuristic; review the finding rather than treating it as a vulnerability.

### 3.2 How findings are ordered

- Per container: High → Medium → Low, then higher penalty first.
- Containers in the ranking: ascending score, then by name.
- All findings shown on the page: High → Medium → Low, then higher penalty, then container name. The UI then applies the selected severity filter (全部 / 高危 / 中危 / 低危).

## 4. Data sources and edge cases

- `ContainerDetail` is produced by `backend/engine.rs::inspect_container` from `inspect <id>`, with the list snapshot’s ports passed as a fallback. For Podman, inspect may not populate `HostConfig.PortBindings`; the published ports from `podman ps` are therefore essential for rules 12 and the detail view.
- `Config.User` is normalized for display: an empty value becomes `root (默认)`. Rule 8 treats that as root, matching `root`, `0`, `0:*`, and `0(*`.
- Environment values are parsed from `KEY=VALUE` strings; malformed entries without `=` are stored with an empty value and never treated as secret values. The finding detail lists only key names. Secret values never appear in findings, scores, or activity log entries.
- Capabilities are compared in uppercase. `CapDrop` is collected for display but is not part of any rule in v0.1.0.
- Image tags: an `@sha256:` reference is always considered pinned and does not trigger rule 11, even without an explicit tag. A tag such as `undev` or `1.0-latest` is not equal to `latest` and passes.
- `NanoCpus` is Docker’s CPU limit field. If an engine/version reports CPU limits only through quota/period fields and not `NanoCpus`, rule 10 may still consider CPU unlimited. Podman inspect usually mirrors Docker fields; verify in your environment if this matters.
- Port rule 12 checks the port list on the container detail. Inspect-derived bindings (and exposed ports) are merged with the list snapshot’s published ports via `merge_baseline_ports`, so Podman published mappings reported by `ps` are visible even when inspect omits bindings. IPv6 wildcard `::` is treated like `0.0.0.0`. Exposed-but-unpublished ports are not flagged by rule 12.
- The audit never inspects image layers, installed packages, running processes, seccomp/AppArmor/SELinux policy effectiveness, mounts’ propagation flags, or Kubernetes-level policies.

## 5. Interpreting results and limitations

**What the score is good for**

- A fast, repeatable hygiene check after deploying or changing containers.
- Surfacing high-impact misconfigurations (privileged mode, runtime socket mounts, host namespaces, dangerous capabilities).
- Tracking gradual cleanup of low-severity findings across containers.

**What it is not**

- Not a CVE or malware scanner; it does not look inside images.
- Not a runtime security monitor; behavior at runtime is not observed.
- Not a compliance certification (CIS, PCI, etc.).
- Not exhaustive: many hardening controls (seccomp profiles, AppArmor, user namespace remapping, read-only tmpfs, healthchecks, log driver settings) are collected or available in Inspect but not yet scored.

**Common false positives**

- Development containers running as root with writable root filesystems and no limits accumulate 12–15 low/medium penalty points even when they are acceptable for local development.
- Project bind mounts under `/home` or `/var/lib` trigger rule 6.
- Single-process tools with a `latest` tag trigger rule 11.
- Containers publishing ports on `0.0.0.0` inside a private host trigger rule 12.

Use the ranking and findings as prompts for review; pair with image scanning and runtime policy tools for production environments.

---

# Part 2 — Image update radar

## 6. Overview and data model

The update radar answers a single question for each local tagged image:

> Does the digest currently served by the image’s remote tag differ from the digest(s) recorded for the local image?

It is **read-only**: it performs HTTP(S) GET requests to registries and never pulls, modifies, or deletes local images. Pulling is a separate explicit action.

**Core types** (`src/backend/registry.rs`):

```rust
pub struct ImageRef { registry, repository, tag }

pub enum UpdateStatus { UpToDate, UpdateAvailable, LocalOnly, Error }

pub struct UpdateResult {
    image_id, image, local_digest, remote_digest,
    status, message, checked_at,
}
```

`Image` (from `list_images`) supplies `id`, `repo`, `tag`, `digest`, `repo_digests`, `size_bytes`, `created_ts`, and `containers`.

**Local digest selection** (`Image::local_digest()`):

1. Prefer the `digest` value from the image listing if it starts with `sha256:`.
2. Otherwise take the first entry in `repo_digests` containing `@sha256:…`.
3. Otherwise there is no local digest → result is `LocalOnly` (“本地镜像没有仓库摘要，可能是本地构建产物”).

**Session key:** the UI maps results by `"{image.id}|{image.reference()}"`. Results are cleared when switching profiles; single-update pulls remove only that image’s entry; bulk pulls clear the whole map before starting.

## 7. Image reference normalization

`parse_image_ref(repo, tag)` turns Docker- and Podman-style image names into `{ registry, repository, tag }`.

Steps:

1. Reject empty or `<none>` repositories.
2. Strip any `@digest` suffix from the repository.
3. If the explicit tag is empty or `<none>`, use an embedded `:tag` on the last path segment; if still empty, default to `latest`.
4. Split the repository into path segments and strip an embedded `:tag` from the last segment.
5. Registry rule: if there is more than one segment and the first contains `.` or `:`, or equals `localhost`, that first segment is the registry; otherwise the registry is `docker.io`. `index.docker.io` and `registry-1.docker.io` normalize to `docker.io`.
6. For `docker.io` images with a single repository segment, prefix `library/` (official images).
7. Registry API host: `registry-1.docker.io` for Docker Hub, otherwise the registry value. Scheme is `http` only for `localhost`, `127.0.0.1`, or `[::1]`; everything else uses `https`.

Examples:

| Local repo / tag | Registry | Repository | Tag | Manifest host |
| --- | --- | --- | --- | --- |
| `nginx` / `1.27-alpine` | `docker.io` | `library/nginx` | `1.27-alpine` | `registry-1.docker.io` |
| `docker.io/library/ubuntu` / `24.04` | `docker.io` | `library/ubuntu` | `24.04` | `registry-1.docker.io` |
| `openspeedtest/latest` / `latest` | `docker.io` | `openspeedtest/latest` | `latest` | `registry-1.docker.io` |
| `ghcr.io/dockur/windows` / `5.07` | `ghcr.io` | `dockur/windows` | `5.07` | `ghcr.io` |
| `quay.io/toolbx/ubuntu-toolbox` / `22.04` | `quay.io` | `toolbx/ubuntu-toolbox` | `22.04` | `quay.io` |
| `localhost:5000/team/app` / `dev` | `localhost:5000` | `team/app` | `dev` | `localhost:5000` over `http` |
| `<none>` / `<none>` | — | — | — | no reference; `LocalOnly` |

Notes:

- Podman image names are commonly fully qualified (`docker.io/library/ubuntu:24.04`), which the parser handles directly.
- Repository path segments and tag are percent-encoded when building URLs; `/` separators between repository segments are preserved.
- A registry alias that requires a different domain (for example an internal mirror with a non-standard auth realm) is followed from the registry’s own `WWW-Authenticate` challenge; the manifest URL itself is always built from the normalized registry host.

## 8. Registry v2 request flow

Whaler uses a small blocking HTTP agent built on `ureq` with:

- a **7-second global timeout** per agent (covering DNS, connect, TLS, redirects, and body read);
- HTTP statuses treated as data, not errors (`http_status_as_error(false)`);
- header `User-Agent: Whaler/0.1 (container cockpit)`.

### 8.1 Manifest request

```
GET https://{api_host}/v2/{encoded_repository}/manifests/{encoded_tag}
Accept: application/vnd.oci.image.index.v1+json,
        application/vnd.docker.distribution.manifest.list.v2+json,
        application/vnd.oci.image.manifest.v1+json,
        application/vnd.docker.distribution.manifest.v2+json,
        */*;q=0.5
```

Asking for index/list media types first allows registries to return the multi-architecture manifest list digest, which is normally the digest recorded in local `RepoDigests` / image listings.

### 8.2 Handling `401` and registry credentials

Whaler reads credentials saved locally by `docker login` / `podman login` from standard auth files (`$DOCKER_CONFIG/config.json`, `~/.docker/config.json`, `$REGISTRY_AUTH_FILE`, `$XDG_RUNTIME_DIR/containers/auth.json`, `$XDG_CONFIG_HOME/containers/auth.json`, `~/.config/containers/auth.json`). Direct `auths` entries with base64 `auth` or `username`/`password` are normalized by registry host; external credential helpers are not invoked.

If the manifest request returns HTTP 401:

1. Read the `WWW-Authenticate` response header. If it is a **Basic** challenge and credentials for the registry are available, retry the manifest request once with `Authorization: Basic {base64(username:password)}`.
2. Otherwise parse `Bearer realm="…",service="…",scope="…"[,account="…"]` (quoted values and commas inside quotes are supported). Build the token URL `{realm}?service={service}&scope={scope}` (plus `&account=…` if present; fallback scope `repository:{repository}:pull`).
3. `GET` the token URL with `Accept: application/json`, adding the Basic `Authorization` header when credentials exist. The JSON body may contain `token` or `access_token`; an empty token or non-200 response is an error.
4. Retry the manifest request once with `Authorization: Bearer {token}`.

Only one retry is performed. If the token endpoint fails or the retried request is still not 200, the result is an `Error` with a mapped message. Without stored credentials the flow remains anonymous; registry login/logout can be managed from the Images page.

### 8.3 Reading the digest

On HTTP 200 the response header `Docker-Content-Digest` must be present and start with `sha256:`. That value is the remote digest. If the header is missing or malformed, the check fails with “远程仓库响应缺少 Docker-Content-Digest 摘要”. The response body is not parsed.

### 8.4 Sequence

```
check_image_update(image)
  ├─ is_dangling?            → LocalOnly
  ├─ parse_image_ref fails?  → Error
  ├─ no local digest?        → LocalOnly
  └─ fetch_remote_digest (with saved docker/podman credentials if present)
        ├─ GET manifest
        │     ├─ 200 → read Docker-Content-Digest
        │     ├─ 401 Basic → retry with Basic → 200 / error
        │     └─ 401 Bearer → token (with Basic if creds) → GET manifest again → 200 / error
        └─ compare digests (case-insensitive)
              equal   → UpToDate
              differ  → UpdateAvailable
```

## 9. Concurrent scanning

- `check_updates(images)` runs a bounded worker pool using scoped OS threads. Worker count is `min(image_count, 6)`.
- Workers pull indices from an `AtomicUsize`; each result is written into its original index slot in a shared `Vec<Option<UpdateResult>>` guarded by a `Mutex`.
- Output preserves the order of the input image list, regardless of completion order.
- Each image creates its own `ureq` agent, so a slow or unresolvable registry can consume up to 7 seconds before that image reports a timeout. With six workers, a typical batch of 10 images with several unreachable registries finishes in roughly two timeout waves.
- The scan runs as a background task (`updates_scanning = true`). While scanning, the top-bar shows the task/scan label; duplicate scans are ignored. Results are discarded if the active profile epoch changed.
- Individual retries (`check_image_update`) run as a single background task, update one map entry, and do not set the global “scanning” flag.

## 10. Status classification and failure mapping

| Status | UI label | When |
| --- | --- | --- |
| `UpdateAvailable` | 有可用更新 | Remote digest differs from local digest |
| `UpToDate` | 已是最新 | Remote digest equals local digest (case-insensitive) |
| `LocalOnly` | 仅本地 | Dangling image (no repo/tag), no parseable reference, or no local digest — typically locally built images |
| `Error` | 检查失败 | Parse failure, network error, timeout, DNS failure, unauthorized/forbidden, missing tag, rate limiting, 5xx, missing digest header, or token failure |

**HTTP and network error messages** (from `fetch_remote_digest` and `short_error`):

| Condition | Message pattern |
| --- | --- |
| `ureq` transport error containing `timeout` / `timed out` | `网络错误：连接超时，当前网络无法访问该镜像仓库` |
| Transport error containing `dns`, `name or service not known`, or `failed to lookup` | `网络错误：域名解析失败，请检查网络或 DNS 设置` |
| Transport error containing `connection refused` | `网络错误：连接被拒绝，仓库可能不可达` |
| Other transport errors | `网络错误：<first line, truncated to 140 chars>` |
| HTTP 401 or 403 without/with invalid credentials | `未授权（私有仓库需要先登录）` / `未授权（私有仓库凭据无效或缺少权限）` |
| HTTP 404 | `远程仓库不存在 {repository}:{tag}` |
| HTTP 429 | `触发仓库速率限制，请稍后重试` |
| HTTP 5xx | `远程仓库暂时不可用（HTTP {status}）` |
| Other non-200 | `远程仓库返回 HTTP {status}` |
| 200 without a valid `Docker-Content-Digest` | `远程仓库响应缺少 Docker-Content-Digest 摘要` |
| Token endpoint non-200 | `获取仓库令牌失败（HTTP {status}）` |
| Missing realm in `WWW-Authenticate` | `远程仓库要求认证，但未提供 Bearer 认证地址` |
| Invalid token JSON / empty token | `令牌响应不是合法 JSON` / `远程仓库返回了空令牌` |

UI messages for non-error statuses:

- `UpToDate`: “本地摘要与远程仓库一致”
- `UpdateAvailable`: “远程仓库摘要已变化，建议拉取最新镜像”
- `LocalOnly` (dangling): “悬空镜像，没有可比较的远程标签”
- `LocalOnly` (no digest): “本地镜像没有仓库摘要，可能是本地构建产物”

The update table shows each message under the status pill; long messages truncate in the table. Status labels and messages are localized; switching language in Settings re-scans an existing update radar so generated messages use the new language.

## 11. Pulling updates

### 11.1 Single image

- Available from an image row in the Images page (inline **拉取更新** button) or an available row in the Updates table.
- Runs `pull <reference>` as a background task. On success, that image’s scan result is removed (status shows “待检查” on the Images page until re-scanned), an activity entry and toast are recorded, and the snapshot refreshes.
- If the pull fails, the previous scan result remains and the failure is reported.

### 11.2 Bulk pull

- Available from the Updates page top bar or summary card when at least one image has status `UpdateAvailable`. It opens a confirmation listing the references.
- On confirm, all currently available references are pulled sequentially in one background task. The entire update-results map is cleared before starting, so rows show “待检查” after completion until a new scan.
- The result summarizes successes and failures; any failure turns the task into an error toast/entry while still reporting the successful count.

### 11.3 What pulling does not do

- Whaler never recreates containers, restarts stacks, or prunes old images as part of an update. The UI toast and confirm dialog state that existing containers keep their current image until recreated.
- Local image tags are overwritten in place by the engine’s `pull`; the previous image ID may remain untagged until pruned.

## 12. Tested behavior and known limits

- **Live verification:** in the development environment, GHCR lookups succeeded for `ghcr.io/dockur/windows:5.07` and reported `UpToDate` with matching digests. `registry::tests::live_registry_lookup` performs a live GHCR manifest lookup and is ignored by default.
- **Docker Hub in the development network:** both `registry-1.docker.io` and `auth.docker.io` were unreachable from the sandbox, so Docker Hub images (`ubuntu:24.04`, `debian:trixie`, `openspeedtest/latest:latest`) reported timeouts in the radar. The URL construction and challenge flow are covered by unit tests and the same code path works against GHCR, but Docker Hub itself was not verified live in that network.
- **Private registries:** credentials saved in standard Docker/Podman auth files are reused for Bearer/Basic authentication. External credential helpers and Docker daemon mirror/proxy settings are not read, so private images may still report unauthorized when only a helper or custom proxy is configured.
- **Rate limits:** Docker Hub and other registries may limit anonymous manifest requests (HTTP 429 mapping). There is no caching across scans, so repeated scans make new requests.
- **Multi-arch digests:** some engines or image stores may record a platform-specific digest instead of the manifest-list digest; in that case a multi-arch tag can appear as “update available” even when the local platform image is current. Verify the reported local/remote digests before pulling.
- **Registry compatibility:** standard Docker Registry HTTP API v2 / OCI Distribution registries are supported, including non-default ports and plain HTTP for loopback hosts. Proprietary registry APIs, mirror configuration from the Docker daemon, and credential helpers are out of scope.
- **No persistence:** results and last-scan time are in memory only; restarting Whaler clears them. A scan checks every image in the snapshot each time; there is no per-tag TTL cache and no ETag conditional request.

---

# Part 3 — Whaler’s own security posture

- **No daemon or network listener:** Whaler is a desktop GUI process. It does not expose an HTTP/TCP port.
- **Engine commands are not shell-interpolated:** Arguments are built as vectors and passed to `std::process::Command` directly. The command preview is shell-quoted only for display and clipboard copy.
- **Container exec is intentional code execution:** the Terminal tab runs `/bin/sh -c` *inside the selected container* with the same privileges as `docker exec` / `podman exec`. It cannot run host commands, but a privileged or host-mounted container may expose host resources exactly as it would from a terminal.
- **Raw inspect data stays local:** environment variables, labels, and inspect JSON are held in memory and rendered locally. Secret-like environment values are masked in the overview and never copied into audit findings, but they remain present in the raw Config tab and in the underlying data.
- **Clipboard actions are explicit:** copying logs, JSON, commands, ids, or mountpoints happens only when you click the corresponding button.
- **Registry traffic:** only HTTPS (or HTTP for loopback registries) requests to the image’s registry and its auth realm; when stored credentials exist they are sent to that registry/auth realm for the manifest lookup. No telemetry, analytics, or update checks for Whaler itself. The User-Agent contains the app name and version.
- **Local configuration:** `config.json` stores profile names, CLI binary paths, global arguments, refresh interval, presets, theme, language, and the notification toggle; `activity.json` stores the last 150 activity entries. Global arguments could contain sensitive SSH options or hostnames; files are written with default user file permissions in the user’s config directory. Passwords typed in the registry-login dialog are passed to the engine CLI via stdin and are never written to Whaler config. No secrets manager integration exists in v0.1.0.
- **Process permissions:** Whaler has exactly the permissions of the user running it, including any Docker/Podman socket or remote credentials available to that user. Treat access to the Whaler desktop session as equivalent to access to those engines.
- **Activity log:** persisted locally to `activity.json` (up to 150 mutating-task entries) and can contain engine output (including paths or usernames); clear it from the drawer when needed.
- **Supply chain:** embedded SVG icons, fonts, and Rust dependencies are compiled into the binary. The frontend does not load remote scripts or web content.

---

# Appendix — Quick verification checklist

**Security audit**

1. Run `cargo test --lib` — tests cover a clean container scoring 100/A, a risky container accumulating high findings, secret values not appearing in findings, sensitive path boundary matching, and severity counts/scores.
2. In the app, open Security on an engine with a privileged container (for example a distrobox container). Expect a high finding “特权模式运行” (−25), a root-user finding, no-limits/writable-rootfs findings, and a visibly reduced score.
3. Check that secret-like environment keys display as masked in container overview and appear only as key names in audit findings.
4. Add/remove a container and confirm the stale-report banner appears; press **重新巡检** and confirm the banner disappears.

**Update radar**

1. `cargo test --lib` — unit tests cover official Docker Hub references, Podman-style fully qualified names, GHCR/Quay parsing, dangling references, Bearer challenge parsing, and local digest selection.
2. `cargo test --lib registry::tests::live_registry_lookup -- --ignored` — live GHCR manifest lookup (requires network access to `ghcr.io`).
3. In the app, scan images on a network that can reach GHCR: a GHCR image should show “已是最新” or “有可用更新” with real digests; locally built images show “仅本地”; unreachable registries show “检查失败” with a timeout/network message.
4. Pulling an update should remove that image’s scan result, and existing containers should continue running until manually recreated.

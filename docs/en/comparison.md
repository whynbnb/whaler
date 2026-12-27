# Comparison with Portainer, 1Panel, and DPanel

**English** | [简体中文](../zh-CN/comparison.md)

This document compares Whaler's capabilities with three popular open-source container management panels — **Portainer Community Edition**, **1Panel**, and **DPanel** — and records which gaps were closed in the current implementation round.

> **Scope note:** Portainer CE, 1Panel, and DPanel are web-based server panels with multi-user/RBAC, HTTP services, and (especially 1Panel) broad server operations such as websites, databases, firewalls, and SSH. Whaler is a local-first desktop cockpit built with Rust + GPUI that drives the official `docker` / `podman` CLI. Features that only make sense for a web service or multi-user control plane are listed as intentional non-goals rather than missing UI.

## 1. Capability matrix

Legend: ✅ implemented, ◐ partial / basic version, ❌ not implemented (see section 3 for details).

| Area | Portainer CE | 1Panel | DPanel | Whaler (current) |
| --- | --- | --- | --- | --- |
| Deployment model | Web UI + server/agent | Web panel + server agent | Web UI + agent | ✅ Native desktop (Linux verified; macOS/Windows code-supported) |
| Engines | Docker, Swarm, Podman, Kubernetes (CE limited) | Docker / Compose | Docker / Compose | ✅ Docker + Podman via CLI, multiple local/remote profiles |
| Containers: lifecycle | ✅ start/stop/restart/kill/pause/resume/delete | ✅ same | ✅ same | ✅ start/stop/restart/pause/resume/kill/delete, bulk operations |
| Container creation | ✅ full form (ports, env, volumes, network, resources, restart, healthcheck, devices, etc.) | ✅ form + compose | ✅ form | ◐ ports, env, volumes, command, network, workdir, memory/CPU, restart, privileged, auto-remove, publish-all, Podman Pod, create-without-start, clone from inspect, live CLI preview |
| Container inspect / rename / copy ID | ✅ | ✅ | ✅ | ✅ |
| Container stats | ✅ live stats | ✅ monitor charts | ✅ monitor | ✅ live CPU/mem + per-container history trend chart |
| Container logs | ✅ follow/search/download | ✅ logs | ✅ logs | ◐ static tail 500 + follow stream + copy; no search/download/ANSI |
| Container console | ✅ exec/attach | ✅ web terminal | ✅ terminal | ◐ non-PTY `/bin/sh -c` console + copyable interactive `exec` command; no embedded PTY |
| Container files | ✅ file browser / upload / download / edit (CE/BE varies) | ✅ file manager | ✅ file list / edit / upload / download | ◐ directory listing (`ls`), `cp` download/upload; no in-browser editor/delete/chmod |
| Container commit / export / resource update | ✅ (varies by edition) | ✅ | ✅ | ✅ commit image, export tar, clone, update memory/CPU/restart policy |
| Images: list / inspect / tag / delete / pull | ✅ | ✅ | ✅ | ✅ plus update radar |
| Image build | ✅ Dockerfile editor/upload | ✅ build | ✅ build | ✅ context/Dockerfile/tags/build-args/target/no-cache/pull with live command preview |
| Image push / save / load | ✅ | ✅ | ✅ | ✅ push, save tar, load tar |
| Image / registry search | ✅ pull from registry | ✅ search | ✅ search | ✅ `search` modal with pull handoff |
| Registry login / logout | ✅ registries UI | ✅ registries | ✅ registries | ✅ login/logout via engine CLI with masked stdin password |
| Update detection | ◐ notifications/recreate | ✅ image update | ✅ one-click update | ✅ Registry v2 digest radar, private-registry auth reuse, per-image retry, bulk pull |
| Stacks / Compose | ✅ web editor, upload, Git repo, env vars, logs, update/delete | ✅ compose editor, deploy, logs | ✅ compose create/edit/deploy/logs | ✅ deploy/edit YAML, update, compose down, logs, managed files, label grouping |
| One-click app templates | ✅ templates / app catalogue | ✅ app store | ◐ compose templates | ✅ 10 curated templates with editable YAML before deploy |
| Networks | ✅ create/inspect/delete/connect/disconnect | ✅ | ✅ | ✅ create/inspect/delete/connect/disconnect |
| Volumes | ✅ create/inspect/delete/browse (edition-dependent) | ✅ backup/restore | ✅ | ✅ create/inspect/delete, usage links, backup/restore via helper container |
| Podman Pods | ✅ (via Podman) | ◐ | ◐ | ✅ list/create/start/stop/restart/delete, run-in-Pod selector |
| Events | ✅ event log | ✅ logs | ✅ | ✅ live stream + prefill + filters + optional desktop notifications for failure/OOM/unhealthy |
| Monitoring | ✅ basic stats | ✅ host + container monitor | ✅ monitor | ✅ engine summary, aggregate 48-sample chart, per-container chart |
| Security audit | ◐ image scanning (BE), RBAC | ✅ security tools (WAF, ClamAV, fail2ban) | ◐ | ✅ offline 13-rule config audit with score/grade/remediation, copy Markdown/JSON report |
| Cleanup / prune | ✅ | ✅ | ✅ | ✅ disk usage + selectable prune with confirmation |
| Activity / operation log | ✅ event/audit log | ✅ operation log | ✅ | ✅ persisted local activity log (`activity.json`, up to 150), copy JSON |
| Notifications | ✅ webhooks/email (edition-dependent) | ✅ email/webhook | ◐ | ◐ local desktop notifications (`notify-send`) for container failure/OOM/unhealthy; no webhooks/email |
| Users, teams, RBAC, SSO | ✅ | ✅ | ✅ | ❌ desktop single-user, out of scope |
| Multi-host / Swarm / Kubernetes | ✅ | ◐ multi-host agents | ◐ | ❌ CLI profiles cover remote Docker/Podman engines; no Swarm/Kubernetes |
| Websites, databases, SSL, cron, firewall, SSH terminal | ❌ | ✅ | ❌ | ❌ intentionally out of scope (server panel features) |
| Backup / restore panel data | ✅ | ✅ | ✅ | ◐ volume backup/restore + local config/activity JSON; no full panel backup |
| Themes / language | ◐ dark/light, English | ◐ Chinese/English | ◐ | ✅ System/Dark/Light + System/简体中文/English |
| Packaging | Docker image | Linux packages/script | Docker image | ✅ AppImage, `.deb`, pacman package, source build |

## 2. Gaps closed in this round

The following missing capabilities were implemented one by one (each in its own commit):

1. **Container power features** — pause/resume, force kill, create-without-start, Podman `--pod` on run, commit container as image, export container filesystem tar.
2. **Image operations** — Dockerfile build modal with preview, push, save/load tar, registry login/logout with masked password via stdin.
3. **Private registry update radar** — reuses credentials saved by `docker login` / `podman login` (standard Docker/Podman auth files) for Bearer/Basic Registry v2 challenges.
4. **Registry search** — search remote images and hand off to the pull modal.
5. **Compose stack lifecycle** — multiline YAML editor, deploy/update (`compose up -d --remove-orphans`), stop/remove (`compose down`), stack logs drawer, managed `stacks/<project>/compose.yaml`, edit existing stack files.
6. **App templates** — 10 curated self-hosted Compose templates (Nginx, PostgreSQL, MySQL, Redis, MongoDB, WordPress, Gitea, Uptime Kuma, Portainer CE, File Browser) editable before deployment.
7. **Network membership** — connect/disconnect containers from the network drawer with live drawer refresh.
8. **Volume management** — backup/restore via disposable helper container (`alpine:latest`), plus container usage links in the volume drawer.
9. **Container file operations** — new Files tab with directory listing via `ls`, `cp` download/upload dialogs.
10. **Clone container** — pre-fills the run modal from inspect data (ports, env, mounts, command, limits, restart, privileged, auto-remove).
11. **Container resource updates** — update memory, CPU limits, and restart policy on existing containers.
12. **Per-container monitoring** — CPU/memory trend chart sampled on each refresh.
13. **Reports and persistence** — audit report export as Markdown/JSON to clipboard; activity log persisted to `activity.json` with JSON copy and clear.
14. **Desktop notifications** — optional toggle in Settings; `notify-send` alerts for container die (non-zero), OOM, and unhealthy events on Linux.

## 3. Remaining gaps and intentional non-goals

### Still open (candidates)
- **Embedded PTY terminal:** the Terminal tab is still a non-interactive `/bin/sh -c` console. A real TTY/terminal emulator is a larger GPUI project.
- **In-container file editor/delete/chmod:** Files tab lists and copies files, but does not edit, delete, or change permissions.
- **Logs tooling:** no log search/highlight, timestamps toggle, ANSI colors, download, or full-log streaming.
- **Compose advanced workflows:** no Git repository stacks, no `.env` editor, no multi-file Compose editing, no dry-run/validate view; validation is delegated to `compose` CLI errors.
- **Registry credential helpers / proxy config:** direct `auths` entries are read; external credential helpers, Docker daemon mirrors, and custom proxy settings are not used by Whaler's HTTP client.
- **Image layer history and streamed build output:** build runs as a background task with a summarized result toast; no live build log pane or layer history browser.
- **Image vulnerability scanning:** only configuration heuristics; no CVE scan integration (Trivy/Grype).
- **Advanced container options:** healthcheck, devices, sysctls, seccomp/AppArmor, ulimits, and editable config are not in the run/edit forms.
- **Persistent audit/update history:** audit reports and update results are in-memory; only activity log is persisted.
- **Webhooks/email notifications:** only local desktop notifications.
- **Web/multi-user/RBAC/Swarm/Kubernetes:** intentionally out of scope for a local desktop cockpit.

### 1Panel-specific server features (out of scope)
1Panel is also a full Linux server operations panel: website/Nginx reverse proxy, database lifecycle and backups, WAF, firewall, fail2ban, ClamAV, cron jobs, system monitoring, SSH terminal, snapshots, and file manager. Whaler intentionally focuses on container management.

## 4. Free-software posture

All Whaler features are available with no paid tiers, feature flags, trial limits, or license gating. Every action is performed locally through the user's own `docker` / `podman` CLI; there is no account system or telemetry.

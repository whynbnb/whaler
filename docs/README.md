# Whaler Documentation

**English** | [简体中文](zh-CN/README.md)

This directory contains the complete, long-form documentation for **Whaler v0.1.0**. Both the documentation and the application UI support English and Simplified Chinese; the app also supports dark and light themes (both follow the system by default).

| Language | Index | Contents |
| --- | --- | --- |
| **English** | [`en/README.md`](en/README.md) | Comparison, user guide, security & update radar, architecture, development guide, roadmap |
| **简体中文** | [`zh-CN/README.md`](zh-CN/README.md) | 竞品对比、用户指南、安全巡检与更新雷达、架构说明、开发指南、路线图 |

## Guides at a glance

| Guide | English | 简体中文 | What it covers |
| --- | --- | --- | --- |
| Comparison | [comparison.md](en/comparison.md) | [comparison.md](zh-CN/comparison.md) | Capability matrix vs. Portainer CE, 1Panel, and DPanel; closed gaps and remaining non-goals |
| User guide | [user-guide.md](en/user-guide.md) | [user-guide.md](zh-CN/user-guide.md) | Installation, first launch, every page and dialog, run form fields, limits, shortcuts, FAQ |
| Security & update radar | [security-and-updates.md](en/security-and-updates.md) | [security-and-updates.md](zh-CN/security-and-updates.md) | Audit rule table with penalties, scoring, registry protocol, failure mapping, privacy |
| Architecture | [architecture.md](en/architecture.md) | [architecture.md](zh-CN/architecture.md) | State model, rendering, async tasks, streams, CLI matrix, persistence, extension recipes |
| Development guide | [development.md](en/development.md) | [development.md](zh-CN/development.md) | Toolchain, tests, asset pipeline, smoke checklist, cross-platform notes, troubleshooting |
| Roadmap | [roadmap.md](en/roadmap.md) | [roadmap.md](zh-CN/roadmap.md) | Shipped scope, known limitations, planned work, non-goals |

## Entry points from the repository root

- [README.md](../README.md) — English landing page
- [README.zh-CN.md](../README.zh-CN.md) — 简体中文首页
- [docs/screenshots/](screenshots/) — screenshots used across the READMEs and guides
- [docs/images/](images/) — README hero artwork
- [packaging/](../packaging/) — release packaging (Linux AppImage/deb/pacman scripts and templates; reserved Windows/macOS templates)

## Conventions used in the docs

- **UI labels** are documented as the Simplified Chinese label with its English gloss, for example “运行容器 *(Run container)*”. The app displays the Chinese or English label depending on the interface language setting, so both forms map directly to the UI.
- **Commands** are shown for the active profile. `docker` and `podman` are usually interchangeable in the same position; where an operation is Podman-only (for example Pods) this is stated explicitly.
- **Version:** the docs describe v0.1.0. If code and docs diverge, the code and its tests are the source of truth — please open an issue or PR.
- **Contributing to docs:** update both `en/` and `zh-CN/` in the same change whenever behavior changes.

## Documentation policy

- Root READMEs are short tours in English and Chinese; every root README links to the other language at the top.
- Detailed documentation lives under `docs/en/` and `docs/zh-CN/` with mirroring file names.
- The application UI supports **Follow system / Simplified Chinese / English** and **Follow system / Dark / Light**; both preferences are persisted in `config.json` and can be changed from the standalone Settings dialog.

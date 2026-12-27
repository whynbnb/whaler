# Whaler Documentation (English)

**English** | [简体中文](../zh-CN/README.md)

Welcome to the Whaler documentation. This index is the English entry point; the Chinese edition lives at [`../zh-CN/README.md`](../zh-CN/README.md) with matching file names.

- Repository landing page: [README.md](../../README.md) · [简体中文](../../README.zh-CN.md)
- Documentation hub: [docs/README.md](../README.md)
- Screenshots: [`../screenshots/`](../screenshots/)
- README hero artwork: [`../images/hero.png`](../images/hero.png)

## Quick facts

| Item | Value |
| --- | --- |
| Application | Whaler — Container Cockpit |
| Application ID | `me.whynbnb.whaler` |
| Version | 0.1.0 |
| Built with | Rust (edition 2024), GPUI 0.3, GPUI Platform 0.3 |
| Engines | Docker CLI, Podman CLI (local or remote connections) |
| Verified platform | Linux (KDE Wayland, Vulkan / RADV) |
| Code-level platform support | Linux, macOS, Windows (macOS/Windows not hardware-verified in 0.1.0) |
| UI language | Simplified Chinese, English (follows the system by default) |
| UI theme | System / Dark (Deep Ocean) / Light (Morning Mist) |
| Documentation languages | English, Simplified Chinese |
| Config file | `~/.config/whaler/config.json` (Linux), `~/Library/Application Support/whaler/config.json` (macOS), `%APPDATA%\whaler\config.json` (Windows) |
| License | Apache-2.0 |

## Read by role

### I want to use Whaler
Start with the **[User guide](user-guide.md)**:

1. [Requirements and installation](user-guide.md#1-requirements-and-installation)
2. [First launch and concepts](user-guide.md#2-first-launch-and-mental-model)
3. [Pages and dialogs](user-guide.md#5-dashboard) — Dashboard, Containers, Images, Volumes, Networks, Stacks, Pods, Cleanup, Security, Updates, Events, and the standalone Settings dialog
4. [Run container form reference](user-guide.md#62-run-container-form-reference)
5. [Keyboard shortcuts](user-guide.md#18-keyboard-shortcuts) and [limits reference](user-guide.md#19-limits-and-behavior-reference)
6. [FAQ and troubleshooting](user-guide.md#20-faq-and-troubleshooting)

If you are evaluating the security and image-update features, read **[Security audit & update radar](security-and-updates.md)** — it documents every rule, penalty, grade threshold, Registry request, and failure mode. For a feature-by-feature comparison against Portainer CE, 1Panel, and DPanel, see **[Comparison](comparison.md)**.

### I want to understand how it works
Read the **[Architecture guide](architecture.md)**:

- [Process and threading model](architecture.md#3-process-and-threading-model)
- [State model](architecture.md#4-state-model)
- [Engine CLI matrix](architecture.md#7-engine-cli-matrix)
- [Async workflows](architecture.md#8-async-workflows)
- [Extension recipes](architecture.md#11-extension-recipes) — how to add a page, modal, async task, audit rule, or icon

### I want to build, test, or contribute
Read the **[Development guide](development.md)**:

- [Toolchain and platform prerequisites](development.md#2-toolchain-and-platform-prerequisites)
- [Tests](development.md#4-tests)
- [Manual smoke checklist](development.md#5-manual-smoke-checklist)
- [Debugging and logging](development.md#6-debugging-and-logging)
- [Troubleshooting](development.md#9-troubleshooting)
- [Roadmap and known limitations](roadmap.md)

## Document map

| Document | Purpose | Key questions answered |
| --- | --- | --- |
| [user-guide.md](user-guide.md) | Complete product manual | What does each page do? How do I run a container? Why is a field formatted this way? What are the limits? |
| [security-and-updates.md](security-and-updates.md) | Deep dive on two differentiating features | How is the security score computed? What does each audit rule detect? How does the update radar talk to registries? Why did a check fail? |
| [architecture.md](architecture.md) | Maintainer reference | How is state organized? How do background tasks, refreshes, streams, and overlays work? Which CLI commands run per operation? How do I extend Whaler? |
| [development.md](development.md) | Contributor manual | How do I set up a dev environment? How do I run tests? How are icons/fonts embedded? What should I check before submitting? |
| [comparison.md](comparison.md) | Competitive capability map | How does Whaler compare with Portainer CE, 1Panel, and DPanel? Which gaps were closed and which remain intentional non-goals? |
| [roadmap.md](roadmap.md) | Scope and future | What is shipped? What is intentionally missing? What comes next? |

## App language note

Whaler’s UI supports Simplified Chinese and English; the default **Follow system** option picks Chinese when the OS locale starts with `zh` and English otherwise. Switch languages (and themes) in the standalone Settings dialog. Documentation quotes each Simplified Chinese label with its English gloss, matching the labels shown in either UI language. See [Roadmap: themes and language](roadmap.md#5-themes-and-language).

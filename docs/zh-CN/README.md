# Whaler 文档（简体中文）

[English](../en/README.md) | **简体中文**

欢迎阅读 Whaler 文档。本页是中文文档入口；英文版本位于 [`../en/README.md`](../en/README.md)，文件名一一对应。

- 仓库首页：[README.zh-CN.md](../../README.zh-CN.md) · [English](../../README.md)
- 文档总索引：[docs/README.md](../README.md)
- 界面截图：[`../screenshots/`](../screenshots/)
- README 顶部插画：[`../images/hero.png`](../images/hero.png)

## 快速信息

| 项目 | 内容 |
| --- | --- |
| 应用名称 | Whaler — Container Cockpit |
| 应用标识 | `me.whynbnb.whaler` |
| 版本 | 0.1.0 |
| 技术栈 | Rust（edition 2024）、GPUI 0.3、GPUI Platform 0.3 |
| 支持引擎 | Docker CLI、Podman CLI（本地或远程连接） |
| 已验证平台 | Linux（KDE Wayland，Vulkan / RADV） |
| 代码层平台支持 | Linux、macOS、Windows（0.1.0 未在 macOS / Windows 实机验证） |
| 软件界面语言 | 简体中文、English（默认跟随系统） |
| 界面主题 | 跟随系统 / 深色（深海夜色）/ 浅色（晨雾） |
| 文档语言 | 英文、简体中文 |
| 配置文件 | Linux `~/.config/whaler/config.json`；macOS `~/Library/Application Support/whaler/config.json`；Windows `%APPDATA%\whaler\config.json` |
| 开源许可 | Apache-2.0 |

## 按角色阅读

### 我想使用 Whaler
从 **[用户指南](user-guide.md)** 开始：

1. [环境要求与安装](user-guide.md#1-环境要求与安装)
2. [首次启动与核心概念](user-guide.md#2-首次启动与核心概念)
3. [各页面与对话框](user-guide.md#5-工作台dashboard) —— 工作台、容器、镜像、数据卷、网络、应用栈、Pods、资源清理、安全巡检、镜像更新、事件流，以及独立弹出的设置界面
4. [运行容器表单字段参考](user-guide.md#62-运行容器表单字段参考)
5. [键盘快捷键](user-guide.md#18-键盘快捷键) 与 [限制与行为速查](user-guide.md#19-限制与行为速查)
6. [常见问题与排查](user-guide.md#20-常见问题与排查)

如果你关心安全巡检和镜像更新功能，请阅读 **[安全巡检与更新雷达](security-and-updates.md)**：其中完整列出了每条巡检规则、扣分、等级阈值、Registry 请求流程与失败原因。若想查看与 Portainer CE、1Panel、DPanel 的逐项对比，请阅读 **[竞品对比](comparison.md)**。

### 我想理解实现原理
阅读 **[架构说明](architecture.md)**：

- [进程与线程模型](architecture.md#3-进程与线程模型)
- [状态模型](architecture.md#4-状态模型)
- [引擎 CLI 命令矩阵](architecture.md#7-引擎-cli-命令矩阵)
- [异步工作流](architecture.md#8-异步工作流)
- [扩展配方](architecture.md#11-扩展配方) —— 如何新增页面、弹窗、异步任务、巡检规则或图标

### 我想构建、测试或贡献代码
阅读 **[开发指南](development.md)**：

- [工具链与平台依赖](development.md#2-工具链与平台依赖)
- [测试](development.md#4-测试)
- [手动验收清单](development.md#5-手动验收清单)
- [调试与日志](development.md#6-调试与日志)
- [故障排查](development.md#9-故障排查)
- [路线图与已知边界](roadmap.md)

## 文档地图

| 文档 | 作用 | 回答的问题 |
| --- | --- | --- |
| [user-guide.md](user-guide.md) | 完整产品手册 | 每个页面做什么？如何运行容器？字段格式有什么要求？各功能的限制是什么？ |
| [security-and-updates.md](security-and-updates.md) | 两项差异化功能深入说明 | 安全评分如何计算？每条规则检查什么？更新雷达如何访问仓库？检查为什么失败？ |
| [architecture.md](architecture.md) | 维护者参考 | 状态如何组织？后台任务、刷新、流与浮层如何协作？每种操作执行哪些 CLI 命令？如何扩展？ |
| [development.md](development.md) | 贡献者手册 | 如何准备开发环境、运行测试？图标与字体如何内嵌？提交前应检查什么？ |
| [comparison.md](comparison.md) | 竞品能力对比 | Whaler 与 Portainer CE、1Panel、DPanel 有哪些差异？本轮补齐了哪些缺口，哪些是有意不做的非目标？ |
| [roadmap.md](roadmap.md) | 范围与规划 | 已交付什么？有意缺少什么？后续计划是什么？ |

## 软件语言说明

Whaler 界面支持简体中文与 English；默认的**跟随系统**选项会在系统语言以 `zh` 开头时使用中文，否则使用英文。可在独立弹出的设置界面中切换语言（以及主题）。文档以“简体中文标签 + 英文释义”的方式书写，对应任一种界面语言下显示的标签。计划与现状见[路线图：主题与语言](roadmap.md#5-主题与语言)。

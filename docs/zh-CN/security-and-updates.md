# 安全巡检与镜像更新雷达

[English](../en/security-and-updates.md) | **简体中文**

本文档是 Whaler 两项差异化功能的完整参考：

1. **安全巡检**：对容器运行配置进行离线、启发式检查并给出 0–100 评分。
2. **镜像更新雷达**：对本地镜像与远程标签执行只读的 Registry v2 摘要比较。

文末还总结了 Whaler 自身的隐私与安全边界。偏操作性的快速导览见[用户指南](user-guide.md#13-安全巡检与镜像更新雷达)。

**目录**

- [第一部分 —— 安全巡检](#第一部分--安全巡检)
  - [1. 运行时机与流程](#1-运行时机与流程)
  - [2. 评分与等级](#2-评分与等级)
  - [3. 规则参考](#3-规则参考)
  - [4. 数据来源与边界情况](#4-数据来源与边界情况)
  - [5. 结果解读与局限](#5-结果解读与局限)
- [第二部分 —— 镜像更新雷达](#第二部分--镜像更新雷达)
  - [6. 概览与数据模型](#6-概览与数据模型)
  - [7. 镜像引用归一化](#7-镜像引用归一化)
  - [8. Registry v2 请求流程](#8-registry-v2-请求流程)
  - [9. 并发扫描](#9-并发扫描)
  - [10. 状态分类与失败原因映射](#10-状态分类与失败原因映射)
  - [11. 拉取更新](#11-拉取更新)
  - [12. 已验证行为与已知限制](#12-已验证行为与已知限制)
- [第三部分 —— Whaler 自身的安全边界](#第三部分--whaler-自身的安全边界)
- [附录 —— 快速验证清单](#附录--快速验证清单)

---

# 第一部分 —— 安全巡检

## 1. 运行时机与流程

- **触发入口：** 进入 **安全巡检** 页且当前配置尚无报告、也没有正在执行的巡检时自动开始；顶栏 **重新巡检**；命令面板 **安全巡检**；过期报告横幅中的 **重新巡检**；工作台横幅的 **安全巡检**（先跳转，尚无报告时自动开始）。
- **范围：** 当前快照中的全部容器，无论运行还是已停止。巡检在后台任务中执行：
  1. 逐个（顺序）对容器执行 `inspect <id>`，并以列表快照中的端口作为回退。
  2. 将 inspect JSON 解析为 `ContainerDetail`。
  3. 对所有成功获取的详情运行离线规则引擎。
- **失败处理：** inspect 失败的容器计入 `audit_errors` 并被跳过。页面显示琥珀色“N 个未检查”徽章，扫描结束后弹出 Toast。若全部 inspect 失败，则报告为空（100 分、A 级）但错误数量可见；应视为巡检不完整，而不是“干净”。
- **加载行为：** 点击 **重新巡检** 时保留旧报告并显示“正在重新巡检…”提示，完成后更新。结果受当前引擎 epoch 保护，切换引擎会丢弃在途结果。
- **持久化与导出：** 报告仅保存在内存中；切换配置会清空。自动刷新不会清空报告；“过期”横幅只比较容器数量和 id。安全巡检页可把完整报告以 Markdown 或 JSON 复制到剪贴板。
- **空引擎：** 没有任何容器时，报告为 100 分、A 级、无问题、无容器。

## 2. 评分与等级

### 2.1 单容器评分

每个容器从 **100 分** 起算，每条发现的扣分从该容器扣除：

```
容器得分 = max(0, 100 - 该容器所有发现的扣分之和)
```

不同规则的发现相互独立、全部生效。部分规则按容器聚合（运行时套接字挂载、Capabilities）；敏感挂载路径则按唯一路径各生成一条发现。

### 2.2 综合评分与等级

```
综合得分 = round(所有已扫描容器的得分平均值)   // 没有容器时为 100
```

| 综合得分 | 等级 | 界面等级说明 | 圆环颜色 |
| --- | --- | --- | --- |
| 90–100 | A | 防护优秀 | 青绿 |
| 75–89 | B | 总体良好 | 浅蓝 |
| 55–74 | C | 需要关注 | 琥珀 |
| 35–54 | D | 风险较高 | 橙色 |
| 0–34 | E | 高风险 | 红色 |

综合得分是平均值，因此一个非常危险的容器可能被其他干净容器“平均掉”。请务必查看左侧的 **容器风险排行**（按得分升序排列）。

### 2.3 报告过期检测

满足以下任一条件时报告被视为过期：

- 已扫描容器数量与当前快照不同，**或**
- 报告中任一容器 id 不再存在于当前快照中。

该检查有意保持轻量、仅基于 id。对同一容器配置的修改（例如 `docker update --memory`）不会被检测为过期，直到重新巡检；重启同一个容器 id 后报告仍视为“有效”，即使有效配置可能已经变化。存在疑问时请点击 **重新巡检**。

## 3. 规则参考

每条发现包含严重级别（高危 / 中危 / 低危）、类别、标题、详情与建议。所有巡检文本均支持中英双语（简体中文 / English）；下表列出简体中文原文与英文释义，英文界面下会显示对应英文文本。在设置界面切换语言时，已有巡检报告会按新语言重新生成。

| # | 类别 | 规则 / 界面标题 | 严重级别 | 扣分 | 触发条件 | 界面给出的建议 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 权限 | 特权模式运行 | 高危 | 25 | `HostConfig.Privileged == true` | 移除 `--privileged`，仅按需添加 `--cap-add` 与设备映射 |
| 2 | 隔离 | 共享宿主机网络命名空间 | 高危 | 15 | `HostConfig.NetworkMode` 等于 `host`（不区分大小写） | 改用桥接网络，并用 `-p 127.0.0.1:端口:容器端口` 精确发布端口 |
| 3 | 隔离 | 共享宿主机 PID 命名空间 | 高危 | 15 | `HostConfig.PidMode` 等于 `host` | 除非明确排障需要，移除 `--pid=host` |
| 4 | 隔离 | 共享宿主机 IPC 命名空间 | 中危 | 8 | `HostConfig.IpcMode` 等于 `host` | 移除 `--ipc=host`，使用独立的 IPC 命名空间 |
| 5 | 挂载 | 挂载了容器运行时套接字 | 高危 | 20（每个容器最多一次） | **bind** 挂载的来源包含 `docker.sock`、`podman.sock`、`containerd.sock` 或 `crio.sock` | 不要把运行时套接字挂载进普通容器；确需使用只读受限代理 |
| 6 | 挂载 | 挂载了敏感路径 `<路径>` | 中危 | 每个唯一路径 8 | **bind** 挂载的来源或目标为敏感路径；来源敏感时报告来源，否则报告目标 | 只挂载业务所需最小目录，优先命名数据卷，尽量以 `:ro` 只读挂载 |
| 7 | 权限 | 添加了高危 Linux Capabilities | 只要添加了 `ALL`、`SYS_ADMIN`、`SYS_MODULE`、`SYS_RAWIO` 之一即为高危，否则中危 | 基础 14（高危）或 7（中危）+ 每多一个危险 capability 加 2，上限 20 | `HostConfig.CapAdd` 包含以下任一值：`ALL`、`SYS_ADMIN`、`SYS_PTRACE`、`NET_ADMIN`、`SYS_MODULE`、`DAC_OVERRIDE`、`SYS_RAWIO`、`BPF`、`PERFMON`（不区分大小写） | 遵循最小权限，仅保留必要的 capability，考虑 `--cap-drop=ALL` |
| 8 | 权限 | 以 root 用户运行 | 中危 | 6 | `Config.User` 为空、以 `root` 开头、等于 `0`，或以 `0:` / `0(` 开头。空用户在界面上显示为“root (默认)” | 在镜像或运行参数中用 `--user` 指定非特权 UID/GID，如 `1000:1000` |
| 9 | 凭据 | 环境变量中可能包含明文凭据 | 中危 | 10 | 任意非空环境变量的**键名**包含（不区分大小写）`PASSWORD`、`PASSWD`、`SECRET`、`TOKEN`、`API_KEY`、`APIKEY`、`PRIVATE_KEY`、`ACCESS_KEY`、`CREDENTIAL` 或 `AUTH_KEY`。发现中只列出键名 | 使用 Docker/Podman secrets 或外部密钥管理服务，不要把明文写入环境变量 |
| 10 | 稳定性 | 未设置 CPU / 内存限制 | 低危 | 4 | `HostConfig.Memory == 0` **且** `HostConfig.NanoCpus == 0` | 设置 `--memory`、`--cpus`，视情况配置 `--pids-limit` |
| 11 | 供应链 | 使用 latest 或未固定标签 | 低危 | 4 | 镜像引用不含 `@` 摘要，且最后一段路径没有标签或标签为 `latest`。其他标签（如 `24.04`、`alpine`）通过 | 固定到明确版本标签；生产环境建议使用 `@sha256` 摘要 |
| 12 | 网络 | 端口监听所有网卡 | 低危 | 3（按容器聚合） | 至少有一个已发布端口满足 `HostPort > 0`，且宿主机 IP 为空、`0.0.0.0` 或 `::` | 本地服务绑定 `127.0.0.1`，如 `-p 127.0.0.1:8080:80` |
| 13 | 加固 | 根文件系统可写 | 低危 | 2 | `HostConfig.ReadonlyRootfs == false` | 对无状态服务启用 `--read-only`，为必要目录挂载 tmpfs 或数据卷 |

### 3.1 敏感路径匹配（规则 6）

敏感路径集合：

```
/、/etc、/root、/home、/boot、/dev、/proc、/sys、/var/run、/run、/usr、
/bin、/sbin、/lib、/var/lib
```

匹配时会去掉尾部斜杠：路径等于敏感路径或位于其下即命中。示例：

| 路径 | 是否命中 | 原因 |
| --- | --- | --- |
| `/etc` | 是 | 精确匹配 |
| `/etc/nginx` | 是 | 位于 `/etc/` 下 |
| `/home/alice/project` | 是 | 位于 `/home/` 下 |
| `/` | 是 | 根路径本身 |
| `/etcetera` | 否 | 不是路径边界匹配 |
| `/data/app` | 否 | 不在敏感集合中 |
| `/var/lib/data` | 是 | 位于 `/var/lib/` 下 |

注意事项与边界情况：

- 只检查类型为 `bind` 的挂载；命名数据卷和 tmpfs 不参与规则 5、6。
- 运行时套接字由规则 5 优先处理：套接字挂载只报告一次（遇到的首个匹配套接字），同一挂载不再生成敏感路径发现。
- 来源与目标都会检查。把无害的宿主机目录挂载到 `/etc` 也会命中，此时报告 `/etc` 为敏感路径。
- 仅当匹配挂载的 `RW == false` 时，详情文本才会注明“只读”；只读与可写的扣分相同。
- 由于 `/home` 与 `/var/lib` 被视为敏感路径，挂载项目目录或数据目录的开发环境会被标记为中危。这是启发式规则有意的保守取向，请结合实际情况审阅，而不是直接视为漏洞。

### 3.2 发现排序

- 单容器内：高危 → 中危 → 低危，再按扣分从高到低。
- 容器风险排行：按得分升序，再按名称排序。
- 页面问题列表：高危 → 中危 → 低危，再按扣分从高到低、容器名称排序；界面随后应用严重级别筛选（全部 / 高危 / 中危 / 低危）。

## 4. 数据来源与边界情况

- `ContainerDetail` 由 `backend/engine.rs::inspect_container` 从 `inspect <id>` 生成，并传入列表快照中的端口作为回退。Podman 的 inspect 可能不填充 `HostConfig.PortBindings`，因此 `podman ps` 的已发布端口对规则 12 与详情展示很关键。
- `Config.User` 在展示时会归一化：空值变为 `root (默认)`。规则 8 将其视为 root，并同样匹配 `root`、`0`、`0:*` 与 `0(*`。
- 环境变量从 `KEY=VALUE` 字符串解析；没有 `=` 的异常条目会以空值保存，不会被视为凭据值。发现详情只列出键名，凭据值不会出现在发现、评分或活动日志中。
- Capabilities 比较前统一转为大写。`CapDrop` 会被收集用于展示，但 v0.1.0 中不参与任何规则。
- 标签规则：带 `@sha256:` 的引用始终视为已固定版本，即使没有显式标签也不触发规则 11；`undev` 或 `1.0-latest` 这类标签不等于 `latest`，可以通过。
- `NanoCpus` 是 Docker 的 CPU 限制字段。如果某些引擎/版本只通过 quota/period 字段报告 CPU 限制而不填 `NanoCpus`，规则 10 可能仍认为 CPU 未限制。Podman inspect 通常沿用 Docker 字段；如在意这一点，请在目标环境中确认。
- 端口规则 12 检查容器详情中的端口列表。inspect 得到的绑定（及暴露端口）会通过 `merge_baseline_ports` 与列表快照中的已发布端口合并，因此即使 inspect 省略绑定，`ps` 报告的 Podman 已发布映射也能被看到。IPv6 通配 `::` 与 `0.0.0.0` 同等对待。仅暴露但未发布的端口不会被规则 12 标记。
- 巡检不会检查镜像层、安装的软件包、运行中进程、seccomp/AppArmor/SELinux 策略是否真正生效、挂载传播标志，也不会检查 Kubernetes 层面的策略。

## 5. 结果解读与局限

**评分的适用场景**

- 部署或修改容器后进行快速、可重复的配置卫生检查。
- 暴露高影响错误配置（特权模式、运行时套接字挂载、host 命名空间、危险 Capabilities）。
- 跟踪多个容器低危问题的逐步清理。

**它不是什么**

- 不是 CVE 或恶意软件扫描器，不检查镜像内部内容。
- 不是运行时安全监控，不观察运行时行为。
- 不是合规认证（CIS、PCI 等）。
- 并不穷尽：许多加固项（seccomp、AppArmor、用户命名空间重映射、只读 tmpfs、健康检查、日志驱动设置）虽有数据或可从 Inspect 获得，但尚未纳入评分。

**常见误报**

- 以 root 运行、根文件系统可写且未设限制的开发容器，即使本地开发完全可接受，也会累计 12–15 分的中低危扣分。
- `/home` 或 `/var/lib` 下的项目/数据目录绑定挂载会触发规则 6。
- 使用 `latest` 标签的单进程工具会触发规则 11。
- 在私有主机上把端口发布到 `0.0.0.0` 会触发规则 12。

请把排行与发现作为审阅提示；生产环境应结合镜像扫描与运行时策略工具一起使用。

---

# 第二部分 —— 镜像更新雷达

## 6. 概览与数据模型

更新雷达只回答每个带标签本地镜像的一个问题：

> 远程标签当前提供的摘要，是否与本地镜像记录的摘要不同？

它是**只读**的：只向仓库发送 HTTP(S) GET 请求，绝不拉取、修改或删除本地镜像；拉取是单独的显式操作。

**核心类型**（`src/backend/registry.rs`）：

```rust
pub struct ImageRef { registry, repository, tag }

pub enum UpdateStatus { UpToDate, UpdateAvailable, LocalOnly, Error }

pub struct UpdateResult {
    image_id, image, local_digest, remote_digest,
    status, message, checked_at,
}
```

`Image`（来自 `list_images`）提供 `id`、`repo`、`tag`、`digest`、`repo_digests`、`size_bytes`、`created_ts` 与 `containers`。

**本地摘要选择**（`Image::local_digest()`）：

1. 若镜像列表中的 `digest` 以 `sha256:` 开头，优先使用它。
2. 否则取 `repo_digests` 中第一个包含 `@sha256:…` 的条目中的摘要。
3. 否则视为没有本地摘要 → 结果为 `LocalOnly`（“本地镜像没有仓库摘要，可能是本地构建产物”）。

**会话键：** 界面以 `"{image.id}|{image.reference()}"` 映射结果。切换配置会清空结果；单镜像更新拉取只移除该镜像的条目；批量拉取前会清空整个映射。

## 7. 镜像引用归一化

`parse_image_ref(repo, tag)` 将 Docker 与 Podman 风格的镜像名转换为 `{ registry, repository, tag }`。

步骤：

1. 仓库为空或 `<none>` 时返回无引用。
2. 去掉仓库中的 `@digest` 后缀。
3. 若显式标签为空或 `<none>`，使用最后一段路径中的内嵌 `:tag`；仍为空则默认 `latest`。
4. 将仓库拆分为路径段，并去掉最后一段中内嵌的 `:tag`。
5. 仓库判定：若存在多个路径段，且第一段包含 `.` 或 `:`，或等于 `localhost`，第一段即仓库地址；否则仓库默认为 `docker.io`。`index.docker.io` 与 `registry-1.docker.io` 归一化为 `docker.io`。
6. 对于只有单个仓库段的 `docker.io` 镜像，自动补 `library/`（官方镜像）。
7. Registry API 主机：Docker Hub 使用 `registry-1.docker.io`，其他仓库使用仓库值本身。仅 `localhost`、`127.0.0.1`、`[::1]` 使用 `http`，其余使用 `https`。

示例：

| 本地 repo / tag | Registry | Repository | Tag | Manifest 主机 |
| --- | --- | --- | --- | --- |
| `nginx` / `1.27-alpine` | `docker.io` | `library/nginx` | `1.27-alpine` | `registry-1.docker.io` |
| `docker.io/library/ubuntu` / `24.04` | `docker.io` | `library/ubuntu` | `24.04` | `registry-1.docker.io` |
| `openspeedtest/latest` / `latest` | `docker.io` | `openspeedtest/latest` | `latest` | `registry-1.docker.io` |
| `ghcr.io/dockur/windows` / `5.07` | `ghcr.io` | `dockur/windows` | `5.07` | `ghcr.io` |
| `quay.io/toolbx/ubuntu-toolbox` / `22.04` | `quay.io` | `toolbx/ubuntu-toolbox` | `22.04` | `quay.io` |
| `localhost:5000/team/app` / `dev` | `localhost:5000` | `team/app` | `dev` | `localhost:5000`（http） |
| `<none>` / `<none>` | — | — | — | 无引用，`LocalOnly` |

说明：

- Podman 镜像名通常为完全限定形式（`docker.io/library/ubuntu:24.04`），解析器可直接处理。
- 构造 URL 时仓库路径段与标签会进行百分号编码，仓库段之间的 `/` 保留。
- 若某仓库别名需要不同域名（例如内部镜像源使用非标准认证地址），Whaler 会遵循该仓库自己返回的 `WWW-Authenticate` 质询；Manifest URL 本身始终基于归一化后的仓库主机。

## 8. Registry v2 请求流程

Whaler 使用基于 `ureq` 的小型阻塞 HTTP agent：

- 每个 agent 的**全局超时为 7 秒**（覆盖 DNS、连接、TLS、重定向与响应体读取）；
- HTTP 状态码作为数据处理，不视为错误（`http_status_as_error(false)`）；
- 请求头 `User-Agent: Whaler/0.1 (container cockpit)`。

### 8.1 Manifest 请求

```
GET https://{api_host}/v2/{encoded_repository}/manifests/{encoded_tag}
Accept: application/vnd.oci.image.index.v1+json,
        application/vnd.docker.distribution.manifest.list.v2+json,
        application/vnd.oci.image.manifest.v1+json,
        application/vnd.docker.distribution.manifest.v2+json,
        */*;q=0.5
```

优先请求 index / list 媒体类型，使仓库返回多架构 manifest list 摘要——这通常与本地 `RepoDigests` / 镜像列表中记录的摘要一致。

### 8.2 处理 `401` 与仓库凭据

Whaler 会从标准认证文件读取 `docker login` / `podman login` 保存在本机的凭据（`$DOCKER_CONFIG/config.json`、`~/.docker/config.json`、`$REGISTRY_AUTH_FILE`、`$XDG_RUNTIME_DIR/containers/auth.json`、`$XDG_CONFIG_HOME/containers/auth.json`、`~/.config/containers/auth.json`）。直接包含 base64 `auth` 或 `username`/`password` 的 `auths` 条目会按仓库主机归一化；不会调用外部 credential helper。

若 Manifest 请求返回 HTTP 401：

1. 读取 `WWW-Authenticate` 响应头。若是 **Basic** 质询且存在该仓库凭据，则携带 `Authorization: Basic {base64(username:password)}` 重试一次 Manifest 请求。
2. 否则解析 `Bearer realm="…",service="…",scope="…"[,account="…"]`（支持引号值与引号内逗号），构造令牌 URL `{realm}?service={service}&scope={scope}`（若有 `account` 追加 `&account=…`；缺失 scope 时回退 `repository:{repository}:pull`）。
3. 以 `Accept: application/json` GET 令牌 URL；有凭据时附加 Basic `Authorization` 头。JSON 响应可以是 `token` 或 `access_token`；空令牌或非 200 响应均视为错误。
4. 携带 `Authorization: Bearer {token}` 重试一次 Manifest 请求。

只会重试一次。令牌端点失败或重试后仍非 200 时，结果为 `Error` 并给出映射后的消息。没有保存凭据时仍使用匿名流程；可在镜像页管理仓库登录/退出。

### 8.3 读取摘要

HTTP 200 时，响应头 `Docker-Content-Digest` 必须存在且以 `sha256:` 开头，该值即远程摘要。若响应头缺失或格式错误，则检查失败并提示“远程仓库响应缺少 Docker-Content-Digest 摘要”。不解析响应体。

### 8.4 流程

```
check_image_update(image)
  ├─ 悬空镜像？                → LocalOnly
  ├─ parse_image_ref 失败？    → Error
  ├─ 无本地摘要？              → LocalOnly
  └─ fetch_remote_digest（有保存的 docker/podman 凭据时自动携带）
        ├─ GET manifest
        │     ├─ 200 → 读取 Docker-Content-Digest
        │     ├─ 401 Basic → 携带 Basic 重试 → 200 / 错误
        │     └─ 401 Bearer → 获取令牌（有凭据则带 Basic）→ 再次 GET manifest → 200 / 错误
        └─ 比较摘要（不区分大小写）
              相等 → UpToDate
              不同 → UpdateAvailable
```

## 9. 并发扫描

- `check_updates(images)` 使用作用域 OS 线程实现有界工作池，工作线程数为 `min(镜像数, 6)`。
- 工作线程通过 `AtomicUsize` 获取索引；每个结果写入共享 `Vec<Option<UpdateResult>>` 中对应的原始下标位置（由 `Mutex` 保护）。
- 无论完成顺序如何，输出始终与输入镜像列表顺序一致。
- 每个镜像都会创建自己的 `ureq` agent，因此一个缓慢或无法解析的仓库最多消耗 7 秒，然后该镜像报告超时。六个并发下，10 个镜像且其中数个仓库不可达时通常需要约两个超时波次。
- 扫描作为后台任务运行（`updates_scanning = true`）；扫描期间顶栏显示状态，重复触发会被忽略。若当前配置 epoch 已变化，结果会被丢弃。
- 单镜像重试（`check_image_update`）作为单个后台任务运行，只更新一个映射条目，不会设置全局“扫描中”标志。

## 10. 状态分类与失败原因映射

| 状态 | 界面标签 | 条件 |
| --- | --- | --- |
| `UpdateAvailable` | 有可用更新 | 远程摘要与本地摘要不同 |
| `UpToDate` | 已是最新 | 远程摘要与本地摘要相同（不区分大小写） |
| `LocalOnly` | 仅本地 | 悬空镜像（无 repo/tag）、无法解析引用或没有本地摘要——通常是本地构建的镜像 |
| `Error` | 检查失败 | 解析失败、网络错误、超时、DNS 失败、未授权/禁止访问、标签不存在、限流、5xx、缺少摘要响应头或令牌失败 |

**HTTP 与网络错误消息**（来自 `fetch_remote_digest` 与 `short_error`）：

| 条件 | 消息模式 |
| --- | --- |
| `ureq` 传输错误包含 `timeout` / `timed out` | `网络错误：连接超时，当前网络无法访问该镜像仓库` |
| 传输错误包含 `dns`、`name or service not known` 或 `failed to lookup` | `网络错误：域名解析失败，请检查网络或 DNS 设置` |
| 传输错误包含 `connection refused` | `网络错误：连接被拒绝，仓库可能不可达` |
| 其他传输错误 | `网络错误：<首行，截断至 140 字符>` |
| Manifest 请求返回 HTTP 401 或 403（无凭据/凭据无效） | `未授权（私有仓库需要先登录）` / `未授权（私有仓库凭据无效或缺少权限）` |
| HTTP 404 | `远程仓库不存在 {repository}:{tag}` |
| HTTP 429 | `触发仓库速率限制，请稍后重试` |
| HTTP 5xx | `远程仓库暂时不可用（HTTP {status}）` |
| 其他非 200 | `远程仓库返回 HTTP {status}` |
| 200 但缺少有效 `Docker-Content-Digest` | `远程仓库响应缺少 Docker-Content-Digest 摘要` |
| 令牌端点非 200 | `获取仓库令牌失败（HTTP {status}）` |
| `WWW-Authenticate` 缺少 realm | `远程仓库要求认证，但未提供 Bearer 认证地址` |
| 令牌 JSON 无效 / 令牌为空 | `令牌响应不是合法 JSON` / `远程仓库返回了空令牌` |

非错误状态的界面消息：

- `UpToDate`：“本地摘要与远程仓库一致”
- `UpdateAvailable`：“远程仓库摘要已变化，建议拉取最新镜像”
- `LocalOnly`（悬空镜像）：“悬空镜像，没有可比较的远程标签”
- `LocalOnly`（无摘要）：“本地镜像没有仓库摘要，可能是本地构建产物”

更新表格在状态徽章下显示对应消息；过长消息在表格中截断。状态标签与消息均已本地化；在设置界面切换语言时会重新扫描已有更新雷达，使生成的消息使用新语言。

## 11. 拉取更新

### 11.1 单个镜像

- 入口：镜像页行内 **拉取更新** 按钮，或“镜像更新”页可更新行的按钮。
- 作为后台任务执行 `pull <引用>`。成功后移除该镜像的扫描结果（镜像页在重新扫描前显示“待检查”），写入活动日志与 Toast，并刷新快照。
- 拉取失败时保留原扫描结果并报告错误。

### 11.2 批量拉取

- 至少有一个镜像为 `UpdateAvailable` 时，“镜像更新”页顶栏与摘要卡提供 **全部拉取 (N)**，点击后弹出确认框列出引用列表。
- 确认后在同一个后台任务中按顺序拉取所有当前可更新引用。开始前会清空整个更新结果映射，因此完成后各行在重新扫描前显示“待检查”。
- 结果会汇总成功与失败；存在失败时任务以错误 Toast/记录呈现，同时报告成功数量。

### 11.3 拉取更新不会做什么

- Whaler 不会在更新时重建容器、重启应用栈或清理旧镜像。Toast 与确认框都会提示：已有容器在重新创建前继续使用当前镜像。
- 引擎的 `pull` 会原地覆盖本地标签；旧镜像 ID 可能以无标签形式保留，直到被清理。

## 12. 已验证行为与已知限制

- **实机验证：** 在开发环境中，`ghcr.io/dockur/windows:5.07` 的 GHCR 查询成功，摘要一致并报告 `UpToDate`。`registry::tests::live_registry_lookup` 会执行真实的 GHCR manifest 查询，默认被忽略。
- **开发网络中的 Docker Hub：** 沙箱无法访问 `registry-1.docker.io` 与 `auth.docker.io`，因此 Docker Hub 镜像（`ubuntu:24.04`、`debian:trixie`、`openspeedtest/latest:latest`）在更新雷达中显示超时。URL 构造与 401 质询流程有单元测试覆盖，相同代码路径在 GHCR 上工作正常，但在该网络中未对 Docker Hub 本身做实机验证。
- **私有仓库：** 会复用标准 Docker/Podman 认证文件中保存的凭据进行 Bearer/Basic 认证。不会读取外部 credential helper 与 Docker 守护进程镜像源/代理配置，因此仅配置 helper 或自定义代理时仍可能报告未授权。
- **限流：** Docker Hub 等仓库可能限制匿名 manifest 请求（HTTP 429 映射）。扫描之间没有缓存，重复扫描会产生新的请求。
- **多架构摘要：** 部分引擎或镜像存储可能记录平台特定摘要，而不是 manifest list 摘要；此时多架构标签可能显示“有可用更新”，即使本地平台镜像已是最新。拉取前请核对界面给出的本地/远程摘要。
- **仓库兼容性：** 支持标准 Docker Registry HTTP API v2 / OCI Distribution 仓库，包括非默认端口以及回环主机上的明文 HTTP。专有仓库 API、Docker 守护进程的镜像源配置与凭据助手不在支持范围。
- **不做持久化：** 结果与上次扫描时间仅在内存中，重启 Whaler 即清空。每次扫描都会检查快照中的所有镜像，没有按标签的 TTL 缓存，也不使用 ETag 条件请求。

---

# 第三部分 —— Whaler 自身的安全边界

- **无守护进程、无网络监听：** Whaler 是桌面 GUI 进程，不开放任何 HTTP/TCP 端口。
- **引擎命令不经过 shell 拼接：** 参数以 `Vec<String>` 直接传给 `std::process::Command`；命令预览的 shell 引号仅用于展示与剪贴板复制。
- **容器 exec 是有意的代码执行功能：** 终端标签以选中容器的权限（等同 `docker exec` / `podman exec`）在容器内运行 `/bin/sh -c`。它不能直接执行宿主机命令，但特权容器或带宿主机挂载的容器可能暴露相应宿主机资源。
- **原始 inspect 数据留在本地：** 环境变量、标签与 inspect JSON 仅保存在内存并在本地渲染。类似凭据的环境变量值会在概览中隐藏，也不会进入巡检发现，但在原始“配置”标签与底层数据中仍然存在。
- **剪贴板操作均由用户触发：** 只有点击对应按钮时才会复制日志、JSON、命令、id 或挂载点。
- **仓库流量：** 仅向镜像所在仓库及其认证地址发送 HTTPS（回环仓库为 HTTP）请求；存在保存的凭据时会随 manifest 查询发送给对应仓库/认证域。没有遥测、统计或 Whaler 自身的更新检查。User-Agent 包含应用名称与版本。
- **本地配置：** `config.json` 保存配置名称、CLI 路径、全局参数、刷新间隔、模板、主题、语言与通知开关；`activity.json` 保存最近 150 条活动记录。全局参数可能包含敏感的 SSH 选项或主机名；文件以默认用户权限写入用户配置目录。仓库登录弹窗中输入的密码仅通过 stdin 传给引擎 CLI，绝不会写入 Whaler 配置。v0.1.0 没有密钥管理集成。
- **进程权限：** Whaler 拥有的权限与运行它的用户完全一致，包括该用户可访问的 Docker/Podman socket 或远程凭据。请把能访问 Whaler 桌面会话视为能访问这些引擎。
- **活动日志：** 持久化到本地 `activity.json`（最多 150 条变更任务记录），可能包含引擎输出（包括路径或用户名）；可在抽屉中清空。
- **供应链：** 内嵌 SVG 图标、字体与 Rust 依赖全部编译进二进制；前端不加载远程脚本或网页内容。

---

# 附录 —— 快速验证清单

**安全巡检**

1. 运行 `cargo test --lib`：测试覆盖干净容器 100 分/A 级、危险容器累计高危发现、凭据值不进入发现文本、敏感路径边界匹配、严重级别计数与评分。
2. 在应用中进入“安全巡检”，对存在特权容器的引擎（例如 distrobox 容器）执行巡检：应出现高危发现“特权模式运行”（−25）、root 用户发现、未设限制与可写根文件系统发现，评分明显下降。
3. 确认类似凭据的环境变量在容器概览中显示为隐藏，在巡检发现中只出现键名。
4. 增加或删除一个容器，确认出现过期横幅；点击 **重新巡检** 后横幅消失。

**镜像更新雷达**

1. `cargo test --lib`：单元测试覆盖 Docker Hub 官方镜像引用、Podman 风格完全限定名称、GHCR/Quay 解析、悬空引用、Bearer 质询解析与本地摘要选择。
2. `cargo test --lib registry::tests::live_registry_lookup -- --ignored`：真实 GHCR manifest 查询（需要访问 `ghcr.io`）。
3. 在可访问 GHCR 的网络中扫描镜像：GHCR 镜像应显示“已是最新”或“有可用更新”及真实摘要；本地构建镜像显示“仅本地”；不可达仓库显示“检查失败”及超时/网络消息。
4. 拉取更新后该镜像的扫描结果应被移除，已有容器在手动重新创建前应继续运行。

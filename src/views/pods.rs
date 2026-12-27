use crate::app::*;
use crate::assets::icon;
use crate::backend::engine;
use crate::backend::models::{EngineKind, Pod, Profile, short_id};
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, div, px};

fn pod_color(status: &str) -> gpui::Rgba {
    match status.to_ascii_lowercase().as_str() {
        "running" => theme::green(),
        "degraded" => theme::amber(),
        "created" => theme::blue(),
        "exited" | "stopped" => theme::faint(),
        "error" | "dead" => theme::red(),
        _ => theme::muted(),
    }
}

fn pod_state(status: &str) -> (&'static str, &'static str) {
    match status.to_ascii_lowercase().as_str() {
        "running" => ("running", "运行中"),
        "degraded" => ("paused", "降级"),
        "created" => ("created", "已创建"),
        "exited" | "stopped" => ("exited", "已停止"),
        "error" | "dead" => ("dead", "异常"),
        "paused" => ("paused", "已暂停"),
        _ => ("exited", "未知"),
    }
}

impl Whaler {
    pub(crate) fn render_pods(&self, cx: &mut Context<Self>) -> AnyElement {
        let profile = self
            .config
            .active()
            .cloned()
            .unwrap_or_else(|| Profile::local(EngineKind::Docker));
        if !profile.kind.supports_pods() {
            let podman_profile = self
                .config
                .profiles
                .iter()
                .find(|p| p.kind == EngineKind::Podman)
                .cloned();
            let mut actions = div().flex().items_center().gap(px(8.));
            if let Some(pm) = podman_profile {
                let pid = pm.id.clone();
                let label = format!("切换到 {}", pm.name);
                actions = actions.child(
                    btn_primary("pods-switch-podman", Some("zap"), label).on_click(
                        cx.listener(move |this, _, _, cx| this.switch_profile(pid.clone(), cx)),
                    ),
                );
            }
            actions = actions.child(
                btn_secondary("pods-add-podman", Some("plus"), "添加 Podman 连接")
                    .on_click(cx.listener(|this, _, _, cx| this.open_add_profile_modal(cx))),
            );
            let feature_rows = [
                (
                    "component",
                    "共享命名空间",
                    "Pod 内的容器共享网络（可选 IPC / PID / UTS），通过 localhost 直接互访",
                ),
                (
                    "network",
                    "统一发布端口",
                    "端口在 Pod 级别发布，由内部容器共同使用，避免端口冲突",
                ),
                (
                    "boxes",
                    "基础设施容器",
                    "Podman 自动维护 infra 容器来持有命名空间，业务容器可独立启停",
                ),
            ];
            let mut features = div().flex().flex_col().gap(px(10.)).w_full().mt(px(8.));
            for (ic, title, desc) in feature_rows {
                features = features.child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(11.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_none()
                                .size(px(34.))
                                .rounded(px(9.))
                                .bg(theme::purple_soft())
                                .text_color(theme::purple())
                                .child(icon(ic).size(px(17.))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text())
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .line_height(px(18.))
                                        .text_color(theme::muted())
                                        .child(desc),
                                ),
                        ),
                );
            }
            return div()
                .id("pods-page")
                .size_full()
                .overflow_y_scroll()
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .p(px(26.))
                        .child(
                            card_pad()
                                .w(px(660.))
                                .mt(px(24.))
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .size(px(58.))
                                        .rounded(px(17.))
                                        .bg(theme::purple_soft())
                                        .text_color(theme::purple())
                                        .mb(px(8.))
                                        .child(icon("component").size(px(29.))),
                                )
                                .child(
                                    div()
                                        .text_size(px(18.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text())
                                        .child("Pod 是 Podman 的原生能力"),
                                )
                                .child(
                                    div()
                                        .max_w(px(520.))
                                        .text_size(px(12.5))
                                        .line_height(px(20.))
                                        .text_color(theme::muted())
                                        .text_center()
                                        .child(format!(
                                            "当前连接「{}」是 {} 引擎。Docker 没有 Pod 概念；切换到 Podman 即可在这里创建、启停与管理 Pod。",
                                            profile.name,
                                            profile.kind.display()
                                        )),
                                )
                                .child(features)
                                .child(div().mt(px(12.)).child(actions)),
                        ),
                )
                .into_any_element();
        }

        let all = &self.snapshot.pods;
        let q = self.query.trim().to_lowercase();
        let filtered: Vec<&Pod> = all
            .iter()
            .filter(|p| {
                if q.is_empty() {
                    return true;
                }
                let hay = format!(
                    "{} {} {} {} {}",
                    p.name,
                    p.id,
                    p.status,
                    p.networks.join(" "),
                    p.containers
                        .iter()
                        .map(|c| format!("{} {}", c.name, c.id))
                        .collect::<Vec<_>>()
                        .join(" ")
                )
                .to_lowercase();
                q.split_whitespace().all(|t| hay.contains(t))
            })
            .collect();
        let running_pods = all.iter().filter(|p| p.running()).count();

        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .text_size(px(12.5))
                    .text_color(theme::muted())
                    .child(format!(
                        "共 {} 个 Pod · {} 个运行中",
                        all.len(),
                        running_pods
                    ))
                    .when(!q.is_empty(), |d| {
                        d.child(pill(
                            format!("筛选出 {} 个", filtered.len()),
                            theme::accent(),
                            theme::accent_soft(),
                        ))
                    }),
            )
            .child(self.render_search_box(cx));

        let content: AnyElement = if all.is_empty() {
            card()
                .flex()
                .flex_col()
                .items_center()
                .pb(px(12.))
                .child(empty_state(
                    "component",
                    theme::purple(),
                    "还没有 Pod",
                    "Pod 是一组共享网络与命名空间的容器，适合把紧密协作的服务（如 Web + Sidecar）作为一个单元部署",
                ))
                .child(
                    btn_primary("empty-create-pod", Some("plus"), "创建第一个 Pod")
                        .on_click(cx.listener(|this, _, _, cx| this.open_create_pod_modal(cx))),
                )
                .into_any_element()
        } else if filtered.is_empty() {
            card()
                .child(empty_state(
                    "search",
                    theme::faint(),
                    "没有匹配的 Pod",
                    "尝试更换搜索关键字，或清空筛选条件",
                ))
                .into_any_element()
        } else {
            let mut grid = div().grid().grid_cols(2).gap(px(12.)).w_full();
            for (i, p) in filtered.iter().enumerate() {
                let p = *p;
                let (state, state_text) = pod_state(&p.status);
                let open_pod = p.clone();
                let pid_toggle = p.id.clone();
                let pid_restart = p.id.clone();
                let pname_del = p.name.clone();
                let is_running = p.running();
                let (toggle_icon, toggle_verb) = if is_running {
                    ("square", "stop")
                } else {
                    ("play", "start")
                };

                let mut containers_col = div().flex().flex_col().gap(px(2.));
                if p.containers.is_empty() {
                    containers_col = containers_col.child(
                        div()
                            .py(px(4.))
                            .text_size(px(11.5))
                            .text_color(theme::faint())
                            .child("Pod 中还没有业务容器"),
                    );
                } else {
                    for c in &p.containers {
                        containers_col = containers_col.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .py(px(5.))
                                .child(dot(pod_color(&c.status), 6.))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .truncate()
                                        .text_size(px(12.))
                                        .text_color(theme::text().opacity(0.92))
                                        .child(c.name.clone()),
                                )
                                .child(
                                    div()
                                        .font_family(theme::FONT_MONO)
                                        .text_size(px(10.))
                                        .text_color(theme::faint())
                                        .child(short_id(&c.id)),
                                )
                                .child(pill(
                                    if c.status.is_empty() {
                                        "unknown".into()
                                    } else {
                                        c.status.clone()
                                    },
                                    pod_color(&c.status),
                                    pod_color(&c.status).opacity(0.12),
                                )),
                        );
                    }
                }
                let mut nets = div().flex().items_center().gap(px(5.)).flex_wrap();
                if p.networks.is_empty() {
                    nets = nets.child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme::faint())
                            .child("—"),
                    );
                } else {
                    for n in &p.networks {
                        nets = nets.child(pill(n.clone(), theme::amber(), theme::amber_soft()));
                    }
                }

                let toggle_title = format!("{} Pod {}", engine::verb_label(toggle_verb), p.name);
                let restart_title = format!("重启 Pod {}", p.name);
                grid = grid.child(
                    card_pad()
                        .id(format!("pod-card-{i}"))
                        .flex()
                        .flex_col()
                        .gap(px(11.))
                        .min_w(px(0.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .flex_none()
                                        .size(px(40.))
                                        .rounded(px(11.))
                                        .bg(theme::purple_soft())
                                        .text_color(theme::purple())
                                        .child(icon("component").size(px(20.))),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .gap(px(3.))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(7.))
                                                .min_w(px(0.))
                                                .child(
                                                    div()
                                                        .min_w(px(0.))
                                                        .truncate()
                                                        .text_size(px(14.5))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(theme::text())
                                                        .child(p.name.clone()),
                                                )
                                                .child(state_pill(state, state_text)),
                                        )
                                        .child(
                                            div()
                                                .font_family(theme::FONT_MONO)
                                                .text_size(px(10.5))
                                                .text_color(theme::faint())
                                                .truncate()
                                                .child(format!(
                                                    "{} · 创建于 {}",
                                                    p.short_id(),
                                                    if p.created.is_empty() { "—" } else { &p.created }
                                                )),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(1.))
                                        .flex_none()
                                        .child(
                                            icon_btn(format!("pod-inspect-{i}"), "file-text", theme::muted(), theme::text())
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.open_pod_drawer(open_pod.clone(), cx);
                                                })),
                                        )
                                        .child(
                                            icon_btn(
                                                format!("pod-toggle-{i}"),
                                                toggle_icon,
                                                if is_running { theme::amber() } else { theme::green() },
                                                if is_running { theme::amber() } else { theme::green() },
                                            )
                                            .on_click(cx.listener({
                                                let title = toggle_title.clone();
                                                move |this, _, _, cx| {
                                                    let id = pid_toggle.clone();
                                                    let title = title.clone();
                                                    this.run_task(title, cx, move |p| engine::pod_action(p, &id, toggle_verb));
                                                }
                                            })),
                                        )
                                        .child(
                                            icon_btn(format!("pod-restart-{i}"), "rotate-cw", theme::muted(), theme::blue())
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    let id = pid_restart.clone();
                                                    let title = restart_title.clone();
                                                    this.run_task(title, cx, move |p| engine::pod_action(p, &id, "restart"));
                                                })),
                                        )
                                        .child(
                                            icon_btn(format!("pod-delete-{i}"), "trash-2", theme::muted(), theme::red())
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    let name = pname_del.clone();
                                                    this.open_confirm(
                                                        ConfirmModal {
                                                            title: "删除 Pod".into(),
                                                            message: format!("确定要强制删除 Pod「{name}」及其中的所有容器吗？未持久化的数据将丢失。"),
                                                            confirm_label: "删除 Pod".into(),
                                                            danger: true,
                                                            action: ConfirmAction::RemovePod { name },
                                                        },
                                                        cx,
                                                    );
                                                })),
                                        ),
                                ),
                        )
                        .child(div().w_full().h(px(1.)).bg(theme::border()))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .child(
                                    div()
                                        .text_size(px(10.)
                                        )
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::faint())
                                        .child(format!("包含容器 ({})", p.containers.len())),
                                )
                                .child(containers_col),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(theme::faint())
                                        .child("网络"),
                                )
                                .child(nets),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(7.))
                                .text_size(px(10.5))
                                .text_color(theme::faint())
                                .child(icon("server").size(px(12.)))
                                .child("Infra 容器")
                                .child(
                                    div()
                                        .font_family(theme::FONT_MONO)
                                        .text_color(theme::muted())
                                        .child(short_id(&p.infra_id)),
                                ),
                        ),
                );
            }
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .w_full()
                .child(grid)
                .child(
                    div().text_size(px(11.)).text_color(theme::faint()).child(
                        "Pod 由 Podman 管理；点击「创建 Pod」可设置发布端口与共享命名空间。",
                    ),
                )
                .into_any_element()
        };

        div()
            .id("pods-page")
            .size_full()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .p(px(26.))
                    .pb(px(32.))
                    .w_full()
                    .child(toolbar)
                    .child(content),
            )
            .into_any_element()
    }
}
